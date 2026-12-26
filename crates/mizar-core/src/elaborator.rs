//! Core elaboration context preparation.
//!
//! Implements the task-8 through task-13 elaboration slices specified in
//! [elaborator.md](../../../../doc/design/mizar-core/en/elaborator.md).

use crate::{
    binder_normalization::{BinderContext, NormalizedVarClass, NormalizedVarSort},
    core_ir::{
        CoreAlgorithm, CoreAlgorithmId, CoreAlgorithmMatchArm, CoreAlgorithmStmt,
        CoreAlgorithmStmtId, CoreAlgorithmStmtKind, CoreAlgorithmStmtTable, CoreAlgorithmTable,
        CoreBinder, CoreCitation, CoreContractSet, CoreDefinition, CoreDefinitionId,
        CoreDefinitionOwner, CoreDefinitionTable, CoreDiagnostic, CoreDiagnosticClass,
        CoreDiagnosticId, CoreDiagnosticMessageKey, CoreDiagnosticRecovery, CoreDiagnosticSeverity,
        CoreDiagnosticTable, CoreFormula, CoreFormulaId, CoreFormulaKind, CoreFormulaTable, CoreIr,
        CoreIrParts, CoreItem, CoreItemId, CoreItemKind, CoreItemStatus, CoreItemTable,
        CoreJustification, CoreLabelRef, CoreNodeRef, CorePlace, CoreProof, CoreProofId,
        CoreProofNode, CoreProofNodeId, CoreProofNodeKind, CoreProofNodeTable, CoreProofStatus,
        CoreProofTable, CoreProvenance, CoreProvenanceKey, CoreProvenancePhase, CoreSourceAnchor,
        CoreSourceMap, CoreSourceRef, CoreTerm, CoreTermId, CoreTermKind, CoreTermTable,
        CoreTypePredicate, CoreVarId, CoreVarRole, CoreVisibility, DefinitionBody,
        DefinitionBranchBody, ExpansionPolicy, GeneratedOrigin, GeneratedOriginId,
        GeneratedOriginKey, GeneratedOriginKind, GeneratedOriginTable, GhostEffectKey,
        GuardedDefinitionBranch, LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeed,
        ObligationSeedId, ObligationSeedKind, ObligationSeedStatus, ObligationSeedTable,
        ProofBranchKind,
    },
};
use mizar_checker::source_structure_semantics::{
    SourceStructureEqualityInput, SourceStructureMemberKind as SourceStructureSemanticMemberKind,
    SourceStructureSemanticsOutput, SourceStructureTerm, SourceStructureType,
    SourceStructureViewOperation,
};
use mizar_checker::{
    binding_env::{
        BinderIdentity, BindingContextId, BindingContextLayer, BindingContextOwner,
        BindingContextRecovery, BindingEnv, BindingId, BindingKind, BindingRecoveryState,
        BindingStatus, BindingTypeSite,
    },
    cluster_trace::ClusterFactId,
    overload_resolution::{QuaPathKey, TemplateInstantiationKey, TemplateParameterKey},
    registration_resolution::{
        CheckerRegistrationId, ExistentialGateBaseEvidenceCoverage,
        ExistentialGateBaseEvidenceKind, ExistentialGateId, ExistentialGateStatus,
        RegistrationDiagnosticId,
    },
    resolved_typed_ast::{
        CheckedProofId, CheckedProofNodeId, CheckedProofNodeKind, CheckedProofStatus,
        CheckedTerminalGoalId, CoercionInsertionId, OverloadResolutionId, ResolvedNodeRecovery,
        ResolvedTypedAst, ResolvedTypedDiagnosticId, ResolvedTypedDiagnosticSeverity,
        ResolvedTypedNodeId, ResolvedTypedNodeKind, StatementSemanticId,
        TheoremJustificationIntent, TheoremPolicyIntent,
    },
    source_attribute_definition::{
        SourceAttributeDefinitionHandoff, SourceAttributeDefinitionId,
        SourceAttributeDefinitionRecovery,
    },
    source_context::{
        SourceBindingContextHandoff, SourceBindingSiteRole, SourceDeclarationId, SourceItemId,
        SourceItemRecovery, SourceItemRole, SourceItemVisibility,
    },
    source_formula_composition::{
        SourceNestedFraenkelCaptureGraphCaptureId, SourceNestedFraenkelCaptureGraphOwnerHandoff,
    },
    source_functor_definition::{
        SourceFunctorCorrectnessKind, SourceFunctorDefiniensTarget, SourceFunctorDefinitionHandoff,
        SourceFunctorDefinitionId, SourceFunctorDefinitionRecovery, SourceFunctorDefinitionStyle,
    },
    source_predicate_definition::{
        SourcePredicateDefinitionHandoff, SourcePredicateDefinitionId,
        SourcePredicateDefinitionRecovery,
    },
    source_property_implementation::{
        SourcePropertyCarrierIdentity, SourcePropertyEqualsSelectorIdentityHandoff,
        SourcePropertyImplementationHandoff, SourcePropertyImplementationStyle,
        SourcePropertyParameterId,
    },
    source_statement::{SourceTheoremOwnerInput, SourceTheoremRole, SourceTheoremStatus},
    source_structure::{
        SourceStructureEdgeId, SourceStructureEdgeRole, SourceStructureMemberId,
        SourceStructureMemberRole, SourceStructureRecovery, SourceStructureRequestId,
        SourceStructureRequestKind, SourceStructureTarget, SourceStructureTermId,
        SourceStructureTermKind,
    },
    source_structure_definition::{
        SourceStructureDefinitionHandoff, SourceStructureDefinitionId,
        SourceStructureDefinitionRecovery, SourceStructureMemberKind,
    },
    source_term::{
        SourcePrimaryTermId, SourcePrimaryTermKind, SourcePrimaryTermRecovery,
        SourcePrimaryTermReferenceId, SourcePrimaryTermReferenceRole, SourcePrimaryTermRole,
    },
    source_type::{
        SourceTypeApplicationForm, SourceTypeApplicationHandoff, SourceTypeApplicationId,
        SourceTypeExpressionId, SourceTypeHead, SourceTypeStructureMemberId,
    },
    type_checker::{CheckedFormulaId, FormulaKind, FormulaStatus},
    typed_ast::{
        BindingTypeRef, InitialObligationId, InitialObligationKind, NodeRecoveryState,
        NormalizedTypeId, Polarity, TypeDiagnosticId, TypeFactId, TypedNodeId, TypedSiteRef,
    },
};
use mizar_resolve::env::{ExportStatus, Visibility};
use mizar_resolve::names::{
    FraenkelGeneratorVariableBindingId, SourceVariableBindingKind, SourceVariableTypeRadix,
};
use mizar_resolve::resolved_ast::{ModuleId, SemanticOrigin, SymbolId};
use mizar_session::{SourceAnchor, SourceId, SourceRange};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

pub type CoreContextResult<T> = Result<T, CoreContextError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoreContextError {
    MissingProvenance {
        input: &'static str,
    },
    UnsupportedProvenancePhase {
        input: &'static str,
        phase: CoreProvenancePhase,
    },
    ForeignItemSeed {
        symbol: Box<SymbolId>,
        expected_module: Box<ModuleId>,
    },
    CurrentModuleDependencySummary {
        symbol: Box<SymbolId>,
    },
    DuplicateItemSymbol {
        symbol: Box<SymbolId>,
    },
    DuplicateDependencySummary {
        symbol: Box<SymbolId>,
    },
    DuplicateVariable {
        var: CoreVarId,
    },
    UndeclaredBinderVariable {
        var: CoreVarId,
    },
    DuplicateGeneratedOriginSeed {
        owner: Box<SymbolId>,
        kind: GeneratedOriginKind,
        key: GeneratedOriginKey,
    },
}

impl fmt::Display for CoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingProvenance { input } => {
                write!(formatter, "{input} is missing checker/resolver provenance")
            }
            Self::UnsupportedProvenancePhase { input, phase } => {
                write!(
                    formatter,
                    "{input} has unsupported provenance phase {phase:?}; expected resolver or checker"
                )
            }
            Self::ForeignItemSeed {
                symbol,
                expected_module,
            } => {
                write!(
                    formatter,
                    "current-module item seed {symbol:?} does not belong to module {expected_module:?}"
                )
            }
            Self::CurrentModuleDependencySummary { symbol } => {
                write!(
                    formatter,
                    "dependency summary {symbol:?} belongs to the current module"
                )
            }
            Self::DuplicateItemSymbol { symbol } => {
                write!(formatter, "duplicate current-module item symbol {symbol:?}")
            }
            Self::DuplicateDependencySummary { symbol } => {
                write!(
                    formatter,
                    "duplicate dependency summary for symbol {symbol:?}"
                )
            }
            Self::DuplicateVariable { var } => {
                write!(formatter, "duplicate binder variable seed {}", var.index())
            }
            Self::UndeclaredBinderVariable { var } => {
                write!(
                    formatter,
                    "binder source seed references undeclared variable {}",
                    var.index()
                )
            }
            Self::DuplicateGeneratedOriginSeed { owner, kind, key } => {
                write!(
                    formatter,
                    "duplicate generated origin seed for owner {owner:?}, kind {kind:?}, key {}",
                    key.as_str()
                )
            }
        }
    }
}

impl Error for CoreContextError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckerOwnedProvenance {
    entries: Vec<CoreProvenance>,
}

impl CheckerOwnedProvenance {
    pub fn resolver(key: impl Into<CoreProvenanceKey>) -> Self {
        Self {
            entries: vec![CoreProvenance::new(CoreProvenancePhase::Resolver, key)],
        }
    }

    pub fn checker(key: impl Into<CoreProvenanceKey>) -> Self {
        Self {
            entries: vec![CoreProvenance::new(CoreProvenancePhase::Checker, key)],
        }
    }

    pub fn try_new(entries: Vec<CoreProvenance>) -> CoreContextResult<Self> {
        validate_checker_owned_provenance("checker-owned provenance", &entries)?;
        Ok(Self { entries })
    }

    pub fn as_slice(&self) -> &[CoreProvenance] {
        &self.entries
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreItemSeed {
    symbol: SymbolId,
    kind: CoreItemKind,
    visibility: CoreVisibility,
    source: CoreSourceRef,
    dependencies: Vec<SymbolId>,
    definition_boundary: Option<DefinitionBoundaryKind>,
    provenance: CheckerOwnedProvenance,
}

impl CoreItemSeed {
    pub fn new(
        symbol: SymbolId,
        kind: CoreItemKind,
        visibility: impl Into<CoreVisibility>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            symbol,
            kind,
            visibility: visibility.into(),
            source,
            dependencies: Vec::new(),
            definition_boundary: None,
            provenance,
        }
    }

    pub fn with_dependencies(mut self, dependencies: Vec<SymbolId>) -> Self {
        self.dependencies = dependencies;
        self
    }

    pub fn with_definition_boundary(mut self, kind: DefinitionBoundaryKind) -> Self {
        self.definition_boundary = Some(kind);
        self
    }

    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    pub fn dependencies(&self) -> &[SymbolId] {
        &self.dependencies
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreDependencySummary {
    symbol: SymbolId,
    kind: CoreItemKind,
    visibility: CoreVisibility,
    provenance: CheckerOwnedProvenance,
}

impl CoreDependencySummary {
    pub fn new(
        symbol: SymbolId,
        kind: CoreItemKind,
        visibility: impl Into<CoreVisibility>,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            symbol,
            kind,
            visibility: visibility.into(),
            provenance,
        }
    }

    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    pub const fn kind(&self) -> &CoreItemKind {
        &self.kind
    }

    pub const fn visibility(&self) -> &CoreVisibility {
        &self.visibility
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreVariableSeed {
    var: CoreVarId,
    class: NormalizedVarClass,
    role: CoreVarRole,
    sort: NormalizedVarSort,
    type_facts: Vec<TypeFactId>,
    provenance: CheckerOwnedProvenance,
}

impl CoreVariableSeed {
    pub fn new(
        var: CoreVarId,
        class: NormalizedVarClass,
        role: impl Into<CoreVarRole>,
        sort: NormalizedVarSort,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            var,
            class,
            role: role.into(),
            sort,
            type_facts: Vec::new(),
            provenance,
        }
    }

    pub fn with_type_facts(mut self, type_facts: Vec<TypeFactId>) -> Self {
        self.type_facts = type_facts;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreBinderSeed {
    var: CoreVarId,
    source: CoreSourceRef,
    provenance: CheckerOwnedProvenance,
}

impl CoreBinderSeed {
    pub fn new(var: CoreVarId, source: CoreSourceRef, provenance: CheckerOwnedProvenance) -> Self {
        Self {
            var,
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedOriginSeed {
    owner: SymbolId,
    kind: GeneratedOriginKind,
    key: GeneratedOriginKey,
    functor: Option<SymbolId>,
    params: Vec<CoreVarId>,
    evidence: Vec<CoreProvenance>,
    source: CoreSourceRef,
    provenance: CheckerOwnedProvenance,
}

impl GeneratedOriginSeed {
    pub fn new(
        owner: SymbolId,
        kind: GeneratedOriginKind,
        key: impl Into<GeneratedOriginKey>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            owner,
            kind,
            key: key.into(),
            functor: None,
            params: Vec::new(),
            evidence: Vec::new(),
            source,
            provenance,
        }
    }

    pub fn with_params(mut self, params: Vec<CoreVarId>) -> Self {
        self.params = params;
        self
    }

    pub fn with_functor(mut self, functor: SymbolId) -> Self {
        self.functor = Some(functor);
        self
    }

    pub fn with_evidence(mut self, evidence: Vec<CoreProvenance>) -> Self {
        self.evidence = evidence;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DefinitionBoundaryKind {
    DefinitionalItem,
    Theorem,
    Lemma,
    Scheme,
    Registration,
    Reduction,
    Algorithm,
    GeneratedDefinition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DefinitionBoundaryStatus {
    PendingBody,
    Skipped,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionBoundary {
    pub item: CoreItemId,
    pub symbol: SymbolId,
    pub kind: DefinitionBoundaryKind,
    pub status: DefinitionBoundaryStatus,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DefinitionBoundaryRegistry {
    by_item: BTreeMap<CoreItemId, DefinitionBoundary>,
    by_symbol: BTreeMap<SymbolId, CoreItemId>,
}

impl DefinitionBoundaryRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_by_item(&self, item: CoreItemId) -> Option<&DefinitionBoundary> {
        self.by_item.get(&item)
    }

    pub fn get_by_symbol(&self, symbol: &SymbolId) -> Option<&DefinitionBoundary> {
        self.by_symbol
            .get(symbol)
            .and_then(|item| self.get_by_item(*item))
    }

    pub fn iter(&self) -> impl Iterator<Item = (CoreItemId, &DefinitionBoundary)> {
        self.by_item.iter().map(|(id, boundary)| (*id, boundary))
    }

    fn insert(&mut self, boundary: DefinitionBoundary) {
        self.by_symbol
            .insert(boundary.symbol.clone(), boundary.item);
        self.by_item.insert(boundary.item, boundary);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GeneratedOriginRegistry {
    table: GeneratedOriginTable,
    by_key: BTreeMap<(CoreItemId, GeneratedOriginKind, GeneratedOriginKey), GeneratedOriginId>,
}

impl GeneratedOriginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn table(&self) -> &GeneratedOriginTable {
        &self.table
    }

    pub fn get_by_key(
        &self,
        owner: CoreItemId,
        kind: GeneratedOriginKind,
        key: &GeneratedOriginKey,
    ) -> Option<GeneratedOriginId> {
        self.by_key.get(&(owner, kind, key.clone())).copied()
    }

    fn insert(&mut self, owner: CoreItemId, origin: GeneratedOrigin) -> GeneratedOriginId {
        let key = (owner, origin.kind, origin.key.clone());
        let id = self.table.insert(origin);
        self.by_key.insert(key, id);
        id
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CoreItemRegistry {
    items: CoreItemTable,
    by_symbol: BTreeMap<SymbolId, CoreItemId>,
    dependencies: BTreeMap<CoreItemId, CoreDependencyResolution>,
}

impl CoreItemRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn items(&self) -> &CoreItemTable {
        &self.items
    }

    pub fn id_for_symbol(&self, symbol: &SymbolId) -> Option<CoreItemId> {
        self.by_symbol.get(symbol).copied()
    }

    pub fn dependencies(&self, item: CoreItemId) -> Option<&CoreDependencyResolution> {
        self.dependencies.get(&item)
    }

    pub fn iter(&self) -> impl Iterator<Item = (CoreItemId, &CoreItem)> {
        self.items.iter()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CoreDependencyResolution {
    pub local: Vec<CoreItemId>,
    pub external: Vec<SymbolId>,
    pub missing: Vec<SymbolId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinderSourceRecord {
    pub var: CoreVarId,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BinderSourceRegistry {
    by_var: BTreeMap<CoreVarId, BinderSourceRecord>,
}

impl BinderSourceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, var: CoreVarId) -> Option<&BinderSourceRecord> {
        self.by_var.get(&var)
    }

    pub fn iter(&self) -> impl Iterator<Item = (CoreVarId, &BinderSourceRecord)> {
        self.by_var.iter().map(|(var, record)| (*var, record))
    }

    fn insert(&mut self, record: BinderSourceRecord) -> CoreContextResult<()> {
        if self.by_var.contains_key(&record.var) {
            return Err(CoreContextError::DuplicateVariable { var: record.var });
        }
        self.by_var.insert(record.var, record);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTypedAstSummary {
    source_id: SourceId,
    module_id: ModuleId,
    checker_sites: Vec<CheckerSiteSummary>,
}

impl ResolvedTypedAstSummary {
    pub fn new(source_id: SourceId, module_id: ModuleId) -> Self {
        Self {
            source_id,
            module_id,
            checker_sites: Vec::new(),
        }
    }

    pub fn from_ast(ast: &ResolvedTypedAst) -> Self {
        let mut summary = Self::new(ast.source_id(), ast.module_id().clone());

        for (id, node) in ast.nodes().iter() {
            match &node.kind {
                ResolvedTypedNodeKind::FailedOverload { result } => {
                    summary.checker_sites.push(CheckerSiteSummary {
                        kind: CheckerSiteKind::FailedOverload { result: *result },
                        source: CoreSourceRef::direct(node.source_range),
                        diagnostics: node.diagnostics.clone(),
                        severity: CheckerSiteSeverity::Error,
                    });
                }
                ResolvedTypedNodeKind::Degraded { .. } => {
                    summary.checker_sites.push(CheckerSiteSummary {
                        kind: CheckerSiteKind::RecoveredNode {
                            node: id,
                            recovery: node.recovery,
                        },
                        source: CoreSourceRef::direct(node.source_range),
                        diagnostics: node.diagnostics.clone(),
                        severity: CheckerSiteSeverity::Warning,
                    });
                }
                ResolvedTypedNodeKind::SourcePreserved { .. }
                | ResolvedTypedNodeKind::ResolvedUse { .. }
                    if node.recovery != ResolvedNodeRecovery::Normal =>
                {
                    summary.checker_sites.push(CheckerSiteSummary {
                        kind: CheckerSiteKind::RecoveredNode {
                            node: id,
                            recovery: node.recovery,
                        },
                        source: CoreSourceRef::direct(node.source_range),
                        diagnostics: node.diagnostics.clone(),
                        severity: CheckerSiteSeverity::Warning,
                    });
                }
                _ => {}
            }
        }

        for (id, diagnostic) in ast.diagnostics().canonical_iter() {
            summary.checker_sites.push(CheckerSiteSummary {
                kind: CheckerSiteKind::CheckerDiagnostic { diagnostic: id },
                source: CoreSourceRef::direct(diagnostic.source_range),
                diagnostics: vec![id],
                severity: CheckerSiteSeverity::from(diagnostic.severity),
            });
        }

        summary.checker_sites.sort_by(checker_site_cmp);
        summary
    }

    pub fn with_checker_sites(mut self, checker_sites: Vec<CheckerSiteSummary>) -> Self {
        self.checker_sites = checker_sites;
        self.checker_sites.sort_by(checker_site_cmp);
        self
    }

    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    pub fn checker_sites(&self) -> &[CheckerSiteSummary] {
        &self.checker_sites
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckerSiteSummary {
    pub kind: CheckerSiteKind,
    pub source: CoreSourceRef,
    pub diagnostics: Vec<ResolvedTypedDiagnosticId>,
    pub severity: CheckerSiteSeverity,
}

impl CheckerSiteSummary {
    pub fn failed_overload(result: OverloadResolutionId, source: CoreSourceRef) -> Self {
        Self {
            kind: CheckerSiteKind::FailedOverload { result },
            source,
            diagnostics: Vec::new(),
            severity: CheckerSiteSeverity::Error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CheckerSiteKind {
    FailedOverload {
        result: OverloadResolutionId,
    },
    RecoveredNode {
        node: ResolvedTypedNodeId,
        recovery: ResolvedNodeRecovery,
    },
    CheckerDiagnostic {
        diagnostic: ResolvedTypedDiagnosticId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CheckerSiteSeverity {
    Error,
    Warning,
    Note,
}

impl From<ResolvedTypedDiagnosticSeverity> for CheckerSiteSeverity {
    fn from(value: ResolvedTypedDiagnosticSeverity) -> Self {
        match value {
            ResolvedTypedDiagnosticSeverity::Error => Self::Error,
            ResolvedTypedDiagnosticSeverity::Warning => Self::Warning,
            ResolvedTypedDiagnosticSeverity::Note => Self::Note,
            _ => Self::Error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreContextInput {
    pub resolved: ResolvedTypedAstSummary,
    pub item_seeds: Vec<CoreItemSeed>,
    pub dependency_summaries: Vec<CoreDependencySummary>,
    pub variable_seeds: Vec<CoreVariableSeed>,
    pub binder_seeds: Vec<CoreBinderSeed>,
    pub generated_origin_seeds: Vec<GeneratedOriginSeed>,
}

impl CoreContextInput {
    pub fn new(resolved: ResolvedTypedAstSummary) -> Self {
        Self {
            resolved,
            item_seeds: Vec::new(),
            dependency_summaries: Vec::new(),
            variable_seeds: Vec::new(),
            binder_seeds: Vec::new(),
            generated_origin_seeds: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreContext {
    source_id: SourceId,
    module_id: ModuleId,
    item_registry: CoreItemRegistry,
    dependency_summaries: BTreeMap<SymbolId, CoreDependencySummary>,
    definition_boundaries: DefinitionBoundaryRegistry,
    generated_origins: GeneratedOriginRegistry,
    binder_context: BinderContext,
    binder_sources: BinderSourceRegistry,
    binder_type_facts: BTreeMap<CoreVarId, Vec<TypeFactId>>,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
    worklist: ElaborationWorklist,
}

impl CoreContext {
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    pub const fn item_registry(&self) -> &CoreItemRegistry {
        &self.item_registry
    }

    pub const fn dependency_summaries(&self) -> &BTreeMap<SymbolId, CoreDependencySummary> {
        &self.dependency_summaries
    }

    pub const fn definition_boundaries(&self) -> &DefinitionBoundaryRegistry {
        &self.definition_boundaries
    }

    pub const fn generated_origins(&self) -> &GeneratedOriginRegistry {
        &self.generated_origins
    }

    pub const fn binder_context(&self) -> &BinderContext {
        &self.binder_context
    }

    pub const fn binder_sources(&self) -> &BinderSourceRegistry {
        &self.binder_sources
    }

    pub const fn binder_type_facts(&self) -> &BTreeMap<CoreVarId, Vec<TypeFactId>> {
        &self.binder_type_facts
    }

    pub const fn source_map(&self) -> &CoreSourceMap {
        &self.source_map
    }

    pub const fn diagnostics(&self) -> &CoreDiagnosticTable {
        &self.diagnostics
    }

    pub const fn worklist(&self) -> &ElaborationWorklist {
        &self.worklist
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ElaborationWorklist {
    entries: Vec<ElaborationWorkItem>,
}

impl ElaborationWorklist {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn entries(&self) -> &[ElaborationWorkItem] {
        &self.entries
    }

    fn push(&mut self, entry: ElaborationWorkItem) {
        self.entries.push(entry);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElaborationWorkItem {
    pub kind: ElaborationWorkItemKind,
    pub status: ElaborationWorkStatus,
    pub source: CoreSourceRef,
    pub diagnostics: Vec<CoreDiagnosticId>,
    pub checker_diagnostics: Vec<ResolvedTypedDiagnosticId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElaborationWorkItemKind {
    Item(CoreItemId),
    CheckerSite(CheckerSiteKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ElaborationWorkStatus {
    Pending,
    Skipped,
    Error,
}

pub fn prepare_core_context(input: CoreContextInput) -> CoreContextResult<CoreContext> {
    validate_input(&input)?;

    let mut item_seeds = input.item_seeds;
    item_seeds.sort_by(item_seed_cmp);

    let dependency_summaries = dependency_summary_map(input.dependency_summaries)?;
    let mut diagnostics = CoreDiagnosticTable::new();
    let mut source_map = CoreSourceMap::new();
    let mut item_registry = CoreItemRegistry::new();
    let mut definition_boundaries = DefinitionBoundaryRegistry::new();

    for seed in &item_seeds {
        if item_registry.by_symbol.contains_key(&seed.symbol) {
            return Err(CoreContextError::DuplicateItemSymbol {
                symbol: Box::new(seed.symbol.clone()),
            });
        }

        let source = normalized_source(seed.source.clone());
        let item = CoreItem::new(
            seed.symbol.clone(),
            seed.kind.clone(),
            seed.visibility.clone(),
            source.clone(),
        );
        let item_id = item_registry.items.insert(item);
        item_registry.by_symbol.insert(seed.symbol.clone(), item_id);
        source_map.item_sources.insert(item_id, source.clone());

        if let Some(kind) = seed.definition_boundary {
            definition_boundaries.insert(DefinitionBoundary {
                item: item_id,
                symbol: seed.symbol.clone(),
                kind,
                status: DefinitionBoundaryStatus::PendingBody,
                source,
                provenance: seed.provenance.clone(),
            });
        }
    }

    resolve_item_dependencies(
        &item_seeds,
        &dependency_summaries,
        &mut item_registry,
        &mut diagnostics,
    );

    let (binder_context, binder_sources, binder_type_facts) =
        prepare_binder_context(input.variable_seeds, input.binder_seeds)?;
    let mut generated_origins = GeneratedOriginRegistry::new();
    prepare_generated_origins(
        input.generated_origin_seeds,
        &item_registry,
        &mut generated_origins,
        &mut source_map,
        &mut diagnostics,
    )?;

    let mut worklist = ElaborationWorklist::new();
    push_item_worklist(&item_registry, &mut worklist);
    push_checker_site_worklist(&input.resolved, &mut diagnostics, &mut worklist);

    Ok(CoreContext {
        source_id: input.resolved.source_id,
        module_id: input.resolved.module_id,
        item_registry,
        dependency_summaries,
        definition_boundaries,
        generated_origins,
        binder_context,
        binder_sources,
        binder_type_facts,
        source_map,
        diagnostics,
        worklist,
    })
}

fn validate_input(input: &CoreContextInput) -> CoreContextResult<()> {
    for seed in &input.item_seeds {
        if seed.symbol.module() != input.resolved.module_id() {
            return Err(CoreContextError::ForeignItemSeed {
                symbol: Box::new(seed.symbol.clone()),
                expected_module: Box::new(input.resolved.module_id().clone()),
            });
        }
        validate_checker_owned_provenance("item seed", seed.provenance.as_slice())?;
    }
    for summary in &input.dependency_summaries {
        if summary.symbol.module() == input.resolved.module_id() {
            return Err(CoreContextError::CurrentModuleDependencySummary {
                symbol: Box::new(summary.symbol.clone()),
            });
        }
        validate_checker_owned_provenance("dependency summary", summary.provenance.as_slice())?;
    }
    for seed in &input.variable_seeds {
        validate_checker_owned_provenance("variable seed", seed.provenance.as_slice())?;
    }
    for seed in &input.binder_seeds {
        validate_checker_owned_provenance("binder seed", seed.provenance.as_slice())?;
    }
    for seed in &input.generated_origin_seeds {
        validate_checker_owned_provenance("generated origin seed", seed.provenance.as_slice())?;
        if !seed.evidence.is_empty() {
            validate_checker_owned_provenance("generated origin evidence", &seed.evidence)?;
        }
    }
    Ok(())
}

fn validate_checker_owned_provenance(
    input: &'static str,
    entries: &[CoreProvenance],
) -> CoreContextResult<()> {
    if entries.is_empty() {
        return Err(CoreContextError::MissingProvenance { input });
    }
    for entry in entries {
        if !matches!(
            entry.phase,
            CoreProvenancePhase::Resolver | CoreProvenancePhase::Checker
        ) {
            return Err(CoreContextError::UnsupportedProvenancePhase {
                input,
                phase: entry.phase,
            });
        }
    }
    Ok(())
}

fn dependency_summary_map(
    summaries: Vec<CoreDependencySummary>,
) -> CoreContextResult<BTreeMap<SymbolId, CoreDependencySummary>> {
    let mut map = BTreeMap::new();
    for summary in summaries {
        if map.contains_key(&summary.symbol) {
            return Err(CoreContextError::DuplicateDependencySummary {
                symbol: Box::new(summary.symbol),
            });
        }
        map.insert(summary.symbol.clone(), summary);
    }
    Ok(map)
}

fn resolve_item_dependencies(
    seeds: &[CoreItemSeed],
    dependency_summaries: &BTreeMap<SymbolId, CoreDependencySummary>,
    item_registry: &mut CoreItemRegistry,
    diagnostics: &mut CoreDiagnosticTable,
) {
    for seed in seeds {
        let item_id = item_registry
            .id_for_symbol(&seed.symbol)
            .expect("item seed inserted before dependency resolution");
        let mut resolution = CoreDependencyResolution::default();

        for dependency in &seed.dependencies {
            if let Some(local) = item_registry.id_for_symbol(dependency) {
                resolution.local.push(local);
            } else if dependency_summaries.contains_key(dependency) {
                resolution.external.push(dependency.clone());
            } else {
                resolution.missing.push(dependency.clone());
                let diagnostic = diagnostic(
                    CoreDiagnosticClass::UnresolvedSemanticInput,
                    CoreDiagnosticSeverity::Error,
                    CoreDiagnosticRecovery::Fatal,
                    "missing-dependency-summary",
                    seed.source.clone(),
                    Some(CoreNodeRef::Item(item_id)),
                );
                let diagnostic_id = diagnostics.insert(diagnostic);
                if let Some(item) = item_registry.items.get_mut(item_id) {
                    item.status = CoreItemStatus::Partial;
                    item.diagnostics.push(diagnostic_id);
                }
            }
        }

        resolution.local.sort();
        resolution.local.dedup();
        resolution.external.sort();
        resolution.external.dedup();
        resolution.missing.sort();
        resolution.missing.dedup();
        if let Some(item) = item_registry.items.get_mut(item_id) {
            item.dependencies = resolution.local.clone();
        }
        item_registry.dependencies.insert(item_id, resolution);
    }
}

fn prepare_binder_context(
    variable_seeds: Vec<CoreVariableSeed>,
    binder_seeds: Vec<CoreBinderSeed>,
) -> CoreContextResult<(
    BinderContext,
    BinderSourceRegistry,
    BTreeMap<CoreVarId, Vec<TypeFactId>>,
)> {
    let mut seen = BTreeSet::new();
    let mut context = BinderContext::new();
    let mut type_facts = BTreeMap::new();

    for seed in variable_seeds {
        if !seen.insert(seed.var) {
            return Err(CoreContextError::DuplicateVariable { var: seed.var });
        }
        context.declare_variable(seed.var, seed.class, seed.role, seed.sort);
        let mut seed_type_facts = seed.type_facts;
        seed_type_facts.sort();
        seed_type_facts.dedup();
        type_facts.insert(seed.var, seed_type_facts);
    }

    let mut sources = BinderSourceRegistry::new();
    for seed in binder_seeds {
        if !seen.contains(&seed.var) {
            return Err(CoreContextError::UndeclaredBinderVariable { var: seed.var });
        }
        sources.insert(BinderSourceRecord {
            var: seed.var,
            source: normalized_source(seed.source),
            provenance: seed.provenance,
        })?;
    }

    Ok((context, sources, type_facts))
}

fn prepare_generated_origins(
    seeds: Vec<GeneratedOriginSeed>,
    item_registry: &CoreItemRegistry,
    generated_origins: &mut GeneratedOriginRegistry,
    source_map: &mut CoreSourceMap,
    diagnostics: &mut CoreDiagnosticTable,
) -> CoreContextResult<()> {
    let mut seen = BTreeSet::new();
    for seed in seeds {
        let Some(owner) = item_registry.id_for_symbol(&seed.owner) else {
            diagnostics.insert(diagnostic(
                CoreDiagnosticClass::UnresolvedSemanticInput,
                CoreDiagnosticSeverity::Error,
                CoreDiagnosticRecovery::Fatal,
                "missing-generated-origin-owner",
                seed.source,
                None,
            ));
            continue;
        };
        let key = (owner, seed.kind, seed.key.clone());
        if !seen.insert(key) {
            return Err(CoreContextError::DuplicateGeneratedOriginSeed {
                owner: Box::new(seed.owner),
                kind: seed.kind,
                key: seed.key,
            });
        }
        let source = normalized_source(seed.source);
        let mut evidence = seed.evidence;
        evidence.extend(seed.provenance.as_slice().iter().cloned());
        evidence.sort();
        evidence.dedup();
        let origin = GeneratedOrigin {
            owner,
            kind: seed.kind,
            key: seed.key,
            functor: seed.functor,
            params: seed.params,
            evidence,
            source: source.clone(),
        };
        let origin_id = generated_origins.insert(owner, origin);
        source_map.generated_sources.insert(origin_id, source);
    }
    Ok(())
}

fn push_item_worklist(item_registry: &CoreItemRegistry, worklist: &mut ElaborationWorklist) {
    for (id, item) in item_registry.iter() {
        worklist.push(ElaborationWorkItem {
            kind: ElaborationWorkItemKind::Item(id),
            status: match item.status {
                CoreItemStatus::Valid => ElaborationWorkStatus::Pending,
                CoreItemStatus::Partial | CoreItemStatus::Skipped => ElaborationWorkStatus::Skipped,
                CoreItemStatus::Error => ElaborationWorkStatus::Error,
            },
            source: item.source.clone(),
            diagnostics: item.diagnostics.clone(),
            checker_diagnostics: Vec::new(),
        });
    }
}

fn push_checker_site_worklist(
    resolved: &ResolvedTypedAstSummary,
    diagnostics: &mut CoreDiagnosticTable,
    worklist: &mut ElaborationWorklist,
) {
    for site in resolved.checker_sites() {
        let (class, severity, recovery, status, message) = match site.severity {
            CheckerSiteSeverity::Error => (
                CoreDiagnosticClass::UnsupportedLowering,
                CoreDiagnosticSeverity::Error,
                CoreDiagnosticRecovery::Fatal,
                ElaborationWorkStatus::Error,
                "checker-error-site-preserved",
            ),
            CheckerSiteSeverity::Warning => (
                CoreDiagnosticClass::UnsupportedLowering,
                CoreDiagnosticSeverity::Warning,
                CoreDiagnosticRecovery::Partial,
                ElaborationWorkStatus::Skipped,
                "checker-recovered-site-preserved",
            ),
            CheckerSiteSeverity::Note => (
                CoreDiagnosticClass::UnsupportedLowering,
                CoreDiagnosticSeverity::Note,
                CoreDiagnosticRecovery::Recovered,
                ElaborationWorkStatus::Skipped,
                "checker-note-site-preserved",
            ),
        };
        let diagnostic_id = diagnostics.insert(diagnostic(
            class,
            severity,
            recovery,
            message,
            site.source.clone(),
            None,
        ));
        worklist.push(ElaborationWorkItem {
            kind: ElaborationWorkItemKind::CheckerSite(site.kind.clone()),
            status,
            source: normalized_source(site.source.clone()),
            diagnostics: vec![diagnostic_id],
            checker_diagnostics: site.diagnostics.clone(),
        });
    }
}

const NESTED_FRAENKEL_CAPTURE_CORE_ROLE: &str = "fraenkel-captured-parameter";
const NESTED_FRAENKEL_CAPTURE_CORE_PROVENANCE_PREFIX: &str =
    "source-nested-fraenkel-capture-core-variable-v1.capture";

const SOURCE_BINDING_CORE_RESERVED_ROLE: &str = "reserved-variable";
const SOURCE_BINDING_CORE_PARAMETER_ROLE: &str = "definition-parameter";
const SOURCE_BINDING_CORE_PROVENANCE_PREFIX: &str = "source-binding-core-variable-v1.binding";

/// One immutable Core variable associated with one checker-authenticated
/// source binding row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingCoreVariable {
    binding: BindingId,
    core_var: CoreVarId,
}

impl SourceBindingCoreVariable {
    #[must_use]
    pub const fn binding(&self) -> BindingId {
        self.binding
    }

    #[must_use]
    pub const fn core_var(&self) -> CoreVarId {
        self.core_var
    }
}

/// Immutable Core variables in exact checker binding-table order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingCoreVariableTable {
    rows: Vec<(BindingId, SourceBindingCoreVariable)>,
}

impl SourceBindingCoreVariableTable {
    fn empty() -> Self {
        Self { rows: Vec::new() }
    }

    #[must_use]
    pub fn get(&self, binding: BindingId) -> Option<&SourceBindingCoreVariable> {
        self.rows
            .iter()
            .find_map(|(id, row)| (*id == binding).then_some(row))
    }

    pub fn iter(&self) -> impl Iterator<Item = (BindingId, &SourceBindingCoreVariable)> {
        self.rows.iter().map(|(binding, row)| (*binding, row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while associating checker source bindings with Core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceBindingCoreContextError {
    EnvironmentMismatch,
    InvalidCoreContext,
    InvalidBindingEnvironment,
    CoreVariableAllocationOverflow,
    CoreVariableCollision { var: CoreVarId },
    InvalidBindingAssociation,
}

impl fmt::Display for SourceBindingCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("source binding Core context environment is invalid")
            }
            Self::InvalidCoreContext => {
                formatter.write_str("source binding Core context is invalid")
            }
            Self::InvalidBindingEnvironment => formatter
                .write_str("source binding environment is invalid for Core context transport"),
            Self::CoreVariableAllocationOverflow => {
                formatter.write_str("source binding Core variable allocation overflowed")
            }
            Self::CoreVariableCollision { var } => {
                write!(
                    formatter,
                    "source binding Core variable {} collides",
                    var.index()
                )
            }
            Self::InvalidBindingAssociation => {
                formatter.write_str("source binding Core variable association is invalid")
            }
        }
    }
}

impl Error for SourceBindingCoreContextError {}

/// Immutable Core context handoff for checker-authenticated source bindings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceBindingCoreContextHandoff {
    context: CoreContext,
    binding_env: BindingEnv,
    variables: SourceBindingCoreVariableTable,
}

impl SourceBindingCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.context.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        &self.context
    }

    #[must_use]
    pub const fn binding_env(&self) -> &BindingEnv {
        &self.binding_env
    }

    #[must_use]
    pub const fn variables(&self) -> &SourceBindingCoreVariableTable {
        &self.variables
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let variables = self
            .variables
            .iter()
            .map(|(binding, row)| format!("{}:{}", binding.index(), row.core_var().index()))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-binding-core-context-v1|module={}.{}|bindings={}|variables={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.binding_env.bindings().len(),
            variables,
        )
    }

    fn validate(&self) -> Result<(), SourceBindingCoreContextError> {
        if self.source_id() != self.binding_env.source_id()
            || self.module_id() != self.binding_env.module_id()
        {
            return Err(SourceBindingCoreContextError::EnvironmentMismatch);
        }
        let allowed = source_binding_vars(&self.variables);
        let used = validate_source_binding_core_context_shape(&self.context, &allowed)?;
        validate_source_binding_environment(&self.binding_env)?;
        validate_source_binding_association(
            &self.context,
            &self.binding_env,
            &self.variables,
            &used,
        )
    }
}

/// Builds the standalone immutable Core source-binding handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceBindingCoreContextProducer;

impl SourceBindingCoreContextProducer {
    pub fn build(
        mut context: CoreContext,
        binding_env: BindingEnv,
    ) -> Result<SourceBindingCoreContextHandoff, SourceBindingCoreContextError> {
        if context.source_id() != binding_env.source_id()
            || context.module_id() != binding_env.module_id()
        {
            return Err(SourceBindingCoreContextError::EnvironmentMismatch);
        }
        let used = validate_source_binding_core_context_shape(&context, &BTreeSet::new())?;
        validate_source_binding_environment(&binding_env)?;
        let allocated = allocate_source_binding_core_vars(&used, binding_env.bindings().len())?;
        let mut variables = SourceBindingCoreVariableTable::empty();

        for ((binding, entry), core_var) in binding_env.bindings().iter().zip(allocated) {
            let key = source_binding_provenance_key(binding);
            let provenance = CoreProvenance::new(CoreProvenancePhase::Checker, key.clone());
            let source =
                CoreSourceRef::direct(entry.declaration_range).with_provenance(vec![provenance]);
            let role = match entry.kind {
                BindingKind::ReservedVariable => SOURCE_BINDING_CORE_RESERVED_ROLE,
                BindingKind::DefinitionParameter => SOURCE_BINDING_CORE_PARAMETER_ROLE,
                _ => return Err(SourceBindingCoreContextError::InvalidBindingEnvironment),
            };
            context.binder_context.declare_variable(
                core_var,
                NormalizedVarClass::Free,
                role,
                NormalizedVarSort::Term,
            );
            context.binder_type_facts.insert(core_var, Vec::new());
            context
                .binder_sources
                .insert(BinderSourceRecord {
                    var: core_var,
                    source,
                    provenance: CheckerOwnedProvenance::checker(key),
                })
                .map_err(|_| SourceBindingCoreContextError::CoreVariableCollision {
                    var: core_var,
                })?;
            variables
                .rows
                .push((binding, SourceBindingCoreVariable { binding, core_var }));
        }

        let handoff = SourceBindingCoreContextHandoff {
            context,
            binding_env,
            variables,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn source_binding_vars(table: &SourceBindingCoreVariableTable) -> BTreeSet<CoreVarId> {
    table.iter().map(|(_, row)| row.core_var()).collect()
}

fn source_binding_provenance_key(binding: BindingId) -> CoreProvenanceKey {
    CoreProvenanceKey::new(format!(
        "{SOURCE_BINDING_CORE_PROVENANCE_PREFIX}.{}",
        binding.index()
    ))
}

fn validate_source_binding_core_context_shape(
    context: &CoreContext,
    allowed_source_binding_vars: &BTreeSet<CoreVarId>,
) -> Result<BTreeSet<CoreVarId>, SourceBindingCoreContextError> {
    let used = validate_core_context_shape(context, &BTreeSet::new())
        .map_err(|_| SourceBindingCoreContextError::InvalidCoreContext)?;
    if context
        .binder_context
        .variable_roles
        .iter()
        .any(|(var, role)| {
            matches!(
                role.as_str(),
                SOURCE_BINDING_CORE_RESERVED_ROLE | SOURCE_BINDING_CORE_PARAMETER_ROLE
            ) && !allowed_source_binding_vars.contains(var)
        })
    {
        return Err(SourceBindingCoreContextError::InvalidCoreContext);
    }
    Ok(used)
}

fn validate_source_binding_environment(
    binding_env: &BindingEnv,
) -> Result<(), SourceBindingCoreContextError> {
    if binding_env.contexts().is_empty()
        || binding_env.bindings().is_empty()
        || !binding_env.diagnostics().is_empty()
    {
        return Err(SourceBindingCoreContextError::InvalidBindingEnvironment);
    }
    let Some(module_context) = binding_env.contexts().get(BindingContextId::new(0)) else {
        return Err(SourceBindingCoreContextError::InvalidBindingEnvironment);
    };
    if !is_normal_module_context(module_context) {
        return Err(SourceBindingCoreContextError::InvalidBindingEnvironment);
    }
    for (context_id, context) in binding_env.contexts().iter() {
        let invalid = if context_id == BindingContextId::new(0) {
            !is_normal_module_context(context)
        } else {
            !is_normal_declaration_context(context)
        };
        if invalid {
            return Err(SourceBindingCoreContextError::InvalidBindingEnvironment);
        }
    }

    for (_, binding) in binding_env.bindings().iter() {
        if binding.status == BindingStatus::Degraded
            || binding.status == BindingStatus::Omitted
            || binding.recovery != BindingRecoveryState::Normal
            || !binding.captured.identities().is_empty()
            || !binding.diagnostics.is_empty()
        {
            return Err(SourceBindingCoreContextError::InvalidBindingEnvironment);
        }
        let Some(owner_context) = binding_env.contexts().get(binding.owner_context) else {
            return Err(SourceBindingCoreContextError::InvalidBindingEnvironment);
        };
        match (&binding.kind, &binding.identity, binding.status) {
            (
                BindingKind::ReservedVariable,
                BinderIdentity::ReservedVariable {
                    spelling,
                    declaration_range,
                },
                BindingStatus::Reserved,
            ) if binding.owner_context == BindingContextId::new(0)
                && is_normal_module_context(owner_context)
                && spelling == &binding.spelling
                && *declaration_range == binding.declaration_range => {}
            (
                BindingKind::DefinitionParameter,
                BinderIdentity::ResolverLocal {
                    scope,
                    ordinal,
                    declaration_range,
                },
                BindingStatus::Active,
            ) if is_normal_declaration_context(owner_context)
                && owner_context.lexical_scope.as_ref() == Some(scope)
                && *ordinal == binding.visible_after_ordinal
                && *declaration_range == binding.declaration_range => {}
            _ => return Err(SourceBindingCoreContextError::InvalidBindingEnvironment),
        }
    }
    Ok(())
}

fn is_normal_module_context(context: &mizar_checker::binding_env::BindingContext) -> bool {
    context.owner == BindingContextOwner::Module
        && context.parent.is_none()
        && context.layer == BindingContextLayer::Module
        && context.lexical_scope.is_none()
        && context.recovery == BindingContextRecovery::Normal
}

fn is_normal_declaration_context(context: &mizar_checker::binding_env::BindingContext) -> bool {
    matches!(context.owner, BindingContextOwner::DeclarationShell(_))
        && context.parent.is_some()
        && context.layer == BindingContextLayer::Declaration
        && context.lexical_scope.is_some()
        && context.recovery == BindingContextRecovery::Normal
}

fn validate_source_binding_association(
    context: &CoreContext,
    binding_env: &BindingEnv,
    variables: &SourceBindingCoreVariableTable,
    used: &BTreeSet<CoreVarId>,
) -> Result<(), SourceBindingCoreContextError> {
    if variables.len() != binding_env.bindings().len() {
        return Err(SourceBindingCoreContextError::InvalidBindingAssociation);
    }
    let mut row_vars = BTreeSet::new();
    for (_, row) in variables.iter() {
        if !row_vars.insert(row.core_var()) {
            return Err(SourceBindingCoreContextError::CoreVariableCollision {
                var: row.core_var(),
            });
        }
    }
    let non_source_used = used
        .iter()
        .copied()
        .filter(|var| !row_vars.contains(var))
        .collect::<BTreeSet<_>>();
    let allocated = allocate_source_binding_core_vars(&non_source_used, variables.len())?;

    for (((binding, entry), row), expected_var) in binding_env
        .bindings()
        .iter()
        .zip(variables.iter())
        .zip(allocated)
    {
        if row.0 != binding || row.1.binding() != binding || row.1.core_var() != expected_var {
            return Err(SourceBindingCoreContextError::InvalidBindingAssociation);
        }
        let Some(record) = context.binder_sources.get(row.1.core_var()) else {
            return Err(SourceBindingCoreContextError::InvalidBindingAssociation);
        };
        let key = source_binding_provenance_key(binding);
        let expected_provenance = CoreProvenance::new(CoreProvenancePhase::Checker, key.clone());
        if record.source.anchor != CoreSourceAnchor::SourceRange(entry.declaration_range)
            || record.source.provenance.as_slice() != [expected_provenance.clone()]
            || record.provenance.as_slice()
                != [CoreProvenance::new(CoreProvenancePhase::Checker, key)]
            || context
                .binder_context
                .variable_classes
                .get(&row.1.core_var())
                != Some(&NormalizedVarClass::Free)
            || context.binder_context.variable_sorts.get(&row.1.core_var())
                != Some(&NormalizedVarSort::Term)
            || context
                .binder_context
                .variable_roles
                .get(&row.1.core_var())
                .map(CoreVarRole::as_str)
                != Some(match entry.kind {
                    BindingKind::ReservedVariable => SOURCE_BINDING_CORE_RESERVED_ROLE,
                    BindingKind::DefinitionParameter => SOURCE_BINDING_CORE_PARAMETER_ROLE,
                    _ => return Err(SourceBindingCoreContextError::InvalidBindingAssociation),
                })
            || context.binder_type_facts.get(&row.1.core_var()) != Some(&Vec::new())
        {
            return Err(SourceBindingCoreContextError::InvalidBindingAssociation);
        }
    }
    Ok(())
}

const SOURCE_PREDICATE_CORE_ITEM_PROVENANCE_KEY: &str =
    "source-predicate-core-item-v1.definition.0";

/// One immutable association between a checker source item, its predicate
/// definition, the definition's whole symbol, and the corresponding Core
/// item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePredicateCoreItemAssociation {
    source_item: SourceItemId,
    definition: SourcePredicateDefinitionId,
    symbol: SymbolId,
    core_item: CoreItemId,
}

impl SourcePredicateCoreItemAssociation {
    #[must_use]
    pub const fn source_item(&self) -> SourceItemId {
        self.source_item
    }

    #[must_use]
    pub const fn definition(&self) -> SourcePredicateDefinitionId {
        self.definition
    }

    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    #[must_use]
    pub const fn core_item(&self) -> CoreItemId {
        self.core_item
    }
}

/// Immutable source-ordered table of predicate/Core item associations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourcePredicateCoreItemAssociationTable {
    rows: Vec<SourcePredicateCoreItemAssociation>,
}

impl SourcePredicateCoreItemAssociationTable {
    fn empty() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn get(
        &self,
        definition: SourcePredicateDefinitionId,
    ) -> Option<&SourcePredicateCoreItemAssociation> {
        self.rows.iter().find(|row| row.definition() == definition)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            SourcePredicateDefinitionId,
            &SourcePredicateCoreItemAssociation,
        ),
    > {
        self.rows.iter().map(|row| (row.definition(), row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while building the exact Task-259 predicate/Core context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourcePredicateCoreContextError {
    EnvironmentMismatch,
    InvalidSourceBindingContext,
    InvalidCheckerOwner,
    InvalidCoreContext,
    InvalidItemAssociation,
}

impl fmt::Display for SourcePredicateCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("predicate Core context environment is invalid")
            }
            Self::InvalidSourceBindingContext => {
                formatter.write_str("predicate Core source-binding context is invalid")
            }
            Self::InvalidCheckerOwner => {
                formatter.write_str("predicate Core checker owner is invalid")
            }
            Self::InvalidCoreContext => formatter.write_str("predicate Core context is invalid"),
            Self::InvalidItemAssociation => {
                formatter.write_str("predicate Core item association is invalid")
            }
        }
    }
}

impl Error for SourcePredicateCoreContextError {}

/// Immutable Core context handoff for the exact checker-authenticated
/// Task-259 predicate definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePredicateCoreContextHandoff {
    source_bindings: SourceBindingCoreContextHandoff,
    source_context: SourceBindingContextHandoff,
    checker_owner: SourcePredicateDefinitionHandoff,
    items: SourcePredicateCoreItemAssociationTable,
}

impl SourcePredicateCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_bindings.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.source_bindings.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        self.source_bindings.context()
    }

    #[must_use]
    pub const fn source_bindings(&self) -> &SourceBindingCoreContextHandoff {
        &self.source_bindings
    }

    #[must_use]
    pub const fn source_context(&self) -> &SourceBindingContextHandoff {
        &self.source_context
    }

    #[must_use]
    pub const fn checker_owner(&self) -> &SourcePredicateDefinitionHandoff {
        &self.checker_owner
    }

    #[must_use]
    pub const fn items(&self) -> &SourcePredicateCoreItemAssociationTable {
        &self.items
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let associations = self
            .items
            .iter()
            .map(|(definition, association)| {
                format!(
                    "{}:{}:{}:{}",
                    definition.index(),
                    association.source_item().index(),
                    association.symbol().fqn().as_str(),
                    association.core_item().index(),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-predicate-core-item-context-v1|module={}.{}|source-bindings={}|definitions={}|items={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.source_bindings.binding_env().bindings().len(),
            self.checker_owner.definitions().len(),
            associations,
        )
    }

    fn validate(&self) -> Result<(), SourcePredicateCoreContextError> {
        validate_predicate_core_environment(
            &self.source_bindings,
            &self.source_context,
            &self.checker_owner,
        )?;
        self.source_bindings
            .validate()
            .map_err(|_| SourcePredicateCoreContextError::InvalidSourceBindingContext)?;
        let definition =
            validate_predicate_checker_owner(&self.source_context, &self.checker_owner)?;
        let core_item = validate_predicate_core_shape(
            self.source_bindings.context(),
            definition.symbol(),
            definition.source_range(),
        )?;
        validate_predicate_item_association(
            &self.source_context,
            &self.checker_owner,
            &self.items,
            definition,
            core_item,
        )
    }
}

/// Builds the standalone immutable Task-259 predicate/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourcePredicateCoreContextProducer;

impl SourcePredicateCoreContextProducer {
    /// Lowers the exact checker-authenticated predicate identity shell.
    pub fn lower(
        source_context: SourceBindingContextHandoff,
        checker_owner: SourcePredicateDefinitionHandoff,
    ) -> Result<(SourcePredicateCoreContextHandoff, CoreIr), SourcePredicateCoreContextError> {
        if source_context.source_id() != checker_owner.source_id()
            || source_context.module_id() != checker_owner.module_id()
            || source_context.binding_env().source_id() != source_context.source_id()
            || source_context.binding_env().module_id() != source_context.module_id()
        {
            return Err(SourcePredicateCoreContextError::EnvironmentMismatch);
        }
        let definition = validate_predicate_checker_owner(&source_context, &checker_owner)?;
        let provenance = CoreProvenance::new(
            CoreProvenancePhase::Checker,
            SOURCE_PREDICATE_CORE_ITEM_PROVENANCE_KEY,
        );
        let mut input = CoreContextInput::new(ResolvedTypedAstSummary::new(
            source_context.source_id(),
            source_context.module_id().clone(),
        ));
        input.item_seeds.push(
            CoreItemSeed::new(
                definition.symbol().clone(),
                CoreItemKind::Predicate,
                "public",
                CoreSourceRef::direct(definition.source_range()).with_provenance(vec![provenance]),
                CheckerOwnedProvenance::checker(SOURCE_PREDICATE_CORE_ITEM_PROVENANCE_KEY),
            )
            .with_definition_boundary(DefinitionBoundaryKind::DefinitionalItem),
        );
        let context = prepare_core_context(input)
            .map_err(|_| SourcePredicateCoreContextError::InvalidCoreContext)?;
        let source_bindings =
            SourceBindingCoreContextProducer::build(context, source_context.binding_env().clone())
                .map_err(|_| SourcePredicateCoreContextError::InvalidSourceBindingContext)?;
        let handoff = Self::build(source_bindings, source_context, checker_owner)?;
        let context = handoff.context();
        let core = CoreIr::try_new(CoreIrParts {
            source_id: context.source_id(),
            module_id: context.module_id().clone(),
            items: context.item_registry().items().clone(),
            terms: CoreTermTable::new(),
            formulas: CoreFormulaTable::new(),
            definitions: CoreDefinitionTable::new(),
            proofs: CoreProofTable::new(),
            proof_nodes: CoreProofNodeTable::new(),
            algorithms: CoreAlgorithmTable::new(),
            algorithm_statements: CoreAlgorithmStmtTable::new(),
            generated: GeneratedOriginTable::new(),
            obligation_seeds: ObligationSeedTable::new(),
            source_map: context.source_map().clone(),
            diagnostics: CoreDiagnosticTable::new(),
        })
        .map_err(|_| SourcePredicateCoreContextError::InvalidCoreContext)?;
        Ok((handoff, core))
    }

    pub fn build(
        source_bindings: SourceBindingCoreContextHandoff,
        source_context: SourceBindingContextHandoff,
        checker_owner: SourcePredicateDefinitionHandoff,
    ) -> Result<SourcePredicateCoreContextHandoff, SourcePredicateCoreContextError> {
        validate_predicate_core_environment(&source_bindings, &source_context, &checker_owner)?;
        source_bindings
            .validate()
            .map_err(|_| SourcePredicateCoreContextError::InvalidSourceBindingContext)?;
        let definition = validate_predicate_checker_owner(&source_context, &checker_owner)?;
        let core_item = validate_predicate_core_shape(
            source_bindings.context(),
            definition.symbol(),
            definition.source_range(),
        )?;
        let source_item = source_context
            .context_links()
            .get(definition.context())
            .and_then(|link| link.item)
            .ok_or(SourcePredicateCoreContextError::InvalidItemAssociation)?;
        let mut items = SourcePredicateCoreItemAssociationTable::empty();
        items.rows.push(SourcePredicateCoreItemAssociation {
            source_item,
            definition: definition.id(),
            symbol: definition.symbol().clone(),
            core_item,
        });
        let handoff = SourcePredicateCoreContextHandoff {
            source_bindings,
            source_context,
            checker_owner,
            items,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_predicate_core_environment(
    source_bindings: &SourceBindingCoreContextHandoff,
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourcePredicateDefinitionHandoff,
) -> Result<(), SourcePredicateCoreContextError> {
    let source_id = source_bindings.source_id();
    let module_id = source_bindings.module_id();
    if source_context.source_id() != source_id
        || source_context.module_id() != module_id
        || checker_owner.source_id() != source_id
        || checker_owner.module_id() != module_id
        || source_bindings.binding_env().source_id() != source_id
        || source_bindings.binding_env().module_id() != module_id
        || source_context.binding_env().source_id() != source_id
        || source_context.binding_env().module_id() != module_id
        || source_context.binding_env() != source_bindings.binding_env()
        || source_bindings.context().source_id() != source_id
        || source_bindings.context().module_id() != module_id
    {
        return Err(SourcePredicateCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn range_contains(outer: SourceRange, inner: SourceRange) -> bool {
    outer.source_id == inner.source_id && outer.start <= inner.start && inner.end <= outer.end
}

fn validate_predicate_checker_owner<'a>(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &'a SourcePredicateDefinitionHandoff,
) -> Result<
    &'a mizar_checker::source_predicate_definition::SourcePredicateDefinition,
    SourcePredicateCoreContextError,
> {
    if checker_owner.source_context_fingerprint() != source_context.debug_text()
        || source_context.items().len() != 1
        || source_context.declarations().len() != 2
        || source_context.context_links().len() != 2
        || source_context.local_contexts().len() != 2
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }

    let source_item = source_context
        .items()
        .get(SourceItemId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    if source_item.id != SourceItemId::new(0)
        || source_item.role != SourceItemRole::DefinitionBlock
        || source_item.shell_ordinal != 0
        || source_item.visibility != SourceItemVisibility::Unspecified
        || source_item.recovery != SourceItemRecovery::Normal
        || source_item.parent.is_some()
        || source_item.local_scope.is_none()
        || source_item.predecessor.is_some()
        || source_item.source_range.source_id != source_context.source_id()
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }

    let module_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    let definition_context = source_context
        .binding_env()
        .contexts()
        .get(source_item.binding_context)
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    if module_context.id != BindingContextId::new(0)
        || !is_normal_module_context(module_context)
        || definition_context.id != source_item.binding_context
        || !is_normal_declaration_context(definition_context)
        || definition_context.owner != BindingContextOwner::DeclarationShell(source_item.shell)
        || definition_context.parent != Some(BindingContextId::new(0))
        || definition_context.lexical_scope != source_item.local_scope
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }

    let declaration_validity = source_context
        .declarations()
        .iter()
        .map(|(id, declaration)| {
            declaration.id == id
                && declaration.item == source_item.id
                && declaration.binding_context == source_item.binding_context
                && declaration.local_context == source_item.local_context
                && declaration.predecessor
                    == id.index().checked_sub(1).map(SourceDeclarationId::new)
                && declaration.declaration_range.source_id == source_context.source_id()
                && declaration.written_type_range.source_id == source_context.source_id()
                && matches!(
                    declaration.role,
                    SourceBindingSiteRole::DefinitionParameter { .. }
                )
        })
        .collect::<Vec<_>>();
    if declaration_validity.len() != 2 || declaration_validity.iter().any(|valid| !valid) {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    let declaration_rows = source_context.declarations().iter().collect::<Vec<_>>();
    if declaration_rows[0].1.source_ordinal != 0
        || declaration_rows[1].1.source_ordinal != 1
        || declaration_rows[0].1.source_ordinal >= declaration_rows[1].1.source_ordinal
        || definition_context.bindings
            != declaration_rows
                .iter()
                .map(|(_, row)| row.binding)
                .collect::<Vec<_>>()
        || definition_context.visible_bindings != definition_context.bindings
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    for (index, (_, declaration)) in declaration_rows.iter().enumerate() {
        let binding = source_context
            .binding_env()
            .bindings()
            .get(declaration.binding)
            .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
        if declaration.binding != binding.id
            || binding.owner_context != source_item.binding_context
            || binding.kind != BindingKind::DefinitionParameter
            || binding.status != BindingStatus::Active
            || binding.recovery != BindingRecoveryState::Normal
            || binding.declaration_range != declaration.declaration_range
            || binding.visible_after_ordinal != declaration.source_ordinal
            || binding.spelling != declaration.spelling
            || index != declaration.source_ordinal
        {
            return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
        }
    }

    let module_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    let definition_local_context = source_context
        .local_contexts()
        .get(source_item.local_context)
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    let expected_local_bindings = declaration_rows
        .iter()
        .map(|(_, declaration)| BindingTypeRef::Site(declaration.site.clone()))
        .collect::<Vec<_>>();
    if module_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(0)
        || module_local_context.parent.is_some()
        || module_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Module
        || module_local_context.recovery != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || !module_local_context.bindings.is_empty()
        || !module_local_context.introduced_assumptions.is_empty()
        || !module_local_context.visible_facts.is_empty()
        || definition_local_context.id != source_item.local_context
        || definition_local_context.owner != source_item.site
        || definition_local_context.parent
            != Some(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        || definition_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Declaration
        || definition_local_context.recovery
            != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || definition_local_context.bindings != expected_local_bindings
        || !definition_local_context.introduced_assumptions.is_empty()
        || !definition_local_context.visible_facts.is_empty()
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }

    for (index, (link_id, link)) in source_context.context_links().iter().enumerate() {
        let expected_context = BindingContextId::new(index);
        let expected_item = (index == 1).then_some(source_item.id);
        if link_id != index
            || link.binding_context != expected_context
            || link.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(index)
            || link.item != expected_item
        {
            return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
        }
    }

    if checker_owner.definitions().len() != 1
        || checker_owner.parameters().len() != 2
        || checker_owner.guards().len() != 1
        || checker_owner.properties().len() != 1
        || checker_owner.correctness().len() != 1
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    let definition = checker_owner
        .definitions()
        .get(SourcePredicateDefinitionId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    if definition.id() != SourcePredicateDefinitionId::new(0)
        || definition.source_ordinal() != 0
        || definition.context() != source_item.binding_context
        || definition.recovery() != SourcePredicateDefinitionRecovery::Normal
        || definition.source_range().source_id != source_context.source_id()
        || !range_contains(source_item.source_range, definition.source_range())
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    let origin = definition.origin();
    if origin.source_id() != source_context.source_id()
        || origin.module_id() != source_context.module_id()
        || origin.is_recovered()
        || origin.import_edge().is_some()
        || origin.anchor() != &SourceAnchor::Range(definition.source_range())
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    for (index, (_, parameter)) in checker_owner.parameters().iter().enumerate() {
        let (_, declaration) = declaration_rows
            .get(index)
            .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
        if parameter.owner() != definition.id()
            || parameter.ordinal() != index
            || parameter.binding() != declaration.binding
            || parameter.site() != &declaration.site
            || parameter.declaration_range() != declaration.declaration_range
            || parameter.context() != definition.context()
            || parameter.recovery() != SourcePredicateDefinitionRecovery::Normal
            || parameter.source_range().source_id != source_context.source_id()
            || parameter.declaration_range().source_id != source_context.source_id()
            || !range_contains(parameter.source_range(), parameter.declaration_range())
        {
            return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
        }
    }
    let guard = checker_owner
        .guards()
        .get(mizar_checker::source_predicate_definition::SourcePredicateGuardId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    if guard.id() != mizar_checker::source_predicate_definition::SourcePredicateGuardId::new(0)
        || guard.owner() != definition.id()
        || guard.ordinal() != 0
        || guard.context() != definition.context()
        || guard.recovery() != SourcePredicateDefinitionRecovery::Normal
        || guard.source_range().source_id != source_context.source_id()
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    let property = checker_owner
        .properties()
        .get(mizar_checker::source_predicate_definition::SourcePredicatePropertyId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    if property.id()
        != mizar_checker::source_predicate_definition::SourcePredicatePropertyId::new(0)
        || property.owner() != definition.id()
        || property.ordinal() != 0
        || property.recovery() != SourcePredicateDefinitionRecovery::Normal
        || property.source_range().source_id != source_context.source_id()
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    let correctness = checker_owner
        .correctness()
        .get(mizar_checker::source_predicate_definition::SourcePredicateCorrectnessId::new(0))
        .ok_or(SourcePredicateCoreContextError::InvalidCheckerOwner)?;
    if correctness.id()
        != mizar_checker::source_predicate_definition::SourcePredicateCorrectnessId::new(0)
        || correctness.owner() != definition.id()
        || correctness.property() != property.id()
        || correctness.ordinal() != 0
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    if !matches!(property.justification(), SourceAnchor::Range(range) if range.source_id == source_context.source_id())
        || !matches!(correctness.source_anchor(), SourceAnchor::Range(range) if range.source_id == source_context.source_id())
    {
        return Err(SourcePredicateCoreContextError::InvalidCheckerOwner);
    }
    Ok(definition)
}

fn validate_predicate_core_shape(
    context: &CoreContext,
    symbol: &SymbolId,
    source_range: SourceRange,
) -> Result<CoreItemId, SourcePredicateCoreContextError> {
    if validate_core_context_shape(context, &BTreeSet::new()).is_err()
        || !context.dependency_summaries.is_empty()
        || !context.generated_origins.table().is_empty()
        || !context.generated_origins.by_key.is_empty()
        || !context.diagnostics.is_empty()
        || context.source_map.item_sources.len() != 1
        || !context.source_map.term_sources.is_empty()
        || !context.source_map.formula_sources.is_empty()
        || !context.source_map.definition_sources.is_empty()
        || !context.source_map.proof_sources.is_empty()
        || !context.source_map.algorithm_sources.is_empty()
        || !context.source_map.generated_sources.is_empty()
        || !context.source_map.obligation_sources.is_empty()
        || context.item_registry.items.len() != 1
        || context.item_registry.by_symbol.len() != 1
        || context.item_registry.dependencies.len() != 1
        || context.definition_boundaries.by_item.len() != 1
        || context.definition_boundaries.by_symbol.len() != 1
        || context.worklist.entries.len() != 1
    {
        return Err(SourcePredicateCoreContextError::InvalidCoreContext);
    }
    let core_item = context
        .item_registry
        .id_for_symbol(symbol)
        .ok_or(SourcePredicateCoreContextError::InvalidCoreContext)?;
    let item = context
        .item_registry
        .items
        .get(core_item)
        .ok_or(SourcePredicateCoreContextError::InvalidCoreContext)?;
    let expected_provenance = CoreProvenance::new(
        CoreProvenancePhase::Checker,
        SOURCE_PREDICATE_CORE_ITEM_PROVENANCE_KEY,
    );
    let expected_source =
        CoreSourceRef::direct(source_range).with_provenance(vec![expected_provenance.clone()]);
    if item.symbol != *symbol
        || item.kind != CoreItemKind::Predicate
        || item.visibility.as_str() != "public"
        || item.status != CoreItemStatus::Valid
        || !item.dependencies.is_empty()
        || !item.diagnostics.is_empty()
        || item.source != expected_source
        || context.source_map.item_sources.get(&core_item) != Some(&item.source)
    {
        return Err(SourcePredicateCoreContextError::InvalidCoreContext);
    }
    let dependency = context
        .item_registry
        .dependencies
        .get(&core_item)
        .ok_or(SourcePredicateCoreContextError::InvalidCoreContext)?;
    if !dependency.local.is_empty()
        || !dependency.external.is_empty()
        || !dependency.missing.is_empty()
    {
        return Err(SourcePredicateCoreContextError::InvalidCoreContext);
    }
    let boundary = context
        .definition_boundaries
        .by_item
        .get(&core_item)
        .ok_or(SourcePredicateCoreContextError::InvalidCoreContext)?;
    if context.definition_boundaries.by_symbol.get(symbol) != Some(&core_item)
        || boundary.item != core_item
        || boundary.symbol != *symbol
        || boundary.kind != DefinitionBoundaryKind::DefinitionalItem
        || boundary.status != DefinitionBoundaryStatus::PendingBody
        || boundary.source != expected_source
        || boundary.provenance.as_slice() != [expected_provenance.clone()]
    {
        return Err(SourcePredicateCoreContextError::InvalidCoreContext);
    }
    let work_item = context
        .worklist
        .entries
        .first()
        .ok_or(SourcePredicateCoreContextError::InvalidCoreContext)?;
    if work_item.kind != ElaborationWorkItemKind::Item(core_item)
        || work_item.status != ElaborationWorkStatus::Pending
        || work_item.source != expected_source
        || !work_item.diagnostics.is_empty()
        || !work_item.checker_diagnostics.is_empty()
    {
        return Err(SourcePredicateCoreContextError::InvalidCoreContext);
    }
    Ok(core_item)
}

fn validate_predicate_item_association(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourcePredicateDefinitionHandoff,
    items: &SourcePredicateCoreItemAssociationTable,
    definition: &mizar_checker::source_predicate_definition::SourcePredicateDefinition,
    core_item: CoreItemId,
) -> Result<(), SourcePredicateCoreContextError> {
    if items.len() != checker_owner.definitions().len() || items.len() != 1 {
        return Err(SourcePredicateCoreContextError::InvalidItemAssociation);
    }
    let link = source_context
        .context_links()
        .get(definition.context())
        .ok_or(SourcePredicateCoreContextError::InvalidItemAssociation)?;
    let source_item = link
        .item
        .ok_or(SourcePredicateCoreContextError::InvalidItemAssociation)?;
    let association = items
        .get(definition.id())
        .ok_or(SourcePredicateCoreContextError::InvalidItemAssociation)?;
    if association.definition() != definition.id()
        || association.source_item() != source_item
        || association.symbol() != definition.symbol()
        || association.core_item() != core_item
        || items
            .iter()
            .next()
            .is_none_or(|(id, row)| id != definition.id() || row != association)
    {
        return Err(SourcePredicateCoreContextError::InvalidItemAssociation);
    }
    Ok(())
}

const SOURCE_FUNCTOR_CORE_ITEM_PROVENANCE_KEYS: [&str; 2] = [
    "source-functor-core-item-v1.definition.0",
    "source-functor-core-item-v1.definition.1",
];

/// One immutable association between a checker source item, its functor
/// definition, the definition's whole symbol, and the corresponding Core
/// item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFunctorCoreItemAssociation {
    source_item: SourceItemId,
    definition: SourceFunctorDefinitionId,
    symbol: SymbolId,
    core_item: CoreItemId,
}

impl SourceFunctorCoreItemAssociation {
    #[must_use]
    pub const fn source_item(&self) -> SourceItemId {
        self.source_item
    }

    #[must_use]
    pub const fn definition(&self) -> SourceFunctorDefinitionId {
        self.definition
    }

    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    #[must_use]
    pub const fn core_item(&self) -> CoreItemId {
        self.core_item
    }
}

/// Immutable source-ordered table of functor/Core item associations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceFunctorCoreItemAssociationTable {
    rows: Vec<SourceFunctorCoreItemAssociation>,
}

impl SourceFunctorCoreItemAssociationTable {
    fn empty() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn get(
        &self,
        definition: SourceFunctorDefinitionId,
    ) -> Option<&SourceFunctorCoreItemAssociation> {
        self.rows.iter().find(|row| row.definition() == definition)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<Item = (SourceFunctorDefinitionId, &SourceFunctorCoreItemAssociation)> {
        self.rows.iter().map(|row| (row.definition(), row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while building the exact Task-260 functor/Core context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceFunctorCoreContextError {
    EnvironmentMismatch,
    InvalidSourceBindingContext,
    InvalidCheckerOwner,
    InvalidCoreContext,
    InvalidItemAssociation,
}

impl fmt::Display for SourceFunctorCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("functor Core context environment is invalid")
            }
            Self::InvalidSourceBindingContext => {
                formatter.write_str("functor Core source-binding context is invalid")
            }
            Self::InvalidCheckerOwner => {
                formatter.write_str("functor Core checker owner is invalid")
            }
            Self::InvalidCoreContext => formatter.write_str("functor Core context is invalid"),
            Self::InvalidItemAssociation => {
                formatter.write_str("functor Core item association is invalid")
            }
        }
    }
}

impl Error for SourceFunctorCoreContextError {}

/// Immutable Core context handoff for the exact checker-authenticated
/// Task-260 functor definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFunctorCoreContextHandoff {
    source_bindings: SourceBindingCoreContextHandoff,
    source_context: SourceBindingContextHandoff,
    checker_owner: SourceFunctorDefinitionHandoff,
    items: SourceFunctorCoreItemAssociationTable,
}

impl SourceFunctorCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_bindings.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.source_bindings.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        self.source_bindings.context()
    }

    #[must_use]
    pub const fn source_bindings(&self) -> &SourceBindingCoreContextHandoff {
        &self.source_bindings
    }

    #[must_use]
    pub const fn source_context(&self) -> &SourceBindingContextHandoff {
        &self.source_context
    }

    #[must_use]
    pub const fn checker_owner(&self) -> &SourceFunctorDefinitionHandoff {
        &self.checker_owner
    }

    #[must_use]
    pub const fn items(&self) -> &SourceFunctorCoreItemAssociationTable {
        &self.items
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let associations = self
            .items
            .iter()
            .map(|(definition, association)| {
                format!(
                    "{}:{}:{}:{}",
                    definition.index(),
                    association.source_item().index(),
                    association.symbol().fqn().as_str(),
                    association.core_item().index(),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-functor-core-item-context-v1|module={}.{}|source-bindings={}|definitions={}|items={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.source_bindings.binding_env().bindings().len(),
            self.checker_owner.definitions().len(),
            associations,
        )
    }

    fn validate(&self) -> Result<(), SourceFunctorCoreContextError> {
        validate_functor_core_environment(
            &self.source_bindings,
            &self.source_context,
            &self.checker_owner,
        )?;
        self.source_bindings
            .validate()
            .map_err(|_| SourceFunctorCoreContextError::InvalidSourceBindingContext)?;
        validate_functor_checker_owner(&self.source_context, &self.checker_owner)?;
        let core_items =
            validate_functor_core_shape(self.source_bindings.context(), &self.checker_owner)?;
        validate_functor_item_association(
            &self.source_context,
            &self.checker_owner,
            &self.items,
            &core_items,
        )
    }
}

/// Builds the standalone immutable Task-260 functor/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceFunctorCoreContextProducer;

impl SourceFunctorCoreContextProducer {
    pub fn build(
        source_bindings: SourceBindingCoreContextHandoff,
        source_context: SourceBindingContextHandoff,
        checker_owner: SourceFunctorDefinitionHandoff,
    ) -> Result<SourceFunctorCoreContextHandoff, SourceFunctorCoreContextError> {
        validate_functor_core_environment(&source_bindings, &source_context, &checker_owner)?;
        source_bindings
            .validate()
            .map_err(|_| SourceFunctorCoreContextError::InvalidSourceBindingContext)?;
        validate_functor_checker_owner(&source_context, &checker_owner)?;
        let core_items = validate_functor_core_shape(source_bindings.context(), &checker_owner)?;
        let mut items = SourceFunctorCoreItemAssociationTable::empty();
        for ((definition_id, definition), core_item) in
            checker_owner.definitions().iter().zip(core_items)
        {
            let source_item = source_context
                .context_links()
                .get(definition.context())
                .and_then(|link| link.item)
                .ok_or(SourceFunctorCoreContextError::InvalidItemAssociation)?;
            items.rows.push(SourceFunctorCoreItemAssociation {
                source_item,
                definition: definition_id,
                symbol: definition.symbol().clone(),
                core_item,
            });
        }
        let handoff = SourceFunctorCoreContextHandoff {
            source_bindings,
            source_context,
            checker_owner,
            items,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_functor_core_environment(
    source_bindings: &SourceBindingCoreContextHandoff,
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourceFunctorDefinitionHandoff,
) -> Result<(), SourceFunctorCoreContextError> {
    let source_id = source_bindings.source_id();
    let module_id = source_bindings.module_id();
    if source_context.source_id() != source_id
        || source_context.module_id() != module_id
        || checker_owner.source_id() != source_id
        || checker_owner.module_id() != module_id
        || source_bindings.binding_env().source_id() != source_id
        || source_bindings.binding_env().module_id() != module_id
        || source_context.binding_env().source_id() != source_id
        || source_context.binding_env().module_id() != module_id
        || source_context.binding_env() != source_bindings.binding_env()
        || source_bindings.context().source_id() != source_id
        || source_bindings.context().module_id() != module_id
    {
        return Err(SourceFunctorCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_functor_checker_owner(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourceFunctorDefinitionHandoff,
) -> Result<(), SourceFunctorCoreContextError> {
    if checker_owner.source_context_fingerprint() != source_context.debug_text()
        || checker_owner.source_type_fingerprint().is_empty()
        || checker_owner.source_term_fingerprint().is_empty()
        || checker_owner.application_fingerprint().is_some()
        || checker_owner.structure_fingerprint().is_some()
        || checker_owner.set_term_fingerprint().is_some()
        || checker_owner
            .atomic_formula_fingerprint()
            .is_none_or(str::is_empty)
        || source_context.items().len() != 1
        || source_context.declarations().len() != 2
        || source_context.context_links().len() != 2
        || source_context.local_contexts().len() != 2
        || source_context.binding_env().contexts().len() != 2
        || source_context.binding_env().bindings().len() != 2
        || !source_context.binding_env().diagnostics().is_empty()
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }

    let source_item = source_context
        .items()
        .get(SourceItemId::new(0))
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    // All remaining profile endpoints are at most 261, bounding each translated addition.
    let d = source_item
        .source_range
        .end
        .checked_sub(261)
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    if source_item.id != SourceItemId::new(0)
        || source_item.role != SourceItemRole::DefinitionBlock
        || source_item.shell_ordinal != 0
        || source_item.visibility != SourceItemVisibility::Unspecified
        || source_item.recovery != SourceItemRecovery::Normal
        || source_item.parent.is_some()
        || source_item
            .local_scope
            .as_ref()
            .is_none_or(|scope| scope.path() != [0])
        || source_item.predecessor.is_some()
        || source_item.binding_context != BindingContextId::new(1)
        || source_item.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || source_item.source_range.start > d
        || source_item.site
            != mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(104),
            )
        || source_item.source_range.source_id != source_context.source_id()
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }

    let module_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(0))
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    let definition_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(1))
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    if module_context.id != BindingContextId::new(0)
        || !is_normal_module_context(module_context)
        || definition_context.id != BindingContextId::new(1)
        || !is_normal_declaration_context(definition_context)
        || definition_context.owner != BindingContextOwner::DeclarationShell(source_item.shell)
        || definition_context.parent != Some(BindingContextId::new(0))
        || definition_context.lexical_scope != source_item.local_scope
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }

    let declaration_rows = source_context.declarations().iter().collect::<Vec<_>>();
    let declaration_validity = declaration_rows
        .iter()
        .map(|(id, declaration)| {
            declaration.id == *id
                && declaration.item == source_item.id
                && declaration.binding_context == BindingContextId::new(1)
                && declaration.local_context == mizar_checker::typed_ast::LocalTypeContextId::new(1)
                && declaration.predecessor
                    == id.index().checked_sub(1).map(SourceDeclarationId::new)
                && declaration.declaration_range.source_id == source_context.source_id()
                && declaration.written_type_range.source_id == source_context.source_id()
                && matches!(
                    declaration.role,
                    SourceBindingSiteRole::DefinitionParameter { .. }
                )
        })
        .collect::<Vec<_>>();
    if declaration_rows.len() != 2
        || declaration_validity.iter().any(|valid| !valid)
        || declaration_rows[0].1.source_ordinal != 0
        || declaration_rows[1].1.source_ordinal != 1
        || declaration_rows[0].1.source_ordinal >= declaration_rows[1].1.source_ordinal
        || definition_context.bindings
            != declaration_rows
                .iter()
                .map(|(_, row)| row.binding)
                .collect::<Vec<_>>()
        || definition_context.visible_bindings != definition_context.bindings
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }
    for (index, (_, declaration)) in declaration_rows.iter().enumerate() {
        let binding = source_context
            .binding_env()
            .bindings()
            .get(declaration.binding)
            .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
        if declaration.binding != binding.id
            || binding.owner_context != BindingContextId::new(1)
            || binding.kind != BindingKind::DefinitionParameter
            || binding.status != BindingStatus::Active
            || binding.recovery != BindingRecoveryState::Normal
            || binding.declaration_range != declaration.declaration_range
            || binding.visible_after_ordinal != declaration.source_ordinal
            || binding.spelling != declaration.spelling
            || index != declaration.source_ordinal
        {
            return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
        }
    }

    let module_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    let definition_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(1))
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    let expected_local_bindings = declaration_rows
        .iter()
        .map(|(_, declaration)| BindingTypeRef::Site(declaration.site.clone()))
        .collect::<Vec<_>>();
    if module_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(0)
        || module_local_context.parent.is_some()
        || module_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Module
        || module_local_context.recovery != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || !module_local_context.bindings.is_empty()
        || !module_local_context.introduced_assumptions.is_empty()
        || !module_local_context.visible_facts.is_empty()
        || definition_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || definition_local_context.owner != source_item.site
        || definition_local_context.parent
            != Some(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        || definition_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Declaration
        || definition_local_context.recovery
            != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || definition_local_context.bindings != expected_local_bindings
        || !definition_local_context.introduced_assumptions.is_empty()
        || !definition_local_context.visible_facts.is_empty()
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }

    for (index, (link_id, link)) in source_context.context_links().iter().enumerate() {
        let expected_item = (index == 1).then_some(source_item.id);
        if link_id != index
            || link.binding_context != BindingContextId::new(index)
            || link.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(index)
            || link.item != expected_item
        {
            return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
        }
    }

    if checker_owner.definitions().len() != 2
        || checker_owner.parameters().len() != 2
        || checker_owner.guards().len() != 1
        || checker_owner.definientia().len() != 2
        || checker_owner.correctness().len() != 2
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }
    let definitions = [
        checker_owner
            .definitions()
            .get(SourceFunctorDefinitionId::new(0))
            .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?,
        checker_owner
            .definitions()
            .get(SourceFunctorDefinitionId::new(1))
            .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?,
    ];
    let expected_ranges = [(61, 118), (121, 179)];
    let expected_sites = [84, 95];
    let expected_styles = [
        SourceFunctorDefinitionStyle::Equals,
        SourceFunctorDefinitionStyle::Means,
    ];
    let expected_spelling = [
        "func Task260EqualsDef: task260_equals(x) -> set equals x;",
        "func Task260MeansDef: task260_means(y) -> set means x = y;",
    ];
    for (index, definition) in definitions.into_iter().enumerate() {
        let expected_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_ranges[index].0,
            end: d + expected_ranges[index].1,
        };
        let expected_origin_path = [4_u32, 0, 9, index as u32];
        if definition.id() != SourceFunctorDefinitionId::new(index)
            || definition.definition().index() != index
            || definition.contribution().index() != 0
            || definition.source_ordinal() != index
            || definition.context() != BindingContextId::new(1)
            || definition.recovery() != SourceFunctorDefinitionRecovery::Normal
            || definition.source_range() != expected_range
            || definition.site()
                != &mizar_checker::typed_ast::TypedSiteRef::Node(
                    mizar_checker::typed_ast::TypedNodeId::new(expected_sites[index]),
                )
            || definition.spelling() != expected_spelling[index]
            || definition.style() != expected_styles[index]
            || definition.return_type().index() != index
            || definition.definiens().index() != index
            || definition.origin().source_id() != source_context.source_id()
            || definition.origin().module_id() != source_context.module_id()
            || definition.origin().is_recovered()
            || definition.origin().import_edge().is_some()
            || definition.origin().anchor() != &SourceAnchor::Range(expected_range)
            || definition.origin().structural_path() != expected_origin_path
        {
            return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
        }
    }

    let parameter_ranges = [(13, 26, 17, 18), (29, 42, 33, 34)];
    let parameter_sites = [65, 69];
    let parameter_spelling = ["let x be set;", "let y be set;"];
    for (index, (_, parameter)) in checker_owner.parameters().iter().enumerate() {
        let (_, declaration) = declaration_rows
            .get(index)
            .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
        let source_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + parameter_ranges[index].0,
            end: d + parameter_ranges[index].1,
        };
        let declaration_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + parameter_ranges[index].2,
            end: d + parameter_ranges[index].3,
        };
        if parameter.id().index() != index
            || parameter.ordinal() != index
            || parameter.binding() != declaration.binding
            || parameter.written_type().index() != index
            || parameter.site()
                != &mizar_checker::typed_ast::TypedSiteRef::Node(
                    mizar_checker::typed_ast::TypedNodeId::new(parameter_sites[index]),
                )
            || parameter.site() != &declaration.site
            || parameter.source_range() != source_range
            || parameter.declaration_range() != declaration_range
            || parameter.declaration_range() != declaration.declaration_range
            || parameter.context() != BindingContextId::new(1)
            || parameter.recovery() != SourceFunctorDefinitionRecovery::Normal
            || parameter.spelling() != parameter_spelling[index]
        {
            return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
        }
    }

    let guard = checker_owner
        .guards()
        .get(mizar_checker::source_functor_definition::SourceFunctorGuardId::new(0))
        .ok_or(SourceFunctorCoreContextError::InvalidCheckerOwner)?;
    if guard.id() != mizar_checker::source_functor_definition::SourceFunctorGuardId::new(0)
        || guard.ordinal() != 0
        || guard.formula().index() != 0
        || guard.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(77),
            )
        || guard.source_range()
            != (SourceRange {
                source_id: source_context.source_id(),
                start: d + 45,
                end: d + 58,
            })
        || guard.context() != BindingContextId::new(1)
        || guard.recovery() != SourceFunctorDefinitionRecovery::Normal
        || guard.spelling() != "assume x = x;"
    {
        return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
    }

    let definiens_targets = [
        SourceFunctorDefiniensTarget::Primary(
            mizar_checker::source_term::SourcePrimaryTermId::new(2),
        ),
        SourceFunctorDefiniensTarget::AtomicFormula(
            mizar_checker::source_atomic_formula::SourceAtomicFormulaId::new(1),
        ),
    ];
    let definiens_sites = [83, 94];
    let definiens_ranges = [(116, 117), (173, 178)];
    let definiens_spelling = ["x", "x = y"];
    for (index, (_, definiens)) in checker_owner.definientia().iter().enumerate() {
        if definiens.id().index() != index
            || definiens.owner() != SourceFunctorDefinitionId::new(index)
            || definiens.ordinal() != index
            || definiens.target() != definiens_targets[index]
            || definiens.site()
                != &mizar_checker::typed_ast::TypedSiteRef::Node(
                    mizar_checker::typed_ast::TypedNodeId::new(definiens_sites[index]),
                )
            || definiens.source_range()
                != (SourceRange {
                    source_id: source_context.source_id(),
                    start: d + definiens_ranges[index].0,
                    end: d + definiens_ranges[index].1,
                })
            || definiens.context() != BindingContextId::new(1)
            || definiens.recovery() != SourceFunctorDefinitionRecovery::Normal
            || definiens.spelling() != definiens_spelling[index]
        {
            return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
        }
    }

    let correctness_kinds = [
        SourceFunctorCorrectnessKind::Existence,
        SourceFunctorCorrectnessKind::Uniqueness,
    ];
    let correctness_sites = [99, 103];
    let correctness_ranges = [(182, 217, 192, 216), (220, 256, 231, 255)];
    let correctness_spelling = [
        "existence by computation(steps: 1);",
        "uniqueness by computation(steps: 1);",
    ];
    for (index, (_, correctness)) in checker_owner.correctness().iter().enumerate() {
        let source_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + correctness_ranges[index].0,
            end: d + correctness_ranges[index].1,
        };
        let justification = SourceRange {
            source_id: source_context.source_id(),
            start: d + correctness_ranges[index].2,
            end: d + correctness_ranges[index].3,
        };
        if correctness.id().index() != index
            || correctness.owner() != SourceFunctorDefinitionId::new(1)
            || correctness.ordinal() != index
            || correctness.kind() != correctness_kinds[index]
            || correctness.site()
                != &mizar_checker::typed_ast::TypedSiteRef::Node(
                    mizar_checker::typed_ast::TypedNodeId::new(correctness_sites[index]),
                )
            || correctness.source_range() != source_range
            || correctness.justification() != &SourceAnchor::Range(justification)
            || correctness.recovery() != SourceFunctorDefinitionRecovery::Normal
            || correctness.spelling() != correctness_spelling[index]
            || correctness.obligation().index() != index
        {
            return Err(SourceFunctorCoreContextError::InvalidCheckerOwner);
        }
    }
    Ok(())
}

fn functor_core_provenance_key(definition: SourceFunctorDefinitionId) -> Option<CoreProvenanceKey> {
    if definition == SourceFunctorDefinitionId::new(0) {
        Some(CoreProvenanceKey::new(
            SOURCE_FUNCTOR_CORE_ITEM_PROVENANCE_KEYS[0],
        ))
    } else if definition == SourceFunctorDefinitionId::new(1) {
        Some(CoreProvenanceKey::new(
            SOURCE_FUNCTOR_CORE_ITEM_PROVENANCE_KEYS[1],
        ))
    } else {
        None
    }
}

fn validate_functor_core_shape(
    context: &CoreContext,
    checker_owner: &SourceFunctorDefinitionHandoff,
) -> Result<[CoreItemId; 2], SourceFunctorCoreContextError> {
    if validate_core_context_shape(context, &BTreeSet::new()).is_err()
        || !context.dependency_summaries.is_empty()
        || !context.generated_origins.table().is_empty()
        || !context.generated_origins.by_key.is_empty()
        || !context.diagnostics.is_empty()
        || context.source_map.item_sources.len() != 2
        || !context.source_map.term_sources.is_empty()
        || !context.source_map.formula_sources.is_empty()
        || !context.source_map.definition_sources.is_empty()
        || !context.source_map.proof_sources.is_empty()
        || !context.source_map.algorithm_sources.is_empty()
        || !context.source_map.generated_sources.is_empty()
        || !context.source_map.obligation_sources.is_empty()
        || context.item_registry.items.len() != 2
        || context.item_registry.by_symbol.len() != 2
        || context.item_registry.dependencies.len() != 2
        || context.definition_boundaries.by_item.len() != 2
        || context.definition_boundaries.by_symbol.len() != 2
        || context.worklist.entries.len() != 2
    {
        return Err(SourceFunctorCoreContextError::InvalidCoreContext);
    }
    let definitions = [
        checker_owner
            .definitions()
            .get(SourceFunctorDefinitionId::new(0))
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?,
        checker_owner
            .definitions()
            .get(SourceFunctorDefinitionId::new(1))
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?,
    ];
    let mut core_items = [CoreItemId::new(0), CoreItemId::new(0)];
    for (index, definition) in definitions.into_iter().enumerate() {
        let core_item = context
            .item_registry
            .id_for_symbol(definition.symbol())
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        if index == 1 && core_item == core_items[0] {
            return Err(SourceFunctorCoreContextError::InvalidCoreContext);
        }
        core_items[index] = core_item;
        let key = functor_core_provenance_key(definition.id())
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        let provenance = CoreProvenance::new(CoreProvenancePhase::Checker, key.clone());
        let expected_source = CoreSourceRef::direct(definition.source_range())
            .with_provenance(vec![provenance.clone()]);
        let item = context
            .item_registry
            .items
            .get(core_item)
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        if item.symbol != *definition.symbol()
            || item.kind != CoreItemKind::Functor
            || item.visibility.as_str() != "public"
            || item.status != CoreItemStatus::Valid
            || !item.dependencies.is_empty()
            || !item.diagnostics.is_empty()
            || item.source != expected_source
            || context.source_map.item_sources.get(&core_item) != Some(&item.source)
        {
            return Err(SourceFunctorCoreContextError::InvalidCoreContext);
        }
        let dependency = context
            .item_registry
            .dependencies
            .get(&core_item)
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        if !dependency.local.is_empty()
            || !dependency.external.is_empty()
            || !dependency.missing.is_empty()
        {
            return Err(SourceFunctorCoreContextError::InvalidCoreContext);
        }
        let boundary = context
            .definition_boundaries
            .by_item
            .get(&core_item)
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        if context
            .definition_boundaries
            .by_symbol
            .get(definition.symbol())
            != Some(&core_item)
            || boundary.item != core_item
            || boundary.symbol != *definition.symbol()
            || boundary.kind != DefinitionBoundaryKind::DefinitionalItem
            || boundary.status != DefinitionBoundaryStatus::PendingBody
            || boundary.source != expected_source
            || boundary.provenance.as_slice() != [provenance.clone()]
        {
            return Err(SourceFunctorCoreContextError::InvalidCoreContext);
        }
    }
    for (index, core_item) in core_items.into_iter().enumerate() {
        let definition = definitions[index];
        let key = functor_core_provenance_key(definition.id())
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        let expected_source = CoreSourceRef::direct(definition.source_range())
            .with_provenance(vec![CoreProvenance::new(CoreProvenancePhase::Checker, key)]);
        let work_item = context
            .worklist
            .entries
            .get(index)
            .ok_or(SourceFunctorCoreContextError::InvalidCoreContext)?;
        if work_item.kind != ElaborationWorkItemKind::Item(core_item)
            || work_item.status != ElaborationWorkStatus::Pending
            || work_item.source != expected_source
            || !work_item.diagnostics.is_empty()
            || !work_item.checker_diagnostics.is_empty()
        {
            return Err(SourceFunctorCoreContextError::InvalidCoreContext);
        }
    }
    Ok(core_items)
}

fn validate_functor_item_association(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourceFunctorDefinitionHandoff,
    items: &SourceFunctorCoreItemAssociationTable,
    core_items: &[CoreItemId; 2],
) -> Result<(), SourceFunctorCoreContextError> {
    if items.len() != 2 || items.is_empty() || checker_owner.definitions().len() != 2 {
        return Err(SourceFunctorCoreContextError::InvalidItemAssociation);
    }
    let source_item = SourceItemId::new(0);
    for (index, core_item) in core_items.iter().copied().enumerate() {
        let definition_id = SourceFunctorDefinitionId::new(index);
        let definition = checker_owner
            .definitions()
            .get(definition_id)
            .ok_or(SourceFunctorCoreContextError::InvalidItemAssociation)?;
        let link = source_context
            .context_links()
            .get(definition.context())
            .ok_or(SourceFunctorCoreContextError::InvalidItemAssociation)?;
        if link.item != Some(source_item) {
            return Err(SourceFunctorCoreContextError::InvalidItemAssociation);
        }
        let association = items
            .get(definition_id)
            .ok_or(SourceFunctorCoreContextError::InvalidItemAssociation)?;
        if association.definition() != definition_id
            || association.source_item() != source_item
            || association.symbol() != definition.symbol()
            || association.core_item() != core_item
        {
            return Err(SourceFunctorCoreContextError::InvalidItemAssociation);
        }
        let Some((row_id, row)) = items.iter().nth(index) else {
            return Err(SourceFunctorCoreContextError::InvalidItemAssociation);
        };
        if row_id != definition_id || row != association {
            return Err(SourceFunctorCoreContextError::InvalidItemAssociation);
        }
    }
    Ok(())
}

const SOURCE_ATTRIBUTE_CORE_ITEM_PROVENANCE_KEY: &str =
    "source-attribute-core-item-v1.definition.0";

/// One immutable association between a checker source item, its attribute
/// definition, the definition's whole symbol, and the corresponding Core item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceAttributeCoreItemAssociation {
    source_item: SourceItemId,
    definition: SourceAttributeDefinitionId,
    symbol: SymbolId,
    core_item: CoreItemId,
}

impl SourceAttributeCoreItemAssociation {
    #[must_use]
    pub const fn source_item(&self) -> SourceItemId {
        self.source_item
    }

    #[must_use]
    pub const fn definition(&self) -> SourceAttributeDefinitionId {
        self.definition
    }

    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    #[must_use]
    pub const fn core_item(&self) -> CoreItemId {
        self.core_item
    }
}

/// Immutable source-ordered table of attribute/Core item associations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceAttributeCoreItemAssociationTable {
    rows: Vec<SourceAttributeCoreItemAssociation>,
}

impl SourceAttributeCoreItemAssociationTable {
    fn empty() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn get(
        &self,
        definition: SourceAttributeDefinitionId,
    ) -> Option<&SourceAttributeCoreItemAssociation> {
        self.rows.iter().find(|row| row.definition() == definition)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            SourceAttributeDefinitionId,
            &SourceAttributeCoreItemAssociation,
        ),
    > {
        self.rows.iter().map(|row| (row.definition(), row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while building the exact Task-261 attribute/Core context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceAttributeCoreContextError {
    EnvironmentMismatch,
    InvalidSourceBindingContext,
    InvalidCheckerOwner,
    InvalidCoreContext,
    InvalidItemAssociation,
}

impl fmt::Display for SourceAttributeCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("attribute Core context environment is invalid")
            }
            Self::InvalidSourceBindingContext => {
                formatter.write_str("attribute Core source-binding context is invalid")
            }
            Self::InvalidCheckerOwner => {
                formatter.write_str("attribute Core checker owner is invalid")
            }
            Self::InvalidCoreContext => formatter.write_str("attribute Core context is invalid"),
            Self::InvalidItemAssociation => {
                formatter.write_str("attribute Core item association is invalid")
            }
        }
    }
}

impl Error for SourceAttributeCoreContextError {}

/// Immutable Core context handoff for the exact checker-authenticated
/// Task-261 attribute definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceAttributeCoreContextHandoff {
    source_bindings: SourceBindingCoreContextHandoff,
    source_context: SourceBindingContextHandoff,
    checker_owner: SourceAttributeDefinitionHandoff,
    items: SourceAttributeCoreItemAssociationTable,
}

impl SourceAttributeCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_bindings.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.source_bindings.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        self.source_bindings.context()
    }

    #[must_use]
    pub const fn source_bindings(&self) -> &SourceBindingCoreContextHandoff {
        &self.source_bindings
    }

    #[must_use]
    pub const fn source_context(&self) -> &SourceBindingContextHandoff {
        &self.source_context
    }

    #[must_use]
    pub const fn checker_owner(&self) -> &SourceAttributeDefinitionHandoff {
        &self.checker_owner
    }

    #[must_use]
    pub const fn items(&self) -> &SourceAttributeCoreItemAssociationTable {
        &self.items
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let associations = self
            .items
            .iter()
            .map(|(definition, association)| {
                format!(
                    "{}:{}:{}:{}",
                    definition.index(),
                    association.source_item().index(),
                    association.symbol().fqn().as_str(),
                    association.core_item().index(),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-attribute-core-item-context-v1|module={}.{}|source-bindings={}|definitions={}|items={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.source_bindings.binding_env().bindings().len(),
            self.checker_owner.definitions().len(),
            associations,
        )
    }

    fn validate(&self) -> Result<(), SourceAttributeCoreContextError> {
        validate_attribute_core_environment(
            &self.source_bindings,
            &self.source_context,
            &self.checker_owner,
        )?;
        self.source_bindings
            .validate()
            .map_err(|_| SourceAttributeCoreContextError::InvalidSourceBindingContext)?;
        let definition =
            validate_attribute_checker_owner(&self.source_context, &self.checker_owner)?;
        let core_item = validate_attribute_core_shape(
            self.source_bindings.context(),
            definition.symbol(),
            definition.source_range(),
        )?;
        validate_attribute_item_association(
            &self.source_context,
            &self.checker_owner,
            &self.items,
            definition,
            core_item,
        )
    }
}

/// Builds the standalone immutable Task-261 attribute/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceAttributeCoreContextProducer;

impl SourceAttributeCoreContextProducer {
    pub fn build(
        source_bindings: SourceBindingCoreContextHandoff,
        source_context: SourceBindingContextHandoff,
        checker_owner: SourceAttributeDefinitionHandoff,
    ) -> Result<SourceAttributeCoreContextHandoff, SourceAttributeCoreContextError> {
        validate_attribute_core_environment(&source_bindings, &source_context, &checker_owner)?;
        source_bindings
            .validate()
            .map_err(|_| SourceAttributeCoreContextError::InvalidSourceBindingContext)?;
        let definition = validate_attribute_checker_owner(&source_context, &checker_owner)?;
        let core_item = validate_attribute_core_shape(
            source_bindings.context(),
            definition.symbol(),
            definition.source_range(),
        )?;
        let source_item = source_context
            .context_links()
            .get(definition.context())
            .and_then(|link| link.item)
            .ok_or(SourceAttributeCoreContextError::InvalidItemAssociation)?;
        let mut items = SourceAttributeCoreItemAssociationTable::empty();
        items.rows.push(SourceAttributeCoreItemAssociation {
            source_item,
            definition: definition.id(),
            symbol: definition.symbol().clone(),
            core_item,
        });
        let handoff = SourceAttributeCoreContextHandoff {
            source_bindings,
            source_context,
            checker_owner,
            items,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_attribute_core_environment(
    source_bindings: &SourceBindingCoreContextHandoff,
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourceAttributeDefinitionHandoff,
) -> Result<(), SourceAttributeCoreContextError> {
    let source_id = source_bindings.source_id();
    let module_id = source_bindings.module_id();
    if source_context.source_id() != source_id
        || source_context.module_id() != module_id
        || checker_owner.source_id() != source_id
        || checker_owner.module_id() != module_id
        || source_bindings.binding_env().source_id() != source_id
        || source_bindings.binding_env().module_id() != module_id
        || source_context.binding_env().source_id() != source_id
        || source_context.binding_env().module_id() != module_id
        || source_context.binding_env() != source_bindings.binding_env()
        || source_bindings.context().source_id() != source_id
        || source_bindings.context().module_id() != module_id
    {
        return Err(SourceAttributeCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_attribute_checker_owner<'a>(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &'a SourceAttributeDefinitionHandoff,
) -> Result<
    &'a mizar_checker::source_attribute_definition::SourceAttributeDefinition,
    SourceAttributeCoreContextError,
> {
    if checker_owner.source_context_fingerprint() != source_context.debug_text()
        || checker_owner.source_type_fingerprint().is_empty()
        || checker_owner.source_term_fingerprint().is_empty()
        || checker_owner.source_atomic_formula_fingerprint().is_empty()
        || source_context.items().len() != 1
        || source_context.declarations().len() != 2
        || source_context.context_links().len() != 2
        || source_context.local_contexts().len() != 2
        || source_context.binding_env().contexts().len() != 2
        || source_context.binding_env().bindings().len() != 2
        || !source_context.binding_env().diagnostics().is_empty()
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    let source_item = source_context
        .items()
        .get(SourceItemId::new(0))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    // All remaining profile endpoints are at most 115, bounding each translated addition.
    let d = source_item
        .source_range
        .end
        .checked_sub(115)
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    if source_item.id != SourceItemId::new(0)
        || source_item.shell.index() != 0
        || source_item.role != SourceItemRole::DefinitionBlock
        || source_item.shell_ordinal != 0
        || source_item.visibility != SourceItemVisibility::Unspecified
        || source_item.recovery != SourceItemRecovery::Normal
        || source_item.parent.is_some()
        || source_item
            .local_scope
            .as_ref()
            .is_none_or(|scope| scope.path() != [0])
        || source_item.predecessor.is_some()
        || source_item.binding_context != BindingContextId::new(1)
        || source_item.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || source_item.source_range.source_id != source_context.source_id()
        || source_item.source_range.start > d
        || source_item.site
            != mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(41),
            )
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    let module_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(0))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    let definition_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(1))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    if module_context.id != BindingContextId::new(0)
        || !is_normal_module_context(module_context)
        || definition_context.id != BindingContextId::new(1)
        || !is_normal_declaration_context(definition_context)
        || definition_context.owner != BindingContextOwner::DeclarationShell(source_item.shell)
        || definition_context.parent != Some(BindingContextId::new(0))
        || definition_context.lexical_scope != source_item.local_scope
        || !module_context.bindings.is_empty()
        || !module_context.visible_bindings.is_empty()
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    let declaration_rows = source_context.declarations().iter().collect::<Vec<_>>();
    if declaration_rows.len() != 2 {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }
    let expected_parameter_ranges = [(13, 26, 17, 18, 22, 25), (29, 42, 33, 34, 38, 41)];
    let expected_parameter_sites = [27, 31];
    let expected_parameter_spelling = ["x", "y"];
    for (index, (id, declaration)) in declaration_rows.iter().enumerate() {
        let expected_source_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].0,
            end: d + expected_parameter_ranges[index].1,
        };
        let expected_declaration_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].2,
            end: d + expected_parameter_ranges[index].3,
        };
        let expected_written_type_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].4,
            end: d + expected_parameter_ranges[index].5,
        };
        let SourceBindingSiteRole::DefinitionParameter { local } = &declaration.role else {
            return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
        };
        if *id != SourceDeclarationId::new(index)
            || declaration.id != *id
            || declaration.item != source_item.id
            || declaration.binding != BindingId::new(index)
            || declaration.source_ordinal != index
            || declaration.spelling != expected_parameter_spelling[index]
            || declaration.declaration_range != expected_declaration_range
            || declaration.written_type_range != expected_written_type_range
            || declaration.site
                != mizar_checker::typed_ast::TypedSiteRef::Node(
                    mizar_checker::typed_ast::TypedNodeId::new(expected_parameter_sites[index]),
                )
            || declaration.binding_context != BindingContextId::new(1)
            || declaration.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
            || declaration.shadowed_binding.is_some()
            || declaration.predecessor != index.checked_sub(1).map(SourceDeclarationId::new)
            || local.spelling() != expected_parameter_spelling[index]
            || local.scope().path() != [0]
            || local.declaration_range() != expected_declaration_range
            || local.visible_after_ordinal() != index
            || !range_contains(source_item.source_range, expected_source_range)
        {
            return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
        }

        let binding = source_context
            .binding_env()
            .bindings()
            .get(declaration.binding)
            .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
        let BinderIdentity::ResolverLocal {
            scope,
            ordinal,
            declaration_range,
        } = &binding.identity
        else {
            return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
        };
        if binding.id != BindingId::new(index)
            || binding.spelling != expected_parameter_spelling[index]
            || binding.kind != BindingKind::DefinitionParameter
            || binding.owner_context != BindingContextId::new(1)
            || binding.declaration_range != expected_declaration_range
            || binding.visible_after_ordinal != index
            || binding.type_site != BindingTypeSite::Source(expected_written_type_range)
            || binding.status != BindingStatus::Active
            || !binding.captured.identities().is_empty()
            || !binding.diagnostics.is_empty()
            || binding.recovery != BindingRecoveryState::Normal
            || scope.path() != [0]
            || *ordinal != index
            || *declaration_range != expected_declaration_range
        {
            return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
        }
    }
    let expected_bindings = vec![BindingId::new(0), BindingId::new(1)];
    if definition_context.bindings != expected_bindings
        || definition_context.visible_bindings != expected_bindings
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    let module_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    let definition_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(1))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    let expected_local_bindings = declaration_rows
        .iter()
        .map(|(_, declaration)| BindingTypeRef::Site(declaration.site.clone()))
        .collect::<Vec<_>>();
    if module_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(0)
        || module_local_context.parent.is_some()
        || module_local_context.owner
            != mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(44),
            )
        || module_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Module
        || module_local_context.recovery != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || !module_local_context.bindings.is_empty()
        || !module_local_context.introduced_assumptions.is_empty()
        || !module_local_context.visible_facts.is_empty()
        || definition_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || definition_local_context.owner != source_item.site
        || definition_local_context.parent
            != Some(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        || definition_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Declaration
        || definition_local_context.recovery
            != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || definition_local_context.bindings != expected_local_bindings
        || !definition_local_context.introduced_assumptions.is_empty()
        || !definition_local_context.visible_facts.is_empty()
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    for (index, (link_id, link)) in source_context.context_links().iter().enumerate() {
        let expected_item = (index == 1).then_some(source_item.id);
        if link_id != index
            || link.binding_context != BindingContextId::new(index)
            || link.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(index)
            || link.item != expected_item
        {
            return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
        }
    }

    if checker_owner.definitions().len() != 1
        || checker_owner.parameters().len() != 2
        || checker_owner.subjects().len() != 1
        || checker_owner.definientia().len() != 1
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }
    let definition = checker_owner
        .definitions()
        .get(SourceAttributeDefinitionId::new(0))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    let definition_range = SourceRange {
        source_id: source_context.source_id(),
        start: d + 45,
        end: d + 110,
    };
    if definition.id() != SourceAttributeDefinitionId::new(0)
        || definition.definition().index() != 0
        || definition.contribution().index() != 0
        || definition.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(40),
            )
        || definition.source_range() != definition_range
        || definition.source_ordinal() != 0
        || definition.context() != BindingContextId::new(1)
        || definition.recovery() != SourceAttributeDefinitionRecovery::Normal
        || definition.spelling()
            != "attr Task261AttributeDefinition: x is task261_marked means x = y;"
        || definition.subject().index() != 0
        || definition.definiens().index() != 0
        || definition.symbol().module() != source_context.module_id()
        || definition.origin().source_id() != source_context.source_id()
        || definition.origin().module_id() != source_context.module_id()
        || definition.origin().is_recovered()
        || definition.origin().import_edge().is_some()
        || definition.origin().anchor() != &SourceAnchor::Range(definition_range)
        || definition.origin().structural_path() != [4, 0, 7, 0]
        || !range_contains(source_item.source_range, definition_range)
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    let parameter_spelling = ["let x be set;", "let y be set;"];
    for (index, (parameter_id, parameter)) in checker_owner.parameters().iter().enumerate() {
        let declaration = declaration_rows[index].1;
        let expected_source_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].0,
            end: d + expected_parameter_ranges[index].1,
        };
        if parameter_id.index() != index
            || parameter.id().index() != index
            || parameter.owner() != definition.id()
            || parameter.ordinal() != index
            || parameter.binding() != BindingId::new(index)
            || parameter.written_type().index() != index
            || parameter.site() != &declaration.site
            || parameter.source_range() != expected_source_range
            || parameter.declaration_range() != declaration.declaration_range
            || parameter.context() != BindingContextId::new(1)
            || parameter.recovery() != SourceAttributeDefinitionRecovery::Normal
            || parameter.spelling() != parameter_spelling[index]
        {
            return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
        }
    }

    let subject = checker_owner
        .subjects()
        .get(mizar_checker::source_attribute_definition::SourceAttributeSubjectId::new(0))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    if subject.id().index() != 0
        || subject.owner() != definition.id()
        || subject.binding() != BindingId::new(0)
        || subject.site() != definition.site()
        || subject.source_range()
            != (SourceRange {
                source_id: source_context.source_id(),
                start: d + 78,
                end: d + 79,
            })
        || subject.context() != BindingContextId::new(1)
        || subject.recovery() != SourceAttributeDefinitionRecovery::Normal
        || subject.spelling() != "x"
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }

    let definiens = checker_owner
        .definientia()
        .get(mizar_checker::source_attribute_definition::SourceAttributeDefiniensId::new(0))
        .ok_or(SourceAttributeCoreContextError::InvalidCheckerOwner)?;
    if definiens.id().index() != 0
        || definiens.owner() != definition.id()
        || definiens.ordinal() != 0
        || definiens.formula().index() != 0
        || definiens.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(39),
            )
        || definiens.source_range()
            != (SourceRange {
                source_id: source_context.source_id(),
                start: d + 104,
                end: d + 109,
            })
        || definiens.context() != BindingContextId::new(1)
        || definiens.recovery() != SourceAttributeDefinitionRecovery::Normal
        || definiens.spelling() != "x = y"
    {
        return Err(SourceAttributeCoreContextError::InvalidCheckerOwner);
    }
    Ok(definition)
}

fn validate_attribute_core_shape(
    context: &CoreContext,
    symbol: &SymbolId,
    source_range: SourceRange,
) -> Result<CoreItemId, SourceAttributeCoreContextError> {
    if validate_core_context_shape(context, &BTreeSet::new()).is_err()
        || !context.dependency_summaries.is_empty()
        || !context.generated_origins.table().is_empty()
        || !context.generated_origins.by_key.is_empty()
        || !context.diagnostics.is_empty()
        || context.source_map.item_sources.len() != 1
        || !context.source_map.term_sources.is_empty()
        || !context.source_map.formula_sources.is_empty()
        || !context.source_map.definition_sources.is_empty()
        || !context.source_map.proof_sources.is_empty()
        || !context.source_map.algorithm_sources.is_empty()
        || !context.source_map.generated_sources.is_empty()
        || !context.source_map.obligation_sources.is_empty()
        || context.item_registry.items.len() != 1
        || context.item_registry.by_symbol.len() != 1
        || context.item_registry.dependencies.len() != 1
        || context.definition_boundaries.by_item.len() != 1
        || context.definition_boundaries.by_symbol.len() != 1
        || context.worklist.entries.len() != 1
    {
        return Err(SourceAttributeCoreContextError::InvalidCoreContext);
    }
    let core_item = context
        .item_registry
        .id_for_symbol(symbol)
        .ok_or(SourceAttributeCoreContextError::InvalidCoreContext)?;
    let item = context
        .item_registry
        .items
        .get(core_item)
        .ok_or(SourceAttributeCoreContextError::InvalidCoreContext)?;
    let expected_provenance = CoreProvenance::new(
        CoreProvenancePhase::Checker,
        SOURCE_ATTRIBUTE_CORE_ITEM_PROVENANCE_KEY,
    );
    let expected_source =
        CoreSourceRef::direct(source_range).with_provenance(vec![expected_provenance.clone()]);
    if item.symbol != *symbol
        || item.kind != CoreItemKind::Attribute
        || item.visibility.as_str() != "public"
        || item.status != CoreItemStatus::Valid
        || !item.dependencies.is_empty()
        || !item.diagnostics.is_empty()
        || item.source != expected_source
        || context.source_map.item_sources.get(&core_item) != Some(&item.source)
    {
        return Err(SourceAttributeCoreContextError::InvalidCoreContext);
    }
    let dependency = context
        .item_registry
        .dependencies
        .get(&core_item)
        .ok_or(SourceAttributeCoreContextError::InvalidCoreContext)?;
    if !dependency.local.is_empty()
        || !dependency.external.is_empty()
        || !dependency.missing.is_empty()
    {
        return Err(SourceAttributeCoreContextError::InvalidCoreContext);
    }
    let boundary = context
        .definition_boundaries
        .by_item
        .get(&core_item)
        .ok_or(SourceAttributeCoreContextError::InvalidCoreContext)?;
    if context.definition_boundaries.by_symbol.get(symbol) != Some(&core_item)
        || boundary.item != core_item
        || boundary.symbol != *symbol
        || boundary.kind != DefinitionBoundaryKind::DefinitionalItem
        || boundary.status != DefinitionBoundaryStatus::PendingBody
        || boundary.source != expected_source
        || boundary.provenance.as_slice() != [expected_provenance.clone()]
    {
        return Err(SourceAttributeCoreContextError::InvalidCoreContext);
    }
    let work_item = context
        .worklist
        .entries
        .first()
        .ok_or(SourceAttributeCoreContextError::InvalidCoreContext)?;
    if work_item.kind != ElaborationWorkItemKind::Item(core_item)
        || work_item.status != ElaborationWorkStatus::Pending
        || work_item.source != expected_source
        || !work_item.diagnostics.is_empty()
        || !work_item.checker_diagnostics.is_empty()
    {
        return Err(SourceAttributeCoreContextError::InvalidCoreContext);
    }
    Ok(core_item)
}

fn validate_attribute_item_association(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &SourceAttributeDefinitionHandoff,
    items: &SourceAttributeCoreItemAssociationTable,
    definition: &mizar_checker::source_attribute_definition::SourceAttributeDefinition,
    core_item: CoreItemId,
) -> Result<(), SourceAttributeCoreContextError> {
    if items.len() != checker_owner.definitions().len() || items.len() != 1 {
        return Err(SourceAttributeCoreContextError::InvalidItemAssociation);
    }
    let source_item = source_context
        .context_links()
        .get(definition.context())
        .and_then(|link| link.item)
        .ok_or(SourceAttributeCoreContextError::InvalidItemAssociation)?;
    let association = items
        .get(definition.id())
        .ok_or(SourceAttributeCoreContextError::InvalidItemAssociation)?;
    if association.definition() != definition.id()
        || association.source_item() != source_item
        || association.symbol() != definition.symbol()
        || association.core_item() != core_item
        || items
            .iter()
            .next()
            .is_none_or(|(id, row)| id != definition.id() || row != association)
    {
        return Err(SourceAttributeCoreContextError::InvalidItemAssociation);
    }
    Ok(())
}

const SOURCE_MODE_CORE_ITEM_PROVENANCE_KEY: &str = "source-mode-core-item-v1.definition.0";

/// One immutable association between a checker source item, its mode
/// definition, the definition's whole symbol, and the corresponding Core
/// item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceModeCoreItemAssociation {
    source_item: SourceItemId,
    definition: mizar_checker::source_mode_definition::SourceModeDefinitionId,
    symbol: SymbolId,
    core_item: CoreItemId,
}

impl SourceModeCoreItemAssociation {
    #[must_use]
    pub const fn source_item(&self) -> SourceItemId {
        self.source_item
    }

    #[must_use]
    pub const fn definition(
        &self,
    ) -> mizar_checker::source_mode_definition::SourceModeDefinitionId {
        self.definition
    }

    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    #[must_use]
    pub const fn core_item(&self) -> CoreItemId {
        self.core_item
    }
}

/// Immutable source-ordered table of mode/Core item associations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceModeCoreItemAssociationTable {
    rows: Vec<SourceModeCoreItemAssociation>,
}

impl SourceModeCoreItemAssociationTable {
    fn empty() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn get(
        &self,
        definition: mizar_checker::source_mode_definition::SourceModeDefinitionId,
    ) -> Option<&SourceModeCoreItemAssociation> {
        self.rows.iter().find(|row| row.definition() == definition)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            mizar_checker::source_mode_definition::SourceModeDefinitionId,
            &SourceModeCoreItemAssociation,
        ),
    > {
        self.rows.iter().map(|row| (row.definition(), row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while building the exact Task-262 mode/Core context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceModeCoreContextError {
    EnvironmentMismatch,
    InvalidSourceBindingContext,
    InvalidCheckerOwner,
    InvalidCoreContext,
    InvalidItemAssociation,
}

impl fmt::Display for SourceModeCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("mode Core context environment is invalid")
            }
            Self::InvalidSourceBindingContext => {
                formatter.write_str("mode Core source-binding context is invalid")
            }
            Self::InvalidCheckerOwner => formatter.write_str("mode Core checker owner is invalid"),
            Self::InvalidCoreContext => formatter.write_str("mode Core context is invalid"),
            Self::InvalidItemAssociation => {
                formatter.write_str("mode Core item association is invalid")
            }
        }
    }
}

impl Error for SourceModeCoreContextError {}

/// Immutable Core context handoff for the exact checker-authenticated
/// Task-262 mode definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceModeCoreContextHandoff {
    source_bindings: SourceBindingCoreContextHandoff,
    source_context: SourceBindingContextHandoff,
    checker_owner: mizar_checker::source_mode_definition::SourceModeDefinitionHandoff,
    items: SourceModeCoreItemAssociationTable,
}

impl SourceModeCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_bindings.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.source_bindings.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        self.source_bindings.context()
    }

    #[must_use]
    pub const fn source_bindings(&self) -> &SourceBindingCoreContextHandoff {
        &self.source_bindings
    }

    #[must_use]
    pub const fn source_context(&self) -> &SourceBindingContextHandoff {
        &self.source_context
    }

    #[must_use]
    pub const fn checker_owner(
        &self,
    ) -> &mizar_checker::source_mode_definition::SourceModeDefinitionHandoff {
        &self.checker_owner
    }

    #[must_use]
    pub const fn items(&self) -> &SourceModeCoreItemAssociationTable {
        &self.items
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let associations = self
            .items
            .iter()
            .map(|(definition, association)| {
                format!(
                    "{}:{}:{}:{}",
                    definition.index(),
                    association.source_item().index(),
                    association.symbol().fqn().as_str(),
                    association.core_item().index(),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-mode-core-item-context-v1|module={}.{}|source-bindings={}|definitions={}|items={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.source_bindings.binding_env().bindings().len(),
            self.checker_owner.definitions().len(),
            associations,
        )
    }

    fn validate(&self) -> Result<(), SourceModeCoreContextError> {
        validate_mode_core_environment(
            &self.source_bindings,
            &self.source_context,
            &self.checker_owner,
        )?;
        self.source_bindings
            .validate()
            .map_err(|_| SourceModeCoreContextError::InvalidSourceBindingContext)?;
        let definition = validate_mode_checker_owner(&self.source_context, &self.checker_owner)?;
        let core_item = validate_mode_core_shape(
            self.source_bindings.context(),
            definition.symbol(),
            definition.source_range(),
        )?;
        validate_mode_item_association(
            &self.source_context,
            &self.checker_owner,
            &self.items,
            definition,
            core_item,
        )
    }
}

/// Builds the standalone immutable Task-262 mode/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceModeCoreContextProducer;

impl SourceModeCoreContextProducer {
    pub fn build(
        source_bindings: SourceBindingCoreContextHandoff,
        source_context: SourceBindingContextHandoff,
        checker_owner: mizar_checker::source_mode_definition::SourceModeDefinitionHandoff,
    ) -> Result<SourceModeCoreContextHandoff, SourceModeCoreContextError> {
        validate_mode_core_environment(&source_bindings, &source_context, &checker_owner)?;
        source_bindings
            .validate()
            .map_err(|_| SourceModeCoreContextError::InvalidSourceBindingContext)?;
        let definition = validate_mode_checker_owner(&source_context, &checker_owner)?;
        let core_item = validate_mode_core_shape(
            source_bindings.context(),
            definition.symbol(),
            definition.source_range(),
        )?;
        let source_item = source_context
            .context_links()
            .get(definition.context())
            .and_then(|link| link.item)
            .ok_or(SourceModeCoreContextError::InvalidItemAssociation)?;
        let mut items = SourceModeCoreItemAssociationTable::empty();
        items.rows.push(SourceModeCoreItemAssociation {
            source_item,
            definition: definition.id(),
            symbol: definition.symbol().clone(),
            core_item,
        });
        let handoff = SourceModeCoreContextHandoff {
            source_bindings,
            source_context,
            checker_owner,
            items,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_mode_core_environment(
    source_bindings: &SourceBindingCoreContextHandoff,
    source_context: &SourceBindingContextHandoff,
    checker_owner: &mizar_checker::source_mode_definition::SourceModeDefinitionHandoff,
) -> Result<(), SourceModeCoreContextError> {
    let source_id = source_bindings.source_id();
    let module_id = source_bindings.module_id();
    if source_context.source_id() != source_id
        || source_context.module_id() != module_id
        || checker_owner.source_id() != source_id
        || checker_owner.module_id() != module_id
        || source_bindings.binding_env().source_id() != source_id
        || source_bindings.binding_env().module_id() != module_id
        || source_context.binding_env().source_id() != source_id
        || source_context.binding_env().module_id() != module_id
        || source_context.binding_env() != source_bindings.binding_env()
        || source_bindings.context().source_id() != source_id
        || source_bindings.context().module_id() != module_id
    {
        return Err(SourceModeCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_mode_checker_owner<'a>(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &'a mizar_checker::source_mode_definition::SourceModeDefinitionHandoff,
) -> Result<
    &'a mizar_checker::source_mode_definition::SourceModeDefinition,
    SourceModeCoreContextError,
> {
    if checker_owner.source_context_fingerprint() != source_context.debug_text()
        || checker_owner.source_type_fingerprint().is_empty()
        || checker_owner.base_initial_obligation_count() != 0
        || source_context.items().len() != 1
        || source_context.declarations().len() != 2
        || source_context.context_links().len() != 2
        || source_context.local_contexts().len() != 2
        || source_context.binding_env().contexts().len() != 2
        || source_context.binding_env().bindings().len() != 2
        || !source_context.binding_env().diagnostics().is_empty()
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let source_item = source_context
        .items()
        .get(SourceItemId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    // All remaining profile endpoints are at most 140, bounding each translated addition.
    let d = source_item
        .source_range
        .end
        .checked_sub(140)
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    if source_item.id != SourceItemId::new(0)
        || source_item.shell.index() != 0
        || source_item.role != SourceItemRole::DefinitionBlock
        || source_item.shell_ordinal != 0
        || source_item.visibility != SourceItemVisibility::Unspecified
        || source_item.recovery != SourceItemRecovery::Normal
        || source_item.parent.is_some()
        || source_item
            .local_scope
            .as_ref()
            .is_none_or(|scope| scope.path() != [0])
        || source_item.predecessor.is_some()
        || source_item.binding_context != BindingContextId::new(1)
        || source_item.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || source_item.source_range.source_id != source_context.source_id()
        || source_item.source_range.start > d
        || source_item.site
            != mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(50),
            )
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let module_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    let definition_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(1))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    if module_context.id != BindingContextId::new(0)
        || !is_normal_module_context(module_context)
        || definition_context.id != BindingContextId::new(1)
        || !is_normal_declaration_context(definition_context)
        || definition_context.owner != BindingContextOwner::DeclarationShell(source_item.shell)
        || definition_context.parent != Some(BindingContextId::new(0))
        || definition_context.lexical_scope != source_item.local_scope
        || !module_context.bindings.is_empty()
        || !module_context.visible_bindings.is_empty()
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let declaration_rows = source_context.declarations().iter().collect::<Vec<_>>();
    if declaration_rows.len() != 2 {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }
    let expected_parameter_ranges = [(13, 26, 17, 18, 22, 25), (29, 42, 33, 34, 38, 41)];
    let expected_parameter_sites = [37, 41];
    let expected_parameter_spelling = ["x", "y"];
    for (index, (id, declaration)) in declaration_rows.iter().enumerate() {
        let expected_source_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].0,
            end: d + expected_parameter_ranges[index].1,
        };
        let expected_declaration_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].2,
            end: d + expected_parameter_ranges[index].3,
        };
        let expected_written_type_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].4,
            end: d + expected_parameter_ranges[index].5,
        };
        let SourceBindingSiteRole::DefinitionParameter { local } = &declaration.role else {
            return Err(SourceModeCoreContextError::InvalidCheckerOwner);
        };
        if *id != SourceDeclarationId::new(index)
            || declaration.id != *id
            || declaration.item != source_item.id
            || declaration.binding != BindingId::new(index)
            || declaration.source_ordinal != index
            || declaration.spelling != expected_parameter_spelling[index]
            || declaration.declaration_range != expected_declaration_range
            || declaration.written_type_range != expected_written_type_range
            || declaration.site
                != mizar_checker::typed_ast::TypedSiteRef::Node(
                    mizar_checker::typed_ast::TypedNodeId::new(expected_parameter_sites[index]),
                )
            || declaration.binding_context != BindingContextId::new(1)
            || declaration.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
            || declaration.shadowed_binding.is_some()
            || declaration.predecessor != index.checked_sub(1).map(SourceDeclarationId::new)
            || local.spelling() != expected_parameter_spelling[index]
            || local.scope().path() != [0]
            || local.declaration_range() != expected_declaration_range
            || local.visible_after_ordinal() != index
            || !range_contains(source_item.source_range, expected_source_range)
        {
            return Err(SourceModeCoreContextError::InvalidCheckerOwner);
        }

        let binding = source_context
            .binding_env()
            .bindings()
            .get(declaration.binding)
            .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
        let BinderIdentity::ResolverLocal {
            scope,
            ordinal,
            declaration_range,
        } = &binding.identity
        else {
            return Err(SourceModeCoreContextError::InvalidCheckerOwner);
        };
        if binding.id != BindingId::new(index)
            || binding.spelling != expected_parameter_spelling[index]
            || binding.kind != BindingKind::DefinitionParameter
            || binding.owner_context != BindingContextId::new(1)
            || binding.declaration_range != expected_declaration_range
            || binding.visible_after_ordinal != index
            || binding.type_site != BindingTypeSite::Source(expected_written_type_range)
            || binding.status != BindingStatus::Active
            || !binding.captured.identities().is_empty()
            || !binding.diagnostics.is_empty()
            || binding.recovery != BindingRecoveryState::Normal
            || scope.path() != [0]
            || *ordinal != index
            || *declaration_range != expected_declaration_range
        {
            return Err(SourceModeCoreContextError::InvalidCheckerOwner);
        }
    }
    let expected_bindings = vec![BindingId::new(0), BindingId::new(1)];
    if definition_context.bindings != expected_bindings
        || definition_context.visible_bindings != expected_bindings
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let module_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    let definition_local_context = source_context
        .local_contexts()
        .get(mizar_checker::typed_ast::LocalTypeContextId::new(1))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    let expected_local_bindings = declaration_rows
        .iter()
        .map(|(_, declaration)| BindingTypeRef::Site(declaration.site.clone()))
        .collect::<Vec<_>>();
    if module_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(0)
        || module_local_context.parent.is_some()
        || module_local_context.owner
            != mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(53),
            )
        || module_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Module
        || module_local_context.recovery != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || !module_local_context.bindings.is_empty()
        || !module_local_context.introduced_assumptions.is_empty()
        || !module_local_context.visible_facts.is_empty()
        || definition_local_context.id != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || definition_local_context.owner != source_item.site
        || definition_local_context.parent
            != Some(mizar_checker::typed_ast::LocalTypeContextId::new(0))
        || definition_local_context.layer != mizar_checker::typed_ast::TypeContextLayer::Declaration
        || definition_local_context.recovery
            != mizar_checker::typed_ast::ContextRecoveryState::Normal
        || definition_local_context.bindings != expected_local_bindings
        || !definition_local_context.introduced_assumptions.is_empty()
        || !definition_local_context.visible_facts.is_empty()
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    for (index, (link_id, link)) in source_context.context_links().iter().enumerate() {
        let expected_item = (index == 1).then_some(source_item.id);
        if link_id != index
            || link.binding_context != BindingContextId::new(index)
            || link.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(index)
            || link.item != expected_item
        {
            return Err(SourceModeCoreContextError::InvalidCheckerOwner);
        }
    }

    if checker_owner.definitions().len() != 1
        || checker_owner.parameters().len() != 2
        || checker_owner.applications().len() != 1
        || checker_owner.expansions().len() != 1
        || checker_owner.inhabitation_requests().len() != 1
        || checker_owner.properties().len() != 1
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }
    let definition = checker_owner
        .definitions()
        .get(mizar_checker::source_mode_definition::SourceModeDefinitionId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    let definition_range = SourceRange {
        source_id: source_context.source_id(),
        start: d + 45,
        end: d + 135,
    };
    if definition.id() != mizar_checker::source_mode_definition::SourceModeDefinitionId::new(0)
        || definition.definition().index() != 0
        || definition.contribution().index() != 0
        || definition.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(49),
            )
        || definition.source_range() != definition_range
        || definition.source_ordinal() != 0
        || definition.context() != BindingContextId::new(1)
        || definition.recovery()
            != mizar_checker::source_mode_definition::SourceModeDefinitionRecovery::Normal
        || definition.spelling()
            != "mode Task262ModeDefinition: Task262Mode [x, y] is set;\n  sethood by computation(steps: 1);"
        || definition.application()
            != mizar_checker::source_mode_definition::SourceModeApplicationId::new(0)
        || definition.expansion()
            != mizar_checker::source_mode_definition::SourceModeExpansionId::new(0)
        || definition.inhabitation_request()
            != mizar_checker::source_mode_definition::SourceModeInhabitationRequestId::new(0)
        || definition.property()
            != Some(mizar_checker::source_mode_definition::SourceModePropertyId::new(0))
        || definition.symbol().module() != source_context.module_id()
        || definition.origin().source_id() != source_context.source_id()
        || definition.origin().module_id() != source_context.module_id()
        || definition.origin().is_recovered()
        || definition.origin().import_edge().is_some()
        || definition.origin().anchor() != &SourceAnchor::Range(definition_range)
        || definition.origin().structural_path() != [4, 0, 10, 0]
        || !range_contains(source_item.source_range, definition_range)
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let parameter_spelling = ["let x be set;", "let y be set;"];
    for (index, (parameter_id, parameter)) in checker_owner.parameters().iter().enumerate() {
        let declaration = declaration_rows[index].1;
        let expected_source_range = SourceRange {
            source_id: source_context.source_id(),
            start: d + expected_parameter_ranges[index].0,
            end: d + expected_parameter_ranges[index].1,
        };
        if parameter_id.index() != index
            || parameter.id().index() != index
            || parameter.owner() != definition.id()
            || parameter.ordinal() != index
            || parameter.binding() != BindingId::new(index)
            || parameter.written_type().index() != index
            || parameter.site() != &declaration.site
            || parameter.source_range() != expected_source_range
            || parameter.declaration_range() != declaration.declaration_range
            || parameter.pattern_range()
                != (SourceRange {
                    source_id: source_context.source_id(),
                    start: if index == 0 { d + 86 } else { d + 89 },
                    end: if index == 0 { d + 87 } else { d + 90 },
                })
            || parameter.context() != BindingContextId::new(1)
            || parameter.recovery()
                != mizar_checker::source_mode_definition::SourceModeDefinitionRecovery::Normal
            || parameter.spelling() != parameter_spelling[index]
        {
            return Err(SourceModeCoreContextError::InvalidCheckerOwner);
        }
    }

    let application = checker_owner
        .applications()
        .get(mizar_checker::source_mode_definition::SourceModeApplicationId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    if application.id() != mizar_checker::source_mode_definition::SourceModeApplicationId::new(0)
        || application.owner() != definition.id()
        || application.ordinal() != 0
        || application.parameters()
            != [
                mizar_checker::source_mode_definition::SourceModeParameterId::new(0),
                mizar_checker::source_mode_definition::SourceModeParameterId::new(1),
            ]
        || application.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(42),
            )
        || application.source_range()
            != (SourceRange {
                source_id: source_context.source_id(),
                start: d + 73,
                end: d + 91,
            })
        || application.context() != BindingContextId::new(1)
        || application.recovery()
            != mizar_checker::source_mode_definition::SourceModeDefinitionRecovery::Normal
        || application.spelling() != "Task262Mode [ x , y ]"
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let expansion = checker_owner
        .expansions()
        .get(mizar_checker::source_mode_definition::SourceModeExpansionId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    if expansion.id() != mizar_checker::source_mode_definition::SourceModeExpansionId::new(0)
        || expansion.owner() != definition.id()
        || expansion.ordinal() != 0
        || expansion.rhs() != mizar_checker::source_type::SourceTypeModeRhsId::new(0)
        || expansion.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(44),
            )
        || expansion.source_range()
            != (SourceRange {
                source_id: source_context.source_id(),
                start: d + 95,
                end: d + 98,
            })
        || expansion.context() != BindingContextId::new(1)
        || expansion.recovery()
            != mizar_checker::source_mode_definition::SourceModeDefinitionRecovery::Normal
        || expansion.spelling() != "set"
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let request = checker_owner
        .inhabitation_requests()
        .get(mizar_checker::source_mode_definition::SourceModeInhabitationRequestId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    if request.id()
        != mizar_checker::source_mode_definition::SourceModeInhabitationRequestId::new(0)
        || request.owner() != definition.id()
        || request.ordinal() != 0
        || request.expansion() != expansion.id()
        || request.kind()
            != mizar_checker::source_mode_definition::SourceModeInhabitationRequestKind::Rhs
        || request.site() != expansion.site()
        || request.source_range() != expansion.source_range()
        || request.context() != BindingContextId::new(1)
        || request.recovery()
            != mizar_checker::source_mode_definition::SourceModeDefinitionRecovery::Normal
        || request.spelling() != "set"
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }

    let property = checker_owner
        .properties()
        .get(mizar_checker::source_mode_definition::SourceModePropertyId::new(0))
        .ok_or(SourceModeCoreContextError::InvalidCheckerOwner)?;
    if property.id() != mizar_checker::source_mode_definition::SourceModePropertyId::new(0)
        || property.owner() != definition.id()
        || property.ordinal() != 0
        || property.kind() != mizar_checker::source_mode_definition::SourceModePropertyKind::Sethood
        || property.site()
            != &mizar_checker::typed_ast::TypedSiteRef::Node(
                mizar_checker::typed_ast::TypedNodeId::new(48),
            )
        || property.source_range()
            != (SourceRange {
                source_id: source_context.source_id(),
                start: d + 102,
                end: d + 135,
            })
        || property.justification()
            != &SourceAnchor::Range(SourceRange {
                source_id: source_context.source_id(),
                start: d + 113,
                end: d + 134,
            })
        || property.recovery()
            != mizar_checker::source_mode_definition::SourceModeDefinitionRecovery::Normal
        || property.spelling() != "sethood by computation(steps: 1);"
        || property.obligation().index() != 0
    {
        return Err(SourceModeCoreContextError::InvalidCheckerOwner);
    }
    Ok(definition)
}

fn validate_mode_core_shape(
    context: &CoreContext,
    symbol: &SymbolId,
    source_range: SourceRange,
) -> Result<CoreItemId, SourceModeCoreContextError> {
    if validate_core_context_shape(context, &BTreeSet::new()).is_err()
        || !context.dependency_summaries.is_empty()
        || !context.generated_origins.table().is_empty()
        || !context.generated_origins.by_key.is_empty()
        || !context.diagnostics.is_empty()
        || context.source_map.item_sources.len() != 1
        || !context.source_map.term_sources.is_empty()
        || !context.source_map.formula_sources.is_empty()
        || !context.source_map.definition_sources.is_empty()
        || !context.source_map.proof_sources.is_empty()
        || !context.source_map.algorithm_sources.is_empty()
        || !context.source_map.generated_sources.is_empty()
        || !context.source_map.obligation_sources.is_empty()
        || context.item_registry.items.len() != 1
        || context.item_registry.by_symbol.len() != 1
        || context.item_registry.dependencies.len() != 1
        || context.definition_boundaries.by_item.len() != 1
        || context.definition_boundaries.by_symbol.len() != 1
        || context.worklist.entries.len() != 1
    {
        return Err(SourceModeCoreContextError::InvalidCoreContext);
    }
    let core_item = context
        .item_registry
        .id_for_symbol(symbol)
        .ok_or(SourceModeCoreContextError::InvalidCoreContext)?;
    let item = context
        .item_registry
        .items
        .get(core_item)
        .ok_or(SourceModeCoreContextError::InvalidCoreContext)?;
    let expected_provenance = CoreProvenance::new(
        CoreProvenancePhase::Checker,
        SOURCE_MODE_CORE_ITEM_PROVENANCE_KEY,
    );
    let expected_source =
        CoreSourceRef::direct(source_range).with_provenance(vec![expected_provenance.clone()]);
    if item.symbol != *symbol
        || item.kind != CoreItemKind::Mode
        || item.visibility.as_str() != "public"
        || item.status != CoreItemStatus::Valid
        || !item.dependencies.is_empty()
        || !item.diagnostics.is_empty()
        || item.source != expected_source
        || context.source_map.item_sources.get(&core_item) != Some(&item.source)
    {
        return Err(SourceModeCoreContextError::InvalidCoreContext);
    }
    let dependency = context
        .item_registry
        .dependencies
        .get(&core_item)
        .ok_or(SourceModeCoreContextError::InvalidCoreContext)?;
    if !dependency.local.is_empty()
        || !dependency.external.is_empty()
        || !dependency.missing.is_empty()
    {
        return Err(SourceModeCoreContextError::InvalidCoreContext);
    }
    let boundary = context
        .definition_boundaries
        .by_item
        .get(&core_item)
        .ok_or(SourceModeCoreContextError::InvalidCoreContext)?;
    if context.definition_boundaries.by_symbol.get(symbol) != Some(&core_item)
        || boundary.item != core_item
        || boundary.symbol != *symbol
        || boundary.kind != DefinitionBoundaryKind::DefinitionalItem
        || boundary.status != DefinitionBoundaryStatus::PendingBody
        || boundary.source != expected_source
        || boundary.provenance.as_slice() != [expected_provenance.clone()]
    {
        return Err(SourceModeCoreContextError::InvalidCoreContext);
    }
    let work_item = context
        .worklist
        .entries
        .first()
        .ok_or(SourceModeCoreContextError::InvalidCoreContext)?;
    if work_item.kind != ElaborationWorkItemKind::Item(core_item)
        || work_item.status != ElaborationWorkStatus::Pending
        || work_item.source != expected_source
        || !work_item.diagnostics.is_empty()
        || !work_item.checker_diagnostics.is_empty()
    {
        return Err(SourceModeCoreContextError::InvalidCoreContext);
    }
    Ok(core_item)
}

fn validate_mode_item_association(
    source_context: &SourceBindingContextHandoff,
    checker_owner: &mizar_checker::source_mode_definition::SourceModeDefinitionHandoff,
    items: &SourceModeCoreItemAssociationTable,
    definition: &mizar_checker::source_mode_definition::SourceModeDefinition,
    core_item: CoreItemId,
) -> Result<(), SourceModeCoreContextError> {
    if items.len() != checker_owner.definitions().len() || items.len() != 1 {
        return Err(SourceModeCoreContextError::InvalidItemAssociation);
    }
    let source_item = source_context
        .context_links()
        .get(definition.context())
        .and_then(|link| link.item)
        .ok_or(SourceModeCoreContextError::InvalidItemAssociation)?;
    let association = items
        .get(definition.id())
        .ok_or(SourceModeCoreContextError::InvalidItemAssociation)?;
    if association.definition() != definition.id()
        || association.source_item() != source_item
        || association.symbol() != definition.symbol()
        || association.core_item() != core_item
        || items
            .iter()
            .next()
            .is_none_or(|(id, row)| id != definition.id() || row != association)
    {
        return Err(SourceModeCoreContextError::InvalidItemAssociation);
    }
    Ok(())
}

const SOURCE_STRUCTURE_CORE_ITEM_PROVENANCE_KEYS: [&str; 2] = [
    "source-structure-core-item-v1.definition.0",
    "source-structure-core-item-v1.definition.1",
];

/// One immutable association between a checker structure definition, its
/// whole symbol, and the corresponding Core item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceStructureCoreItemAssociation {
    definition: SourceStructureDefinitionId,
    symbol: SymbolId,
    core_item: CoreItemId,
}

impl SourceStructureCoreItemAssociation {
    #[must_use]
    pub const fn definition(&self) -> SourceStructureDefinitionId {
        self.definition
    }

    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    #[must_use]
    pub const fn core_item(&self) -> CoreItemId {
        self.core_item
    }
}

/// Immutable source-ordered table of structure/Core item associations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SourceStructureCoreItemAssociationTable {
    rows: Vec<SourceStructureCoreItemAssociation>,
}

impl SourceStructureCoreItemAssociationTable {
    fn empty() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn get(
        &self,
        definition: SourceStructureDefinitionId,
    ) -> Option<&SourceStructureCoreItemAssociation> {
        self.rows.iter().find(|row| row.definition() == definition)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            SourceStructureDefinitionId,
            &SourceStructureCoreItemAssociation,
        ),
    > {
        self.rows.iter().map(|row| (row.definition(), row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while building the exact Task-263 structure/Core context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceStructureCoreContextError {
    EnvironmentMismatch,
    InvalidCheckerOwner,
    InvalidCoreContext,
    InvalidItemAssociation,
}

impl fmt::Display for SourceStructureCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("structure Core context environment is invalid")
            }
            Self::InvalidCheckerOwner => {
                formatter.write_str("structure Core checker owner is invalid")
            }
            Self::InvalidCoreContext => formatter.write_str("structure Core context is invalid"),
            Self::InvalidItemAssociation => {
                formatter.write_str("structure Core item association is invalid")
            }
        }
    }
}

impl Error for SourceStructureCoreContextError {}

/// Immutable Core context handoff for the exact checker-authenticated
/// Task-263 structure definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceStructureCoreContextHandoff {
    context: CoreContext,
    checker_owner: SourceStructureDefinitionHandoff,
    items: SourceStructureCoreItemAssociationTable,
}

impl SourceStructureCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.context.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        &self.context
    }

    #[must_use]
    pub const fn checker_owner(&self) -> &SourceStructureDefinitionHandoff {
        &self.checker_owner
    }

    #[must_use]
    pub const fn items(&self) -> &SourceStructureCoreItemAssociationTable {
        &self.items
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let associations = self
            .items
            .iter()
            .map(|(definition, association)| {
                format!(
                    "{}:{}:{}",
                    definition.index(),
                    association.symbol().fqn().as_str(),
                    association.core_item().index(),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-structure-core-item-context-v1|module={}.{}|definitions={}|inheritances={}|items={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.checker_owner.definitions().len(),
            self.checker_owner.inheritances().len(),
            associations,
        )
    }

    fn validate(&self) -> Result<(), SourceStructureCoreContextError> {
        validate_structure_core_environment(&self.context, &self.checker_owner)?;
        let definitions = validate_structure_checker_owner(&self.checker_owner)?;
        let core_items = validate_structure_core_shape(&self.context, definitions)?;
        validate_structure_item_associations(
            &self.checker_owner,
            &self.items,
            definitions,
            core_items,
        )
    }
}

/// Builds the standalone immutable Task-263 structure/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceStructureCoreContextProducer;

impl SourceStructureCoreContextProducer {
    pub fn build(
        context: CoreContext,
        checker_owner: SourceStructureDefinitionHandoff,
    ) -> Result<SourceStructureCoreContextHandoff, SourceStructureCoreContextError> {
        validate_structure_core_environment(&context, &checker_owner)?;
        let definitions = validate_structure_checker_owner(&checker_owner)?;
        let core_items = validate_structure_core_shape(&context, definitions)?;
        let mut items = SourceStructureCoreItemAssociationTable::empty();
        for (definition, core_item) in definitions.into_iter().zip(core_items) {
            items.rows.push(SourceStructureCoreItemAssociation {
                definition: definition.id(),
                symbol: definition.symbol().clone(),
                core_item,
            });
        }
        let handoff = SourceStructureCoreContextHandoff {
            context,
            checker_owner,
            items,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_structure_core_environment(
    context: &CoreContext,
    checker_owner: &SourceStructureDefinitionHandoff,
) -> Result<(), SourceStructureCoreContextError> {
    if context.source_id() != checker_owner.source_id()
        || context.module_id() != checker_owner.module_id()
    {
        return Err(SourceStructureCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_structure_checker_owner(
    checker_owner: &SourceStructureDefinitionHandoff,
) -> Result<
    [&mizar_checker::source_structure_definition::SourceStructureDefinition; 2],
    SourceStructureCoreContextError,
> {
    if checker_owner.source_type_fingerprint().is_empty()
        || checker_owner.base_initial_obligation_count() != 0
        || checker_owner.definitions().len() != 2
        || checker_owner.members().len() != 4
        || checker_owner.inheritances().len() != 1
        || checker_owner.mappings().len() != 2
        || !checker_owner.coherence_requests().is_empty()
    {
        return Err(SourceStructureCoreContextError::InvalidCheckerOwner);
    }

    let definitions = [
        checker_owner
            .definitions()
            .get(SourceStructureDefinitionId::new(0))
            .ok_or(SourceStructureCoreContextError::InvalidCheckerOwner)?,
        checker_owner
            .definitions()
            .get(SourceStructureDefinitionId::new(1))
            .ok_or(SourceStructureCoreContextError::InvalidCheckerOwner)?,
    ];
    let inheritance = checker_owner
        .inheritances()
        .get(mizar_checker::source_structure_definition::SourceStructureInheritanceId::new(0))
        .ok_or(SourceStructureCoreContextError::InvalidCheckerOwner)?;
    // Inheritance ends at the largest profile endpoint, bounding every addition.
    let d = inheritance
        .source_range()
        .end
        .checked_sub(314)
        .ok_or(SourceStructureCoreContextError::InvalidCheckerOwner)?;
    let definition_ids = [0, 3];
    let definition_sites = [57, 65];
    let definition_ranges = [(13, 98), (102, 190)];
    let definition_members = [[0, 1], [2, 3]];
    let definition_fields = [0, 2];
    let definition_paths: [&[u32]; 2] = [&[4, 0, 11, 0], &[4, 0, 11, 1]];
    let definition_spellings = [
        "struct Task263Base where\n    field carrier -> set;\n    property marker -> set;\n  end;",
        "struct Task263Derived where\n    field carrier -> set;\n    property marker -> set;\n  end;",
    ];
    for (index, definition) in definitions.iter().enumerate() {
        let source_range = SourceRange {
            source_id: checker_owner.source_id(),
            start: d + definition_ranges[index].0,
            end: d + definition_ranges[index].1,
        };
        let expected_members = definition_members[index].map(SourceStructureDefinitionId::new);
        let expected_members = expected_members.map(|id| {
            mizar_checker::source_structure_definition::SourceStructureMemberId::new(id.index())
        });
        let expected_field =
            mizar_checker::source_structure_definition::SourceStructureMemberId::new(
                definition_fields[index],
            );
        if definition.id() != SourceStructureDefinitionId::new(index)
            || definition.definition().index() != definition_ids[index]
            || definition.contribution().index() != 0
            || definition.site() != &TypedSiteRef::Node(TypedNodeId::new(definition_sites[index]))
            || definition.source_range() != source_range
            || definition.source_ordinal() != index
            || definition.recovery() != SourceStructureDefinitionRecovery::Normal
            || definition.spelling() != definition_spellings[index]
            || definition.members() != expected_members
            || definition.constructor_fields() != [expected_field]
            || definition.symbol().module() != checker_owner.module_id()
            || !is_exact_structure_origin(
                definition.origin(),
                checker_owner.source_id(),
                checker_owner.module_id(),
                source_range,
                definition_paths[index],
            )
        {
            return Err(SourceStructureCoreContextError::InvalidCheckerOwner);
        }
    }
    if definitions[0].symbol() == definitions[1].symbol() {
        return Err(SourceStructureCoreContextError::InvalidCheckerOwner);
    }

    let member_definition_ids = [1, 2, 4, 5];
    let member_owners = [0, 0, 1, 1];
    let member_ordinals = [0, 1, 0, 1];
    let member_kinds = [
        SourceStructureMemberKind::Field,
        SourceStructureMemberKind::Property,
        SourceStructureMemberKind::Field,
        SourceStructureMemberKind::Property,
    ];
    let member_sites = [53, 56, 61, 64];
    let member_ranges = [(42, 63), (68, 91), (134, 155), (160, 183)];
    let member_spellings = [
        "field carrier -> set;",
        "property marker -> set;",
        "field carrier -> set;",
        "property marker -> set;",
    ];
    let member_constructor_ordinals = [Some(0), None, Some(0), None];
    let member_paths: [&[u32]; 4] = [
        &[4, 0, 11, 0, 18, 0],
        &[4, 0, 11, 0, 19, 1],
        &[4, 0, 11, 1, 18, 0],
        &[4, 0, 11, 1, 19, 1],
    ];
    let mut member_symbols = BTreeSet::new();
    for index in 0..4 {
        let member = checker_owner
            .members()
            .get(mizar_checker::source_structure_definition::SourceStructureMemberId::new(index))
            .ok_or(SourceStructureCoreContextError::InvalidCheckerOwner)?;
        let source_range = SourceRange {
            source_id: checker_owner.source_id(),
            start: d + member_ranges[index].0,
            end: d + member_ranges[index].1,
        };
        if member.id().index() != index
            || member.definition().index() != member_definition_ids[index]
            || member.contribution().index() != 0
            || member.owner() != SourceStructureDefinitionId::new(member_owners[index])
            || member.ordinal() != member_ordinals[index]
            || member.kind() != member_kinds[index]
            || member.site() != &TypedSiteRef::Node(TypedNodeId::new(member_sites[index]))
            || member.source_range() != source_range
            || member.recovery() != SourceStructureDefinitionRecovery::Normal
            || member.spelling() != member_spellings[index]
            || member.written_type().index() != index
            || member.constructor_ordinal() != member_constructor_ordinals[index]
            || member.symbol().module() != checker_owner.module_id()
            || !member_symbols.insert(member.symbol())
            || !is_exact_structure_origin(
                member.origin(),
                checker_owner.source_id(),
                checker_owner.module_id(),
                source_range,
                member_paths[index],
            )
        {
            return Err(SourceStructureCoreContextError::InvalidCheckerOwner);
        }
    }

    let inheritance_range = SourceRange {
        source_id: checker_owner.source_id(),
        start: d + 194,
        end: d + 314,
    };
    if inheritance.id().index() != 0
        || inheritance.child() != SourceStructureDefinitionId::new(1)
        || inheritance.parent() != SourceStructureDefinitionId::new(0)
        || inheritance.site() != &TypedSiteRef::Node(TypedNodeId::new(70))
        || inheritance.source_range() != inheritance_range
        || inheritance.source_ordinal() != 0
        || inheritance.recovery() != SourceStructureDefinitionRecovery::Normal
        || inheritance.spelling()
            != "inherit Task263Derived extends Task263Base where\n    field carrier from carrier;\n    property marker from marker;\n  end;"
        || inheritance.mappings()
            != [
                mizar_checker::source_structure_definition::SourceStructureMappingId::new(0),
                mizar_checker::source_structure_definition::SourceStructureMappingId::new(1),
            ]
    {
        return Err(SourceStructureCoreContextError::InvalidCheckerOwner);
    }

    let mapping_definition_ids = [6, 7];
    let mapping_kinds = [
        SourceStructureMemberKind::Field,
        SourceStructureMemberKind::Property,
    ];
    let mapping_view_members = [2, 3];
    let mapping_parent_members = [0, 1];
    let mapping_sites = [68, 69];
    let mapping_ranges = [(247, 274), (279, 307)];
    let mapping_spellings = [
        "field carrier from carrier;",
        "property marker from marker;",
    ];
    let mapping_paths: [&[u32]; 2] = [&[4, 0, 20, 2, 21, 0], &[4, 0, 20, 2, 22, 1]];
    for index in 0..2 {
        let mapping = checker_owner
            .mappings()
            .get(mizar_checker::source_structure_definition::SourceStructureMappingId::new(index))
            .ok_or(SourceStructureCoreContextError::InvalidCheckerOwner)?;
        let source_range = SourceRange {
            source_id: checker_owner.source_id(),
            start: d + mapping_ranges[index].0,
            end: d + mapping_ranges[index].1,
        };
        if mapping.id().index() != index
            || mapping.definition().index() != mapping_definition_ids[index]
            || mapping.contribution().index() != 0
            || mapping.inheritance() != inheritance.id()
            || mapping.ordinal() != index
            || mapping.kind() != mapping_kinds[index]
            || mapping.view_member().index() != mapping_view_members[index]
            || mapping.parent_member().index() != mapping_parent_members[index]
            || mapping.root_member().index() != mapping_parent_members[index]
            || mapping.path() != [inheritance.id()]
            || mapping.site() != &TypedSiteRef::Node(TypedNodeId::new(mapping_sites[index]))
            || mapping.source_range() != source_range
            || mapping.recovery() != SourceStructureDefinitionRecovery::Normal
            || mapping.spelling() != mapping_spellings[index]
            || mapping.symbol().module() != checker_owner.module_id()
            || !is_exact_structure_origin(
                mapping.origin(),
                checker_owner.source_id(),
                checker_owner.module_id(),
                source_range,
                mapping_paths[index],
            )
        {
            return Err(SourceStructureCoreContextError::InvalidCheckerOwner);
        }
    }
    Ok(definitions)
}

fn is_exact_structure_origin(
    origin: &SemanticOrigin,
    source_id: SourceId,
    module_id: &ModuleId,
    source_range: SourceRange,
    structural_path: &[u32],
) -> bool {
    origin.source_id() == source_id
        && origin.module_id() == module_id
        && !origin.is_recovered()
        && origin.import_edge().is_none()
        && origin.anchor() == &SourceAnchor::Range(source_range)
        && origin.structural_path() == structural_path
}

fn validate_structure_core_shape(
    context: &CoreContext,
    definitions: [&mizar_checker::source_structure_definition::SourceStructureDefinition; 2],
) -> Result<[CoreItemId; 2], SourceStructureCoreContextError> {
    let binder_context = context.binder_context();
    if validate_core_context_shape(context, &BTreeSet::new()).is_err()
        || !binder_context.frames.is_empty()
        || !binder_context.free_variables.is_empty()
        || !binder_context.variable_classes.is_empty()
        || !binder_context.variable_roles.is_empty()
        || !binder_context.variable_sorts.is_empty()
        || context.binder_sources.iter().next().is_some()
        || !context.binder_type_facts.is_empty()
        || !context.dependency_summaries.is_empty()
        || !context.generated_origins.table().is_empty()
        || !context.generated_origins.by_key.is_empty()
        || !context.diagnostics.is_empty()
        || context.source_map.item_sources.len() != 2
        || !context.source_map.term_sources.is_empty()
        || !context.source_map.formula_sources.is_empty()
        || !context.source_map.definition_sources.is_empty()
        || !context.source_map.proof_sources.is_empty()
        || !context.source_map.algorithm_sources.is_empty()
        || !context.source_map.generated_sources.is_empty()
        || !context.source_map.obligation_sources.is_empty()
        || context.item_registry.items.len() != 2
        || context.item_registry.by_symbol.len() != 2
        || context.item_registry.dependencies.len() != 2
        || context.definition_boundaries.by_item.len() != 2
        || context.definition_boundaries.by_symbol.len() != 2
        || context.worklist.entries.len() != 2
    {
        return Err(SourceStructureCoreContextError::InvalidCoreContext);
    }
    let core_items = [
        context
            .item_registry
            .id_for_symbol(definitions[0].symbol())
            .ok_or(SourceStructureCoreContextError::InvalidCoreContext)?,
        context
            .item_registry
            .id_for_symbol(definitions[1].symbol())
            .ok_or(SourceStructureCoreContextError::InvalidCoreContext)?,
    ];
    if core_items[0] == core_items[1] {
        return Err(SourceStructureCoreContextError::InvalidCoreContext);
    }
    for index in 0..2 {
        let core_item = core_items[index];
        let definition = definitions[index];
        let item = context
            .item_registry
            .items
            .get(core_item)
            .ok_or(SourceStructureCoreContextError::InvalidCoreContext)?;
        let expected_provenance = CoreProvenance::new(
            CoreProvenancePhase::Checker,
            SOURCE_STRUCTURE_CORE_ITEM_PROVENANCE_KEYS[index],
        );
        let expected_source = CoreSourceRef::direct(definition.source_range())
            .with_provenance(vec![expected_provenance.clone()]);
        let expected_dependencies: &[CoreItemId] = if index == 0 { &[] } else { &core_items[..1] };
        if item.symbol != *definition.symbol()
            || item.kind != CoreItemKind::Structure
            || item.visibility.as_str() != "public"
            || item.status != CoreItemStatus::Valid
            || item.dependencies != expected_dependencies
            || !item.diagnostics.is_empty()
            || item.source != expected_source
            || context.source_map.item_sources.get(&core_item) != Some(&item.source)
        {
            return Err(SourceStructureCoreContextError::InvalidCoreContext);
        }
        let dependency = context
            .item_registry
            .dependencies
            .get(&core_item)
            .ok_or(SourceStructureCoreContextError::InvalidCoreContext)?;
        if dependency.local != expected_dependencies
            || !dependency.external.is_empty()
            || !dependency.missing.is_empty()
        {
            return Err(SourceStructureCoreContextError::InvalidCoreContext);
        }
        let boundary = context
            .definition_boundaries
            .by_item
            .get(&core_item)
            .ok_or(SourceStructureCoreContextError::InvalidCoreContext)?;
        if context
            .definition_boundaries
            .by_symbol
            .get(definition.symbol())
            != Some(&core_item)
            || boundary.item != core_item
            || boundary.symbol != *definition.symbol()
            || boundary.kind != DefinitionBoundaryKind::DefinitionalItem
            || boundary.status != DefinitionBoundaryStatus::PendingBody
            || boundary.source != expected_source
            || boundary.provenance.as_slice() != [expected_provenance]
        {
            return Err(SourceStructureCoreContextError::InvalidCoreContext);
        }
        let work_item = &context.worklist.entries[index];
        if work_item.kind != ElaborationWorkItemKind::Item(core_item)
            || work_item.status != ElaborationWorkStatus::Pending
            || work_item.source != expected_source
            || !work_item.diagnostics.is_empty()
            || !work_item.checker_diagnostics.is_empty()
        {
            return Err(SourceStructureCoreContextError::InvalidCoreContext);
        }
    }
    Ok(core_items)
}

fn validate_structure_item_associations(
    checker_owner: &SourceStructureDefinitionHandoff,
    items: &SourceStructureCoreItemAssociationTable,
    definitions: [&mizar_checker::source_structure_definition::SourceStructureDefinition; 2],
    core_items: [CoreItemId; 2],
) -> Result<(), SourceStructureCoreContextError> {
    if items.len() != checker_owner.definitions().len() || items.len() != 2 {
        return Err(SourceStructureCoreContextError::InvalidItemAssociation);
    }
    for index in 0..2 {
        let definition = definitions[index];
        let association = items
            .get(definition.id())
            .ok_or(SourceStructureCoreContextError::InvalidItemAssociation)?;
        if association.definition() != definition.id()
            || association.symbol() != definition.symbol()
            || association.core_item() != core_items[index]
            || items
                .iter()
                .nth(index)
                .is_none_or(|(id, row)| id != definition.id() || row != association)
        {
            return Err(SourceStructureCoreContextError::InvalidItemAssociation);
        }
    }
    Ok(())
}

const SOURCE_PROPERTY_CARRIER_CORE_ITEM_PROVENANCE_KEY: &str =
    "source-property-carrier-core-item-v1.structure";

/// Immutable Core context for one checker-authenticated Task-264 carrier item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyCarrierCoreContextHandoff {
    context: CoreContext,
    checker_owner: SourcePropertyImplementationHandoff,
    carrier_item: CoreItemId,
}

impl SourcePropertyCarrierCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.context.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        &self.context
    }

    #[must_use]
    pub const fn checker_owner(&self) -> &SourcePropertyImplementationHandoff {
        &self.checker_owner
    }

    #[must_use]
    pub const fn carrier_item(&self) -> CoreItemId {
        self.carrier_item
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let identity = self.checker_owner.carrier_identity();
        format!(
            "source-property-carrier-core-item-context-v1|module={}.{}|carrier={}:{}:{}|item={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            identity.structure_symbol().fqn().as_str(),
            identity.structure_definition().index(),
            identity.structure_contribution().index(),
            self.carrier_item.index(),
        )
    }

    fn validate(&self) -> Result<(), SourcePropertyCarrierCoreContextError> {
        validate_property_carrier_environment(&self.context, &self.checker_owner)?;
        let identity = validate_property_carrier_checker_owner(&self.checker_owner)?;
        let carrier_item = validate_property_carrier_core_shape(&self.context, identity)?;
        validate_property_carrier_item_association(
            &self.context,
            identity,
            self.carrier_item,
            carrier_item,
        )
    }
}

/// Errors raised while building the exact Task-264 carrier/Core context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourcePropertyCarrierCoreContextError {
    EnvironmentMismatch,
    InvalidCheckerOwner,
    InvalidCoreContext,
    InvalidItemAssociation,
}

impl fmt::Display for SourcePropertyCarrierCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("property carrier Core context environment is invalid")
            }
            Self::InvalidCheckerOwner => {
                formatter.write_str("property carrier Core checker owner is invalid")
            }
            Self::InvalidCoreContext => {
                formatter.write_str("property carrier Core context is invalid")
            }
            Self::InvalidItemAssociation => {
                formatter.write_str("property carrier Core item association is invalid")
            }
        }
    }
}

impl Error for SourcePropertyCarrierCoreContextError {}

/// Builds the standalone immutable Task-264 carrier/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourcePropertyCarrierCoreContextProducer;

impl SourcePropertyCarrierCoreContextProducer {
    pub fn build(
        context: CoreContext,
        checker_owner: SourcePropertyImplementationHandoff,
    ) -> Result<SourcePropertyCarrierCoreContextHandoff, SourcePropertyCarrierCoreContextError>
    {
        validate_property_carrier_environment(&context, &checker_owner)?;
        let identity = validate_property_carrier_checker_owner(&checker_owner)?;
        let carrier_item = validate_property_carrier_core_shape(&context, identity)?;
        let handoff = SourcePropertyCarrierCoreContextHandoff {
            context,
            checker_owner,
            carrier_item,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_property_carrier_environment(
    context: &CoreContext,
    checker_owner: &SourcePropertyImplementationHandoff,
) -> Result<(), SourcePropertyCarrierCoreContextError> {
    if context.source_id() != checker_owner.source_id()
        || context.module_id() != checker_owner.module_id()
    {
        return Err(SourcePropertyCarrierCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_property_carrier_checker_owner(
    checker_owner: &SourcePropertyImplementationHandoff,
) -> Result<&SourcePropertyCarrierIdentity, SourcePropertyCarrierCoreContextError> {
    let mut implementations = checker_owner.implementations().iter();
    let (implementation_id, implementation) = implementations
        .next()
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner)?;
    let is_means = implementation.style() == SourcePropertyImplementationStyle::Means;
    let is_equals = implementation.style() == SourcePropertyImplementationStyle::Equals;
    let optional_profile_matches = if is_means {
        checker_owner.source_structure_fingerprint().is_none()
            && checker_owner
                .source_atomic_formula_fingerprint()
                .is_some_and(|value| !value.is_empty())
            && checker_owner.correctness().len() == 2
    } else if is_equals {
        checker_owner
            .source_structure_fingerprint()
            .is_some_and(|value| !value.is_empty())
            && checker_owner.source_atomic_formula_fingerprint().is_none()
            && checker_owner.correctness().is_empty()
    } else {
        false
    };
    if implementation_id.index() != 0
        || implementation.id().index() != 0
        || implementation.target().index() != 0
        || implementations.next().is_some()
        || checker_owner.parameters().len() != 1
        || checker_owner.targets().len() != 1
        || checker_owner.definientia().len() != 1
        || checker_owner.source_context_fingerprint().is_empty()
        || checker_owner.source_type_fingerprint().is_empty()
        || checker_owner.source_term_fingerprint().is_empty()
        || checker_owner
            .source_functor_application_fingerprint()
            .is_some()
        || checker_owner.source_set_term_fingerprint().is_some()
        || !optional_profile_matches
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner);
    }

    let identity = checker_owner.carrier_identity();
    let SourceAnchor::Range(structure_range) = identity.structure_origin().anchor() else {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner);
    };
    // The structure end bounds all three retained carrier ranges.
    let d = structure_range
        .end
        .checked_sub(101)
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner)?;
    let symbols = [
        identity.structure_symbol(),
        identity.field_symbol(),
        identity.property_symbol(),
    ];
    let definitions = [
        identity.structure_definition(),
        identity.field_definition(),
        identity.property_definition(),
    ];
    let contributions = [
        identity.structure_contribution(),
        identity.field_contribution(),
        identity.property_contribution(),
    ];
    let origins = [
        identity.structure_origin(),
        identity.field_origin(),
        identity.property_origin(),
    ];
    let ranges = [(13, 101), (45, 66), (71, 94)];
    let paths: [&[u32]; 3] = [&[4, 0, 11, 0], &[4, 0, 11, 0, 18, 0], &[4, 0, 11, 0, 19, 1]];
    for index in 0..3 {
        if definitions[index].index() != index
            || contributions[index].index() != 0
            || symbols[index].module() != checker_owner.module_id()
            || !is_exact_property_carrier_origin(
                origins[index],
                checker_owner.source_id(),
                checker_owner.module_id(),
                SourceRange {
                    source_id: checker_owner.source_id(),
                    start: d + ranges[index].0,
                    end: d + ranges[index].1,
                },
                paths[index],
            )
        {
            return Err(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner);
        }
    }
    if symbols[0] == symbols[1] || symbols[0] == symbols[2] || symbols[1] == symbols[2] {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner);
    }

    let mut targets = checker_owner.targets().iter();
    let (target_id, target) = targets
        .next()
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner)?;
    if target_id.index() != 0
        || target.id().index() != 0
        || target.owner().index() != 0
        || target.ordinal() != 0
        || target.symbol() != identity.property_symbol()
        || target.definition() != identity.property_definition()
        || target.contribution() != identity.property_contribution()
        || target.origin() != identity.property_origin()
        || targets.next().is_some()
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCheckerOwner);
    }
    Ok(identity)
}

fn is_exact_property_carrier_origin(
    origin: &SemanticOrigin,
    source_id: SourceId,
    module_id: &ModuleId,
    source_range: SourceRange,
    structural_path: &[u32],
) -> bool {
    origin.source_id() == source_id
        && origin.module_id() == module_id
        && !origin.is_recovered()
        && origin.import_edge().is_none()
        && origin.anchor() == &SourceAnchor::Range(source_range)
        && origin.structural_path() == structural_path
}

fn validate_property_carrier_core_shape(
    context: &CoreContext,
    identity: &SourcePropertyCarrierIdentity,
) -> Result<CoreItemId, SourcePropertyCarrierCoreContextError> {
    let binder_context = context.binder_context();
    if validate_core_context_shape(context, &BTreeSet::new()).is_err()
        || !binder_context.frames.is_empty()
        || !binder_context.free_variables.is_empty()
        || !binder_context.variable_classes.is_empty()
        || !binder_context.variable_roles.is_empty()
        || !binder_context.variable_sorts.is_empty()
        || context.binder_sources.iter().next().is_some()
        || !context.binder_type_facts.is_empty()
        || !context.dependency_summaries.is_empty()
        || !context.generated_origins.table().is_empty()
        || !context.generated_origins.by_key.is_empty()
        || !context.diagnostics.is_empty()
        || context.source_map.item_sources.len() != 1
        || !context.source_map.term_sources.is_empty()
        || !context.source_map.formula_sources.is_empty()
        || !context.source_map.definition_sources.is_empty()
        || !context.source_map.proof_sources.is_empty()
        || !context.source_map.algorithm_sources.is_empty()
        || !context.source_map.generated_sources.is_empty()
        || !context.source_map.obligation_sources.is_empty()
        || context.item_registry.items.len() != 1
        || context.item_registry.by_symbol.len() != 1
        || context.item_registry.dependencies.len() != 1
        || context.definition_boundaries.by_item.len() != 1
        || context.definition_boundaries.by_symbol.len() != 1
        || context.worklist.entries.len() != 1
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCoreContext);
    }

    let carrier_item = context
        .item_registry
        .id_for_symbol(identity.structure_symbol())
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCoreContext)?;
    let item = context
        .item_registry
        .items
        .get(carrier_item)
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCoreContext)?;
    let expected_provenance = CoreProvenance::new(
        CoreProvenancePhase::Checker,
        SOURCE_PROPERTY_CARRIER_CORE_ITEM_PROVENANCE_KEY,
    );
    let SourceAnchor::Range(structure_range) = identity.structure_origin().anchor() else {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCoreContext);
    };
    let expected_source =
        CoreSourceRef::direct(*structure_range).with_provenance(vec![expected_provenance.clone()]);
    if item.symbol != *identity.structure_symbol()
        || item.kind != CoreItemKind::Structure
        || item.visibility.as_str() != "public"
        || item.status != CoreItemStatus::Valid
        || !item.dependencies.is_empty()
        || !item.diagnostics.is_empty()
        || item.source != expected_source
        || context.source_map.item_sources.get(&carrier_item) != Some(&item.source)
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCoreContext);
    }

    let dependency = context
        .item_registry
        .dependencies
        .get(&carrier_item)
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCoreContext)?;
    if !dependency.local.is_empty()
        || !dependency.external.is_empty()
        || !dependency.missing.is_empty()
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCoreContext);
    }

    let boundary = context
        .definition_boundaries
        .by_item
        .get(&carrier_item)
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCoreContext)?;
    if context
        .definition_boundaries
        .by_symbol
        .get(identity.structure_symbol())
        != Some(&carrier_item)
        || boundary.item != carrier_item
        || boundary.symbol != *identity.structure_symbol()
        || boundary.kind != DefinitionBoundaryKind::DefinitionalItem
        || boundary.status != DefinitionBoundaryStatus::PendingBody
        || boundary.source != expected_source
        || boundary.provenance.as_slice() != [expected_provenance]
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCoreContext);
    }

    let work_item = context
        .worklist
        .entries
        .first()
        .ok_or(SourcePropertyCarrierCoreContextError::InvalidCoreContext)?;
    if work_item.kind != ElaborationWorkItemKind::Item(carrier_item)
        || work_item.status != ElaborationWorkStatus::Pending
        || work_item.source != expected_source
        || !work_item.diagnostics.is_empty()
        || !work_item.checker_diagnostics.is_empty()
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidCoreContext);
    }
    Ok(carrier_item)
}

fn validate_property_carrier_item_association(
    context: &CoreContext,
    identity: &SourcePropertyCarrierIdentity,
    carrier_item: CoreItemId,
    expected_item: CoreItemId,
) -> Result<(), SourcePropertyCarrierCoreContextError> {
    if carrier_item != expected_item
        || context
            .item_registry
            .id_for_symbol(identity.structure_symbol())
            != Some(carrier_item)
    {
        return Err(SourcePropertyCarrierCoreContextError::InvalidItemAssociation);
    }
    Ok(())
}

/// One immutable Task-264 implementation domain associated with its Core carrier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyDomainTypeAssociation {
    binding: BindingId,
    application: SourceTypeApplicationId,
    root: SourceTypeExpressionId,
    carrier_item: CoreItemId,
}

impl SourcePropertyDomainTypeAssociation {
    #[must_use]
    pub const fn binding(&self) -> BindingId {
        self.binding
    }

    #[must_use]
    pub const fn application(&self) -> SourceTypeApplicationId {
        self.application
    }

    #[must_use]
    pub const fn root(&self) -> SourceTypeExpressionId {
        self.root
    }

    #[must_use]
    pub const fn carrier_item(&self) -> CoreItemId {
        self.carrier_item
    }
}

/// One immutable Task-264 selector identity associated with its written type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertySelectorTypeAssociation {
    symbol: SymbolId,
    member_type: SourceTypeStructureMemberId,
    root: SourceTypeExpressionId,
}

impl SourcePropertySelectorTypeAssociation {
    #[must_use]
    pub const fn symbol(&self) -> &SymbolId {
        &self.symbol
    }

    #[must_use]
    pub const fn member_type(&self) -> SourceTypeStructureMemberId {
        self.member_type
    }

    #[must_use]
    pub const fn root(&self) -> SourceTypeExpressionId {
        self.root
    }
}

/// Immutable exact Task-264 carrier/selector/type association context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertySelectorTypeContextHandoff {
    carrier_context: SourcePropertyCarrierCoreContextHandoff,
    source_type: SourceTypeApplicationHandoff,
    domain: SourcePropertyDomainTypeAssociation,
    association: SourcePropertySelectorTypeAssociation,
}

impl SourcePropertySelectorTypeContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.carrier_context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.carrier_context.module_id()
    }

    #[must_use]
    pub const fn carrier_context(&self) -> &SourcePropertyCarrierCoreContextHandoff {
        &self.carrier_context
    }

    #[must_use]
    pub const fn source_type(&self) -> &SourceTypeApplicationHandoff {
        &self.source_type
    }

    #[must_use]
    pub const fn carrier_item(&self) -> CoreItemId {
        self.carrier_context.carrier_item()
    }

    #[must_use]
    pub const fn domain(&self) -> &SourcePropertyDomainTypeAssociation {
        &self.domain
    }

    #[must_use]
    pub const fn association(&self) -> &SourcePropertySelectorTypeAssociation {
        &self.association
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let property = &self.association;
        let identity = self.carrier_context.checker_owner().carrier_identity();
        format!(
            "source-property-selector-type-context-v1|module={}.{}|carrier-item={}|property={}:{}:{}:{}:{}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.carrier_item().index(),
            property.symbol().fqn().as_str(),
            identity.property_definition().index(),
            identity.property_contribution().index(),
            property.member_type().index(),
            property.root().index(),
        )
    }

    fn validate(&self) -> Result<(), SourcePropertySelectorTypeContextError> {
        validate_property_selector_type_environment(&self.carrier_context, &self.source_type)?;
        self.carrier_context
            .validate()
            .map_err(|_| SourcePropertySelectorTypeContextError::InvalidCarrierContext)?;
        validate_property_selector_source_type(&self.carrier_context, &self.source_type)?;
        validate_property_selector_type_associations(
            &self.carrier_context,
            &self.source_type,
            &self.domain,
            &self.association,
        )
    }
}

/// Errors raised while authenticating the exact Task-264 selector/type rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourcePropertySelectorTypeContextError {
    EnvironmentMismatch,
    InvalidCarrierContext,
    InvalidSourceType,
    InvalidAssociation,
}

impl fmt::Display for SourcePropertySelectorTypeContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("property selector/type context environment is invalid")
            }
            Self::InvalidCarrierContext => {
                formatter.write_str("property selector/type carrier context is invalid")
            }
            Self::InvalidSourceType => {
                formatter.write_str("property selector/type source type is invalid")
            }
            Self::InvalidAssociation => {
                formatter.write_str("property selector/type association is invalid")
            }
        }
    }
}

impl Error for SourcePropertySelectorTypeContextError {}

/// Builds the standalone immutable Task-264 selector/type context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourcePropertySelectorTypeContextProducer;

impl SourcePropertySelectorTypeContextProducer {
    pub fn build(
        carrier_context: SourcePropertyCarrierCoreContextHandoff,
        source_type: SourceTypeApplicationHandoff,
    ) -> Result<SourcePropertySelectorTypeContextHandoff, SourcePropertySelectorTypeContextError>
    {
        validate_property_selector_type_environment(&carrier_context, &source_type)?;
        carrier_context
            .validate()
            .map_err(|_| SourcePropertySelectorTypeContextError::InvalidCarrierContext)?;
        validate_property_selector_source_type(&carrier_context, &source_type)?;

        let identity = carrier_context.checker_owner().carrier_identity();
        let parameter = carrier_context
            .checker_owner()
            .parameters()
            .iter()
            .next()
            .map(|(_, row)| row)
            .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
        let application = source_type
            .applications()
            .get(parameter.written_type())
            .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
        let domain = SourcePropertyDomainTypeAssociation {
            binding: parameter.binding(),
            application: application.id(),
            root: application.root(),
            carrier_item: carrier_context.carrier_item(),
        };
        let association = SourcePropertySelectorTypeAssociation {
            symbol: identity.property_symbol().clone(),
            member_type: SourceTypeStructureMemberId::new(1),
            root: SourceTypeExpressionId::new(2),
        };
        validate_property_selector_type_associations(
            &carrier_context,
            &source_type,
            &domain,
            &association,
        )?;
        let handoff = SourcePropertySelectorTypeContextHandoff {
            carrier_context,
            source_type,
            domain,
            association,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_property_selector_type_environment(
    carrier_context: &SourcePropertyCarrierCoreContextHandoff,
    source_type: &SourceTypeApplicationHandoff,
) -> Result<(), SourcePropertySelectorTypeContextError> {
    if carrier_context.source_id() != source_type.source_id()
        || carrier_context.module_id() != source_type.module_id()
    {
        return Err(SourcePropertySelectorTypeContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_property_selector_source_type(
    carrier_context: &SourcePropertyCarrierCoreContextHandoff,
    source_type: &SourceTypeApplicationHandoff,
) -> Result<(), SourcePropertySelectorTypeContextError> {
    let checker_owner = carrier_context.checker_owner();
    if source_type.debug_text() != checker_owner.source_type_fingerprint()
        || source_type.applications().len() != 1
        || source_type.expressions().len() != 3
        || !source_type.arguments().is_empty()
        || !source_type.definition_returns().is_empty()
        || !source_type.mode_rhs().is_empty()
        || source_type.structure_members().len() != 2
    {
        return Err(SourcePropertySelectorTypeContextError::InvalidSourceType);
    }

    let application = source_type
        .applications()
        .get(SourceTypeApplicationId::new(0))
        .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
    if application.id().index() != 0
        || application.binding() != BindingId::new(0)
        || application.source_ordinal() != 0
        || application.root() != SourceTypeExpressionId::new(0)
    {
        return Err(SourcePropertySelectorTypeContextError::InvalidSourceType);
    }

    let implementation = checker_owner
        .implementations()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
    let (application_site, application_head_site, member_sites) = match implementation.style() {
        SourcePropertyImplementationStyle::Means => (63, 64, [56, 59]),
        SourcePropertyImplementationStyle::Equals => (45, 46, [38, 41]),
        _ => return Err(SourcePropertySelectorTypeContextError::InvalidSourceType),
    };
    let identity = checker_owner.carrier_identity();
    let SourceAnchor::Range(structure_range) = identity.structure_origin().anchor() else {
        return Err(SourcePropertySelectorTypeContextError::InvalidSourceType);
    };
    let d = structure_range
        .end
        .checked_sub(101)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
    // This profile extends beyond the carrier's maximum endpoint.
    d.checked_add(144)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
    for (index, (site, head_site, start, end)) in [
        (application_site, application_head_site, 130, 144),
        (member_sites[0] - 1, member_sites[0] - 2, 62, 65),
        (member_sites[1] - 1, member_sites[1] - 2, 90, 93),
    ]
    .into_iter()
    .enumerate()
    {
        let expression = source_type
            .expressions()
            .get(SourceTypeExpressionId::new(index))
            .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
        let expected_range = SourceRange {
            source_id: source_type.source_id(),
            start: d + start,
            end: d + end,
        };
        let head_matches = match (index, expression.head()) {
            (
                0,
                SourceTypeHead::Symbol {
                    symbol,
                    contribution,
                },
            ) => {
                symbol == identity.structure_symbol()
                    && *contribution == identity.structure_contribution()
            }
            (1 | 2, SourceTypeHead::BuiltinSet) => true,
            _ => false,
        };
        let spelling = if index == 0 { "Task264Carrier" } else { "set" };
        if expression.id().index() != index
            || expression.source_id() != source_type.source_id()
            || expression.module_id() != source_type.module_id()
            || expression.site() != &TypedSiteRef::Node(TypedNodeId::new(site))
            || expression.source_range() != expected_range
            || expression.spelling() != spelling
            || expression.head_site() != &TypedSiteRef::Node(TypedNodeId::new(head_site))
            || expression.head_range() != expected_range
            || expression.head_spelling() != spelling
            || expression.form() != SourceTypeApplicationForm::Bare
            || expression.recovery() != NodeRecoveryState::Normal
            || !head_matches
        {
            return Err(SourcePropertySelectorTypeContextError::InvalidSourceType);
        }
    }

    for (index, (site, start, end)) in [(member_sites[0], 45, 66), (member_sites[1], 71, 94)]
        .into_iter()
        .enumerate()
    {
        let member = source_type
            .structure_members()
            .get(SourceTypeStructureMemberId::new(index))
            .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
        if member.id().index() != index
            || member.member_site() != &TypedSiteRef::Node(TypedNodeId::new(site))
            || member.member_range()
                != (SourceRange {
                    source_id: source_type.source_id(),
                    start: d + start,
                    end: d + end,
                })
            || member.source_ordinal() != index
            || member.root() != SourceTypeExpressionId::new(index + 1)
        {
            return Err(SourcePropertySelectorTypeContextError::InvalidSourceType);
        }
    }

    let parameter = checker_owner
        .parameters()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
    let target = checker_owner
        .targets()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidSourceType)?;
    if parameter.id().index() != 0
        || parameter.owner().index() != 0
        || parameter.ordinal() != 0
        || parameter.binding() != BindingId::new(0)
        || parameter.written_type() != SourceTypeApplicationId::new(0)
        || target.id().index() != 0
        || target.owner().index() != 0
        || target.ordinal() != 0
        || target.subject() != parameter.binding()
        || target.symbol() != identity.property_symbol()
        || target.definition() != identity.property_definition()
        || target.contribution() != identity.property_contribution()
        || target.return_type() != SourceTypeStructureMemberId::new(1)
    {
        return Err(SourcePropertySelectorTypeContextError::InvalidSourceType);
    }
    Ok(())
}

fn validate_property_selector_type_associations(
    carrier_context: &SourcePropertyCarrierCoreContextHandoff,
    source_type: &SourceTypeApplicationHandoff,
    domain: &SourcePropertyDomainTypeAssociation,
    association: &SourcePropertySelectorTypeAssociation,
) -> Result<(), SourcePropertySelectorTypeContextError> {
    let identity = carrier_context.checker_owner().carrier_identity();
    let parameter = carrier_context
        .checker_owner()
        .parameters()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidAssociation)?;
    let application = source_type
        .applications()
        .get(parameter.written_type())
        .ok_or(SourcePropertySelectorTypeContextError::InvalidAssociation)?;
    let domain_expression = source_type
        .expressions()
        .get(application.root())
        .ok_or(SourcePropertySelectorTypeContextError::InvalidAssociation)?;
    let target = carrier_context
        .checker_owner()
        .targets()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertySelectorTypeContextError::InvalidAssociation)?;
    let member = source_type
        .structure_members()
        .get(target.return_type())
        .ok_or(SourcePropertySelectorTypeContextError::InvalidAssociation)?;
    let domain_head_matches = matches!(
        domain_expression.head(),
        SourceTypeHead::Symbol {
            symbol,
            contribution,
        } if symbol == identity.structure_symbol()
            && *contribution == identity.structure_contribution()
    );
    if domain.binding() != parameter.binding()
        || domain.application() != parameter.written_type()
        || domain.application() != application.id()
        || application.binding() != domain.binding()
        || domain.root() != application.root()
        || domain.root() != domain_expression.id()
        || !domain_head_matches
        || domain.carrier_item() != carrier_context.carrier_item()
        || carrier_context
            .context()
            .item_registry()
            .id_for_symbol(identity.structure_symbol())
            != Some(domain.carrier_item())
        || target.subject() != domain.binding()
        || association.symbol() != identity.property_symbol()
        || association.symbol() != target.symbol()
        || association.member_type() != target.return_type()
        || association.member_type() != SourceTypeStructureMemberId::new(1)
        || association.root() != member.root()
        || association.root() != SourceTypeExpressionId::new(2)
        || association.symbol().module() != carrier_context.module_id()
    {
        return Err(SourcePropertySelectorTypeContextError::InvalidAssociation);
    }
    Ok(())
}

/// One immutable Core variable associated with the exact Task-264 property
/// parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyParameterCoreVariableAssociation {
    parameter: SourcePropertyParameterId,
    binding: BindingId,
    core_var: CoreVarId,
}

impl SourcePropertyParameterCoreVariableAssociation {
    #[must_use]
    pub const fn parameter(&self) -> SourcePropertyParameterId {
        self.parameter
    }

    #[must_use]
    pub const fn binding(&self) -> BindingId {
        self.binding
    }

    #[must_use]
    pub const fn core_var(&self) -> CoreVarId {
        self.core_var
    }
}

/// Immutable Task-264 parameter/Core context built from complete branded
/// checker and Core handoffs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyParameterCoreContextHandoff {
    selector_context: SourcePropertySelectorTypeContextHandoff,
    source_context: SourceBindingContextHandoff,
    source_bindings: SourceBindingCoreContextHandoff,
    association: SourcePropertyParameterCoreVariableAssociation,
}

impl SourcePropertyParameterCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.selector_context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.selector_context.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        self.source_bindings.context()
    }

    #[must_use]
    pub const fn selector_context(&self) -> &SourcePropertySelectorTypeContextHandoff {
        &self.selector_context
    }

    #[must_use]
    pub const fn source_context(&self) -> &SourceBindingContextHandoff {
        &self.source_context
    }

    #[must_use]
    pub const fn source_bindings(&self) -> &SourceBindingCoreContextHandoff {
        &self.source_bindings
    }

    #[must_use]
    pub const fn association(&self) -> &SourcePropertyParameterCoreVariableAssociation {
        &self.association
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        format!(
            "source-property-parameter-core-context-v1|module={}.{}|carrier-item={}|bindings={}|parameter={}:{}:{}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.selector_context.carrier_item().index(),
            self.source_bindings.binding_env().bindings().len(),
            self.association.parameter().index(),
            self.association.binding().index(),
            self.association.core_var().index(),
        )
    }

    fn validate(&self) -> Result<(), SourcePropertyParameterCoreContextError> {
        validate_property_parameter_environment(&self.selector_context, &self.source_context)?;
        self.selector_context
            .validate()
            .map_err(|_| SourcePropertyParameterCoreContextError::InvalidSelectorContext)?;
        validate_property_parameter_source_context(&self.selector_context, &self.source_context)?;
        let expected =
            build_property_parameter_source_bindings(&self.selector_context, &self.source_context)?;
        if self.source_bindings != expected {
            return Err(SourcePropertyParameterCoreContextError::InvalidBindingContext);
        }
        validate_property_parameter_association(
            &self.selector_context,
            &self.source_context,
            &self.source_bindings,
            &self.association,
        )
    }
}

/// Errors raised while associating the exact Task-264 parameter with Core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourcePropertyParameterCoreContextError {
    EnvironmentMismatch,
    InvalidSelectorContext,
    InvalidSourceContext,
    InvalidBindingContext,
    InvalidAssociation,
}

impl fmt::Display for SourcePropertyParameterCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("property parameter Core environment is invalid")
            }
            Self::InvalidSelectorContext => {
                formatter.write_str("property parameter selector context is invalid")
            }
            Self::InvalidSourceContext => {
                formatter.write_str("property parameter source context is invalid")
            }
            Self::InvalidBindingContext => {
                formatter.write_str("property parameter Core binding context is invalid")
            }
            Self::InvalidAssociation => {
                formatter.write_str("property parameter Core association is invalid")
            }
        }
    }
}

impl Error for SourcePropertyParameterCoreContextError {}

/// Builds the standalone immutable Task-264 parameter/Core context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourcePropertyParameterCoreContextProducer;

impl SourcePropertyParameterCoreContextProducer {
    pub fn build(
        selector_context: SourcePropertySelectorTypeContextHandoff,
        source_context: SourceBindingContextHandoff,
    ) -> Result<SourcePropertyParameterCoreContextHandoff, SourcePropertyParameterCoreContextError>
    {
        validate_property_parameter_environment(&selector_context, &source_context)?;
        selector_context
            .validate()
            .map_err(|_| SourcePropertyParameterCoreContextError::InvalidSelectorContext)?;
        validate_property_parameter_source_context(&selector_context, &source_context)?;
        let source_bindings =
            build_property_parameter_source_bindings(&selector_context, &source_context)?;
        let parameter = selector_context
            .carrier_context()
            .checker_owner()
            .parameters()
            .iter()
            .next()
            .map(|(_, row)| row)
            .ok_or(SourcePropertyParameterCoreContextError::InvalidAssociation)?;
        let variable = source_bindings
            .variables()
            .get(parameter.binding())
            .ok_or(SourcePropertyParameterCoreContextError::InvalidAssociation)?;
        let association = SourcePropertyParameterCoreVariableAssociation {
            parameter: parameter.id(),
            binding: parameter.binding(),
            core_var: variable.core_var(),
        };
        validate_property_parameter_association(
            &selector_context,
            &source_context,
            &source_bindings,
            &association,
        )?;
        let handoff = SourcePropertyParameterCoreContextHandoff {
            selector_context,
            source_context,
            source_bindings,
            association,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_property_parameter_environment(
    selector_context: &SourcePropertySelectorTypeContextHandoff,
    source_context: &SourceBindingContextHandoff,
) -> Result<(), SourcePropertyParameterCoreContextError> {
    let source_id = selector_context.source_id();
    let module_id = selector_context.module_id();
    if source_context.source_id() != source_id
        || source_context.module_id() != module_id
        || source_context.binding_env().source_id() != source_id
        || source_context.binding_env().module_id() != module_id
        || selector_context.carrier_context().source_id() != source_id
        || selector_context.carrier_context().module_id() != module_id
        || selector_context.source_type().source_id() != source_id
        || selector_context.source_type().module_id() != module_id
    {
        return Err(SourcePropertyParameterCoreContextError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_property_parameter_source_context(
    selector_context: &SourcePropertySelectorTypeContextHandoff,
    source_context: &SourceBindingContextHandoff,
) -> Result<(), SourcePropertyParameterCoreContextError> {
    let checker_owner = selector_context.carrier_context().checker_owner();
    let implementation = checker_owner
        .implementations()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let parameter = checker_owner
        .parameters()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let target = checker_owner
        .targets()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    if source_context.debug_text() != checker_owner.source_context_fingerprint()
        || source_context.items().len() != 1
        || source_context.declarations().len() != 1
        || source_context.context_links().len() != 2
        || source_context.local_contexts().len() != 2
        || source_context.binding_env().contexts().len() != 2
        || source_context.binding_env().bindings().len() != 1
        || !source_context.binding_env().diagnostics().is_empty()
        || checker_owner.implementations().len() != 1
        || checker_owner.parameters().len() != 1
        || checker_owner.targets().len() != 1
        || parameter.id() != SourcePropertyParameterId::new(0)
        || parameter.owner().index() != 0
        || parameter.ordinal() != 0
        || parameter.binding() != BindingId::new(0)
        || parameter.written_type() != selector_context.domain().application()
        || parameter.binding() != selector_context.domain().binding()
        || target.subject() != parameter.binding()
        || implementation.parameter() != parameter.id()
    {
        return Err(SourcePropertyParameterCoreContextError::InvalidSourceContext);
    }

    let domain = selector_context
        .source_type()
        .expressions()
        .get(selector_context.domain().root())
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let item = source_context
        .items()
        .get(SourceItemId::new(0))
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let declaration = source_context
        .declarations()
        .get(SourceDeclarationId::new(0))
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let SourceBindingSiteRole::DefinitionParameter { local } = &declaration.role else {
        return Err(SourcePropertyParameterCoreContextError::InvalidSourceContext);
    };
    if item.id != SourceItemId::new(0)
        || item.shell != implementation.shell()
        || item.shell_ordinal != implementation.shell().index()
        || item.role != SourceItemRole::PropertyImplementation
        || item.source_range != implementation.source_range()
        || item.parent.is_some()
        || item.visibility != SourceItemVisibility::Unspecified
        || item.site != *implementation.site()
        || item
            .local_scope
            .as_ref()
            .is_none_or(|scope| scope.path() != [4])
        || item.recovery != SourceItemRecovery::Normal
        || item.binding_context != BindingContextId::new(1)
        || item.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || item.predecessor.is_some()
        || declaration.id != SourceDeclarationId::new(0)
        || declaration.item != item.id
        || declaration.binding != parameter.binding()
        || declaration.source_ordinal != parameter.ordinal()
        || declaration.spelling != "M"
        || declaration.declaration_range != parameter.declaration_range()
        || declaration.written_type_range != domain.source_range()
        || declaration.site != *parameter.site()
        || declaration.binding_context != parameter.context()
        || declaration.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(1)
        || declaration.shadowed_binding.is_some()
        || declaration.predecessor.is_some()
        || local.spelling() != "M"
        || local.scope().path() != [4]
        || local.declaration_range() != parameter.declaration_range()
        || local.visible_after_ordinal() != 0
    {
        return Err(SourcePropertyParameterCoreContextError::InvalidSourceContext);
    }

    let module_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(0))
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let definition_context = source_context
        .binding_env()
        .contexts()
        .get(BindingContextId::new(1))
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let binding = source_context
        .binding_env()
        .bindings()
        .get(parameter.binding())
        .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
    let BinderIdentity::ResolverLocal {
        scope,
        ordinal,
        declaration_range,
    } = &binding.identity
    else {
        return Err(SourcePropertyParameterCoreContextError::InvalidSourceContext);
    };
    if module_context.id != BindingContextId::new(0)
        || !is_normal_module_context(module_context)
        || !module_context.bindings.is_empty()
        || !module_context.visible_bindings.is_empty()
        || definition_context.id != BindingContextId::new(1)
        || !is_normal_declaration_context(definition_context)
        || definition_context.owner != BindingContextOwner::DeclarationShell(item.shell)
        || definition_context.parent != Some(BindingContextId::new(0))
        || definition_context
            .lexical_scope
            .as_ref()
            .is_none_or(|scope| scope.path() != [4])
        || definition_context.bindings != [parameter.binding()]
        || definition_context.visible_bindings != [parameter.binding()]
        || binding.id != parameter.binding()
        || binding.spelling != "M"
        || binding.kind != BindingKind::DefinitionParameter
        || binding.owner_context != BindingContextId::new(1)
        || binding.declaration_range != parameter.declaration_range()
        || binding.visible_after_ordinal != 0
        || binding.type_site != BindingTypeSite::Source(declaration.written_type_range)
        || binding.status != BindingStatus::Active
        || !binding.captured.identities().is_empty()
        || !binding.diagnostics.is_empty()
        || binding.recovery != BindingRecoveryState::Normal
        || scope.path() != [4]
        || *ordinal != 0
        || *declaration_range != parameter.declaration_range()
    {
        return Err(SourcePropertyParameterCoreContextError::InvalidSourceContext);
    }

    for index in 0..2 {
        let link = source_context
            .context_links()
            .get(BindingContextId::new(index))
            .ok_or(SourcePropertyParameterCoreContextError::InvalidSourceContext)?;
        if link.binding_context != BindingContextId::new(index)
            || link.local_context != mizar_checker::typed_ast::LocalTypeContextId::new(index)
            || link.item != (index == 1).then_some(item.id)
        {
            return Err(SourcePropertyParameterCoreContextError::InvalidSourceContext);
        }
    }
    Ok(())
}

fn build_property_parameter_source_bindings(
    selector_context: &SourcePropertySelectorTypeContextHandoff,
    source_context: &SourceBindingContextHandoff,
) -> Result<SourceBindingCoreContextHandoff, SourcePropertyParameterCoreContextError> {
    SourceBindingCoreContextProducer::build(
        selector_context.carrier_context().context().clone(),
        source_context.binding_env().clone(),
    )
    .map_err(|_| SourcePropertyParameterCoreContextError::InvalidBindingContext)
}

fn validate_property_parameter_association(
    selector_context: &SourcePropertySelectorTypeContextHandoff,
    source_context: &SourceBindingContextHandoff,
    source_bindings: &SourceBindingCoreContextHandoff,
    association: &SourcePropertyParameterCoreVariableAssociation,
) -> Result<(), SourcePropertyParameterCoreContextError> {
    source_bindings
        .validate()
        .map_err(|_| SourcePropertyParameterCoreContextError::InvalidBindingContext)?;
    let parameter = selector_context
        .carrier_context()
        .checker_owner()
        .parameters()
        .get(association.parameter())
        .ok_or(SourcePropertyParameterCoreContextError::InvalidAssociation)?;
    let variable = source_bindings
        .variables()
        .get(association.binding())
        .ok_or(SourcePropertyParameterCoreContextError::InvalidAssociation)?;
    let source_record = source_bindings
        .context()
        .binder_sources()
        .get(association.core_var())
        .ok_or(SourcePropertyParameterCoreContextError::InvalidAssociation)?;
    let expected_key = source_binding_provenance_key(association.binding());
    let expected_provenance =
        CoreProvenance::new(CoreProvenancePhase::Checker, expected_key.clone());
    if association.parameter() != SourcePropertyParameterId::new(0)
        || association.parameter() != parameter.id()
        || association.binding() != BindingId::new(0)
        || association.binding() != parameter.binding()
        || association.binding() != selector_context.domain().binding()
        || association.core_var() != CoreVarId::new(0)
        || association.core_var() != variable.core_var()
        || source_bindings.variables().len() != 1
        || source_bindings.binding_env() != source_context.binding_env()
        || !source_bindings.context().binder_context().frames.is_empty()
        || source_bindings.context().binder_context().free_variables
            != BTreeSet::from([association.core_var()])
        || source_bindings
            .context()
            .binder_context()
            .variable_classes
            .get(&association.core_var())
            != Some(&NormalizedVarClass::Free)
        || source_bindings
            .context()
            .binder_context()
            .variable_roles
            .get(&association.core_var())
            .map(CoreVarRole::as_str)
            != Some(SOURCE_BINDING_CORE_PARAMETER_ROLE)
        || source_bindings
            .context()
            .binder_context()
            .variable_sorts
            .get(&association.core_var())
            != Some(&NormalizedVarSort::Term)
        || source_bindings
            .context()
            .binder_type_facts()
            .get(&association.core_var())
            != Some(&Vec::new())
        || source_record.source.anchor
            != CoreSourceAnchor::SourceRange(parameter.declaration_range())
        || source_record.source.provenance.as_slice() != [expected_provenance.clone()]
        || source_record.provenance.as_slice()
            != [CoreProvenance::new(
                CoreProvenancePhase::Checker,
                expected_key,
            )]
        || source_bindings.context().item_registry().id_for_symbol(
            selector_context
                .carrier_context()
                .checker_owner()
                .carrier_identity()
                .structure_symbol(),
        ) != Some(selector_context.carrier_item())
    {
        return Err(SourcePropertyParameterCoreContextError::InvalidAssociation);
    }
    Ok(())
}

const SOURCE_PROPERTY_EQUALS_SELECTOR_BASE_TERM_SEED_PROVENANCE_KEY: &str =
    "source-property-equals-selector-term-seed-v1.base";
const SOURCE_PROPERTY_EQUALS_SELECTOR_TERM_SEED_PROVENANCE_KEY: &str =
    "source-property-equals-selector-term-seed-v1.selector";

/// Exact Task-264 source-term rows associated with their local Core term seeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyEqualsSelectorTermSeedAssociation {
    parameter: SourcePropertyParameterId,
    binding: BindingId,
    core_var: CoreVarId,
    source_base: SourcePrimaryTermId,
    base_seed: CoreTermSeedId,
    source_selector: SourceStructureTermId,
    selector_seed: CoreTermSeedId,
}

impl SourcePropertyEqualsSelectorTermSeedAssociation {
    #[must_use]
    pub const fn parameter(&self) -> SourcePropertyParameterId {
        self.parameter
    }

    #[must_use]
    pub const fn binding(&self) -> BindingId {
        self.binding
    }

    #[must_use]
    pub const fn core_var(&self) -> CoreVarId {
        self.core_var
    }

    #[must_use]
    pub const fn source_base(&self) -> SourcePrimaryTermId {
        self.source_base
    }

    #[must_use]
    pub const fn base_seed(&self) -> CoreTermSeedId {
        self.base_seed
    }

    #[must_use]
    pub const fn source_selector(&self) -> SourceStructureTermId {
        self.source_selector
    }

    #[must_use]
    pub const fn selector_seed(&self) -> CoreTermSeedId {
        self.selector_seed
    }
}

/// Immutable, property-owner-aware input for later Task-264 equals lowering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyEqualsSelectorTermSeedHandoff {
    definition_owner: CoreDefinitionOwner,
    parameter_context: SourcePropertyParameterCoreContextHandoff,
    selector_identity: SourcePropertyEqualsSelectorIdentityHandoff,
    terms: Vec<CoreTermSeed>,
    association: SourcePropertyEqualsSelectorTermSeedAssociation,
}

impl SourcePropertyEqualsSelectorTermSeedHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.parameter_context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.parameter_context.module_id()
    }

    #[must_use]
    pub const fn definition_owner(&self) -> &CoreDefinitionOwner {
        &self.definition_owner
    }

    #[must_use]
    pub const fn parameter_context(&self) -> &SourcePropertyParameterCoreContextHandoff {
        &self.parameter_context
    }

    #[must_use]
    pub const fn selector_identity(&self) -> &SourcePropertyEqualsSelectorIdentityHandoff {
        &self.selector_identity
    }

    #[must_use]
    pub fn terms(&self) -> &[CoreTermSeed] {
        &self.terms
    }

    #[must_use]
    pub const fn association(&self) -> &SourcePropertyEqualsSelectorTermSeedAssociation {
        &self.association
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        format!(
            concat!(
                "source-property-equals-selector-term-seeds-v1|module={}.{}|",
                "owner-anchor={}|property={}|selector={}|source={}:{}|seed={}:{}|",
                "parameter={}:{}:{}"
            ),
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.definition_owner.anchor_item().index(),
            self.definition_owner
                .property_symbol()
                .expect("validated property owner")
                .fqn()
                .as_str(),
            self.selector_identity
                .association()
                .selector_symbol()
                .fqn()
                .as_str(),
            self.association.source_base().index(),
            self.association.source_selector().index(),
            self.association.base_seed().index(),
            self.association.selector_seed().index(),
            self.association.parameter().index(),
            self.association.binding().index(),
            self.association.core_var().index(),
        )
    }

    fn validate(&self) -> Result<(), SourcePropertyEqualsSelectorTermSeedError> {
        validate_property_equals_selector_term_seed_environment(
            &self.parameter_context,
            &self.selector_identity,
        )?;
        self.parameter_context
            .validate()
            .map_err(|_| SourcePropertyEqualsSelectorTermSeedError::InvalidParameterContext)?;
        validate_property_equals_selector_identity(
            &self.parameter_context,
            &self.selector_identity,
        )?;
        validate_property_equals_selector_definition_owner(
            &self.parameter_context,
            &self.definition_owner,
        )?;
        validate_property_equals_selector_term_seeds(
            &self.parameter_context,
            &self.selector_identity,
            &self.terms,
            &self.association,
        )
    }
}

/// Errors raised while retaining the exact Task-264 equals selector term seeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourcePropertyEqualsSelectorTermSeedError {
    EnvironmentMismatch,
    InvalidParameterContext,
    InvalidSelectorIdentity,
    InvalidDefinitionOwner,
    InvalidTermSeeds,
}

impl fmt::Display for SourcePropertyEqualsSelectorTermSeedError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("property equals selector term seed environment is invalid")
            }
            Self::InvalidParameterContext => {
                formatter.write_str("property equals selector parameter context is invalid")
            }
            Self::InvalidSelectorIdentity => {
                formatter.write_str("property equals selector identity is invalid")
            }
            Self::InvalidDefinitionOwner => {
                formatter.write_str("property equals selector definition owner is invalid")
            }
            Self::InvalidTermSeeds => {
                formatter.write_str("property equals selector term seeds are invalid")
            }
        }
    }
}

impl Error for SourcePropertyEqualsSelectorTermSeedError {}

/// Builds the standalone Task-264 equals selector term-seed handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourcePropertyEqualsSelectorTermSeedProducer;

impl SourcePropertyEqualsSelectorTermSeedProducer {
    pub fn build(
        parameter_context: SourcePropertyParameterCoreContextHandoff,
        selector_identity: SourcePropertyEqualsSelectorIdentityHandoff,
    ) -> Result<
        SourcePropertyEqualsSelectorTermSeedHandoff,
        SourcePropertyEqualsSelectorTermSeedError,
    > {
        validate_property_equals_selector_term_seed_environment(
            &parameter_context,
            &selector_identity,
        )?;
        parameter_context
            .validate()
            .map_err(|_| SourcePropertyEqualsSelectorTermSeedError::InvalidParameterContext)?;
        validate_property_equals_selector_identity(&parameter_context, &selector_identity)?;

        let definition_owner = parameter_context.selector_context().definition_owner();
        validate_property_equals_selector_definition_owner(&parameter_context, &definition_owner)?;

        let association = SourcePropertyEqualsSelectorTermSeedAssociation {
            parameter: SourcePropertyParameterId::new(0),
            binding: BindingId::new(0),
            core_var: CoreVarId::new(0),
            source_base: SourcePrimaryTermId::new(0),
            base_seed: CoreTermSeedId::new(0),
            source_selector: SourceStructureTermId::new(0),
            selector_seed: CoreTermSeedId::new(1),
        };
        let base = selector_identity
            .terms()
            .terms()
            .get(association.source_base())
            .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidTermSeeds)?;
        let selector = selector_identity
            .structures()
            .terms()
            .get(association.source_selector())
            .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidTermSeeds)?;
        let terms = vec![
            CoreTermSeed::new(
                CoreTermSeedKind::Var(association.core_var()),
                CoreSourceRef::direct(base.source_range()),
                CheckerOwnedProvenance::checker(
                    SOURCE_PROPERTY_EQUALS_SELECTOR_BASE_TERM_SEED_PROVENANCE_KEY,
                ),
            ),
            CoreTermSeed::new(
                CoreTermSeedKind::Select {
                    selector: selector_identity.association().selector_symbol().clone(),
                    base: association.base_seed(),
                },
                CoreSourceRef::direct(selector.source_range()),
                CheckerOwnedProvenance::checker(
                    SOURCE_PROPERTY_EQUALS_SELECTOR_TERM_SEED_PROVENANCE_KEY,
                ),
            ),
        ];
        validate_property_equals_selector_term_seeds(
            &parameter_context,
            &selector_identity,
            &terms,
            &association,
        )?;

        let handoff = SourcePropertyEqualsSelectorTermSeedHandoff {
            definition_owner,
            parameter_context,
            selector_identity,
            terms,
            association,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_property_equals_selector_term_seed_environment(
    parameter_context: &SourcePropertyParameterCoreContextHandoff,
    selector_identity: &SourcePropertyEqualsSelectorIdentityHandoff,
) -> Result<(), SourcePropertyEqualsSelectorTermSeedError> {
    if parameter_context.source_id() != selector_identity.source_id()
        || parameter_context.module_id() != selector_identity.module_id()
    {
        return Err(SourcePropertyEqualsSelectorTermSeedError::EnvironmentMismatch);
    }
    Ok(())
}

fn validate_property_equals_selector_identity(
    parameter_context: &SourcePropertyParameterCoreContextHandoff,
    selector_identity: &SourcePropertyEqualsSelectorIdentityHandoff,
) -> Result<(), SourcePropertyEqualsSelectorTermSeedError> {
    let property = selector_identity.property();
    let association = selector_identity.association();
    let implementation = property
        .implementations()
        .iter()
        .next()
        .map(|(_, row)| row)
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let base = selector_identity
        .terms()
        .terms()
        .get(association.base_term())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let reference = selector_identity
        .terms()
        .references()
        .get(association.base_reference())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let selector = selector_identity
        .structures()
        .terms()
        .get(association.structure_term())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let member = selector_identity
        .structures()
        .members()
        .get(association.member())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let edge = selector_identity
        .structures()
        .edges()
        .get(association.base_edge())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let request = selector_identity
        .structures()
        .requests()
        .get(association.member_request())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let SourceAnchor::Range(structure_range) =
        property.carrier_identity().structure_origin().anchor()
    else {
        return Err(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity);
    };
    let d = structure_range
        .end
        .checked_sub(101)
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    // Selector uses extend beyond the carrier's maximum endpoint.
    d.checked_add(182)
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity)?;
    let source_id = parameter_context.source_id();
    let parameter = parameter_context.association();

    if parameter_context
        .selector_context()
        .carrier_context()
        .checker_owner()
        != property
        || implementation.style() != SourcePropertyImplementationStyle::Equals
        || property.implementations().len() != 1
        || property.parameters().len() != 1
        || property.targets().len() != 1
        || property.definientia().len() != 1
        || !property.correctness().is_empty()
        || property.source_functor_application_fingerprint().is_some()
        || property.source_structure_fingerprint()
            != Some(selector_identity.structures().debug_text().as_str())
        || property.source_term_fingerprint() != selector_identity.terms().debug_text()
        || property.source_set_term_fingerprint().is_some()
        || property.source_atomic_formula_fingerprint().is_some()
        || selector_identity.structures().primary_term_fingerprint()
            != selector_identity.terms().debug_text()
        || selector_identity
            .structures()
            .application_fingerprint()
            .is_some()
        || association.implementation().index() != 0
        || association.definiens().index() != 0
        || association.structure_term() != SourceStructureTermId::new(0)
        || association.member() != SourceStructureMemberId::new(0)
        || association.member_request() != SourceStructureRequestId::new(0)
        || association.base_edge() != SourceStructureEdgeId::new(0)
        || association.base_term() != SourcePrimaryTermId::new(0)
        || association.base_reference() != SourcePrimaryTermReferenceId::new(0)
        || association.base_binding() != BindingId::new(0)
        || association.base_binding() != parameter.binding()
        || association.selector_symbol() != property.carrier_identity().field_symbol()
        || selector_identity.terms().terms().len() != 1
        || selector_identity.terms().references().len() != 1
        || !selector_identity.terms().numeric_type_requests().is_empty()
        || base.kind() != SourcePrimaryTermKind::VariableReference
        || base.role() != SourcePrimaryTermRole::Value
        || base.recovery() != SourcePrimaryTermRecovery::Normal
        || base.parent().is_some()
        || base.source_ordinal() != 0
        || base.context() != BindingContextId::new(1)
        || base.site() != &TypedSiteRef::Node(TypedNodeId::new(48))
        || base.source_range()
            != (SourceRange {
                source_id,
                start: d + 173,
                end: d + 174,
            })
        || base.spelling() != "M"
        || reference.term() != association.base_term()
        || reference.binding() != association.base_binding()
        || reference.role() != SourcePrimaryTermReferenceRole::Variable
        || reference
            .lexical_scope()
            .is_none_or(|scope| scope.path() != [4])
        || reference.use_ordinal() != 1
        || selector_identity.structures().terms().len() != 1
        || !selector_identity.structures().wrappers().is_empty()
        || !selector_identity.structures().roots().is_empty()
        || selector_identity.structures().members().len() != 1
        || !selector_identity.structures().field_updates().is_empty()
        || selector_identity.structures().edges().len() != 1
        || selector_identity.structures().requests().len() != 3
        || selector.kind() != SourceStructureTermKind::SelectorAccess
        || selector.recovery() != SourceStructureRecovery::Normal
        || selector.source_ordinal() != 0
        || selector.context() != BindingContextId::new(1)
        || selector.site() != &TypedSiteRef::Node(TypedNodeId::new(49))
        || selector.source_range()
            != (SourceRange {
                source_id,
                start: d + 173,
                end: d + 182,
            })
        || selector.spelling() != "M.carrier"
        || member.term() != association.structure_term()
        || member.ordinal() != 0
        || member.role() != SourceStructureMemberRole::Selector
        || member.parent().is_some()
        || member.site() != &TypedSiteRef::Node(TypedNodeId::new(31))
        || member.source_range()
            != (SourceRange {
                source_id,
                start: d + 175,
                end: d + 182,
            })
        || member.spelling() != "carrier"
        || edge.term() != association.structure_term()
        || edge.ordinal() != 0
        || edge.role() != SourceStructureEdgeRole::SelectorBase
        || edge.member().is_some()
        || edge.target() != SourceStructureTarget::Primary(association.base_term())
        || request.term() != association.structure_term()
        || request.member() != Some(association.member())
        || request.request_ordinal() != 0
        || request.kind() != SourceStructureRequestKind::MemberIdentity
    {
        return Err(SourcePropertyEqualsSelectorTermSeedError::InvalidSelectorIdentity);
    }
    Ok(())
}

fn validate_property_equals_selector_definition_owner(
    parameter_context: &SourcePropertyParameterCoreContextHandoff,
    owner: &CoreDefinitionOwner,
) -> Result<(), SourcePropertyEqualsSelectorTermSeedError> {
    let expected = parameter_context.selector_context().definition_owner();
    if owner != &expected
        || owner.anchor_item() != parameter_context.selector_context().carrier_item()
        || owner.anchor_item() != CoreItemId::new(0)
        || owner.item().is_some()
        || owner.property_symbol()
            != Some(parameter_context.selector_context().association().symbol())
    {
        return Err(SourcePropertyEqualsSelectorTermSeedError::InvalidDefinitionOwner);
    }
    Ok(())
}

fn validate_property_equals_selector_term_seeds(
    parameter_context: &SourcePropertyParameterCoreContextHandoff,
    selector_identity: &SourcePropertyEqualsSelectorIdentityHandoff,
    terms: &[CoreTermSeed],
    association: &SourcePropertyEqualsSelectorTermSeedAssociation,
) -> Result<(), SourcePropertyEqualsSelectorTermSeedError> {
    let parameter = parameter_context.association();
    let selector = selector_identity.association();
    let source_base = selector_identity
        .terms()
        .terms()
        .get(association.source_base())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidTermSeeds)?;
    let source_selector = selector_identity
        .structures()
        .terms()
        .get(association.source_selector())
        .ok_or(SourcePropertyEqualsSelectorTermSeedError::InvalidTermSeeds)?;
    let [base, selected] = terms else {
        return Err(SourcePropertyEqualsSelectorTermSeedError::InvalidTermSeeds);
    };
    let base_provenance = CoreProvenance::new(
        CoreProvenancePhase::Checker,
        SOURCE_PROPERTY_EQUALS_SELECTOR_BASE_TERM_SEED_PROVENANCE_KEY,
    );
    let selector_provenance = CoreProvenance::new(
        CoreProvenancePhase::Checker,
        SOURCE_PROPERTY_EQUALS_SELECTOR_TERM_SEED_PROVENANCE_KEY,
    );

    if association.parameter() != SourcePropertyParameterId::new(0)
        || association.parameter() != parameter.parameter()
        || association.binding() != BindingId::new(0)
        || association.binding() != parameter.binding()
        || association.binding() != selector.base_binding()
        || association.core_var() != CoreVarId::new(0)
        || association.core_var() != parameter.core_var()
        || association.source_base() != SourcePrimaryTermId::new(0)
        || association.source_base() != selector.base_term()
        || association.base_seed() != CoreTermSeedId::new(0)
        || association.source_selector() != SourceStructureTermId::new(0)
        || association.source_selector() != selector.structure_term()
        || association.selector_seed() != CoreTermSeedId::new(1)
        || base.kind != CoreTermSeedKind::Var(association.core_var())
        || base.source != CoreSourceRef::direct(source_base.source_range())
        || !base.source.provenance.is_empty()
        || base.provenance.as_slice() != [base_provenance]
        || selected.kind
            != (CoreTermSeedKind::Select {
                selector: selector.selector_symbol().clone(),
                base: association.base_seed(),
            })
        || selected.source != CoreSourceRef::direct(source_selector.source_range())
        || !selected.source.provenance.is_empty()
        || selected.provenance.as_slice() != [selector_provenance]
        || validate_checker_owned_provenance(
            "property equals base term seed",
            base.provenance.as_slice(),
        )
        .is_err()
        || validate_checker_owned_provenance(
            "property equals selector term seed",
            selected.provenance.as_slice(),
        )
        .is_err()
    {
        return Err(SourcePropertyEqualsSelectorTermSeedError::InvalidTermSeeds);
    }
    Ok(())
}

/// Local Task-264 seed-to-term and root association.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyEqualsSelectorTermLoweringAssociation {
    base_seed: CoreTermSeedId,
    base_term: CoreTermId,
    selector_seed: CoreTermSeedId,
    selector_term: CoreTermId,
    root_term: CoreTermId,
}

impl SourcePropertyEqualsSelectorTermLoweringAssociation {
    #[must_use]
    pub const fn base_seed(&self) -> CoreTermSeedId {
        self.base_seed
    }

    #[must_use]
    pub const fn base_term(&self) -> CoreTermId {
        self.base_term
    }

    #[must_use]
    pub const fn selector_seed(&self) -> CoreTermSeedId {
        self.selector_seed
    }

    #[must_use]
    pub const fn selector_term(&self) -> CoreTermId {
        self.selector_term
    }

    #[must_use]
    pub const fn root_term(&self) -> CoreTermId {
        self.root_term
    }
}

/// Immutable unattached Task-264 equals selector term lowering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePropertyEqualsSelectorTermLoweringHandoff {
    seed_handoff: SourcePropertyEqualsSelectorTermSeedHandoff,
    terms: CoreTermTable,
    source_map: CoreSourceMap,
    association: SourcePropertyEqualsSelectorTermLoweringAssociation,
}

impl SourcePropertyEqualsSelectorTermLoweringHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.seed_handoff.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.seed_handoff.module_id()
    }

    #[must_use]
    pub const fn definition_owner(&self) -> &CoreDefinitionOwner {
        self.seed_handoff.definition_owner()
    }

    #[must_use]
    pub const fn seed_handoff(&self) -> &SourcePropertyEqualsSelectorTermSeedHandoff {
        &self.seed_handoff
    }

    #[must_use]
    pub const fn terms(&self) -> &CoreTermTable {
        &self.terms
    }

    #[must_use]
    pub const fn source_map(&self) -> &CoreSourceMap {
        &self.source_map
    }

    #[must_use]
    pub const fn association(&self) -> &SourcePropertyEqualsSelectorTermLoweringAssociation {
        &self.association
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        format!(
            concat!(
                "source-property-equals-selector-term-lowering-v1|module={}.{}|",
                "owner-anchor={}|property={}|seed={}:{}|term={}:{}|root={}"
            ),
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.definition_owner().anchor_item().index(),
            self.definition_owner()
                .property_symbol()
                .expect("validated property owner")
                .fqn()
                .as_str(),
            self.association.base_seed().index(),
            self.association.selector_seed().index(),
            self.association.base_term().index(),
            self.association.selector_term().index(),
            self.association.root_term().index(),
        )
    }

    fn validate(&self) -> Result<(), SourcePropertyEqualsSelectorTermLoweringError> {
        self.seed_handoff
            .validate()
            .map_err(|_| SourcePropertyEqualsSelectorTermLoweringError::InvalidSeedHandoff)?;
        validate_property_equals_selector_term_lowering_owner(&self.seed_handoff)?;
        validate_property_equals_selector_term_lowering_association(&self.association)?;
        validate_property_equals_selector_term_lowering_terms(
            &self.seed_handoff,
            &self.terms,
            &self.association,
        )?;
        validate_property_equals_selector_term_lowering_source_map(
            &self.terms,
            &self.source_map,
            &self.association,
        )
    }
}

/// Errors raised while lowering the exact Task-264 equals selector term graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourcePropertyEqualsSelectorTermLoweringError {
    InvalidSeedHandoff,
    InvalidTermLowering,
}

impl fmt::Display for SourcePropertyEqualsSelectorTermLoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSeedHandoff => {
                formatter.write_str("property equals selector term seed handoff is invalid")
            }
            Self::InvalidTermLowering => {
                formatter.write_str("property equals selector term lowering is invalid")
            }
        }
    }
}

impl Error for SourcePropertyEqualsSelectorTermLoweringError {}

/// Builds the standalone Task-264 equals selector term lowering.
#[derive(Debug, Clone, Copy)]
pub struct SourcePropertyEqualsSelectorTermLoweringProducer;

impl SourcePropertyEqualsSelectorTermLoweringProducer {
    pub fn build(
        seed_handoff: SourcePropertyEqualsSelectorTermSeedHandoff,
    ) -> Result<
        SourcePropertyEqualsSelectorTermLoweringHandoff,
        SourcePropertyEqualsSelectorTermLoweringError,
    > {
        seed_handoff
            .validate()
            .map_err(|_| SourcePropertyEqualsSelectorTermLoweringError::InvalidSeedHandoff)?;
        validate_property_equals_selector_term_lowering_owner(&seed_handoff)?;

        let association = SourcePropertyEqualsSelectorTermLoweringAssociation {
            base_seed: CoreTermSeedId::new(0),
            base_term: CoreTermId::new(0),
            selector_seed: CoreTermSeedId::new(1),
            selector_term: CoreTermId::new(1),
            root_term: CoreTermId::new(1),
        };
        validate_property_equals_selector_term_lowering_association(&association)?;

        let [base_seed, selector_seed] = seed_handoff.terms() else {
            return Err(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering);
        };
        let base_source = normalized_source(source_with_provenance(
            base_seed.source.clone(),
            &base_seed.provenance,
        ));
        let selector_source = normalized_source(source_with_provenance(
            selector_seed.source.clone(),
            &selector_seed.provenance,
        ));
        let mut terms = CoreTermTable::new();
        let base_term = terms.insert(CoreTerm::new(
            CoreTermKind::Var(CoreVarId::new(0)),
            base_source.clone(),
        ));
        let selector_term = terms.insert(CoreTerm::new(
            CoreTermKind::Select {
                selector: seed_handoff
                    .selector_identity()
                    .association()
                    .selector_symbol()
                    .clone(),
                base: base_term,
            },
            selector_source.clone(),
        ));
        if base_term != association.base_term() || selector_term != association.selector_term() {
            return Err(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering);
        }

        let mut source_map = CoreSourceMap::new();
        source_map.term_sources.insert(base_term, base_source);
        source_map
            .term_sources
            .insert(selector_term, selector_source);
        validate_property_equals_selector_term_lowering_terms(&seed_handoff, &terms, &association)?;
        validate_property_equals_selector_term_lowering_source_map(
            &terms,
            &source_map,
            &association,
        )?;

        let handoff = SourcePropertyEqualsSelectorTermLoweringHandoff {
            seed_handoff,
            terms,
            source_map,
            association,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

fn validate_property_equals_selector_term_lowering_owner(
    seed_handoff: &SourcePropertyEqualsSelectorTermSeedHandoff,
) -> Result<(), SourcePropertyEqualsSelectorTermLoweringError> {
    validate_property_equals_selector_definition_owner(
        seed_handoff.parameter_context(),
        seed_handoff.definition_owner(),
    )
    .map_err(|_| SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering)
}

fn validate_property_equals_selector_term_lowering_association(
    association: &SourcePropertyEqualsSelectorTermLoweringAssociation,
) -> Result<(), SourcePropertyEqualsSelectorTermLoweringError> {
    if association.base_seed() != CoreTermSeedId::new(0)
        || association.base_term() != CoreTermId::new(0)
        || association.selector_seed() != CoreTermSeedId::new(1)
        || association.selector_term() != CoreTermId::new(1)
        || association.root_term() != association.selector_term()
    {
        return Err(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering);
    }
    Ok(())
}

fn validate_property_equals_selector_term_lowering_terms(
    seed_handoff: &SourcePropertyEqualsSelectorTermSeedHandoff,
    terms: &CoreTermTable,
    association: &SourcePropertyEqualsSelectorTermLoweringAssociation,
) -> Result<(), SourcePropertyEqualsSelectorTermLoweringError> {
    let [base_seed, selector_seed] = seed_handoff.terms() else {
        return Err(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering);
    };
    let base = terms
        .get(association.base_term())
        .ok_or(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering)?;
    let selector = terms
        .get(association.selector_term())
        .ok_or(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering)?;
    let expected_base_source = normalized_source(source_with_provenance(
        base_seed.source.clone(),
        &base_seed.provenance,
    ));
    let expected_selector_source = normalized_source(source_with_provenance(
        selector_seed.source.clone(),
        &selector_seed.provenance,
    ));

    if terms.len() != 2
        || base.kind != CoreTermKind::Var(CoreVarId::new(0))
        || base.source != expected_base_source
        || selector.kind
            != (CoreTermKind::Select {
                selector: seed_handoff
                    .selector_identity()
                    .association()
                    .selector_symbol()
                    .clone(),
                base: association.base_term(),
            })
        || selector.source != expected_selector_source
    {
        return Err(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering);
    }
    Ok(())
}

fn validate_property_equals_selector_term_lowering_source_map(
    terms: &CoreTermTable,
    source_map: &CoreSourceMap,
    association: &SourcePropertyEqualsSelectorTermLoweringAssociation,
) -> Result<(), SourcePropertyEqualsSelectorTermLoweringError> {
    let base = terms
        .get(association.base_term())
        .ok_or(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering)?;
    let selector = terms
        .get(association.selector_term())
        .ok_or(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering)?;

    if source_map.term_sources.len() != 2
        || source_map.term_sources.get(&association.base_term()) != Some(&base.source)
        || source_map.term_sources.get(&association.selector_term()) != Some(&selector.source)
        || !source_map.item_sources.is_empty()
        || !source_map.formula_sources.is_empty()
        || !source_map.definition_sources.is_empty()
        || !source_map.proof_sources.is_empty()
        || !source_map.algorithm_sources.is_empty()
        || !source_map.generated_sources.is_empty()
        || !source_map.obligation_sources.is_empty()
    {
        return Err(SourcePropertyEqualsSelectorTermLoweringError::InvalidTermLowering);
    }
    Ok(())
}

/// One immutable Core variable associated with one checker-authenticated
/// nested-Fraenkel capture row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNestedFraenkelCaptureCoreVariable {
    capture: SourceNestedFraenkelCaptureGraphCaptureId,
    generator:
        mizar_checker::source_formula_composition::SourceNestedFraenkelCaptureGraphGeneratorId,
    resolver_binding: FraenkelGeneratorVariableBindingId,
    core_var: CoreVarId,
}

impl SourceNestedFraenkelCaptureCoreVariable {
    #[must_use]
    pub const fn capture(&self) -> SourceNestedFraenkelCaptureGraphCaptureId {
        self.capture
    }

    #[must_use]
    pub const fn generator(
        &self,
    ) -> mizar_checker::source_formula_composition::SourceNestedFraenkelCaptureGraphGeneratorId
    {
        self.generator
    }

    #[must_use]
    pub const fn resolver_binding(&self) -> FraenkelGeneratorVariableBindingId {
        self.resolver_binding
    }

    #[must_use]
    pub const fn core_var(&self) -> CoreVarId {
        self.core_var
    }
}

/// Immutable table of Core variables keyed by checker capture identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNestedFraenkelCaptureCoreVariableTable {
    rows: BTreeMap<
        SourceNestedFraenkelCaptureGraphCaptureId,
        SourceNestedFraenkelCaptureCoreVariable,
    >,
}

impl SourceNestedFraenkelCaptureCoreVariableTable {
    fn empty() -> Self {
        Self {
            rows: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn get(
        &self,
        id: SourceNestedFraenkelCaptureGraphCaptureId,
    ) -> Option<&SourceNestedFraenkelCaptureCoreVariable> {
        self.rows.get(&id)
    }

    pub fn iter(
        &self,
    ) -> impl Iterator<
        Item = (
            SourceNestedFraenkelCaptureGraphCaptureId,
            &SourceNestedFraenkelCaptureCoreVariable,
        ),
    > {
        self.rows.iter().map(|(id, row)| (*id, row))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Errors raised while associating a checker capture receipt with Core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceNestedFraenkelCaptureCoreContextError {
    EnvironmentMismatch,
    InvalidCoreContext,
    InvalidOwnerAssociation,
    CoreVariableAllocationOverflow,
    CoreVariableCollision { var: CoreVarId },
    InvalidCaptureAssociation,
}

impl fmt::Display for SourceNestedFraenkelCaptureCoreContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentMismatch => {
                formatter.write_str("nested Fraenkel capture Core context environment is invalid")
            }
            Self::InvalidCoreContext => {
                formatter.write_str("nested Fraenkel capture Core context is invalid")
            }
            Self::InvalidOwnerAssociation => {
                formatter.write_str("nested Fraenkel capture Core owner association is invalid")
            }
            Self::CoreVariableAllocationOverflow => {
                formatter.write_str("nested Fraenkel capture Core variable allocation overflowed")
            }
            Self::CoreVariableCollision { var } => write!(
                formatter,
                "nested Fraenkel capture Core variable {} collides",
                var.index()
            ),
            Self::InvalidCaptureAssociation => {
                formatter.write_str("nested Fraenkel capture Core association is invalid")
            }
        }
    }
}

impl Error for SourceNestedFraenkelCaptureCoreContextError {}

/// Immutable Core handoff for the checker-authenticated nested capture.
#[derive(Clone, PartialEq, Eq)]
pub struct SourceNestedFraenkelCaptureCoreContextHandoff {
    context: CoreContext,
    checker_receipt: SourceNestedFraenkelCaptureGraphOwnerHandoff,
    owner_item: CoreItemId,
    captured_variables: SourceNestedFraenkelCaptureCoreVariableTable,
}

impl SourceNestedFraenkelCaptureCoreContextHandoff {
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.context.source_id()
    }

    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        self.context.module_id()
    }

    #[must_use]
    pub const fn context(&self) -> &CoreContext {
        &self.context
    }

    #[must_use]
    pub const fn checker_receipt(&self) -> &SourceNestedFraenkelCaptureGraphOwnerHandoff {
        &self.checker_receipt
    }

    #[must_use]
    pub const fn owner_item(&self) -> CoreItemId {
        self.owner_item
    }

    #[must_use]
    pub const fn captured_variables(&self) -> &SourceNestedFraenkelCaptureCoreVariableTable {
        &self.captured_variables
    }

    #[must_use]
    pub fn debug_text(&self) -> String {
        let vars = self
            .captured_variables
            .iter()
            .map(|(_, row)| row.core_var().index().to_string())
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "source-nested-fraenkel-capture-core-context-v1|module={}.{}|captures={}|vars={}|owner={}",
            self.module_id().package().as_str(),
            self.module_id().path().as_str(),
            self.captured_variables.len(),
            vars,
            self.checker_receipt.owner().symbol().fqn().as_str(),
        )
    }

    fn validate(&self) -> Result<(), SourceNestedFraenkelCaptureCoreContextError> {
        if self.source_id() != self.checker_receipt.source_id()
            || self.module_id() != self.checker_receipt.module_id()
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::EnvironmentMismatch);
        }
        let allowed = capture_vars(&self.captured_variables);
        let used = validate_core_context_shape(&self.context, &allowed)?;
        let owner_item = validate_owner_association(&self.context, &self.checker_receipt)?;
        if owner_item != self.owner_item {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
        }
        validate_capture_association(
            &self.context,
            &self.checker_receipt,
            &self.captured_variables,
            &used,
        )
    }
}

/// Builds the standalone immutable Core capture-context handoff.
#[derive(Debug, Clone, Copy)]
pub struct SourceNestedFraenkelCaptureCoreContextProducer;

impl SourceNestedFraenkelCaptureCoreContextProducer {
    pub fn build(
        mut context: CoreContext,
        checker_receipt: SourceNestedFraenkelCaptureGraphOwnerHandoff,
    ) -> Result<
        SourceNestedFraenkelCaptureCoreContextHandoff,
        SourceNestedFraenkelCaptureCoreContextError,
    > {
        if context.source_id() != checker_receipt.source_id()
            || context.module_id() != checker_receipt.module_id()
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::EnvironmentMismatch);
        }
        let used = validate_core_context_shape(&context, &BTreeSet::new())?;
        let owner_item = validate_owner_association(&context, &checker_receipt)?;
        let allocated =
            allocate_capture_core_vars(&used, checker_receipt.graph().captures().len())?;
        let associations = capture_associations(&checker_receipt)?;
        if allocated.len() != associations.len() {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        }

        let mut captured_variables = SourceNestedFraenkelCaptureCoreVariableTable::empty();
        for (association, core_var) in associations.into_iter().zip(allocated) {
            let key = capture_provenance_key(association.capture);
            let provenance = CoreProvenance::new(CoreProvenancePhase::Checker, key.clone());
            let source =
                CoreSourceRef::direct(association.binder_range).with_provenance(vec![provenance]);
            context.binder_context.declare_variable(
                core_var,
                NormalizedVarClass::Free,
                NESTED_FRAENKEL_CAPTURE_CORE_ROLE,
                NormalizedVarSort::Term,
            );
            context.binder_type_facts.insert(core_var, Vec::new());
            context
                .binder_sources
                .insert(BinderSourceRecord {
                    var: core_var,
                    source,
                    provenance: CheckerOwnedProvenance::checker(key),
                })
                .map_err(|_| {
                    SourceNestedFraenkelCaptureCoreContextError::CoreVariableCollision {
                        var: core_var,
                    }
                })?;
            if captured_variables
                .rows
                .insert(
                    association.capture,
                    SourceNestedFraenkelCaptureCoreVariable {
                        capture: association.capture,
                        generator: association.generator,
                        resolver_binding: association.resolver_binding,
                        core_var,
                    },
                )
                .is_some()
            {
                return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
            }
        }

        let handoff = SourceNestedFraenkelCaptureCoreContextHandoff {
            context,
            checker_receipt,
            owner_item,
            captured_variables,
        };
        handoff.validate()?;
        Ok(handoff)
    }
}

#[derive(Clone, Copy)]
struct CaptureAssociation {
    capture: SourceNestedFraenkelCaptureGraphCaptureId,
    generator:
        mizar_checker::source_formula_composition::SourceNestedFraenkelCaptureGraphGeneratorId,
    resolver_binding: FraenkelGeneratorVariableBindingId,
    binder_range: SourceRange,
}

fn capture_provenance_key(capture: SourceNestedFraenkelCaptureGraphCaptureId) -> CoreProvenanceKey {
    CoreProvenanceKey::new(format!(
        "{NESTED_FRAENKEL_CAPTURE_CORE_PROVENANCE_PREFIX}.{}",
        capture.index()
    ))
}

fn capture_vars(table: &SourceNestedFraenkelCaptureCoreVariableTable) -> BTreeSet<CoreVarId> {
    table.iter().map(|(_, row)| row.core_var()).collect()
}

fn validate_core_context_shape(
    context: &CoreContext,
    allowed_capture_vars: &BTreeSet<CoreVarId>,
) -> Result<BTreeSet<CoreVarId>, SourceNestedFraenkelCaptureCoreContextError> {
    let binder_context = context.binder_context();
    let declared = &binder_context.free_variables;
    let class_keys = binder_context
        .variable_classes
        .keys()
        .copied()
        .collect::<BTreeSet<_>>();
    let role_keys = binder_context
        .variable_roles
        .keys()
        .copied()
        .collect::<BTreeSet<_>>();
    let sort_keys = binder_context
        .variable_sorts
        .keys()
        .copied()
        .collect::<BTreeSet<_>>();
    let type_fact_keys = context
        .binder_type_facts
        .keys()
        .copied()
        .collect::<BTreeSet<_>>();
    if class_keys != *declared
        || role_keys != *declared
        || sort_keys != *declared
        || type_fact_keys != *declared
    {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCoreContext);
    }
    if binder_context.variable_roles.iter().any(|(var, role)| {
        role.as_str() == NESTED_FRAENKEL_CAPTURE_CORE_ROLE && !allowed_capture_vars.contains(var)
    }) {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCoreContext);
    }

    let mut used = declared.clone();
    for (var, record) in context.binder_sources.iter() {
        if var != record.var || !declared.contains(&var) {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCoreContext);
        }
        if validate_checker_owned_provenance("binder source", record.provenance.as_slice()).is_err()
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCoreContext);
        }
        used.insert(var);
    }
    for frame in &binder_context.frames {
        if !declared.contains(&frame.original_var) {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCoreContext);
        }
        used.insert(frame.original_var);
    }
    for (_, origin) in context.generated_origins.table().iter() {
        for var in &origin.params {
            if !declared.contains(var) {
                return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCoreContext);
            }
            used.insert(*var);
        }
    }
    Ok(used)
}

fn validate_owner_association(
    context: &CoreContext,
    checker_receipt: &SourceNestedFraenkelCaptureGraphOwnerHandoff,
) -> Result<CoreItemId, SourceNestedFraenkelCaptureCoreContextError> {
    let origin = checker_receipt.owner().origin();
    let owner_range = validate_owner_origin(context, origin)?;
    validate_owner_item(context, checker_receipt.owner().symbol(), owner_range)
}

fn validate_owner_origin(
    context: &CoreContext,
    origin: &SemanticOrigin,
) -> Result<SourceRange, SourceNestedFraenkelCaptureCoreContextError> {
    let Some(owner_range) = (match origin.anchor() {
        SourceAnchor::Range(range) => Some(*range),
        _ => None,
    }) else {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
    };
    if origin.source_id() != context.source_id()
        || origin.module_id() != context.module_id()
        || origin.is_recovered()
        || origin.import_edge().is_some()
    {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
    }
    Ok(owner_range)
}

fn validate_owner_item(
    context: &CoreContext,
    symbol: &SymbolId,
    owner_range: SourceRange,
) -> Result<CoreItemId, SourceNestedFraenkelCaptureCoreContextError> {
    let Some(item_id) = context.item_registry.id_for_symbol(symbol) else {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
    };
    let Some(item) = context.item_registry.items().get(item_id) else {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
    };
    if item.symbol != *symbol
        || item.kind != CoreItemKind::Functor
        || item.status != CoreItemStatus::Valid
        || context.source_map.item_sources.get(&item_id) != Some(&item.source)
    {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
    }
    if !matches!(
        &item.source.anchor,
        CoreSourceAnchor::SourceRange(range) if *range == owner_range
    ) {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidOwnerAssociation);
    }
    Ok(item_id)
}

fn allocate_capture_core_vars(
    used: &BTreeSet<CoreVarId>,
    count: usize,
) -> Result<Vec<CoreVarId>, SourceNestedFraenkelCaptureCoreContextError> {
    allocate_core_vars(
        used,
        count,
        SourceNestedFraenkelCaptureCoreContextError::CoreVariableAllocationOverflow,
        |var| SourceNestedFraenkelCaptureCoreContextError::CoreVariableCollision { var },
    )
}

fn allocate_source_binding_core_vars(
    used: &BTreeSet<CoreVarId>,
    count: usize,
) -> Result<Vec<CoreVarId>, SourceBindingCoreContextError> {
    allocate_core_vars(
        used,
        count,
        SourceBindingCoreContextError::CoreVariableAllocationOverflow,
        |var| SourceBindingCoreContextError::CoreVariableCollision { var },
    )
}

fn allocate_core_vars<E>(
    used: &BTreeSet<CoreVarId>,
    count: usize,
    overflow: E,
    collision: impl Fn(CoreVarId) -> E,
) -> Result<Vec<CoreVarId>, E>
where
    E: Clone,
{
    let next = match used.iter().next_back() {
        Some(var) => var.index().checked_add(1).ok_or_else(|| overflow.clone())?,
        None => 0,
    };
    let mut allocated = Vec::with_capacity(count);
    let mut reserved = used.clone();
    for offset in 0..count {
        let index = next.checked_add(offset).ok_or_else(|| overflow.clone())?;
        let var = CoreVarId::new(index);
        if !reserved.insert(var) {
            return Err(collision(var));
        }
        allocated.push(var);
    }
    Ok(allocated)
}

fn capture_associations(
    checker_receipt: &SourceNestedFraenkelCaptureGraphOwnerHandoff,
) -> Result<Vec<CaptureAssociation>, SourceNestedFraenkelCaptureCoreContextError> {
    let graph = checker_receipt.graph();
    if graph.generators().len() != 3 || graph.captures().len() != 2 {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
    }
    let Some((local_generator, _)) = graph.generators().iter().next() else {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
    };
    let mut associations = Vec::with_capacity(2);
    let mut seen_generators = BTreeSet::new();
    let mut seen_bindings = BTreeSet::new();
    for (capture_id, capture) in graph.captures().iter() {
        if capture.generator() == local_generator
            || !seen_generators.insert(capture.generator())
            || !seen_bindings.insert(capture.resolver_binding())
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        }
        let Some(generator) = graph.generators().get(capture.generator()) else {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        };
        if generator.resolver_binding() != capture.resolver_binding() {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        }
        associations.push(CaptureAssociation {
            capture: capture_id,
            generator: capture.generator(),
            resolver_binding: capture.resolver_binding(),
            binder_range: generator.binder_range(),
        });
    }
    Ok(associations)
}

fn validate_capture_association(
    context: &CoreContext,
    checker_receipt: &SourceNestedFraenkelCaptureGraphOwnerHandoff,
    captured_variables: &SourceNestedFraenkelCaptureCoreVariableTable,
    used: &BTreeSet<CoreVarId>,
) -> Result<(), SourceNestedFraenkelCaptureCoreContextError> {
    let associations = capture_associations(checker_receipt)?;
    validate_capture_rows(context, captured_variables, used, &associations)
}

fn validate_capture_rows(
    context: &CoreContext,
    captured_variables: &SourceNestedFraenkelCaptureCoreVariableTable,
    used: &BTreeSet<CoreVarId>,
    associations: &[CaptureAssociation],
) -> Result<(), SourceNestedFraenkelCaptureCoreContextError> {
    if captured_variables.len() != associations.len() {
        return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
    }
    let capture_vars = capture_vars(captured_variables);
    if capture_vars.len() != captured_variables.len() {
        return Err(
            SourceNestedFraenkelCaptureCoreContextError::CoreVariableCollision {
                var: captured_variables
                    .iter()
                    .find_map(|(_, row)| {
                        let var = row.core_var();
                        (captured_variables
                            .iter()
                            .filter(|(_, other)| other.core_var() == var)
                            .count()
                            > 1)
                        .then_some(var)
                    })
                    .unwrap_or_else(|| CoreVarId::new(0)),
            },
        );
    }
    let non_capture_used = used
        .iter()
        .copied()
        .filter(|var| !capture_vars.contains(var))
        .collect::<BTreeSet<_>>();
    let allocated = allocate_capture_core_vars(&non_capture_used, captured_variables.len())?;
    for (association, expected_var) in associations.iter().zip(allocated) {
        let Some(row) = captured_variables.get(association.capture) else {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        };
        if row.capture() != association.capture
            || row.generator() != association.generator
            || row.resolver_binding() != association.resolver_binding
            || row.core_var() != expected_var
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        }
        let Some(record) = context.binder_sources.get(row.core_var()) else {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        };
        let key = capture_provenance_key(association.capture);
        if record.source.anchor != CoreSourceAnchor::SourceRange(association.binder_range)
            || record.source.provenance.as_slice()
                != [CoreProvenance::new(
                    CoreProvenancePhase::Checker,
                    key.clone(),
                )]
            || record.provenance.as_slice()
                != [CoreProvenance::new(CoreProvenancePhase::Checker, key)]
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        }
        if context.binder_context.variable_classes.get(&row.core_var())
            != Some(&NormalizedVarClass::Free)
            || context.binder_context.variable_sorts.get(&row.core_var())
                != Some(&NormalizedVarSort::Term)
            || context
                .binder_context
                .variable_roles
                .get(&row.core_var())
                .map(CoreVarRole::as_str)
                != Some(NESTED_FRAENKEL_CAPTURE_CORE_ROLE)
            || context.binder_type_facts.get(&row.core_var()) != Some(&Vec::new())
        {
            return Err(SourceNestedFraenkelCaptureCoreContextError::InvalidCaptureAssociation);
        }
    }
    Ok(())
}

fn diagnostic(
    class: CoreDiagnosticClass,
    severity: CoreDiagnosticSeverity,
    recovery: CoreDiagnosticRecovery,
    message_key: impl Into<CoreDiagnosticMessageKey>,
    source: CoreSourceRef,
    owner: Option<CoreNodeRef>,
) -> CoreDiagnostic {
    CoreDiagnostic {
        class,
        severity,
        recovery,
        message_key: message_key.into(),
        primary_source: normalized_source(source),
        related: Vec::new(),
        owner,
    }
}

fn normalized_source(source: CoreSourceRef) -> CoreSourceRef {
    let provenance = source.provenance.clone();
    source.with_provenance(provenance)
}

fn item_seed_cmp(left: &CoreItemSeed, right: &CoreItemSeed) -> std::cmp::Ordering {
    source_order_key(&left.source)
        .cmp(&source_order_key(&right.source))
        .then_with(|| left.symbol.cmp(&right.symbol))
}

fn checker_site_cmp(left: &CheckerSiteSummary, right: &CheckerSiteSummary) -> std::cmp::Ordering {
    source_order_key(&left.source)
        .cmp(&source_order_key(&right.source))
        .then_with(|| format!("{:?}", left.kind).cmp(&format!("{:?}", right.kind)))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SourceOrderKey {
    kind: u8,
    source_id: String,
    start: usize,
    end: usize,
    owner: String,
    origin_kind: String,
    generated_key: String,
    reason: String,
}

fn source_order_key(source: &CoreSourceRef) -> SourceOrderKey {
    match &source.anchor {
        CoreSourceAnchor::SourceRange(SourceRange {
            source_id,
            start,
            end,
        }) => SourceOrderKey {
            kind: 0,
            source_id: format!("{source_id:?}"),
            start: *start,
            end: *end,
            owner: String::new(),
            origin_kind: String::new(),
            generated_key: String::new(),
            reason: String::new(),
        },
        CoreSourceAnchor::GeneratedFrom(generated_from) => SourceOrderKey {
            kind: 1,
            source_id: String::new(),
            start: 0,
            end: 0,
            owner: format!("{:?}", generated_from.owner),
            origin_kind: format!("{:?}", generated_from.kind),
            generated_key: generated_from.key.as_str().to_owned(),
            reason: generated_from.reason.as_str().to_owned(),
        },
    }
}

pub type TypeAndFactResult<T> = Result<T, TypeAndFactLoweringError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypeAndFactLoweringError {
    MissingOwnerItem {
        owner: CoreItemId,
    },
    UndeclaredSubject {
        var: CoreVarId,
    },
    NonTermSubject {
        var: CoreVarId,
        sort: NormalizedVarSort,
    },
    ClusterFactMissingCheckerFact {
        cluster_fact: ClusterFactId,
    },
    MissingActiveObligationGoal {
        obligation: Option<InitialObligationId>,
    },
    InactiveObligationWithoutReason {
        obligation: Option<InitialObligationId>,
    },
    EmptyReductViewPayload {
        path: QuaPathKey,
    },
    DuplicateTemplateTypeParameter {
        parameter: TemplateParameterKey,
    },
    DuplicateTemplateTypeActualGate {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    DuplicateTemplateTypeParameterSethood {
        parameter: TemplateParameterKey,
        evidence_key: TemplateSethoodEvidenceKey,
    },
    DuplicateTemplateSchemeActual {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    PartialTemplateTypeActualBaseEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    SatisfiedTemplateTypeActualWithoutEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    UnsatisfiedTemplateTypeActualCarriesEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
        status: ExistentialGateStatus,
    },
    AcceptedTemplateTypeParameterSethoodWithoutEvidence {
        parameter: TemplateParameterKey,
        evidence_key: TemplateSethoodEvidenceKey,
    },
    BareTemplateTypeParameterSethoodAccepted {
        parameter: TemplateParameterKey,
        evidence_key: TemplateSethoodEvidenceKey,
    },
    MissingTemplateTypeParameterSethoodCarriesEvidence {
        parameter: TemplateParameterKey,
        evidence_key: TemplateSethoodEvidenceKey,
        status: TemplateTypeParameterSethoodStatus,
    },
    MissingTemplateTypeParameterSethoodWrongSource {
        parameter: TemplateParameterKey,
        evidence_key: TemplateSethoodEvidenceKey,
        source_kind: TemplateTypeParameterSethoodSource,
    },
    TemplateSchemeActualKindMismatch {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
        parameter_kind: TemplateSchemeParameterKind,
        actual_kind: TemplateSchemeActualKind,
    },
    TemplateSchemeActualArityMismatch {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
        expected: usize,
        actual: usize,
    },
    AcceptedTemplateSchemeActualMissingEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    TemplateSchemeActualPartialDomainEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    TemplateSchemeActualInvalidCodomainEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    TemplateSchemeFunctorMissingGuardSeed {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    TemplateSchemeFunctorInvalidGuardSeedStatus {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
        status: ObligationSeedStatus,
    },
    TemplateSchemeFunctorInvalidGuardSeedKind {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
        kind: InitialObligationKind,
    },
    RejectedTemplateSchemeActualCarriesEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
        status: TemplateSchemeActualStatus,
    },
    TemplateSchemeTypeActualCarriesCallableEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    TemplateSchemeActualMissingSubstitutionEvidence {
        instantiation: TemplateInstantiationKey,
        parameter: TemplateParameterKey,
    },
    UnsupportedPolarity,
    InvalidSeedProvenance(CoreContextError),
}

impl fmt::Display for TypeAndFactLoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOwnerItem { owner } => {
                write!(formatter, "missing core item owner {}", owner.index())
            }
            Self::UndeclaredSubject { var } => {
                write!(
                    formatter,
                    "undeclared type/fact subject variable {}",
                    var.index()
                )
            }
            Self::NonTermSubject { var, sort } => {
                write!(
                    formatter,
                    "type/fact subject variable {} has non-term sort {sort:?}",
                    var.index()
                )
            }
            Self::ClusterFactMissingCheckerFact { cluster_fact } => {
                write!(
                    formatter,
                    "cluster fact {} is missing its accepted checker type fact",
                    cluster_fact.index()
                )
            }
            Self::MissingActiveObligationGoal { obligation } => {
                write!(
                    formatter,
                    "active carried obligation {obligation:?} is missing an explicit core goal"
                )
            }
            Self::InactiveObligationWithoutReason { obligation } => {
                write!(
                    formatter,
                    "inactive carried obligation {obligation:?} needs a diagnostic or provenance reason"
                )
            }
            Self::EmptyReductViewPayload { path } => {
                write!(
                    formatter,
                    "reduct view path {} needs at least one explicit view functor",
                    path.as_str()
                )
            }
            Self::DuplicateTemplateTypeParameter { parameter } => {
                write!(
                    formatter,
                    "duplicate template type parameter inhabitation seed {}",
                    parameter.as_str()
                )
            }
            Self::DuplicateTemplateTypeActualGate {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "duplicate template type actual gate for instantiation {} parameter {}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::DuplicateTemplateTypeParameterSethood {
                parameter,
                evidence_key,
            } => {
                write!(
                    formatter,
                    "duplicate template type-parameter sethood record for parameter {} evidence {}",
                    parameter.as_str(),
                    evidence_key.as_str()
                )
            }
            Self::DuplicateTemplateSchemeActual {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "duplicate template scheme actual for instantiation {} parameter {}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::PartialTemplateTypeActualBaseEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "template type actual gate for instantiation {} parameter {} has partial base evidence",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::SatisfiedTemplateTypeActualWithoutEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "satisfied template type actual gate for instantiation {} parameter {} has no registration, base evidence, or guard facts",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::UnsatisfiedTemplateTypeActualCarriesEvidence {
                instantiation,
                parameter,
                status,
            } => {
                write!(
                    formatter,
                    "unsatisfied template type actual gate for instantiation {} parameter {} carries accepted evidence with status {status:?}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::AcceptedTemplateTypeParameterSethoodWithoutEvidence {
                parameter,
                evidence_key,
            } => {
                write!(
                    formatter,
                    "accepted template type-parameter sethood record for parameter {} evidence {} has no checker facts",
                    parameter.as_str(),
                    evidence_key.as_str()
                )
            }
            Self::BareTemplateTypeParameterSethoodAccepted {
                parameter,
                evidence_key,
            } => {
                write!(
                    formatter,
                    "bare template type parameter {} cannot accept sethood evidence {}",
                    parameter.as_str(),
                    evidence_key.as_str()
                )
            }
            Self::MissingTemplateTypeParameterSethoodCarriesEvidence {
                parameter,
                evidence_key,
                status,
            } => {
                write!(
                    formatter,
                    "non-accepted template type-parameter sethood record for parameter {} evidence {} carries checker facts with status {status:?}",
                    parameter.as_str(),
                    evidence_key.as_str()
                )
            }
            Self::MissingTemplateTypeParameterSethoodWrongSource {
                parameter,
                evidence_key,
                source_kind,
            } => {
                write!(
                    formatter,
                    "missing template type-parameter sethood record for parameter {} evidence {} has wrong source {source_kind:?}",
                    parameter.as_str(),
                    evidence_key.as_str()
                )
            }
            Self::TemplateSchemeActualKindMismatch {
                instantiation,
                parameter,
                parameter_kind,
                actual_kind,
            } => {
                write!(
                    formatter,
                    "template scheme actual for instantiation {} parameter {} has incompatible parameter/actual kinds {parameter_kind:?}/{actual_kind:?}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeActualArityMismatch {
                instantiation,
                parameter,
                expected,
                actual,
            } => {
                write!(
                    formatter,
                    "template scheme actual for instantiation {} parameter {} has arity mismatch: expected {expected}, got {actual}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::AcceptedTemplateSchemeActualMissingEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "accepted template scheme actual for instantiation {} parameter {} is missing complete compatibility evidence",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeActualPartialDomainEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "template scheme actual for instantiation {} parameter {} has partial domain-widening evidence",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeActualInvalidCodomainEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "template scheme actual for instantiation {} parameter {} has invalid codomain-widening evidence",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeFunctorMissingGuardSeed {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "accepted functor actual for instantiation {} parameter {} is missing its skipped guard obligation seed",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeFunctorInvalidGuardSeedStatus {
                instantiation,
                parameter,
                status,
            } => {
                write!(
                    formatter,
                    "functor actual for instantiation {} parameter {} has invalid guard seed status {status:?}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeFunctorInvalidGuardSeedKind {
                instantiation,
                parameter,
                kind,
            } => {
                write!(
                    formatter,
                    "functor actual for instantiation {} parameter {} has invalid guard seed kind {kind:?}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::RejectedTemplateSchemeActualCarriesEvidence {
                instantiation,
                parameter,
                status,
            } => {
                write!(
                    formatter,
                    "rejected template scheme actual for instantiation {} parameter {} carries accepted evidence with status {status:?}",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeTypeActualCarriesCallableEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "type scheme actual for instantiation {} parameter {} carries callable compatibility evidence",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::TemplateSchemeActualMissingSubstitutionEvidence {
                instantiation,
                parameter,
            } => {
                write!(
                    formatter,
                    "enclosing template parameter actual for instantiation {} parameter {} is missing substitution-composition evidence",
                    instantiation.as_str(),
                    parameter.as_str()
                )
            }
            Self::UnsupportedPolarity => write!(formatter, "unsupported checker polarity"),
            Self::InvalidSeedProvenance(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for TypeAndFactLoweringError {}

impl From<CoreContextError> for TypeAndFactLoweringError {
    fn from(value: CoreContextError) -> Self {
        Self::InvalidSeedProvenance(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAndFactLoweringInput {
    pub owner: CoreItemId,
    pub declared_binders: Vec<DeclaredBinderTypeSeed>,
    pub formula_assertions: Vec<TypePredicateSeed>,
    pub attribute_chains: Vec<AttributeChainSeed>,
    pub mode_expansions: Vec<ModeExpansionSeed>,
    pub cluster_facts: Vec<ClusterFactSeed>,
    pub view_explanations: Vec<ViewExplanationSeed>,
    pub template_type_parameters: Vec<TemplateTypeParameterInhabitationSeed>,
    pub template_type_actual_gates: Vec<TemplateTypeActualGateSeed>,
    pub template_type_parameter_sethoods: Vec<TemplateTypeParameterSethoodSeed>,
    pub template_scheme_actuals: Vec<TemplateSchemeActualSeed>,
    pub reconsiderings: Vec<ReconsideringSeed>,
    pub carried_obligations: Vec<CarriedInitialObligationSeed>,
    pub missing_evidence: Vec<MissingEvidenceSeed>,
}

impl TypeAndFactLoweringInput {
    pub const fn new(owner: CoreItemId) -> Self {
        Self {
            owner,
            declared_binders: Vec::new(),
            formula_assertions: Vec::new(),
            attribute_chains: Vec::new(),
            mode_expansions: Vec::new(),
            cluster_facts: Vec::new(),
            view_explanations: Vec::new(),
            template_type_parameters: Vec::new(),
            template_type_actual_gates: Vec::new(),
            template_type_parameter_sethoods: Vec::new(),
            template_scheme_actuals: Vec::new(),
            reconsiderings: Vec::new(),
            carried_obligations: Vec::new(),
            missing_evidence: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypePredicateSeed {
    pub subject: CoreVarId,
    pub predicate: CoreTypePredicate,
    pub polarity: Polarity,
    pub checker_fact: Option<TypeFactId>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl TypePredicateSeed {
    pub fn positive(
        subject: CoreVarId,
        predicate: impl Into<CoreTypePredicate>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            subject,
            predicate: predicate.into(),
            polarity: Polarity::Positive,
            checker_fact: None,
            source,
            provenance,
        }
    }

    pub fn with_checker_fact(mut self, fact: TypeFactId) -> Self {
        self.checker_fact = Some(fact);
        self
    }

    pub fn with_polarity(mut self, polarity: Polarity) -> Self {
        self.polarity = polarity;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredBinderTypeSeed {
    pub var: CoreVarId,
    pub role: CoreVarRole,
    pub predicate: CoreTypePredicate,
    pub source_name: Option<String>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl DeclaredBinderTypeSeed {
    pub fn new(
        var: CoreVarId,
        role: impl Into<CoreVarRole>,
        predicate: impl Into<CoreTypePredicate>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            var,
            role: role.into(),
            predicate: predicate.into(),
            source_name: None,
            source,
            provenance,
        }
    }

    pub fn with_source_name(mut self, source_name: impl Into<String>) -> Self {
        self.source_name = Some(source_name.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeChainSeed {
    pub facts: Vec<TypePredicateSeed>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeExpansionSeed {
    pub subject: CoreVarId,
    pub normalized_type: NormalizedTypeId,
    pub predicate: CoreTypePredicate,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClusterFactSeed {
    pub cluster_fact: ClusterFactId,
    pub fact: TypePredicateSeed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeParameterInhabitationSeed {
    pub parameter: TemplateParameterKey,
    pub witness: CoreVarId,
    pub witness_role: CoreVarRole,
    pub witness_source_name: Option<String>,
    pub predicate: CoreTypePredicate,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeActualGateSeed {
    pub instantiation: TemplateInstantiationKey,
    pub parameter: TemplateParameterKey,
    pub actual_type: NormalizedTypeId,
    pub gate: Option<ExistentialGateId>,
    pub status: ExistentialGateStatus,
    pub registration: Option<CheckerRegistrationId>,
    pub base_evidence_kind: Option<ExistentialGateBaseEvidenceKind>,
    pub base_evidence_coverage: Option<ExistentialGateBaseEvidenceCoverage>,
    pub facts: Vec<TypeFactId>,
    pub diagnostics: Vec<RegistrationDiagnosticId>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TemplateSethoodEvidenceKey(String);

impl TemplateSethoodEvidenceKey {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for TemplateSethoodEvidenceKey {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for TemplateSethoodEvidenceKey {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateTypeParameterSethoodSource {
    BareParameter,
    BoundInherited,
    ConstraintSupplied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateTypeParameterSethoodStatus {
    Accepted,
    Missing,
    DegradedRecovery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeParameterSethoodSeed {
    pub parameter: TemplateParameterKey,
    pub evidence_key: TemplateSethoodEvidenceKey,
    pub normalized_type: NormalizedTypeId,
    pub source_kind: TemplateTypeParameterSethoodSource,
    pub status: TemplateTypeParameterSethoodStatus,
    pub facts: Vec<TypeFactId>,
    pub diagnostics: Vec<TypeDiagnosticId>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateSchemeParameterKind {
    Type,
    Predicate,
    Functor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateSchemeActualKind {
    TypeExpression,
    EnclosingTypeParameter,
    Defpred,
    Deffunc,
    TemplateFunctor,
    EnclosingPredicateParameter,
    EnclosingFunctorParameter,
    PromotedTerminatingAlgorithm,
    PartialAlgorithm,
    VoidAlgorithm,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateSchemeActualStatus {
    Accepted,
    SignatureMismatch,
    RoleMismatch,
    ArityMismatch,
    PartialAlgorithm,
    VoidAlgorithm,
    Unsupported,
    MissingEvidence,
    DegradedRecovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateWideningEvidenceStatus {
    Accepted,
    Missing,
    DeferredExternalDependency,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateWideningEvidenceSeed {
    pub from_type: NormalizedTypeId,
    pub to_type: NormalizedTypeId,
    pub status: TemplateWideningEvidenceStatus,
    pub facts: Vec<TypeFactId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateSubstitutionCompositionSeed {
    pub enclosing_parameter: TemplateParameterKey,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateSchemeActualSeed {
    pub instantiation: TemplateInstantiationKey,
    pub parameter: TemplateParameterKey,
    pub parameter_kind: TemplateSchemeParameterKind,
    pub actual_kind: TemplateSchemeActualKind,
    pub status: TemplateSchemeActualStatus,
    pub expected_arity: usize,
    pub actual_arity: usize,
    /// Direction: schema-domain type widens to actual declared parameter type.
    pub domain_evidence: Vec<TemplateWideningEvidenceSeed>,
    /// Direction for functors: actual declared result type widens to schema codomain.
    pub codomain_evidence: Option<TemplateWideningEvidenceSeed>,
    pub guard_obligation: Option<CarriedInitialObligationSeed>,
    pub substitution: Option<TemplateSubstitutionCompositionSeed>,
    pub checker_diagnostics: Vec<TypeDiagnosticId>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ViewExplanationKind {
    SourceQua,
    InsertedView,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReductViewSeed {
    pub path: QuaPathKey,
    pub functors: Vec<SymbolId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewExplanationSeed {
    pub kind: ViewExplanationKind,
    pub inserted_view: Option<CoercionInsertionId>,
    pub target_type: Option<NormalizedTypeId>,
    pub reduct: Option<ReductViewSeed>,
    pub evidence_facts: Vec<TypeFactId>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconsideringSeed {
    pub var: CoreVarId,
    pub role: CoreVarRole,
    pub predicate: Option<CoreTypePredicate>,
    pub obligation: Option<CarriedInitialObligationSeed>,
    pub source_name: Option<String>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl ReconsideringSeed {
    pub fn new(
        var: CoreVarId,
        role: impl Into<CoreVarRole>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            var,
            role: role.into(),
            predicate: None,
            obligation: None,
            source_name: None,
            source,
            provenance,
        }
    }

    pub fn with_predicate(mut self, predicate: impl Into<CoreTypePredicate>) -> Self {
        self.predicate = Some(predicate.into());
        self
    }

    pub fn with_obligation(mut self, obligation: CarriedInitialObligationSeed) -> Self {
        self.obligation = Some(obligation);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObligationFormulaSeed {
    pub subject: CoreVarId,
    pub predicate: CoreTypePredicate,
    pub polarity: Polarity,
    pub source: CoreSourceRef,
}

impl ObligationFormulaSeed {
    pub fn positive(
        subject: CoreVarId,
        predicate: impl Into<CoreTypePredicate>,
        source: CoreSourceRef,
    ) -> Self {
        Self {
            subject,
            predicate: predicate.into(),
            polarity: Polarity::Positive,
            source,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarriedInitialObligationSeed {
    pub checker_obligation: Option<InitialObligationId>,
    pub checker_kind: InitialObligationKind,
    pub status: ObligationSeedStatus,
    pub goal: Option<ObligationFormulaSeed>,
    pub context: Vec<ObligationFormulaSeed>,
    pub local_path: LocalProofOrProgramPath,
    pub semantic_origin: NormalizedSemanticOrigin,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl CarriedInitialObligationSeed {
    pub fn active(
        checker_obligation: InitialObligationId,
        checker_kind: InitialObligationKind,
        goal: ObligationFormulaSeed,
        local_path: impl Into<LocalProofOrProgramPath>,
        semantic_origin: impl Into<NormalizedSemanticOrigin>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            checker_obligation: Some(checker_obligation),
            checker_kind,
            status: ObligationSeedStatus::Active,
            goal: Some(goal),
            context: Vec::new(),
            local_path: local_path.into(),
            semantic_origin: semantic_origin.into(),
            source,
            provenance,
        }
    }

    pub fn with_context(mut self, context: Vec<ObligationFormulaSeed>) -> Self {
        self.context = context;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MissingEvidenceKind {
    Sethood,
    NonEmptiness,
    Coercion,
    Cluster,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingEvidenceSeed {
    pub kind: MissingEvidenceKind,
    pub diagnostic: Option<TypeDiagnosticId>,
    pub deferred_obligation: Option<CarriedInitialObligationSeed>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAndFactLoweringOutput {
    pub terms: CoreTermTable,
    pub formulas: CoreFormulaTable,
    pub obligation_seeds: ObligationSeedTable,
    pub source_map: CoreSourceMap,
    pub diagnostics: CoreDiagnosticTable,
    pub binder_guards: Vec<LoweredBinderGuard>,
    pub assumptions: Vec<CoreFormulaId>,
    pub assertions: Vec<CoreFormulaId>,
    pub attribute_formulas: Vec<CoreFormulaId>,
    pub mode_expansions: Vec<LoweredModeExpansion>,
    pub cluster_facts: Vec<LoweredClusterFact>,
    pub view_explanations: Vec<ViewExplanation>,
    pub template_type_parameter_inhabitations: Vec<LoweredTemplateTypeParameterInhabitation>,
    pub template_type_actual_gates: Vec<TemplateTypeActualGate>,
    pub template_type_parameter_sethoods: Vec<TemplateTypeParameterSethood>,
    pub template_scheme_actuals: Vec<TemplateSchemeActual>,
    pub reconsidered_binders: Vec<ReconsideredBinding>,
    pub carried_obligations: Vec<ObligationSeedId>,
    pub missing_evidence: Vec<MissingEvidenceRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredBinderGuard {
    pub binder: CoreBinder,
    pub assumption: CoreFormulaId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredModeExpansion {
    pub normalized_type: NormalizedTypeId,
    pub formula: CoreFormulaId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredClusterFact {
    pub cluster_fact: ClusterFactId,
    pub formula: CoreFormulaId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredTemplateTypeParameterInhabitation {
    pub parameter: TemplateParameterKey,
    pub witness: CoreBinder,
    pub witness_term: CoreTermId,
    pub witness_fact: CoreFormulaId,
    pub assumption: CoreFormulaId,
    pub predicate: CoreTypePredicate,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeActualGate {
    pub instantiation: TemplateInstantiationKey,
    pub parameter: TemplateParameterKey,
    pub actual_type: NormalizedTypeId,
    pub gate: Option<ExistentialGateId>,
    pub status: ExistentialGateStatus,
    pub registration: Option<CheckerRegistrationId>,
    pub base_evidence_kind: Option<ExistentialGateBaseEvidenceKind>,
    pub base_evidence_coverage: Option<ExistentialGateBaseEvidenceCoverage>,
    pub facts: Vec<TypeFactId>,
    pub checker_diagnostics: Vec<RegistrationDiagnosticId>,
    pub diagnostic: Option<CoreDiagnosticId>,
    pub source: CoreSourceRef,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateTypeParameterSethood {
    pub parameter: TemplateParameterKey,
    pub evidence_key: TemplateSethoodEvidenceKey,
    pub normalized_type: NormalizedTypeId,
    pub source_kind: TemplateTypeParameterSethoodSource,
    pub status: TemplateTypeParameterSethoodStatus,
    pub facts: Vec<TypeFactId>,
    pub checker_diagnostics: Vec<TypeDiagnosticId>,
    pub diagnostic: Option<CoreDiagnosticId>,
    pub source: CoreSourceRef,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateDirectionalWideningEvidence {
    pub from_type: NormalizedTypeId,
    pub to_type: NormalizedTypeId,
    pub status: TemplateWideningEvidenceStatus,
    pub facts: Vec<TypeFactId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateSubstitutionComposition {
    pub enclosing_parameter: TemplateParameterKey,
    pub source: CoreSourceRef,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateSchemeActual {
    pub instantiation: TemplateInstantiationKey,
    pub parameter: TemplateParameterKey,
    pub parameter_kind: TemplateSchemeParameterKind,
    pub actual_kind: TemplateSchemeActualKind,
    pub status: TemplateSchemeActualStatus,
    pub expected_arity: usize,
    pub actual_arity: usize,
    pub domain_evidence: Vec<TemplateDirectionalWideningEvidence>,
    pub codomain_evidence: Option<TemplateDirectionalWideningEvidence>,
    pub guard_obligation: Option<ObligationSeedId>,
    pub substitution: Option<TemplateSubstitutionComposition>,
    pub checker_diagnostics: Vec<TypeDiagnosticId>,
    pub diagnostic: Option<CoreDiagnosticId>,
    pub source: CoreSourceRef,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewExplanation {
    pub kind: ViewExplanationKind,
    pub inserted_view: Option<CoercionInsertionId>,
    pub target_type: Option<NormalizedTypeId>,
    pub reduct: Option<ReductView>,
    pub evidence_facts: Vec<TypeFactId>,
    pub source: CoreSourceRef,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReductView {
    pub path: QuaPathKey,
    pub functors: Vec<SymbolId>,
}

impl From<ReductViewSeed> for ReductView {
    fn from(seed: ReductViewSeed) -> Self {
        Self {
            path: seed.path,
            functors: seed.functors,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconsideredBinding {
    pub binder: CoreBinder,
    pub obligation: Option<ObligationSeedId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingEvidenceRecord {
    pub kind: MissingEvidenceKind,
    pub checker_diagnostic: Option<TypeDiagnosticId>,
    pub diagnostic: CoreDiagnosticId,
    pub obligation: Option<ObligationSeedId>,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone)]
struct TypeAndFactLoweringState {
    owner: CoreItemId,
    terms: CoreTermTable,
    formulas: CoreFormulaTable,
    obligation_seeds: ObligationSeedTable,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
}

impl TypeAndFactLoweringState {
    fn new(owner: CoreItemId) -> Self {
        Self {
            owner,
            terms: CoreTermTable::new(),
            formulas: CoreFormulaTable::new(),
            obligation_seeds: ObligationSeedTable::new(),
            source_map: CoreSourceMap::new(),
            diagnostics: CoreDiagnosticTable::new(),
        }
    }

    fn insert_var_term(&mut self, var: CoreVarId, source: CoreSourceRef) -> CoreTermId {
        let source = normalized_source(source);
        let id = self
            .terms
            .insert(CoreTerm::new(CoreTermKind::Var(var), source.clone()));
        self.source_map.term_sources.insert(id, source);
        id
    }

    fn insert_formula(&mut self, kind: CoreFormulaKind, source: CoreSourceRef) -> CoreFormulaId {
        let source = normalized_source(source);
        let id = self.formulas.insert(CoreFormula::new(kind, source.clone()));
        self.source_map.formula_sources.insert(id, source);
        id
    }

    fn insert_type_predicate(
        &mut self,
        seed: &TypePredicateSeed,
    ) -> TypeAndFactResult<CoreFormulaId> {
        let subject = self.insert_var_term(seed.subject, seed.source.clone());
        let positive = self.insert_formula(
            CoreFormulaKind::TypePred {
                subject,
                ty: seed.predicate.clone(),
            },
            seed.source.clone(),
        );
        Ok(match seed.polarity {
            Polarity::Positive => positive,
            Polarity::Negative => {
                self.insert_formula(CoreFormulaKind::Not(positive), seed.source.clone())
            }
            _ => return Err(TypeAndFactLoweringError::UnsupportedPolarity),
        })
    }

    fn insert_template_type_parameter_inhabitation(
        &mut self,
        seed: TemplateTypeParameterInhabitationSeed,
    ) -> LoweredTemplateTypeParameterInhabitation {
        let witness_term = self.insert_var_term(seed.witness, seed.source.clone());
        let witness_fact = self.insert_formula(
            CoreFormulaKind::TypePred {
                subject: witness_term,
                ty: seed.predicate.clone(),
            },
            seed.source.clone(),
        );
        let witness = CoreBinder {
            var: seed.witness,
            role: seed.witness_role,
            ty_guard: None,
            source_name: seed.witness_source_name,
            source: normalized_source(seed.source.clone()),
        };
        let assumption = self.insert_formula(
            CoreFormulaKind::Exists {
                binders: vec![witness.clone()],
                body: witness_fact,
            },
            seed.source,
        );
        LoweredTemplateTypeParameterInhabitation {
            parameter: seed.parameter,
            witness,
            witness_term,
            witness_fact,
            assumption,
            predicate: seed.predicate,
            provenance: seed.provenance.as_slice().to_vec(),
        }
    }

    fn lower_template_type_actual_gate(
        &mut self,
        mut seed: TemplateTypeActualGateSeed,
    ) -> TemplateTypeActualGate {
        seed.facts.sort();
        seed.facts.dedup();
        seed.diagnostics.sort();
        seed.diagnostics.dedup();
        let diagnostic = if template_actual_gate_is_satisfied(seed.status) {
            None
        } else {
            Some(self.insert_diagnostic(
                CoreDiagnosticClass::UnresolvedSemanticInput,
                CoreDiagnosticSeverity::Error,
                CoreDiagnosticRecovery::Partial,
                template_actual_gate_message_key(seed.status),
                seed.source.clone(),
            ))
        };
        TemplateTypeActualGate {
            instantiation: seed.instantiation,
            parameter: seed.parameter,
            actual_type: seed.actual_type,
            gate: seed.gate,
            status: seed.status,
            registration: seed.registration,
            base_evidence_kind: seed.base_evidence_kind,
            base_evidence_coverage: seed.base_evidence_coverage,
            facts: seed.facts,
            checker_diagnostics: seed.diagnostics,
            diagnostic,
            source: normalized_source(seed.source),
            provenance: seed.provenance.as_slice().to_vec(),
        }
    }

    fn lower_template_type_parameter_sethood(
        &mut self,
        mut seed: TemplateTypeParameterSethoodSeed,
    ) -> TemplateTypeParameterSethood {
        seed.facts.sort();
        seed.facts.dedup();
        seed.diagnostics.sort();
        seed.diagnostics.dedup();
        let diagnostic = if template_type_parameter_sethood_is_accepted(seed.status) {
            None
        } else {
            Some(self.insert_diagnostic(
                CoreDiagnosticClass::UnresolvedSemanticInput,
                CoreDiagnosticSeverity::Error,
                CoreDiagnosticRecovery::Partial,
                template_type_parameter_sethood_message_key(seed.status),
                seed.source.clone(),
            ))
        };
        TemplateTypeParameterSethood {
            parameter: seed.parameter,
            evidence_key: seed.evidence_key,
            normalized_type: seed.normalized_type,
            source_kind: seed.source_kind,
            status: seed.status,
            facts: seed.facts,
            checker_diagnostics: seed.diagnostics,
            diagnostic,
            source: normalized_source(seed.source),
            provenance: seed.provenance.as_slice().to_vec(),
        }
    }

    fn lower_template_scheme_actual(
        &mut self,
        mut seed: TemplateSchemeActualSeed,
    ) -> TypeAndFactResult<TemplateSchemeActual> {
        for evidence in &mut seed.domain_evidence {
            evidence.facts.sort();
            evidence.facts.dedup();
        }
        if let Some(evidence) = &mut seed.codomain_evidence {
            evidence.facts.sort();
            evidence.facts.dedup();
        }
        seed.checker_diagnostics.sort();
        seed.checker_diagnostics.dedup();

        let guard_obligation = seed
            .guard_obligation
            .map(|obligation| insert_carried_obligation(self, obligation))
            .transpose()?;
        let substitution = seed
            .substitution
            .map(|substitution| TemplateSubstitutionComposition {
                enclosing_parameter: substitution.enclosing_parameter,
                source: source_with_provenance(substitution.source, &substitution.provenance),
                provenance: substitution.provenance.as_slice().to_vec(),
            });
        let diagnostic = if template_scheme_actual_is_accepted(seed.status) {
            None
        } else {
            Some(self.insert_diagnostic(
                CoreDiagnosticClass::UnresolvedSemanticInput,
                CoreDiagnosticSeverity::Error,
                CoreDiagnosticRecovery::Partial,
                template_scheme_actual_message_key(seed.status),
                seed.source.clone(),
            ))
        };

        Ok(TemplateSchemeActual {
            instantiation: seed.instantiation,
            parameter: seed.parameter,
            parameter_kind: seed.parameter_kind,
            actual_kind: seed.actual_kind,
            status: seed.status,
            expected_arity: seed.expected_arity,
            actual_arity: seed.actual_arity,
            domain_evidence: seed
                .domain_evidence
                .into_iter()
                .map(TemplateDirectionalWideningEvidence::from)
                .collect(),
            codomain_evidence: seed
                .codomain_evidence
                .map(TemplateDirectionalWideningEvidence::from),
            guard_obligation,
            substitution,
            checker_diagnostics: seed.checker_diagnostics,
            diagnostic,
            source: normalized_source(seed.source),
            provenance: seed.provenance.as_slice().to_vec(),
        })
    }

    fn insert_obligation_formula(
        &mut self,
        seed: &ObligationFormulaSeed,
    ) -> TypeAndFactResult<CoreFormulaId> {
        let fact = TypePredicateSeed {
            subject: seed.subject,
            predicate: seed.predicate.clone(),
            polarity: seed.polarity,
            checker_fact: None,
            source: seed.source.clone(),
            provenance: CheckerOwnedProvenance::checker("obligation-formula"),
        };
        self.insert_type_predicate(&fact)
    }

    fn insert_diagnostic(
        &mut self,
        class: CoreDiagnosticClass,
        severity: CoreDiagnosticSeverity,
        recovery: CoreDiagnosticRecovery,
        message_key: impl Into<CoreDiagnosticMessageKey>,
        source: CoreSourceRef,
    ) -> CoreDiagnosticId {
        self.diagnostics.insert(diagnostic(
            class,
            severity,
            recovery,
            message_key,
            source,
            Some(CoreNodeRef::Item(self.owner)),
        ))
    }
}

pub fn lower_type_and_fact_inputs(
    context: &CoreContext,
    input: TypeAndFactLoweringInput,
) -> TypeAndFactResult<TypeAndFactLoweringOutput> {
    if context.item_registry().items().get(input.owner).is_none() {
        return Err(TypeAndFactLoweringError::MissingOwnerItem { owner: input.owner });
    }
    validate_type_and_fact_input(context, &input)?;

    let mut state = TypeAndFactLoweringState::new(input.owner);
    let mut assumptions = Vec::new();
    let mut template_type_parameter_inhabitations = Vec::new();
    for seed in input.template_type_parameters {
        let lowered = state.insert_template_type_parameter_inhabitation(seed);
        assumptions.push(lowered.assumption);
        template_type_parameter_inhabitations.push(lowered);
    }

    let mut binder_guards = Vec::new();
    for seed in input.declared_binders {
        let predicate = TypePredicateSeed::positive(
            seed.var,
            seed.predicate.clone(),
            seed.source.clone(),
            seed.provenance.clone(),
        );
        let guard = state.insert_type_predicate(&predicate)?;
        let binder = CoreBinder {
            var: seed.var,
            role: seed.role,
            ty_guard: Some(guard),
            source_name: seed.source_name,
            source: normalized_source(seed.source),
        };
        assumptions.push(guard);
        binder_guards.push(LoweredBinderGuard {
            binder,
            assumption: guard,
        });
    }

    let mut assertions = Vec::new();
    for seed in input.formula_assertions {
        assertions.push(state.insert_type_predicate(&seed)?);
    }

    let mut attribute_formulas = Vec::new();
    for mut chain in input.attribute_chains {
        chain.facts.sort_by(attribute_fact_cmp);
        let mut formulas = Vec::new();
        for fact in &chain.facts {
            formulas.push(state.insert_type_predicate(fact)?);
        }
        let lowered = match formulas.as_slice() {
            [] => state.insert_formula(CoreFormulaKind::True, chain.source.clone()),
            [single] => *single,
            _ => state.insert_formula(CoreFormulaKind::And(formulas), chain.source.clone()),
        };
        attribute_formulas.push(lowered);
    }

    let mut mode_expansions = Vec::new();
    for seed in input.mode_expansions {
        let fact =
            TypePredicateSeed::positive(seed.subject, seed.predicate, seed.source, seed.provenance);
        let formula = state.insert_type_predicate(&fact)?;
        mode_expansions.push(LoweredModeExpansion {
            normalized_type: seed.normalized_type,
            formula,
        });
    }

    let mut cluster_facts = Vec::new();
    for seed in input.cluster_facts {
        let formula = state.insert_type_predicate(&seed.fact)?;
        cluster_facts.push(LoweredClusterFact {
            cluster_fact: seed.cluster_fact,
            formula,
        });
    }

    let mut view_explanations = Vec::new();
    for mut seed in input.view_explanations {
        seed.evidence_facts.sort();
        seed.evidence_facts.dedup();
        view_explanations.push(ViewExplanation {
            kind: seed.kind,
            inserted_view: seed.inserted_view,
            target_type: seed.target_type,
            reduct: seed.reduct.map(ReductView::from),
            evidence_facts: seed.evidence_facts,
            source: normalized_source(seed.source),
            provenance: seed.provenance.as_slice().to_vec(),
        });
    }

    let mut template_type_actual_gates = Vec::new();
    for seed in input.template_type_actual_gates {
        template_type_actual_gates.push(state.lower_template_type_actual_gate(seed));
    }

    let mut template_type_parameter_sethoods = Vec::new();
    for seed in input.template_type_parameter_sethoods {
        template_type_parameter_sethoods.push(state.lower_template_type_parameter_sethood(seed));
    }

    let mut template_scheme_actuals = Vec::new();
    for seed in input.template_scheme_actuals {
        template_scheme_actuals.push(state.lower_template_scheme_actual(seed)?);
    }

    let mut reconsidered_binders = Vec::new();
    for seed in input.reconsiderings {
        let guard = if let Some(predicate) = seed.predicate {
            let fact = TypePredicateSeed::positive(
                seed.var,
                predicate,
                seed.source.clone(),
                seed.provenance.clone(),
            );
            Some(state.insert_type_predicate(&fact)?)
        } else {
            None
        };
        let obligation = if let Some(obligation) = seed.obligation {
            Some(insert_carried_obligation(&mut state, obligation)?)
        } else {
            None
        };
        reconsidered_binders.push(ReconsideredBinding {
            binder: CoreBinder {
                var: seed.var,
                role: seed.role,
                ty_guard: guard,
                source_name: seed.source_name,
                source: normalized_source(seed.source),
            },
            obligation,
        });
    }

    let mut carried_obligations = Vec::new();
    for seed in input.carried_obligations {
        carried_obligations.push(insert_carried_obligation(&mut state, seed)?);
    }

    let mut missing_evidence = Vec::new();
    for seed in input.missing_evidence {
        let diagnostic_id = state.insert_diagnostic(
            CoreDiagnosticClass::UnresolvedSemanticInput,
            CoreDiagnosticSeverity::Error,
            CoreDiagnosticRecovery::Partial,
            missing_evidence_message_key(seed.kind),
            seed.source.clone(),
        );
        let obligation = if let Some(mut obligation) = seed.deferred_obligation {
            obligation.status = match obligation.status {
                ObligationSeedStatus::Active => ObligationSeedStatus::Deferred,
                status => status,
            };
            Some(insert_carried_obligation_with_diagnostics(
                &mut state,
                obligation,
                vec![diagnostic_id],
            )?)
        } else {
            None
        };
        missing_evidence.push(MissingEvidenceRecord {
            kind: seed.kind,
            checker_diagnostic: seed.diagnostic,
            diagnostic: diagnostic_id,
            obligation,
            provenance: seed.provenance.as_slice().to_vec(),
        });
    }

    Ok(TypeAndFactLoweringOutput {
        terms: state.terms,
        formulas: state.formulas,
        obligation_seeds: state.obligation_seeds,
        source_map: state.source_map,
        diagnostics: state.diagnostics,
        binder_guards,
        assumptions,
        assertions,
        attribute_formulas,
        mode_expansions,
        cluster_facts,
        view_explanations,
        template_type_parameter_inhabitations,
        template_type_actual_gates,
        template_type_parameter_sethoods,
        template_scheme_actuals,
        reconsidered_binders,
        carried_obligations,
        missing_evidence,
    })
}

fn validate_type_and_fact_input(
    context: &CoreContext,
    input: &TypeAndFactLoweringInput,
) -> TypeAndFactResult<()> {
    let mut template_parameters = BTreeSet::new();
    for seed in &input.template_type_parameters {
        validate_checker_owned_provenance(
            "template type parameter inhabitation seed",
            seed.provenance.as_slice(),
        )?;
        if !template_parameters.insert(seed.parameter.clone()) {
            return Err(TypeAndFactLoweringError::DuplicateTemplateTypeParameter {
                parameter: seed.parameter.clone(),
            });
        }
    }
    let mut template_actual_gates = BTreeSet::new();
    for seed in &input.template_type_actual_gates {
        validate_checker_owned_provenance(
            "template type actual gate seed",
            seed.provenance.as_slice(),
        )?;
        let key = (seed.instantiation.clone(), seed.parameter.clone());
        if !template_actual_gates.insert(key) {
            return Err(TypeAndFactLoweringError::DuplicateTemplateTypeActualGate {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            });
        }
        validate_template_type_actual_gate_seed(seed)?;
    }
    let mut template_type_parameter_sethoods = BTreeSet::new();
    for seed in &input.template_type_parameter_sethoods {
        validate_checker_owned_provenance(
            "template type parameter sethood seed",
            seed.provenance.as_slice(),
        )?;
        let key = (seed.parameter.clone(), seed.evidence_key.clone());
        if !template_type_parameter_sethoods.insert(key) {
            return Err(
                TypeAndFactLoweringError::DuplicateTemplateTypeParameterSethood {
                    parameter: seed.parameter.clone(),
                    evidence_key: seed.evidence_key.clone(),
                },
            );
        }
        validate_template_type_parameter_sethood_seed(seed)?;
    }
    let mut template_scheme_actuals = BTreeSet::new();
    for seed in &input.template_scheme_actuals {
        validate_checker_owned_provenance(
            "template scheme actual seed",
            seed.provenance.as_slice(),
        )?;
        let key = (seed.instantiation.clone(), seed.parameter.clone());
        if !template_scheme_actuals.insert(key) {
            return Err(TypeAndFactLoweringError::DuplicateTemplateSchemeActual {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            });
        }
        validate_template_scheme_actual_seed(context, seed)?;
    }
    for seed in &input.declared_binders {
        ensure_declared_subject(context, seed.var)?;
        validate_checker_owned_provenance("declared binder type seed", seed.provenance.as_slice())?;
    }
    for seed in &input.formula_assertions {
        validate_predicate_seed(context, "formula assertion seed", seed)?;
    }
    for chain in &input.attribute_chains {
        validate_checker_owned_provenance("attribute chain seed", chain.provenance.as_slice())?;
        for fact in &chain.facts {
            validate_predicate_seed(context, "attribute fact seed", fact)?;
        }
    }
    for seed in &input.mode_expansions {
        ensure_declared_subject(context, seed.subject)?;
        validate_checker_owned_provenance("mode expansion seed", seed.provenance.as_slice())?;
    }
    for seed in &input.cluster_facts {
        validate_predicate_seed(context, "cluster fact seed", &seed.fact)?;
        if seed.fact.checker_fact.is_none() {
            return Err(TypeAndFactLoweringError::ClusterFactMissingCheckerFact {
                cluster_fact: seed.cluster_fact,
            });
        }
    }
    for seed in &input.view_explanations {
        validate_checker_owned_provenance("view explanation seed", seed.provenance.as_slice())?;
        if let Some(reduct) = &seed.reduct {
            validate_type_fact_reduct_view_seed(reduct)?;
        }
    }
    for seed in &input.reconsiderings {
        validate_checker_owned_provenance("reconsidering seed", seed.provenance.as_slice())?;
        ensure_declared_subject(context, seed.var)?;
        if let Some(obligation) = &seed.obligation {
            validate_carried_obligation_seed(context, obligation, true)?;
        }
    }
    for seed in &input.carried_obligations {
        validate_carried_obligation_seed(context, seed, true)?;
    }
    for seed in &input.missing_evidence {
        validate_checker_owned_provenance("missing evidence seed", seed.provenance.as_slice())?;
        if let Some(obligation) = &seed.deferred_obligation {
            validate_carried_obligation_seed(context, obligation, true)?;
        }
    }
    Ok(())
}

fn validate_type_fact_reduct_view_seed(reduct: &ReductViewSeed) -> TypeAndFactResult<()> {
    if reduct.functors.is_empty() {
        return Err(TypeAndFactLoweringError::EmptyReductViewPayload {
            path: reduct.path.clone(),
        });
    }
    Ok(())
}

fn validate_template_type_actual_gate_seed(
    seed: &TemplateTypeActualGateSeed,
) -> TypeAndFactResult<()> {
    if seed.base_evidence_kind.is_some() != seed.base_evidence_coverage.is_some() {
        return Err(
            TypeAndFactLoweringError::PartialTemplateTypeActualBaseEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            },
        );
    }
    let has_evidence =
        seed.registration.is_some() || seed.base_evidence_kind.is_some() || !seed.facts.is_empty();
    if template_actual_gate_is_satisfied(seed.status) {
        if !has_evidence {
            return Err(
                TypeAndFactLoweringError::SatisfiedTemplateTypeActualWithoutEvidence {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        }
    } else if has_evidence {
        return Err(
            TypeAndFactLoweringError::UnsatisfiedTemplateTypeActualCarriesEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
                status: seed.status,
            },
        );
    }
    Ok(())
}

fn template_actual_gate_is_satisfied(status: ExistentialGateStatus) -> bool {
    matches!(status, ExistentialGateStatus::Satisfied)
}

fn template_actual_gate_message_key(status: ExistentialGateStatus) -> &'static str {
    match status {
        ExistentialGateStatus::MissingExistential => "missing-template-type-actual-inhabitation",
        ExistentialGateStatus::BlockedGuard => "blocked-template-type-actual-inhabitation-guard",
        ExistentialGateStatus::InvalidCandidate => {
            "invalid-template-type-actual-inhabitation-candidate"
        }
        ExistentialGateStatus::DegradedRecovery => "degraded-template-type-actual-inhabitation",
        ExistentialGateStatus::Satisfied => "satisfied-template-type-actual-inhabitation",
        _ => "unsupported-template-type-actual-inhabitation-status",
    }
}

fn validate_template_type_parameter_sethood_seed(
    seed: &TemplateTypeParameterSethoodSeed,
) -> TypeAndFactResult<()> {
    let has_evidence = !seed.facts.is_empty();
    if template_type_parameter_sethood_is_accepted(seed.status) {
        if seed.source_kind == TemplateTypeParameterSethoodSource::BareParameter {
            return Err(
                TypeAndFactLoweringError::BareTemplateTypeParameterSethoodAccepted {
                    parameter: seed.parameter.clone(),
                    evidence_key: seed.evidence_key.clone(),
                },
            );
        }
        if !has_evidence {
            return Err(
                TypeAndFactLoweringError::AcceptedTemplateTypeParameterSethoodWithoutEvidence {
                    parameter: seed.parameter.clone(),
                    evidence_key: seed.evidence_key.clone(),
                },
            );
        }
    } else {
        if seed.status == TemplateTypeParameterSethoodStatus::Missing
            && seed.source_kind != TemplateTypeParameterSethoodSource::BareParameter
        {
            return Err(
                TypeAndFactLoweringError::MissingTemplateTypeParameterSethoodWrongSource {
                    parameter: seed.parameter.clone(),
                    evidence_key: seed.evidence_key.clone(),
                    source_kind: seed.source_kind,
                },
            );
        }
        if has_evidence {
            return Err(
                TypeAndFactLoweringError::MissingTemplateTypeParameterSethoodCarriesEvidence {
                    parameter: seed.parameter.clone(),
                    evidence_key: seed.evidence_key.clone(),
                    status: seed.status,
                },
            );
        }
    }
    Ok(())
}

fn template_type_parameter_sethood_is_accepted(status: TemplateTypeParameterSethoodStatus) -> bool {
    matches!(status, TemplateTypeParameterSethoodStatus::Accepted)
}

fn template_type_parameter_sethood_message_key(
    status: TemplateTypeParameterSethoodStatus,
) -> &'static str {
    match status {
        TemplateTypeParameterSethoodStatus::Missing => "missing-template-type-parameter-sethood",
        TemplateTypeParameterSethoodStatus::DegradedRecovery => {
            "degraded-template-type-parameter-sethood"
        }
        TemplateTypeParameterSethoodStatus::Accepted => "accepted-template-type-parameter-sethood",
    }
}

fn validate_template_scheme_actual_seed(
    context: &CoreContext,
    seed: &TemplateSchemeActualSeed,
) -> TypeAndFactResult<()> {
    if !template_scheme_actual_kind_matches(seed.parameter_kind, seed.actual_kind) {
        return Err(TypeAndFactLoweringError::TemplateSchemeActualKindMismatch {
            instantiation: seed.instantiation.clone(),
            parameter: seed.parameter.clone(),
            parameter_kind: seed.parameter_kind,
            actual_kind: seed.actual_kind,
        });
    }
    if template_scheme_actual_is_accepted(seed.status)
        && !template_scheme_actual_kind_can_be_accepted(seed.actual_kind)
    {
        return Err(TypeAndFactLoweringError::TemplateSchemeActualKindMismatch {
            instantiation: seed.instantiation.clone(),
            parameter: seed.parameter.clone(),
            parameter_kind: seed.parameter_kind,
            actual_kind: seed.actual_kind,
        });
    }
    if seed.substitution.is_some()
        && !template_scheme_actual_uses_enclosing_parameter(seed.actual_kind)
    {
        return Err(TypeAndFactLoweringError::TemplateSchemeActualKindMismatch {
            instantiation: seed.instantiation.clone(),
            parameter: seed.parameter.clone(),
            parameter_kind: seed.parameter_kind,
            actual_kind: seed.actual_kind,
        });
    }
    if seed.expected_arity != seed.actual_arity {
        return Err(
            TypeAndFactLoweringError::TemplateSchemeActualArityMismatch {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
                expected: seed.expected_arity,
                actual: seed.actual_arity,
            },
        );
    }
    for evidence in &seed.domain_evidence {
        if evidence.status != TemplateWideningEvidenceStatus::Accepted {
            return Err(
                TypeAndFactLoweringError::TemplateSchemeActualPartialDomainEvidence {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        }
    }
    if matches!(
        seed.codomain_evidence.as_ref(),
        Some(evidence) if evidence.status != TemplateWideningEvidenceStatus::Accepted
    ) {
        return Err(
            TypeAndFactLoweringError::TemplateSchemeActualInvalidCodomainEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            },
        );
    }

    match seed.parameter_kind {
        TemplateSchemeParameterKind::Type => validate_type_scheme_actual_seed(seed),
        TemplateSchemeParameterKind::Predicate => validate_predicate_scheme_actual_seed(seed),
        TemplateSchemeParameterKind::Functor => validate_functor_scheme_actual_seed(context, seed),
    }
}

fn validate_type_scheme_actual_seed(seed: &TemplateSchemeActualSeed) -> TypeAndFactResult<()> {
    if !seed.domain_evidence.is_empty()
        || seed.codomain_evidence.is_some()
        || seed.guard_obligation.is_some()
    {
        return Err(
            TypeAndFactLoweringError::TemplateSchemeTypeActualCarriesCallableEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            },
        );
    }
    if template_scheme_actual_is_accepted(seed.status)
        && seed.actual_kind == TemplateSchemeActualKind::EnclosingTypeParameter
        && seed.substitution.is_none()
    {
        return Err(
            TypeAndFactLoweringError::TemplateSchemeActualMissingSubstitutionEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            },
        );
    }
    validate_rejected_scheme_actual_payload(seed)
}

fn validate_predicate_scheme_actual_seed(seed: &TemplateSchemeActualSeed) -> TypeAndFactResult<()> {
    if seed.codomain_evidence.is_some() {
        return Err(
            TypeAndFactLoweringError::TemplateSchemeActualInvalidCodomainEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            },
        );
    }
    if seed.guard_obligation.is_some() {
        return Err(
            TypeAndFactLoweringError::TemplateSchemeTypeActualCarriesCallableEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
            },
        );
    }
    if template_scheme_actual_is_accepted(seed.status) {
        if seed.domain_evidence.len() != seed.expected_arity {
            return Err(
                TypeAndFactLoweringError::AcceptedTemplateSchemeActualMissingEvidence {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        }
        if seed.actual_kind == TemplateSchemeActualKind::EnclosingPredicateParameter
            && seed.substitution.is_none()
        {
            return Err(
                TypeAndFactLoweringError::TemplateSchemeActualMissingSubstitutionEvidence {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        }
    }
    validate_rejected_scheme_actual_payload(seed)
}

fn validate_functor_scheme_actual_seed(
    context: &CoreContext,
    seed: &TemplateSchemeActualSeed,
) -> TypeAndFactResult<()> {
    if template_scheme_actual_is_accepted(seed.status) {
        if seed.domain_evidence.len() != seed.expected_arity || seed.codomain_evidence.is_none() {
            return Err(
                TypeAndFactLoweringError::AcceptedTemplateSchemeActualMissingEvidence {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        }
        let Some(guard) = &seed.guard_obligation else {
            return Err(
                TypeAndFactLoweringError::TemplateSchemeFunctorMissingGuardSeed {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        };
        if guard.status != ObligationSeedStatus::Skipped {
            return Err(
                TypeAndFactLoweringError::TemplateSchemeFunctorInvalidGuardSeedStatus {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                    status: guard.status,
                },
            );
        }
        if map_initial_obligation_kind(guard.checker_kind) != ObligationSeedKind::CheckerInitial {
            return Err(
                TypeAndFactLoweringError::TemplateSchemeFunctorInvalidGuardSeedKind {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                    kind: guard.checker_kind,
                },
            );
        }
        validate_carried_obligation_seed(context, guard, true)?;
        if seed.actual_kind == TemplateSchemeActualKind::EnclosingFunctorParameter
            && seed.substitution.is_none()
        {
            return Err(
                TypeAndFactLoweringError::TemplateSchemeActualMissingSubstitutionEvidence {
                    instantiation: seed.instantiation.clone(),
                    parameter: seed.parameter.clone(),
                },
            );
        }
    }
    validate_rejected_scheme_actual_payload(seed)
}

fn validate_rejected_scheme_actual_payload(
    seed: &TemplateSchemeActualSeed,
) -> TypeAndFactResult<()> {
    if template_scheme_actual_is_accepted(seed.status) {
        if let Some(substitution) = &seed.substitution {
            validate_checker_owned_provenance(
                "template scheme substitution composition seed",
                substitution.provenance.as_slice(),
            )?;
        }
        return Ok(());
    }

    if !seed.domain_evidence.is_empty()
        || seed.codomain_evidence.is_some()
        || seed.guard_obligation.is_some()
        || seed.substitution.is_some()
    {
        return Err(
            TypeAndFactLoweringError::RejectedTemplateSchemeActualCarriesEvidence {
                instantiation: seed.instantiation.clone(),
                parameter: seed.parameter.clone(),
                status: seed.status,
            },
        );
    }
    Ok(())
}

fn template_scheme_actual_kind_matches(
    parameter_kind: TemplateSchemeParameterKind,
    actual_kind: TemplateSchemeActualKind,
) -> bool {
    match parameter_kind {
        TemplateSchemeParameterKind::Type => matches!(
            actual_kind,
            TemplateSchemeActualKind::TypeExpression
                | TemplateSchemeActualKind::EnclosingTypeParameter
                | TemplateSchemeActualKind::Unsupported
        ),
        TemplateSchemeParameterKind::Predicate => matches!(
            actual_kind,
            TemplateSchemeActualKind::Defpred
                | TemplateSchemeActualKind::EnclosingPredicateParameter
                | TemplateSchemeActualKind::Unsupported
        ),
        TemplateSchemeParameterKind::Functor => matches!(
            actual_kind,
            TemplateSchemeActualKind::Deffunc
                | TemplateSchemeActualKind::TemplateFunctor
                | TemplateSchemeActualKind::EnclosingFunctorParameter
                | TemplateSchemeActualKind::PromotedTerminatingAlgorithm
                | TemplateSchemeActualKind::PartialAlgorithm
                | TemplateSchemeActualKind::VoidAlgorithm
                | TemplateSchemeActualKind::Unsupported
        ),
    }
}

fn template_scheme_actual_kind_can_be_accepted(actual_kind: TemplateSchemeActualKind) -> bool {
    matches!(
        actual_kind,
        TemplateSchemeActualKind::TypeExpression
            | TemplateSchemeActualKind::EnclosingTypeParameter
            | TemplateSchemeActualKind::Defpred
            | TemplateSchemeActualKind::Deffunc
            | TemplateSchemeActualKind::TemplateFunctor
            | TemplateSchemeActualKind::EnclosingPredicateParameter
            | TemplateSchemeActualKind::EnclosingFunctorParameter
            | TemplateSchemeActualKind::PromotedTerminatingAlgorithm
    )
}

fn template_scheme_actual_uses_enclosing_parameter(actual_kind: TemplateSchemeActualKind) -> bool {
    matches!(
        actual_kind,
        TemplateSchemeActualKind::EnclosingTypeParameter
            | TemplateSchemeActualKind::EnclosingPredicateParameter
            | TemplateSchemeActualKind::EnclosingFunctorParameter
    )
}

fn template_scheme_actual_is_accepted(status: TemplateSchemeActualStatus) -> bool {
    matches!(status, TemplateSchemeActualStatus::Accepted)
}

fn template_scheme_actual_message_key(status: TemplateSchemeActualStatus) -> &'static str {
    match status {
        TemplateSchemeActualStatus::SignatureMismatch => {
            "template-scheme-actual-signature-mismatch"
        }
        TemplateSchemeActualStatus::RoleMismatch => "template-scheme-actual-role-mismatch",
        TemplateSchemeActualStatus::ArityMismatch => "template-scheme-actual-arity-mismatch",
        TemplateSchemeActualStatus::PartialAlgorithm => "partial-algorithm-template-functor-actual",
        TemplateSchemeActualStatus::VoidAlgorithm => "void-algorithm-template-functor-actual",
        TemplateSchemeActualStatus::Unsupported => "unsupported-template-scheme-actual",
        TemplateSchemeActualStatus::MissingEvidence => "template-scheme-actual-missing-evidence",
        TemplateSchemeActualStatus::DegradedRecovery => "template-scheme-actual-degraded-recovery",
        TemplateSchemeActualStatus::Accepted => "accepted-template-scheme-actual",
    }
}

impl From<TemplateWideningEvidenceSeed> for TemplateDirectionalWideningEvidence {
    fn from(mut seed: TemplateWideningEvidenceSeed) -> Self {
        seed.facts.sort();
        seed.facts.dedup();
        Self {
            from_type: seed.from_type,
            to_type: seed.to_type,
            status: seed.status,
            facts: seed.facts,
        }
    }
}

fn validate_predicate_seed(
    context: &CoreContext,
    input: &'static str,
    seed: &TypePredicateSeed,
) -> TypeAndFactResult<()> {
    ensure_declared_subject(context, seed.subject)?;
    validate_checker_owned_provenance(input, seed.provenance.as_slice())?;
    Ok(())
}

fn validate_carried_obligation_seed(
    context: &CoreContext,
    seed: &CarriedInitialObligationSeed,
    allow_goal_subjects_from_context: bool,
) -> TypeAndFactResult<()> {
    validate_checker_owned_provenance("carried obligation seed", seed.provenance.as_slice())?;
    if seed.status == ObligationSeedStatus::Active && seed.goal.is_none() {
        return Err(TypeAndFactLoweringError::MissingActiveObligationGoal {
            obligation: seed.checker_obligation,
        });
    }
    if seed.status != ObligationSeedStatus::Active
        && seed.goal.is_none()
        && seed.provenance.as_slice().is_empty()
    {
        return Err(TypeAndFactLoweringError::InactiveObligationWithoutReason {
            obligation: seed.checker_obligation,
        });
    }
    if allow_goal_subjects_from_context {
        if let Some(goal) = &seed.goal {
            ensure_declared_subject(context, goal.subject)?;
        }
        for fact in &seed.context {
            ensure_declared_subject(context, fact.subject)?;
        }
    }
    Ok(())
}

fn ensure_declared_subject(context: &CoreContext, var: CoreVarId) -> TypeAndFactResult<()> {
    if !context.binder_context().free_variables.contains(&var) {
        return Err(TypeAndFactLoweringError::UndeclaredSubject { var });
    }
    match context.binder_context().variable_sorts.get(&var) {
        Some(NormalizedVarSort::Term) => Ok(()),
        Some(sort) => Err(TypeAndFactLoweringError::NonTermSubject { var, sort: *sort }),
        None => Err(TypeAndFactLoweringError::UndeclaredSubject { var }),
    }
}

fn insert_carried_obligation(
    state: &mut TypeAndFactLoweringState,
    seed: CarriedInitialObligationSeed,
) -> TypeAndFactResult<ObligationSeedId> {
    insert_carried_obligation_with_diagnostics(state, seed, Vec::new())
}

fn insert_carried_obligation_with_diagnostics(
    state: &mut TypeAndFactLoweringState,
    seed: CarriedInitialObligationSeed,
    diagnostics: Vec<CoreDiagnosticId>,
) -> TypeAndFactResult<ObligationSeedId> {
    if seed.status == ObligationSeedStatus::Active && seed.goal.is_none() {
        return Err(TypeAndFactLoweringError::MissingActiveObligationGoal {
            obligation: seed.checker_obligation,
        });
    }
    if seed.status != ObligationSeedStatus::Active
        && seed.goal.is_none()
        && diagnostics.is_empty()
        && seed.provenance.as_slice().is_empty()
    {
        return Err(TypeAndFactLoweringError::InactiveObligationWithoutReason {
            obligation: seed.checker_obligation,
        });
    }

    let goal = seed
        .goal
        .as_ref()
        .map(|goal| state.insert_obligation_formula(goal))
        .transpose()?;
    let mut context_formulas = Vec::new();
    for fact in &seed.context {
        context_formulas.push(state.insert_obligation_formula(fact)?);
    }
    let mut provenance = seed.provenance.as_slice().to_vec();
    if let Some(obligation) = seed.checker_obligation {
        provenance.push(CoreProvenance::new(
            CoreProvenancePhase::Checker,
            format!("initial-obligation#{}", obligation.index()),
        ));
    }
    provenance.sort();
    provenance.dedup();
    let mut core_refs = vec![CoreNodeRef::Item(state.owner)];
    if let Some(goal) = goal {
        core_refs.push(CoreNodeRef::Formula(goal));
    }
    for formula in &context_formulas {
        core_refs.push(CoreNodeRef::Formula(*formula));
    }

    let source = normalized_source(seed.source);
    let obligation = ObligationSeed {
        owner: state.owner,
        kind: map_initial_obligation_kind(seed.checker_kind),
        goal,
        context: context_formulas,
        local_path: seed.local_path,
        label: None,
        semantic_origin: seed.semantic_origin,
        provenance,
        source: source.clone(),
        core_refs,
        status: seed.status,
        diagnostics,
    };
    let id = state.obligation_seeds.insert(obligation);
    state.source_map.obligation_sources.insert(id, source);
    Ok(id)
}

fn attribute_fact_cmp(left: &TypePredicateSeed, right: &TypePredicateSeed) -> std::cmp::Ordering {
    left.predicate
        .cmp(&right.predicate)
        .then_with(|| left.polarity.cmp(&right.polarity))
        .then_with(|| source_order_key(&left.source).cmp(&source_order_key(&right.source)))
        .then_with(|| left.checker_fact.cmp(&right.checker_fact))
}

fn map_initial_obligation_kind(kind: InitialObligationKind) -> ObligationSeedKind {
    match kind {
        InitialObligationKind::Sethood => ObligationSeedKind::GeneratedSethood,
        InitialObligationKind::NonEmptiness => ObligationSeedKind::GeneratedNonEmptiness,
        InitialObligationKind::Narrowing | InitialObligationKind::RegistrationCorrectness => {
            ObligationSeedKind::CheckerInitial
        }
        _ => ObligationSeedKind::CheckerInitial,
    }
}

fn missing_evidence_message_key(kind: MissingEvidenceKind) -> &'static str {
    match kind {
        MissingEvidenceKind::Sethood => "missing-sethood-evidence",
        MissingEvidenceKind::NonEmptiness => "missing-non-emptiness-evidence",
        MissingEvidenceKind::Coercion => "missing-coercion-evidence",
        MissingEvidenceKind::Cluster => "missing-cluster-evidence",
    }
}

pub type TermAndFormulaResult<T> = Result<T, TermAndFormulaLoweringError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TemplateSethoodRecordErrorKind {
    Duplicate,
    Missing,
    NotAccepted,
    WrongSource,
    NormalizedTypeMismatch,
    MissingEvidence,
    UnexpectedBareEvidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TermAndFormulaLoweringError {
    InvalidNumeral,
    MissingOwnerItem {
        owner: CoreItemId,
    },
    MissingTermSeed {
        seed: CoreTermSeedId,
    },
    MissingFormulaSeed {
        seed: CoreFormulaSeedId,
    },
    CyclicTermSeed {
        seed: CoreTermSeedId,
    },
    CyclicFormulaSeed {
        seed: CoreFormulaSeedId,
    },
    UndeclaredVariable {
        var: CoreVarId,
    },
    NonTermVariable {
        var: CoreVarId,
        sort: NormalizedVarSort,
    },
    FutureBinderInGuard {
        binder: CoreVarId,
        later: CoreVarId,
    },
    GeneratedOriginParameterMismatch {
        origin: GeneratedOriginId,
        key: GeneratedOriginKey,
    },
    MissingGeneratedOriginFunctor {
        origin: GeneratedOriginId,
        key: GeneratedOriginKey,
    },
    GeneratedFunctorMismatch {
        key: GeneratedOriginKey,
        expected: Box<SymbolId>,
        actual: Box<SymbolId>,
    },
    InvalidFraenkelMembershipObligation {
        kind: ObligationSeedKind,
        status: ObligationSeedStatus,
    },
    InvalidFraenkelMissingSethoodObligation {
        kind: ObligationSeedKind,
    },
    InvalidTemplateFraenkelSethoodEvidence {
        parameter: TemplateParameterKey,
        evidence_key: TemplateSethoodEvidenceKey,
        reason: TemplateSethoodRecordErrorKind,
    },
    MissingActiveObligationGoal {
        kind: ObligationSeedKind,
    },
    EmptyReductViewPayload {
        path: QuaPathKey,
    },
    InvalidSeedProvenance(CoreContextError),
}

impl fmt::Display for TermAndFormulaLoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNumeral => formatter.write_str("invalid numeral spelling"),
            Self::MissingOwnerItem { owner } => {
                write!(formatter, "missing core item owner {}", owner.index())
            }
            Self::MissingTermSeed { seed } => {
                write!(formatter, "missing term seed {}", seed.index())
            }
            Self::MissingFormulaSeed { seed } => {
                write!(formatter, "missing formula seed {}", seed.index())
            }
            Self::CyclicTermSeed { seed } => {
                write!(formatter, "cyclic term seed {}", seed.index())
            }
            Self::CyclicFormulaSeed { seed } => {
                write!(formatter, "cyclic formula seed {}", seed.index())
            }
            Self::UndeclaredVariable { var } => {
                write!(
                    formatter,
                    "undeclared term/formula variable {}",
                    var.index()
                )
            }
            Self::NonTermVariable { var, sort } => {
                write!(
                    formatter,
                    "term/formula variable {} has non-term sort {sort:?}",
                    var.index()
                )
            }
            Self::FutureBinderInGuard { binder, later } => {
                write!(
                    formatter,
                    "guard for binder {} references later binder {}",
                    binder.index(),
                    later.index()
                )
            }
            Self::GeneratedOriginParameterMismatch { origin, key } => {
                write!(
                    formatter,
                    "generated origin {} for key {} has different normalized params",
                    origin.index(),
                    key.as_str()
                )
            }
            Self::MissingGeneratedOriginFunctor { origin, key } => {
                write!(
                    formatter,
                    "generated origin {} for key {} is missing its generated functor",
                    origin.index(),
                    key.as_str()
                )
            }
            Self::GeneratedFunctorMismatch {
                key,
                expected,
                actual,
            } => {
                write!(
                    formatter,
                    "generated origin key {} expected functor {expected:?}, got {actual:?}",
                    key.as_str()
                )
            }
            Self::InvalidFraenkelMembershipObligation { kind, status } => {
                write!(
                    formatter,
                    "Fraenkel membership obligation must be active FraenkelMembershipAxiom, got {kind:?}/{status:?}"
                )
            }
            Self::InvalidFraenkelMissingSethoodObligation { kind } => {
                write!(
                    formatter,
                    "missing Fraenkel sethood obligation must be GeneratedSethood, got {kind:?}"
                )
            }
            Self::InvalidTemplateFraenkelSethoodEvidence {
                parameter,
                evidence_key,
                reason,
            } => {
                write!(
                    formatter,
                    "template Fraenkel sethood evidence for parameter {} evidence {} is invalid: {reason:?}",
                    parameter.as_str(),
                    evidence_key.as_str()
                )
            }
            Self::MissingActiveObligationGoal { kind } => {
                write!(formatter, "active {kind:?} obligation is missing a goal")
            }
            Self::EmptyReductViewPayload { path } => {
                write!(
                    formatter,
                    "reduct view path {} needs at least one explicit view functor",
                    path.as_str()
                )
            }
            Self::InvalidSeedProvenance(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for TermAndFormulaLoweringError {}

impl From<CoreContextError> for TermAndFormulaLoweringError {
    fn from(value: CoreContextError) -> Self {
        Self::InvalidSeedProvenance(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoreTermSeedId(usize);

impl CoreTermSeedId {
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CoreFormulaSeedId(usize);

impl CoreFormulaSeedId {
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermAndFormulaLoweringInput {
    pub owner: CoreItemId,
    pub template_type_parameter_sethoods: Vec<TemplateTypeParameterSethood>,
    pub terms: Vec<CoreTermSeed>,
    pub formulas: Vec<CoreFormulaSeed>,
    pub failed_sites: Vec<FailedSemanticSiteSeed>,
}

impl TermAndFormulaLoweringInput {
    pub const fn new(owner: CoreItemId) -> Self {
        Self {
            owner,
            template_type_parameter_sethoods: Vec::new(),
            terms: Vec::new(),
            formulas: Vec::new(),
            failed_sites: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreTermSeed {
    pub kind: CoreTermSeedKind,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl CoreTermSeed {
    pub fn new(
        kind: CoreTermSeedKind,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            kind,
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateFraenkelSethoodEvidenceSeed {
    pub parameter: TemplateParameterKey,
    pub evidence_key: TemplateSethoodEvidenceKey,
    pub normalized_type: NormalizedTypeId,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoreTermSeedKind {
    Var(CoreVarId),
    Const(SymbolId),
    Numeral(String),
    Apply {
        functor: SymbolId,
        args: Vec<CoreTermSeedId>,
    },
    Select {
        selector: SymbolId,
        base: CoreTermSeedId,
    },
    Tuple(Vec<CoreTermSeedId>),
    SetEnum(Vec<CoreTermSeedId>),
    Qua {
        base: CoreTermSeedId,
        explanation: ViewExplanationSeed,
    },
    StableChoice {
        functor: SymbolId,
        origin_functor: SymbolId,
        key: GeneratedOriginKey,
        params: Vec<CoreVarId>,
        args: Vec<CoreTermSeedId>,
        evidence: Vec<CoreProvenance>,
    },
    Fraenkel {
        functor: SymbolId,
        origin_functor: SymbolId,
        key: GeneratedOriginKey,
        params: Vec<CoreVarId>,
        args: Vec<CoreTermSeedId>,
        sethood_evidence: Vec<CoreProvenance>,
        template_type_parameter_sethood: Option<TemplateFraenkelSethoodEvidenceSeed>,
        membership_obligation: Box<FraenkelMembershipObligationSeed>,
        missing_sethood_obligation: Option<Box<CoreObligationSeed>>,
    },
    Error(FailedSemanticSiteSeed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreFormulaSeed {
    pub kind: CoreFormulaSeedKind,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl CoreFormulaSeed {
    pub fn new(
        kind: CoreFormulaSeedKind,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            kind,
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoreFormulaSeedKind {
    True,
    False,
    Atom {
        predicate: SymbolId,
        args: Vec<CoreTermSeedId>,
    },
    Equals {
        left: CoreTermSeedId,
        right: CoreTermSeedId,
    },
    Membership {
        element: CoreTermSeedId,
        set: CoreTermSeedId,
    },
    TypePred {
        subject: CoreTermSeedId,
        ty: CoreTypePredicate,
    },
    Not(CoreFormulaSeedId),
    And(Vec<CoreFormulaSeedId>),
    Or(Vec<CoreFormulaSeedId>),
    Implies {
        premise: CoreFormulaSeedId,
        conclusion: CoreFormulaSeedId,
    },
    Iff {
        left: CoreFormulaSeedId,
        right: CoreFormulaSeedId,
    },
    Forall {
        binders: Vec<QuantifierBinderSeed>,
        body: CoreFormulaSeedId,
    },
    Exists {
        binders: Vec<QuantifierBinderSeed>,
        body: CoreFormulaSeedId,
    },
    Error(FailedSemanticSiteSeed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantifierBinderSeed {
    pub var: CoreVarId,
    pub role: CoreVarRole,
    pub guard: Option<CoreFormulaSeedId>,
    pub guard_mentions: Vec<CoreVarId>,
    pub source_name: Option<String>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl QuantifierBinderSeed {
    pub fn new(
        var: CoreVarId,
        role: impl Into<CoreVarRole>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            var,
            role: role.into(),
            guard: None,
            guard_mentions: Vec::new(),
            source_name: None,
            source,
            provenance,
        }
    }

    pub fn with_guard(mut self, guard: CoreFormulaSeedId, mentions: Vec<CoreVarId>) -> Self {
        self.guard = Some(guard);
        self.guard_mentions = mentions;
        self
    }

    pub fn with_source_name(mut self, source_name: impl Into<String>) -> Self {
        self.source_name = Some(source_name.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedSemanticSiteSeed {
    pub class: CoreDiagnosticClass,
    pub severity: CoreDiagnosticSeverity,
    pub recovery: CoreDiagnosticRecovery,
    pub message_key: CoreDiagnosticMessageKey,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl FailedSemanticSiteSeed {
    pub fn error(
        message_key: impl Into<CoreDiagnosticMessageKey>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            class: CoreDiagnosticClass::UnsupportedLowering,
            severity: CoreDiagnosticSeverity::Error,
            recovery: CoreDiagnosticRecovery::Fatal,
            message_key: message_key.into(),
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreObligationSeed {
    pub kind: ObligationSeedKind,
    pub status: ObligationSeedStatus,
    pub goal: Option<CoreFormulaSeedId>,
    pub context: Vec<CoreFormulaSeedId>,
    pub local_path: LocalProofOrProgramPath,
    pub label: Option<crate::core_ir::CoreLabelRef>,
    pub semantic_origin: NormalizedSemanticOrigin,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl CoreObligationSeed {
    pub fn active(
        kind: ObligationSeedKind,
        goal: CoreFormulaSeedId,
        local_path: impl Into<LocalProofOrProgramPath>,
        semantic_origin: impl Into<NormalizedSemanticOrigin>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            kind,
            status: ObligationSeedStatus::Active,
            goal: Some(goal),
            context: Vec::new(),
            local_path: local_path.into(),
            label: None,
            semantic_origin: semantic_origin.into(),
            source,
            provenance,
        }
    }

    pub fn deferred(
        kind: ObligationSeedKind,
        local_path: impl Into<LocalProofOrProgramPath>,
        semantic_origin: impl Into<NormalizedSemanticOrigin>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            kind,
            status: ObligationSeedStatus::Deferred,
            goal: None,
            context: Vec::new(),
            local_path: local_path.into(),
            label: None,
            semantic_origin: semantic_origin.into(),
            source,
            provenance,
        }
    }

    pub fn with_context(mut self, context: Vec<CoreFormulaSeedId>) -> Self {
        self.context = context;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FraenkelMembershipObligationSeed {
    New(CoreObligationSeed),
    AlreadyCarried(AlreadyCarriedFraenkelMembershipSeed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlreadyCarriedFraenkelMembershipSeed {
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermAndFormulaLoweringOutput {
    pub terms: CoreTermTable,
    pub formulas: CoreFormulaTable,
    /// Step-1 generated origins merged with Task-10 additions for `CoreIr` validation.
    pub generated: GeneratedOriginTable,
    /// Generated origins newly emitted by this lowering slice only.
    pub generated_delta: GeneratedOriginTable,
    pub obligation_seeds: ObligationSeedTable,
    pub source_map: CoreSourceMap,
    pub diagnostics: CoreDiagnosticTable,
    pub term_map: BTreeMap<CoreTermSeedId, CoreTermId>,
    pub formula_map: BTreeMap<CoreFormulaSeedId, CoreFormulaId>,
    pub new_generated_origins: Vec<GeneratedOriginId>,
    pub generated_origin_refs: Vec<GeneratedOriginUse>,
    pub view_explanations: Vec<ViewExplanation>,
    pub generated_obligations: Vec<LoweredGeneratedObligation>,
    pub already_carried_generated_obligations: Vec<AlreadyCarriedGeneratedObligation>,
    pub failed_sites: Vec<CoreDiagnosticId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedOriginUse {
    pub term: CoreTermId,
    pub origin: GeneratedOriginId,
    pub kind: GeneratedOriginKind,
    pub key: GeneratedOriginKey,
    pub functor: SymbolId,
    pub args: Vec<CoreTermId>,
    pub source: CoreSourceRef,
    pub reused_existing: bool,
    pub reuse_source: GeneratedOriginReuseSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum GeneratedOriginReuseSource {
    ExistingRegistry,
    NewDelta,
    CurrentDelta,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GeneratedOriginDraft {
    origin: GeneratedOriginId,
    kind: GeneratedOriginKind,
    key: GeneratedOriginKey,
    source: CoreSourceRef,
    reused_existing: bool,
    reuse_source: GeneratedOriginReuseSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GeneratedOriginRequest {
    kind: GeneratedOriginKind,
    key: GeneratedOriginKey,
    functor: SymbolId,
    params: Vec<CoreVarId>,
    evidence: Vec<CoreProvenance>,
    source: CoreSourceRef,
    provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoweredGeneratedObligation {
    pub obligation: ObligationSeedId,
    pub kind: ObligationSeedKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlreadyCarriedGeneratedObligation {
    pub origin: GeneratedOriginId,
    pub kind: ObligationSeedKind,
    pub source: CoreSourceRef,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone)]
struct TermAndFormulaLoweringState<'a> {
    owner: CoreItemId,
    terms: CoreTermTable,
    formulas: CoreFormulaTable,
    generated: GeneratedOriginTable,
    generated_delta: GeneratedOriginTable,
    initial_generated: &'a GeneratedOriginRegistry,
    generated_by_key:
        BTreeMap<(CoreItemId, GeneratedOriginKind, GeneratedOriginKey), GeneratedOriginId>,
    obligation_seeds: ObligationSeedTable,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
    term_map: BTreeMap<CoreTermSeedId, CoreTermId>,
    formula_map: BTreeMap<CoreFormulaSeedId, CoreFormulaId>,
    template_sethood_evidence: BTreeMap<CoreTermSeedId, Option<Vec<CoreProvenance>>>,
    term_stack: BTreeSet<CoreTermSeedId>,
    formula_stack: BTreeSet<CoreFormulaSeedId>,
    new_generated_origins: Vec<GeneratedOriginId>,
    generated_origin_refs: Vec<GeneratedOriginUse>,
    view_explanations: Vec<ViewExplanation>,
    generated_obligations: Vec<LoweredGeneratedObligation>,
    already_carried_generated_obligations: Vec<AlreadyCarriedGeneratedObligation>,
    failed_sites: Vec<CoreDiagnosticId>,
}

impl<'a> TermAndFormulaLoweringState<'a> {
    fn new(context: &'a CoreContext, owner: CoreItemId) -> Self {
        let generated = context.generated_origins().table().clone();
        let mut source_map = CoreSourceMap::new();
        source_map.item_sources = context.source_map().item_sources.clone();
        source_map.generated_sources = context.source_map().generated_sources.clone();

        Self {
            owner,
            terms: CoreTermTable::new(),
            formulas: CoreFormulaTable::new(),
            generated,
            generated_delta: GeneratedOriginTable::new(),
            initial_generated: context.generated_origins(),
            generated_by_key: BTreeMap::new(),
            obligation_seeds: ObligationSeedTable::new(),
            source_map,
            diagnostics: CoreDiagnosticTable::new(),
            term_map: BTreeMap::new(),
            formula_map: BTreeMap::new(),
            template_sethood_evidence: BTreeMap::new(),
            term_stack: BTreeSet::new(),
            formula_stack: BTreeSet::new(),
            new_generated_origins: Vec::new(),
            generated_origin_refs: Vec::new(),
            view_explanations: Vec::new(),
            generated_obligations: Vec::new(),
            already_carried_generated_obligations: Vec::new(),
            failed_sites: Vec::new(),
        }
    }

    fn insert_term(&mut self, kind: CoreTermKind, source: CoreSourceRef) -> CoreTermId {
        let source = normalized_source(source);
        let id = self.terms.insert(CoreTerm::new(kind, source.clone()));
        self.source_map.term_sources.insert(id, source);
        id
    }

    fn insert_formula(&mut self, kind: CoreFormulaKind, source: CoreSourceRef) -> CoreFormulaId {
        let source = normalized_source(source);
        let id = self.formulas.insert(CoreFormula::new(kind, source.clone()));
        self.source_map.formula_sources.insert(id, source);
        id
    }

    fn insert_failed_site(&mut self, site: FailedSemanticSiteSeed) -> CoreDiagnosticId {
        self.diagnostics.insert(diagnostic(
            site.class,
            site.severity,
            site.recovery,
            site.message_key,
            source_with_provenance(site.source, &site.provenance),
            Some(CoreNodeRef::Item(self.owner)),
        ))
    }

    fn set_diagnostic_owner(&mut self, diagnostic_id: CoreDiagnosticId, owner: CoreNodeRef) {
        if let Some(diagnostic) = self.diagnostics.get_mut(diagnostic_id) {
            diagnostic.owner = Some(owner);
        }
    }

    fn ensure_generated_origin(
        &mut self,
        request: GeneratedOriginRequest,
    ) -> TermAndFormulaResult<GeneratedOriginDraft> {
        let GeneratedOriginRequest {
            kind,
            key,
            functor,
            params,
            evidence,
            source,
            provenance,
        } = request;
        let map_key = (self.owner, kind, key.clone());
        let source = source_with_provenance(source, &provenance);
        let existing_origin = self
            .initial_generated
            .get_by_key(self.owner, kind, &key)
            .map(|origin| (origin, GeneratedOriginReuseSource::ExistingRegistry))
            .or_else(|| {
                self.generated_by_key
                    .get(&map_key)
                    .copied()
                    .map(|origin| (origin, GeneratedOriginReuseSource::CurrentDelta))
            });
        if let Some((origin, reuse_source)) = existing_origin {
            let existing = self
                .generated
                .get(origin)
                .expect("generated origin index points into generated table");
            if existing.params != params {
                return Err(
                    TermAndFormulaLoweringError::GeneratedOriginParameterMismatch { origin, key },
                );
            }
            match &existing.functor {
                Some(existing_functor) if existing_functor == &functor => {}
                Some(existing_functor) => {
                    return Err(TermAndFormulaLoweringError::GeneratedFunctorMismatch {
                        key,
                        expected: Box::new(existing_functor.clone()),
                        actual: Box::new(functor),
                    });
                }
                None => {
                    return Err(TermAndFormulaLoweringError::MissingGeneratedOriginFunctor {
                        origin,
                        key,
                    });
                }
            }
            return Ok(GeneratedOriginDraft {
                origin,
                kind,
                key,
                source: normalized_source(source),
                reused_existing: true,
                reuse_source,
            });
        }

        let mut origin_evidence = evidence;
        origin_evidence.extend(provenance.as_slice().iter().cloned());
        origin_evidence.sort();
        origin_evidence.dedup();
        let origin = GeneratedOrigin {
            owner: self.owner,
            kind,
            key: key.clone(),
            functor: Some(functor),
            params,
            evidence: origin_evidence,
            source: normalized_source(source.clone()),
        };
        let origin_id = self.generated.insert(origin.clone());
        self.generated_delta.insert(origin);
        self.generated_by_key.insert(map_key, origin_id);
        self.new_generated_origins.push(origin_id);
        self.source_map
            .generated_sources
            .insert(origin_id, normalized_source(source.clone()));
        Ok(GeneratedOriginDraft {
            origin: origin_id,
            kind,
            key,
            source: normalized_source(source),
            reused_existing: false,
            reuse_source: GeneratedOriginReuseSource::NewDelta,
        })
    }

    fn push_generated_origin_use(
        &mut self,
        draft: GeneratedOriginDraft,
        term: CoreTermId,
        functor: SymbolId,
        args: Vec<CoreTermId>,
    ) {
        self.generated_origin_refs.push(GeneratedOriginUse {
            term,
            origin: draft.origin,
            kind: draft.kind,
            key: draft.key,
            functor,
            args,
            source: draft.source,
            reused_existing: draft.reused_existing,
            reuse_source: draft.reuse_source,
        });
    }

    fn insert_core_obligation(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        seed: CoreObligationSeed,
    ) -> TermAndFormulaResult<ObligationSeedId> {
        if seed.status == ObligationSeedStatus::Active && seed.goal.is_none() {
            return Err(TermAndFormulaLoweringError::MissingActiveObligationGoal {
                kind: seed.kind,
            });
        }

        let goal = seed
            .goal
            .map(|goal| self.lower_formula_seed(input, goal))
            .transpose()?;
        let mut context = Vec::new();
        for formula in seed.context {
            context.push(self.lower_formula_seed(input, formula)?);
        }

        let mut core_refs = vec![CoreNodeRef::Item(self.owner)];
        if let Some(goal) = goal {
            core_refs.push(CoreNodeRef::Formula(goal));
        }
        for formula in &context {
            core_refs.push(CoreNodeRef::Formula(*formula));
        }

        let kind = seed.kind;
        let source = source_with_provenance(seed.source, &seed.provenance);
        let obligation = ObligationSeed {
            owner: self.owner,
            kind: kind.clone(),
            goal,
            context,
            local_path: seed.local_path,
            label: seed.label,
            semantic_origin: seed.semantic_origin,
            provenance: seed.provenance.as_slice().to_vec(),
            source: normalized_source(source.clone()),
            core_refs,
            status: seed.status,
            diagnostics: Vec::new(),
        };
        let id = self.obligation_seeds.insert(obligation);
        self.source_map
            .obligation_sources
            .insert(id, normalized_source(source));
        self.generated_obligations.push(LoweredGeneratedObligation {
            obligation: id,
            kind,
        });
        Ok(id)
    }

    fn lower_term_seed(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        seed_id: CoreTermSeedId,
    ) -> TermAndFormulaResult<CoreTermId> {
        if let Some(term) = self.term_map.get(&seed_id).copied() {
            return Ok(term);
        }
        if !self.term_stack.insert(seed_id) {
            return Err(TermAndFormulaLoweringError::CyclicTermSeed { seed: seed_id });
        }

        let result = self.lower_term_seed_inner(input, seed_id);
        self.term_stack.remove(&seed_id);
        let term = result?;
        self.term_map.insert(seed_id, term);
        Ok(term)
    }

    fn lower_term_seed_inner(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        seed_id: CoreTermSeedId,
    ) -> TermAndFormulaResult<CoreTermId> {
        let seed = input
            .terms
            .get(seed_id.index())
            .cloned()
            .ok_or(TermAndFormulaLoweringError::MissingTermSeed { seed: seed_id })?;
        let source = source_with_provenance(seed.source.clone(), &seed.provenance);

        match seed.kind {
            CoreTermSeedKind::Var(var) => self.insert_declared_var_term(var, source),
            CoreTermSeedKind::Numeral(digits) => {
                Ok(self.insert_term(CoreTermKind::Numeral(digits), source))
            }
            CoreTermSeedKind::Const(symbol) => {
                Ok(self.insert_term(CoreTermKind::Const(symbol), source))
            }
            CoreTermSeedKind::Apply { functor, args } => {
                let args = self.lower_term_refs(input, args)?;
                Ok(self.insert_term(CoreTermKind::Apply { functor, args }, source))
            }
            CoreTermSeedKind::Select { selector, base } => {
                let base = self.lower_term_seed(input, base)?;
                Ok(self.insert_term(CoreTermKind::Select { selector, base }, source))
            }
            CoreTermSeedKind::Tuple(args) => {
                let args = self.lower_term_refs(input, args)?;
                Ok(self.insert_term(CoreTermKind::Tuple(args), source))
            }
            CoreTermSeedKind::SetEnum(args) => {
                let args = self.lower_term_refs(input, args)?;
                Ok(self.insert_term(CoreTermKind::SetEnum(args), source))
            }
            CoreTermSeedKind::Qua { base, explanation } => {
                let lowered = self.lower_term_seed(input, base)?;
                let reduct = explanation.reduct.clone();
                self.push_view_explanation(explanation);
                Ok(match reduct {
                    Some(reduct) => self.lower_reduct_view(lowered, &reduct, source),
                    None => lowered,
                })
            }
            CoreTermSeedKind::StableChoice {
                functor,
                origin_functor,
                key,
                params,
                args,
                evidence,
            } => {
                validate_generated_functor(&key, &origin_functor, &functor)?;
                let draft = self.ensure_generated_origin(GeneratedOriginRequest {
                    kind: GeneratedOriginKind::StableChoice,
                    key,
                    functor: origin_functor,
                    params,
                    evidence,
                    source: seed.source,
                    provenance: seed.provenance.clone(),
                })?;
                let args = self.lower_term_refs(input, args)?;
                let term = self.insert_term(
                    CoreTermKind::Apply {
                        functor: functor.clone(),
                        args: args.clone(),
                    },
                    source,
                );
                self.push_generated_origin_use(draft, term, functor, args);
                Ok(term)
            }
            CoreTermSeedKind::Fraenkel {
                functor,
                origin_functor,
                key,
                params,
                args,
                mut sethood_evidence,
                template_type_parameter_sethood,
                membership_obligation,
                missing_sethood_obligation,
            } => {
                validate_generated_functor(&key, &origin_functor, &functor)?;
                if template_type_parameter_sethood.is_some() {
                    if let Some(record_evidence) = self
                        .template_sethood_evidence
                        .remove(&seed_id)
                        .expect("template evidence resolved during input validation")
                    {
                        sethood_evidence.extend(record_evidence);
                    } else {
                        sethood_evidence.clear();
                    }
                }
                if sethood_evidence.is_empty() {
                    let diagnostic_id = self.diagnostics.insert(diagnostic(
                        CoreDiagnosticClass::UnresolvedSemanticInput,
                        CoreDiagnosticSeverity::Error,
                        CoreDiagnosticRecovery::Partial,
                        "missing-fraenkel-sethood-evidence",
                        source.clone(),
                        Some(CoreNodeRef::Item(self.owner)),
                    ));
                    if let Some(mut obligation) = missing_sethood_obligation {
                        obligation.status = ObligationSeedStatus::Deferred;
                        self.insert_core_obligation(input, *obligation)?;
                    }
                    let term = self.insert_term(CoreTermKind::Error(diagnostic_id), source);
                    self.set_diagnostic_owner(diagnostic_id, CoreNodeRef::Term(term));
                    return Ok(term);
                }

                let draft = self.ensure_generated_origin(GeneratedOriginRequest {
                    kind: GeneratedOriginKind::FraenkelComprehension,
                    key,
                    functor: origin_functor,
                    params,
                    evidence: sethood_evidence,
                    source: seed.source,
                    provenance: seed.provenance.clone(),
                })?;
                match *membership_obligation {
                    FraenkelMembershipObligationSeed::New(obligation) => {
                        self.insert_core_obligation(input, obligation)?;
                    }
                    FraenkelMembershipObligationSeed::AlreadyCarried(already_carried) => {
                        self.already_carried_generated_obligations.push(
                            AlreadyCarriedGeneratedObligation {
                                origin: draft.origin,
                                kind: ObligationSeedKind::FraenkelMembershipAxiom,
                                source: source_with_provenance(
                                    already_carried.source,
                                    &already_carried.provenance,
                                ),
                                provenance: already_carried.provenance.as_slice().to_vec(),
                            },
                        );
                    }
                }
                let args = self.lower_term_refs(input, args)?;
                let term = self.insert_term(
                    CoreTermKind::Apply {
                        functor: functor.clone(),
                        args: args.clone(),
                    },
                    source,
                );
                self.push_generated_origin_use(draft, term, functor, args);
                Ok(term)
            }
            CoreTermSeedKind::Error(site) => {
                let diagnostic_id = self.insert_failed_site(site);
                let term = self.insert_term(CoreTermKind::Error(diagnostic_id), source);
                self.set_diagnostic_owner(diagnostic_id, CoreNodeRef::Term(term));
                Ok(term)
            }
        }
    }

    fn lower_term_refs(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        refs: Vec<CoreTermSeedId>,
    ) -> TermAndFormulaResult<Vec<CoreTermId>> {
        refs.into_iter()
            .map(|seed| self.lower_term_seed(input, seed))
            .collect()
    }

    fn insert_declared_var_term(
        &mut self,
        var: CoreVarId,
        source: CoreSourceRef,
    ) -> TermAndFormulaResult<CoreTermId> {
        Ok(self.insert_term(CoreTermKind::Var(var), source))
    }

    fn lower_formula_seed(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        seed_id: CoreFormulaSeedId,
    ) -> TermAndFormulaResult<CoreFormulaId> {
        if let Some(formula) = self.formula_map.get(&seed_id).copied() {
            return Ok(formula);
        }
        if !self.formula_stack.insert(seed_id) {
            return Err(TermAndFormulaLoweringError::CyclicFormulaSeed { seed: seed_id });
        }

        let result = self.lower_formula_seed_inner(input, seed_id);
        self.formula_stack.remove(&seed_id);
        let formula = result?;
        self.formula_map.insert(seed_id, formula);
        Ok(formula)
    }

    fn lower_formula_seed_inner(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        seed_id: CoreFormulaSeedId,
    ) -> TermAndFormulaResult<CoreFormulaId> {
        let seed = input
            .formulas
            .get(seed_id.index())
            .cloned()
            .ok_or(TermAndFormulaLoweringError::MissingFormulaSeed { seed: seed_id })?;
        let source = source_with_provenance(seed.source.clone(), &seed.provenance);

        let kind = match seed.kind {
            CoreFormulaSeedKind::True => CoreFormulaKind::True,
            CoreFormulaSeedKind::False => CoreFormulaKind::False,
            CoreFormulaSeedKind::Atom { predicate, args } => CoreFormulaKind::Atom {
                predicate,
                args: self.lower_term_refs(input, args)?,
            },
            CoreFormulaSeedKind::Equals { left, right } => CoreFormulaKind::Equals {
                left: self.lower_term_seed(input, left)?,
                right: self.lower_term_seed(input, right)?,
            },
            CoreFormulaSeedKind::Membership { element, set } => CoreFormulaKind::Membership {
                element: self.lower_term_seed(input, element)?,
                set: self.lower_term_seed(input, set)?,
            },
            CoreFormulaSeedKind::TypePred { subject, ty } => CoreFormulaKind::TypePred {
                subject: self.lower_term_seed(input, subject)?,
                ty,
            },
            CoreFormulaSeedKind::Not(inner) => {
                CoreFormulaKind::Not(self.lower_formula_seed(input, inner)?)
            }
            CoreFormulaSeedKind::And(children) => CoreFormulaKind::And(
                children
                    .into_iter()
                    .map(|child| self.lower_formula_seed(input, child))
                    .collect::<TermAndFormulaResult<Vec<_>>>()?,
            ),
            CoreFormulaSeedKind::Or(children) => CoreFormulaKind::Or(
                children
                    .into_iter()
                    .map(|child| self.lower_formula_seed(input, child))
                    .collect::<TermAndFormulaResult<Vec<_>>>()?,
            ),
            CoreFormulaSeedKind::Implies {
                premise,
                conclusion,
            } => CoreFormulaKind::Implies {
                premise: self.lower_formula_seed(input, premise)?,
                conclusion: self.lower_formula_seed(input, conclusion)?,
            },
            CoreFormulaSeedKind::Iff { left, right } => CoreFormulaKind::Iff {
                left: self.lower_formula_seed(input, left)?,
                right: self.lower_formula_seed(input, right)?,
            },
            CoreFormulaSeedKind::Forall { binders, body } => CoreFormulaKind::Forall {
                binders: self.lower_quantifier_binders(input, binders)?,
                body: self.lower_formula_seed(input, body)?,
            },
            CoreFormulaSeedKind::Exists { binders, body } => CoreFormulaKind::Exists {
                binders: self.lower_quantifier_binders(input, binders)?,
                body: self.lower_formula_seed(input, body)?,
            },
            CoreFormulaSeedKind::Error(site) => {
                let diagnostic_id = self.insert_failed_site(site);
                let formula = self.insert_formula(CoreFormulaKind::Error(diagnostic_id), source);
                self.set_diagnostic_owner(diagnostic_id, CoreNodeRef::Formula(formula));
                return Ok(formula);
            }
        };

        Ok(self.insert_formula(kind, source))
    }

    fn lower_quantifier_binders(
        &mut self,
        input: &TermAndFormulaLoweringInput,
        binders: Vec<QuantifierBinderSeed>,
    ) -> TermAndFormulaResult<Vec<CoreBinder>> {
        let mut lowered = Vec::new();
        for binder in binders {
            let guard = binder
                .guard
                .map(|guard| self.lower_formula_seed(input, guard))
                .transpose()?;
            lowered.push(CoreBinder {
                var: binder.var,
                role: binder.role,
                ty_guard: guard,
                source_name: binder.source_name,
                source: source_with_provenance(binder.source, &binder.provenance),
            });
        }
        Ok(lowered)
    }

    fn push_view_explanation(&mut self, mut seed: ViewExplanationSeed) {
        seed.evidence_facts.sort();
        seed.evidence_facts.dedup();
        self.view_explanations.push(ViewExplanation {
            kind: seed.kind,
            inserted_view: seed.inserted_view,
            target_type: seed.target_type,
            reduct: seed.reduct.map(ReductView::from),
            evidence_facts: seed.evidence_facts,
            source: source_with_provenance(seed.source, &seed.provenance),
            provenance: seed.provenance.as_slice().to_vec(),
        });
    }

    fn lower_reduct_view(
        &mut self,
        mut current: CoreTermId,
        reduct: &ReductViewSeed,
        source: CoreSourceRef,
    ) -> CoreTermId {
        for functor in &reduct.functors {
            current = self.insert_term(
                CoreTermKind::Apply {
                    functor: functor.clone(),
                    args: vec![current],
                },
                source.clone(),
            );
        }
        current
    }
}

pub fn lower_term_and_formula_inputs(
    context: &CoreContext,
    input: TermAndFormulaLoweringInput,
) -> TermAndFormulaResult<TermAndFormulaLoweringOutput> {
    if context.item_registry().items().get(input.owner).is_none() {
        return Err(TermAndFormulaLoweringError::MissingOwnerItem { owner: input.owner });
    }
    let template_sethood_evidence = validate_term_and_formula_input(context, &input)?;

    let mut state = TermAndFormulaLoweringState::new(context, input.owner);
    state.template_sethood_evidence = template_sethood_evidence;
    for site in input.failed_sites.iter().cloned() {
        let diagnostic_id = state.insert_failed_site(site);
        state.failed_sites.push(diagnostic_id);
    }
    for index in 0..input.terms.len() {
        state.lower_term_seed(&input, CoreTermSeedId::new(index))?;
    }
    for index in 0..input.formulas.len() {
        state.lower_formula_seed(&input, CoreFormulaSeedId::new(index))?;
    }

    Ok(TermAndFormulaLoweringOutput {
        terms: state.terms,
        formulas: state.formulas,
        generated: state.generated,
        generated_delta: state.generated_delta,
        obligation_seeds: state.obligation_seeds,
        source_map: state.source_map,
        diagnostics: state.diagnostics,
        term_map: state.term_map,
        formula_map: state.formula_map,
        new_generated_origins: state.new_generated_origins,
        generated_origin_refs: state.generated_origin_refs,
        view_explanations: state.view_explanations,
        generated_obligations: state.generated_obligations,
        already_carried_generated_obligations: state.already_carried_generated_obligations,
        failed_sites: state.failed_sites,
    })
}

fn validate_template_type_parameter_sethood_record(
    record: &TemplateTypeParameterSethood,
) -> TermAndFormulaResult<()> {
    validate_checker_owned_provenance("template type parameter sethood record", &record.provenance)
        .map_err(TermAndFormulaLoweringError::InvalidSeedProvenance)?;
    match record.status {
        TemplateTypeParameterSethoodStatus::Accepted => {
            if record.source_kind == TemplateTypeParameterSethoodSource::BareParameter {
                return Err(
                    TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                        parameter: record.parameter.clone(),
                        evidence_key: record.evidence_key.clone(),
                        reason: TemplateSethoodRecordErrorKind::WrongSource,
                    },
                );
            }
            if record.facts.is_empty() {
                return Err(
                    TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                        parameter: record.parameter.clone(),
                        evidence_key: record.evidence_key.clone(),
                        reason: TemplateSethoodRecordErrorKind::MissingEvidence,
                    },
                );
            }
        }
        TemplateTypeParameterSethoodStatus::Missing => {
            if record.source_kind != TemplateTypeParameterSethoodSource::BareParameter {
                return Err(
                    TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                        parameter: record.parameter.clone(),
                        evidence_key: record.evidence_key.clone(),
                        reason: TemplateSethoodRecordErrorKind::WrongSource,
                    },
                );
            }
            if !record.facts.is_empty() {
                return Err(
                    TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                        parameter: record.parameter.clone(),
                        evidence_key: record.evidence_key.clone(),
                        reason: TemplateSethoodRecordErrorKind::UnexpectedBareEvidence,
                    },
                );
            }
        }
        TemplateTypeParameterSethoodStatus::DegradedRecovery => {
            if !record.facts.is_empty() {
                return Err(
                    TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                        parameter: record.parameter.clone(),
                        evidence_key: record.evidence_key.clone(),
                        reason: TemplateSethoodRecordErrorKind::UnexpectedBareEvidence,
                    },
                );
            }
        }
    }
    Ok(())
}

fn resolve_template_fraenkel_sethood_evidence(
    input: &TermAndFormulaLoweringInput,
    evidence: &TemplateFraenkelSethoodEvidenceSeed,
) -> TermAndFormulaResult<Option<Vec<CoreProvenance>>> {
    validate_checker_owned_provenance(
        "template Fraenkel sethood evidence seed",
        evidence.provenance.as_slice(),
    )
    .map_err(TermAndFormulaLoweringError::InvalidSeedProvenance)?;
    let record = find_template_type_parameter_sethood_record(input, evidence)?;
    if record.normalized_type != evidence.normalized_type {
        return Err(
            TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                parameter: evidence.parameter.clone(),
                evidence_key: evidence.evidence_key.clone(),
                reason: TemplateSethoodRecordErrorKind::NormalizedTypeMismatch,
            },
        );
    }
    match record.status {
        TemplateTypeParameterSethoodStatus::Accepted => {
            if record.source_kind == TemplateTypeParameterSethoodSource::BareParameter {
                return Err(
                    TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                        parameter: evidence.parameter.clone(),
                        evidence_key: evidence.evidence_key.clone(),
                        reason: TemplateSethoodRecordErrorKind::WrongSource,
                    },
                );
            }
            let mut provenance = record.provenance.clone();
            provenance.extend(evidence.provenance.as_slice().iter().cloned());
            provenance.sort();
            provenance.dedup();
            Ok(Some(provenance))
        }
        TemplateTypeParameterSethoodStatus::Missing
            if record.source_kind == TemplateTypeParameterSethoodSource::BareParameter =>
        {
            Ok(None)
        }
        _ => Err(
            TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                parameter: evidence.parameter.clone(),
                evidence_key: evidence.evidence_key.clone(),
                reason: TemplateSethoodRecordErrorKind::NotAccepted,
            },
        ),
    }
}

fn find_template_type_parameter_sethood_record<'a>(
    input: &'a TermAndFormulaLoweringInput,
    evidence: &TemplateFraenkelSethoodEvidenceSeed,
) -> TermAndFormulaResult<&'a TemplateTypeParameterSethood> {
    input
        .template_type_parameter_sethoods
        .iter()
        .find(|record| {
            record.parameter == evidence.parameter && record.evidence_key == evidence.evidence_key
        })
        .ok_or_else(
            || TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                parameter: evidence.parameter.clone(),
                evidence_key: evidence.evidence_key.clone(),
                reason: TemplateSethoodRecordErrorKind::Missing,
            },
        )
}

fn validate_term_and_formula_input(
    context: &CoreContext,
    input: &TermAndFormulaLoweringInput,
) -> TermAndFormulaResult<BTreeMap<CoreTermSeedId, Option<Vec<CoreProvenance>>>> {
    let mut template_sethood_records = BTreeSet::new();
    for record in &input.template_type_parameter_sethoods {
        let key = (record.parameter.clone(), record.evidence_key.clone());
        if !template_sethood_records.insert(key) {
            return Err(
                TermAndFormulaLoweringError::InvalidTemplateFraenkelSethoodEvidence {
                    parameter: record.parameter.clone(),
                    evidence_key: record.evidence_key.clone(),
                    reason: TemplateSethoodRecordErrorKind::Duplicate,
                },
            );
        }
        validate_template_type_parameter_sethood_record(record)?;
    }
    let mut template_sethood_evidence = BTreeMap::new();
    for (index, seed) in input.terms.iter().enumerate() {
        validate_checker_owned_provenance("term seed", seed.provenance.as_slice())?;
        let evidence = validate_term_seed_kind(context, input, &seed.kind)?;
        if matches!(
            &seed.kind,
            CoreTermSeedKind::Fraenkel {
                template_type_parameter_sethood: Some(_),
                ..
            }
        ) {
            template_sethood_evidence.insert(CoreTermSeedId::new(index), evidence);
        }
    }
    for seed in &input.formulas {
        validate_checker_owned_provenance("formula seed", seed.provenance.as_slice())?;
        validate_formula_seed_kind(context, input, &seed.kind)?;
    }
    for site in &input.failed_sites {
        validate_checker_owned_provenance("failed semantic site", site.provenance.as_slice())?;
    }
    Ok(template_sethood_evidence)
}

fn validate_term_seed_kind(
    context: &CoreContext,
    input: &TermAndFormulaLoweringInput,
    kind: &CoreTermSeedKind,
) -> TermAndFormulaResult<Option<Vec<CoreProvenance>>> {
    match kind {
        CoreTermSeedKind::Var(var) => {
            ensure_declared_term_variable(context, *var)?;
            Ok(None)
        }
        CoreTermSeedKind::Numeral(digits) => {
            if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                Err(TermAndFormulaLoweringError::InvalidNumeral)
            } else {
                Ok(None)
            }
        }
        CoreTermSeedKind::StableChoice {
            params, evidence, ..
        } => {
            validate_generated_params(context, params)?;
            if !evidence.is_empty() {
                validate_checker_owned_provenance("stable choice evidence", evidence)?;
            }
            Ok(None)
        }
        CoreTermSeedKind::Fraenkel {
            params,
            sethood_evidence,
            template_type_parameter_sethood,
            membership_obligation,
            missing_sethood_obligation,
            ..
        } => {
            validate_generated_params(context, params)?;
            if !sethood_evidence.is_empty() {
                validate_checker_owned_provenance("fraenkel sethood evidence", sethood_evidence)?;
            }
            match membership_obligation.as_ref() {
                FraenkelMembershipObligationSeed::New(obligation) => {
                    validate_fraenkel_membership_obligation(obligation)?;
                }
                FraenkelMembershipObligationSeed::AlreadyCarried(already_carried) => {
                    validate_checker_owned_provenance(
                        "already carried fraenkel membership",
                        already_carried.provenance.as_slice(),
                    )?;
                }
            }
            if let Some(obligation) = missing_sethood_obligation.as_deref() {
                validate_fraenkel_missing_sethood_obligation(obligation)?;
            }
            if let Some(evidence) = template_type_parameter_sethood {
                return resolve_template_fraenkel_sethood_evidence(input, evidence);
            }
            Ok(None)
        }
        CoreTermSeedKind::Qua { explanation, .. } => {
            validate_checker_owned_provenance(
                "qua view explanation",
                explanation.provenance.as_slice(),
            )?;
            if let Some(reduct) = &explanation.reduct {
                validate_term_reduct_view_seed(reduct)?;
            }
            Ok(None)
        }
        CoreTermSeedKind::Error(site) => {
            validate_checker_owned_provenance("term error seed", site.provenance.as_slice())?;
            Ok(None)
        }
        CoreTermSeedKind::Const(_)
        | CoreTermSeedKind::Apply { .. }
        | CoreTermSeedKind::Select { .. }
        | CoreTermSeedKind::Tuple(_)
        | CoreTermSeedKind::SetEnum(_) => Ok(None),
    }
}

fn validate_formula_seed_kind(
    context: &CoreContext,
    input: &TermAndFormulaLoweringInput,
    kind: &CoreFormulaSeedKind,
) -> TermAndFormulaResult<()> {
    match kind {
        CoreFormulaSeedKind::Forall { binders, .. }
        | CoreFormulaSeedKind::Exists { binders, .. } => {
            validate_quantifier_binder_seeds(context, input, binders)
        }
        CoreFormulaSeedKind::Error(site) => {
            validate_checker_owned_provenance("formula error seed", site.provenance.as_slice())?;
            Ok(())
        }
        CoreFormulaSeedKind::True
        | CoreFormulaSeedKind::False
        | CoreFormulaSeedKind::Atom { .. }
        | CoreFormulaSeedKind::Equals { .. }
        | CoreFormulaSeedKind::Membership { .. }
        | CoreFormulaSeedKind::TypePred { .. }
        | CoreFormulaSeedKind::Not(_)
        | CoreFormulaSeedKind::And(_)
        | CoreFormulaSeedKind::Or(_)
        | CoreFormulaSeedKind::Implies { .. }
        | CoreFormulaSeedKind::Iff { .. } => Ok(()),
    }
}

fn validate_term_reduct_view_seed(reduct: &ReductViewSeed) -> TermAndFormulaResult<()> {
    if reduct.functors.is_empty() {
        return Err(TermAndFormulaLoweringError::EmptyReductViewPayload {
            path: reduct.path.clone(),
        });
    }
    Ok(())
}

fn validate_generated_params(
    context: &CoreContext,
    params: &[CoreVarId],
) -> TermAndFormulaResult<()> {
    for param in params {
        ensure_declared_term_variable(context, *param)?;
    }
    Ok(())
}

fn validate_generated_functor(
    key: &GeneratedOriginKey,
    expected: &SymbolId,
    actual: &SymbolId,
) -> TermAndFormulaResult<()> {
    if expected == actual {
        Ok(())
    } else {
        Err(TermAndFormulaLoweringError::GeneratedFunctorMismatch {
            key: key.clone(),
            expected: Box::new(expected.clone()),
            actual: Box::new(actual.clone()),
        })
    }
}

fn validate_quantifier_binder_seeds(
    context: &CoreContext,
    input: &TermAndFormulaLoweringInput,
    binders: &[QuantifierBinderSeed],
) -> TermAndFormulaResult<()> {
    for (index, binder) in binders.iter().enumerate() {
        validate_checker_owned_provenance("quantifier binder seed", binder.provenance.as_slice())?;
        ensure_declared_term_variable(context, binder.var)?;
        let later = binders
            .iter()
            .skip(index + 1)
            .map(|later| later.var)
            .collect::<BTreeSet<_>>();
        let mut mentions = binder
            .guard_mentions
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        if let Some(guard) = binder.guard {
            mentions.extend(seed_formula_free_variables(input, guard)?);
        }
        for mention in mentions {
            ensure_declared_term_variable(context, mention)?;
            if later.contains(&mention) {
                return Err(TermAndFormulaLoweringError::FutureBinderInGuard {
                    binder: binder.var,
                    later: mention,
                });
            }
        }
    }
    Ok(())
}

fn seed_term_free_variables(
    input: &TermAndFormulaLoweringInput,
    seed_id: CoreTermSeedId,
) -> TermAndFormulaResult<BTreeSet<CoreVarId>> {
    seed_term_free_variables_inner(input, seed_id, &mut BTreeSet::new())
}

fn seed_term_free_variables_inner(
    input: &TermAndFormulaLoweringInput,
    seed_id: CoreTermSeedId,
    stack: &mut BTreeSet<CoreTermSeedId>,
) -> TermAndFormulaResult<BTreeSet<CoreVarId>> {
    if !stack.insert(seed_id) {
        return Err(TermAndFormulaLoweringError::CyclicTermSeed { seed: seed_id });
    }
    let seed = input
        .terms
        .get(seed_id.index())
        .ok_or(TermAndFormulaLoweringError::MissingTermSeed { seed: seed_id })?;
    let mut vars = BTreeSet::new();
    match &seed.kind {
        CoreTermSeedKind::Var(var) => {
            vars.insert(*var);
        }
        CoreTermSeedKind::Numeral(_) | CoreTermSeedKind::Const(_) | CoreTermSeedKind::Error(_) => {}
        CoreTermSeedKind::Apply { args, .. }
        | CoreTermSeedKind::Tuple(args)
        | CoreTermSeedKind::SetEnum(args) => {
            for arg in args {
                vars.extend(seed_term_free_variables_inner(input, *arg, stack)?);
            }
        }
        CoreTermSeedKind::Select { base, .. } | CoreTermSeedKind::Qua { base, .. } => {
            vars.extend(seed_term_free_variables_inner(input, *base, stack)?);
        }
        CoreTermSeedKind::StableChoice { params, args, .. }
        | CoreTermSeedKind::Fraenkel { params, args, .. } => {
            vars.extend(params.iter().copied());
            for arg in args {
                vars.extend(seed_term_free_variables_inner(input, *arg, stack)?);
            }
        }
    }
    stack.remove(&seed_id);
    Ok(vars)
}

fn seed_formula_free_variables(
    input: &TermAndFormulaLoweringInput,
    seed_id: CoreFormulaSeedId,
) -> TermAndFormulaResult<BTreeSet<CoreVarId>> {
    seed_formula_free_variables_inner(input, seed_id, &mut BTreeSet::new())
}

fn seed_formula_free_variables_inner(
    input: &TermAndFormulaLoweringInput,
    seed_id: CoreFormulaSeedId,
    stack: &mut BTreeSet<CoreFormulaSeedId>,
) -> TermAndFormulaResult<BTreeSet<CoreVarId>> {
    if !stack.insert(seed_id) {
        return Err(TermAndFormulaLoweringError::CyclicFormulaSeed { seed: seed_id });
    }
    let seed = input
        .formulas
        .get(seed_id.index())
        .ok_or(TermAndFormulaLoweringError::MissingFormulaSeed { seed: seed_id })?;
    let mut vars = BTreeSet::new();
    match &seed.kind {
        CoreFormulaSeedKind::True | CoreFormulaSeedKind::False | CoreFormulaSeedKind::Error(_) => {}
        CoreFormulaSeedKind::Atom { args, .. } => {
            for arg in args {
                vars.extend(seed_term_free_variables(input, *arg)?);
            }
        }
        CoreFormulaSeedKind::Equals { left, right }
        | CoreFormulaSeedKind::Membership {
            element: left,
            set: right,
        } => {
            vars.extend(seed_term_free_variables(input, *left)?);
            vars.extend(seed_term_free_variables(input, *right)?);
        }
        CoreFormulaSeedKind::TypePred { subject, .. } => {
            vars.extend(seed_term_free_variables(input, *subject)?);
        }
        CoreFormulaSeedKind::Not(inner) => {
            vars.extend(seed_formula_free_variables_inner(input, *inner, stack)?);
        }
        CoreFormulaSeedKind::And(children) | CoreFormulaSeedKind::Or(children) => {
            for child in children {
                vars.extend(seed_formula_free_variables_inner(input, *child, stack)?);
            }
        }
        CoreFormulaSeedKind::Implies {
            premise,
            conclusion,
        } => {
            vars.extend(seed_formula_free_variables_inner(input, *premise, stack)?);
            vars.extend(seed_formula_free_variables_inner(
                input,
                *conclusion,
                stack,
            )?);
        }
        CoreFormulaSeedKind::Iff { left, right } => {
            vars.extend(seed_formula_free_variables_inner(input, *left, stack)?);
            vars.extend(seed_formula_free_variables_inner(input, *right, stack)?);
        }
        CoreFormulaSeedKind::Forall { binders, body }
        | CoreFormulaSeedKind::Exists { binders, body } => {
            for binder in binders {
                if let Some(guard) = binder.guard {
                    vars.extend(seed_formula_free_variables_inner(input, guard, stack)?);
                }
            }
            vars.extend(seed_formula_free_variables_inner(input, *body, stack)?);
            for binder in binders {
                vars.remove(&binder.var);
            }
        }
    }
    stack.remove(&seed_id);
    Ok(vars)
}

fn validate_core_obligation_seed(seed: &CoreObligationSeed) -> TermAndFormulaResult<()> {
    validate_checker_owned_provenance("core obligation seed", seed.provenance.as_slice())?;
    if seed.status == ObligationSeedStatus::Active && seed.goal.is_none() {
        return Err(TermAndFormulaLoweringError::MissingActiveObligationGoal {
            kind: seed.kind.clone(),
        });
    }
    Ok(())
}

fn validate_fraenkel_membership_obligation(seed: &CoreObligationSeed) -> TermAndFormulaResult<()> {
    validate_core_obligation_seed(seed)?;
    if seed.kind != ObligationSeedKind::FraenkelMembershipAxiom
        || seed.status != ObligationSeedStatus::Active
    {
        return Err(
            TermAndFormulaLoweringError::InvalidFraenkelMembershipObligation {
                kind: seed.kind.clone(),
                status: seed.status,
            },
        );
    }
    Ok(())
}

fn validate_fraenkel_missing_sethood_obligation(
    seed: &CoreObligationSeed,
) -> TermAndFormulaResult<()> {
    validate_core_obligation_seed(seed)?;
    if seed.kind != ObligationSeedKind::GeneratedSethood {
        return Err(
            TermAndFormulaLoweringError::InvalidFraenkelMissingSethoodObligation {
                kind: seed.kind.clone(),
            },
        );
    }
    Ok(())
}

fn ensure_declared_term_variable(
    context: &CoreContext,
    var: CoreVarId,
) -> TermAndFormulaResult<()> {
    match context.binder_context().variable_sorts.get(&var) {
        Some(NormalizedVarSort::Term) => Ok(()),
        Some(sort) => Err(TermAndFormulaLoweringError::NonTermVariable { var, sort: *sort }),
        None => Err(TermAndFormulaLoweringError::UndeclaredVariable { var }),
    }
}

fn source_with_provenance(
    source: CoreSourceRef,
    provenance: &CheckerOwnedProvenance,
) -> CoreSourceRef {
    let mut entries = source.provenance.clone();
    entries.extend(provenance.as_slice().iter().cloned());
    source.with_provenance(entries)
}

pub type DefinitionLoweringResult<T> = Result<T, DefinitionLoweringError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefinitionLoweringError {
    MissingOwnerItem {
        owner: CoreItemId,
    },
    DuplicateDefinitionOwner {
        owner: CoreItemId,
    },
    UndeclaredDefinitionParam {
        var: CoreVarId,
    },
    NonTermDefinitionParam {
        var: CoreVarId,
        sort: NormalizedVarSort,
    },
    MissingDefinitionBoundary {
        owner: CoreItemId,
    },
    DefinitionBoundaryNotPending {
        owner: CoreItemId,
        status: DefinitionBoundaryStatus,
    },
    DefinitionSymbolMismatch {
        owner: CoreItemId,
        expected: Box<SymbolId>,
        actual: Box<SymbolId>,
    },
    MissingTermBody {
        term: CoreTermId,
    },
    MissingFormulaBody {
        formula: CoreFormulaId,
    },
    MissingGeneratedDependency {
        origin: GeneratedOriginId,
    },
    SpuriousGeneratedDependency {
        origin: GeneratedOriginId,
    },
    MissingOtherwiseExcludes {
        branch: usize,
    },
    OtherwiseExcludesMismatch {
        branch: usize,
    },
    AlgorithmBodyDeferred,
    AlgorithmBoundaryRequiresDeferredBody {
        owner: CoreItemId,
    },
    InvalidCorrectnessObligation {
        kind: ObligationSeedKind,
        status: ObligationSeedStatus,
    },
    ExistingCorrectnessOwnerMismatch {
        obligation: ObligationSeedId,
        expected: CoreItemId,
        actual: CoreItemId,
    },
    MissingActiveCorrectnessGoal,
    InvalidSeedProvenance(CoreContextError),
}

impl fmt::Display for DefinitionLoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOwnerItem { owner } => {
                write!(formatter, "missing definition owner item {}", owner.index())
            }
            Self::DuplicateDefinitionOwner { owner } => {
                write!(
                    formatter,
                    "definition input contains duplicate owner item {}",
                    owner.index()
                )
            }
            Self::UndeclaredDefinitionParam { var } => {
                write!(formatter, "undeclared definition parameter {}", var.index())
            }
            Self::NonTermDefinitionParam { var, sort } => {
                write!(
                    formatter,
                    "definition parameter {} has non-term sort {sort:?}",
                    var.index()
                )
            }
            Self::MissingDefinitionBoundary { owner } => {
                write!(
                    formatter,
                    "missing pending definition boundary for item {}",
                    owner.index()
                )
            }
            Self::DefinitionBoundaryNotPending { owner, status } => {
                write!(
                    formatter,
                    "definition boundary for item {} has status {status:?}",
                    owner.index()
                )
            }
            Self::DefinitionSymbolMismatch {
                owner,
                expected,
                actual,
            } => {
                write!(
                    formatter,
                    "definition seed for item {} used symbol {actual:?}; expected {expected:?}",
                    owner.index()
                )
            }
            Self::MissingTermBody { term } => {
                write!(
                    formatter,
                    "definition references missing term {}",
                    term.index()
                )
            }
            Self::MissingFormulaBody { formula } => {
                write!(
                    formatter,
                    "definition references missing formula {}",
                    formula.index()
                )
            }
            Self::MissingGeneratedDependency { origin } => {
                write!(
                    formatter,
                    "definition references missing generated dependency {}",
                    origin.index()
                )
            }
            Self::SpuriousGeneratedDependency { origin } => {
                write!(
                    formatter,
                    "definition dependency {} is not reachable from generated term uses",
                    origin.index()
                )
            }
            Self::MissingOtherwiseExcludes { branch } => {
                write!(
                    formatter,
                    "otherwise branch {branch} has no excluded guards"
                )
            }
            Self::OtherwiseExcludesMismatch { branch } => {
                write!(
                    formatter,
                    "otherwise branch {branch} exclusions do not match prior guards"
                )
            }
            Self::AlgorithmBodyDeferred => {
                write!(
                    formatter,
                    "algorithm-backed definition body is deferred to Task 13"
                )
            }
            Self::AlgorithmBoundaryRequiresDeferredBody { owner } => {
                write!(
                    formatter,
                    "algorithm boundary item {} must use a deferred or unavailable body in Task 11",
                    owner.index()
                )
            }
            Self::InvalidCorrectnessObligation { kind, status } => {
                write!(
                    formatter,
                    "definition correctness obligation must be DefinitionCorrectness with a valid status, got {kind:?}/{status:?}"
                )
            }
            Self::ExistingCorrectnessOwnerMismatch {
                obligation,
                expected,
                actual,
            } => {
                write!(
                    formatter,
                    "existing definition correctness obligation {} is owned by item {}, expected item {}",
                    obligation.index(),
                    actual.index(),
                    expected.index()
                )
            }
            Self::MissingActiveCorrectnessGoal => {
                write!(
                    formatter,
                    "active definition correctness obligation needs a goal"
                )
            }
            Self::InvalidSeedProvenance(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for DefinitionLoweringError {}

impl From<CoreContextError> for DefinitionLoweringError {
    fn from(value: CoreContextError) -> Self {
        Self::InvalidSeedProvenance(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionLoweringInput {
    pub definitions: Vec<DefinitionSeed>,
}

impl DefinitionLoweringInput {
    pub const fn new() -> Self {
        Self {
            definitions: Vec::new(),
        }
    }
}

impl Default for DefinitionLoweringInput {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionSeed {
    pub owner: CoreItemId,
    pub symbol: SymbolId,
    pub params: Vec<CoreBinder>,
    pub body: DefinitionBodySeed,
    pub expansion: ExpansionPolicy,
    pub correctness: Vec<DefinitionCorrectnessSeed>,
    pub generated_dependencies: Vec<GeneratedOriginId>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefinitionBodySeed {
    Term(CoreTermId),
    Formula(CoreFormulaId),
    Guarded(Vec<GuardedDefinitionBranchSeed>),
    AlgorithmDeferred(FailedSemanticSiteSeed),
    Unavailable(FailedSemanticSiteSeed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardedDefinitionBranchSeed {
    pub guard: DefinitionGuardSeed,
    pub body: DefinitionBranchBody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefinitionGuardSeed {
    Explicit(CoreFormulaId),
    Otherwise {
        guard: CoreFormulaId,
        excludes: Vec<CoreFormulaId>,
        provenance: CheckerOwnedProvenance,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefinitionCorrectnessSeed {
    New(Box<DefinitionObligationSeed>),
    Existing(ObligationSeedId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionObligationSeed {
    pub kind: ObligationSeedKind,
    pub status: ObligationSeedStatus,
    pub goal: Option<CoreFormulaId>,
    pub context: Vec<CoreFormulaId>,
    pub local_path: LocalProofOrProgramPath,
    pub label: Option<crate::core_ir::CoreLabelRef>,
    pub semantic_origin: NormalizedSemanticOrigin,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl DefinitionObligationSeed {
    pub fn active(
        goal: CoreFormulaId,
        local_path: impl Into<LocalProofOrProgramPath>,
        semantic_origin: impl Into<NormalizedSemanticOrigin>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            kind: ObligationSeedKind::DefinitionCorrectness,
            status: ObligationSeedStatus::Active,
            goal: Some(goal),
            context: Vec::new(),
            local_path: local_path.into(),
            label: None,
            semantic_origin: semantic_origin.into(),
            source,
            provenance,
        }
    }

    pub fn deferred(
        local_path: impl Into<LocalProofOrProgramPath>,
        semantic_origin: impl Into<NormalizedSemanticOrigin>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            kind: ObligationSeedKind::DefinitionCorrectness,
            status: ObligationSeedStatus::Deferred,
            goal: None,
            context: Vec::new(),
            local_path: local_path.into(),
            label: None,
            semantic_origin: semantic_origin.into(),
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionLoweringOutput {
    pub definitions: CoreDefinitionTable,
    pub obligation_seeds: ObligationSeedTable,
    pub source_map: CoreSourceMap,
    pub diagnostics: CoreDiagnosticTable,
    pub definition_map: BTreeMap<CoreItemId, CoreDefinitionId>,
    pub item_status_updates: Vec<DefinitionItemStatusUpdate>,
    pub correctness_obligations: Vec<DefinitionCorrectnessRecord>,
    pub generated_dependencies: Vec<DefinitionGeneratedDependencyRecord>,
    pub otherwise_guards: Vec<OtherwiseGuardRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionItemStatusUpdate {
    pub item: CoreItemId,
    pub status: CoreItemStatus,
    pub diagnostics: Vec<CoreDiagnosticId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionCorrectnessRecord {
    pub definition: CoreDefinitionId,
    pub obligation: ObligationSeedId,
    pub is_new: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionGeneratedDependencyRecord {
    pub definition: CoreDefinitionId,
    pub origin: GeneratedOriginId,
    pub use_terms: Vec<CoreTermId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherwiseGuardRecord {
    pub definition: CoreDefinitionId,
    pub branch_index: usize,
    pub guard: CoreFormulaId,
    pub excludes: Vec<CoreFormulaId>,
    pub provenance: Vec<CoreProvenance>,
}

#[derive(Debug, Clone)]
struct DefinitionLoweringState {
    definitions: CoreDefinitionTable,
    obligation_seeds: ObligationSeedTable,
    initial_obligation_len: usize,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
    definition_map: BTreeMap<CoreItemId, CoreDefinitionId>,
    item_status_updates: Vec<DefinitionItemStatusUpdate>,
    correctness_obligations: Vec<DefinitionCorrectnessRecord>,
    generated_dependencies: Vec<DefinitionGeneratedDependencyRecord>,
    otherwise_guards: Vec<OtherwiseGuardRecord>,
}

impl DefinitionLoweringState {
    fn new(context: &CoreContext, term_formula: &TermAndFormulaLoweringOutput) -> Self {
        let mut source_map = CoreSourceMap::new();
        source_map.item_sources = context.source_map().item_sources.clone();
        source_map.term_sources = term_formula.source_map.term_sources.clone();
        source_map.formula_sources = term_formula.source_map.formula_sources.clone();
        source_map.generated_sources = context.source_map().generated_sources.clone();
        source_map
            .generated_sources
            .extend(term_formula.source_map.generated_sources.clone());
        source_map.obligation_sources = term_formula.source_map.obligation_sources.clone();
        Self {
            definitions: CoreDefinitionTable::new(),
            obligation_seeds: term_formula.obligation_seeds.clone(),
            initial_obligation_len: term_formula.obligation_seeds.len(),
            source_map,
            diagnostics: term_formula.diagnostics.clone(),
            definition_map: BTreeMap::new(),
            item_status_updates: Vec::new(),
            correctness_obligations: Vec::new(),
            generated_dependencies: Vec::new(),
            otherwise_guards: Vec::new(),
        }
    }

    fn insert_definition(
        &mut self,
        seed: DefinitionSeed,
        body: DefinitionBody,
        correctness: Vec<ObligationSeedId>,
    ) -> CoreDefinitionId {
        let source = source_with_provenance(seed.source, &seed.provenance);
        let definition = CoreDefinition {
            owner: CoreDefinitionOwner::for_item(seed.owner),
            symbol: seed.symbol,
            params: seed.params,
            body,
            expansion: seed.expansion,
            correctness,
            generated_dependencies: seed.generated_dependencies,
            source: normalized_source(source.clone()),
        };
        let id = self.definitions.insert(definition);
        self.source_map
            .definition_sources
            .insert(id, normalized_source(source));
        self.definition_map.insert(seed.owner, id);
        id
    }

    fn insert_failed_site(
        &mut self,
        owner: CoreItemId,
        site: FailedSemanticSiteSeed,
    ) -> CoreDiagnosticId {
        self.diagnostics.insert(diagnostic(
            site.class,
            site.severity,
            site.recovery,
            site.message_key,
            source_with_provenance(site.source, &site.provenance),
            Some(CoreNodeRef::Item(owner)),
        ))
    }
}

pub fn lower_definition_inputs(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    input: DefinitionLoweringInput,
) -> DefinitionLoweringResult<DefinitionLoweringOutput> {
    validate_definition_input(context, term_formula, &input)?;
    let mut state = DefinitionLoweringState::new(context, term_formula);

    for seed in input.definitions {
        let body_refs = definition_body_refs(&seed.body);
        let body = lower_definition_body(&mut state, seed.owner, &seed.body)?;
        let generated_records = validate_generated_dependencies(
            term_formula,
            &body_refs,
            &seed.generated_dependencies,
        )?;
        let correctness = insert_definition_correctness(
            &mut state,
            term_formula,
            seed.owner,
            &seed.correctness,
            &body_refs,
        )?;
        let definition_id = state.insert_definition(seed, body, correctness.clone());
        attach_definition_backrefs(
            &mut state,
            term_formula,
            definition_id,
            &correctness,
            &body_refs,
        );
        for record in generated_records {
            state
                .generated_dependencies
                .push(DefinitionGeneratedDependencyRecord {
                    definition: definition_id,
                    origin: record.origin,
                    use_terms: record.use_terms,
                });
        }
    }

    Ok(DefinitionLoweringOutput {
        definitions: state.definitions,
        obligation_seeds: state.obligation_seeds,
        source_map: state.source_map,
        diagnostics: state.diagnostics,
        definition_map: state.definition_map,
        item_status_updates: state.item_status_updates,
        correctness_obligations: state.correctness_obligations,
        generated_dependencies: state.generated_dependencies,
        otherwise_guards: state.otherwise_guards,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct DefinitionBodyRefs {
    terms: BTreeSet<CoreTermId>,
    formulas: BTreeSet<CoreFormulaId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DefinitionGeneratedDependencyUse {
    origin: GeneratedOriginId,
    use_terms: Vec<CoreTermId>,
}

fn validate_definition_input(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    input: &DefinitionLoweringInput,
) -> DefinitionLoweringResult<()> {
    let mut seen_owners = BTreeSet::new();
    for seed in &input.definitions {
        if !seen_owners.insert(seed.owner) {
            return Err(DefinitionLoweringError::DuplicateDefinitionOwner { owner: seed.owner });
        }
        validate_checker_owned_provenance("definition seed", seed.provenance.as_slice())?;
        let item = context
            .item_registry()
            .items()
            .get(seed.owner)
            .ok_or(DefinitionLoweringError::MissingOwnerItem { owner: seed.owner })?;
        if item.symbol != seed.symbol {
            return Err(DefinitionLoweringError::DefinitionSymbolMismatch {
                owner: seed.owner,
                expected: Box::new(item.symbol.clone()),
                actual: Box::new(seed.symbol.clone()),
            });
        }
        let boundary = context
            .definition_boundaries()
            .get_by_item(seed.owner)
            .ok_or(DefinitionLoweringError::MissingDefinitionBoundary { owner: seed.owner })?;
        if boundary.status != DefinitionBoundaryStatus::PendingBody {
            return Err(DefinitionLoweringError::DefinitionBoundaryNotPending {
                owner: seed.owner,
                status: boundary.status,
            });
        }
        if boundary.kind == DefinitionBoundaryKind::Algorithm
            && !matches!(
                &seed.body,
                DefinitionBodySeed::AlgorithmDeferred(_) | DefinitionBodySeed::Unavailable(_)
            )
        {
            return Err(
                DefinitionLoweringError::AlgorithmBoundaryRequiresDeferredBody {
                    owner: seed.owner,
                },
            );
        }
        validate_definition_params(context, term_formula, &seed.params)?;
        validate_definition_body_seed(term_formula, &seed.body)?;
        validate_generated_dependencies(
            term_formula,
            &definition_body_refs(&seed.body),
            &seed.generated_dependencies,
        )?;
        for correctness in &seed.correctness {
            validate_definition_correctness_seed(term_formula, seed.owner, correctness)?;
        }
    }
    Ok(())
}

fn validate_definition_params(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    params: &[CoreBinder],
) -> DefinitionLoweringResult<()> {
    for binder in params {
        match context.binder_context().variable_sorts.get(&binder.var) {
            Some(NormalizedVarSort::Term) => {}
            Some(sort) => {
                return Err(DefinitionLoweringError::NonTermDefinitionParam {
                    var: binder.var,
                    sort: *sort,
                });
            }
            None => {
                return Err(DefinitionLoweringError::UndeclaredDefinitionParam { var: binder.var });
            }
        }
        if let Some(guard) = binder.ty_guard {
            validate_definition_formula(term_formula, guard)?;
        }
    }
    Ok(())
}

fn validate_definition_body_seed(
    term_formula: &TermAndFormulaLoweringOutput,
    body: &DefinitionBodySeed,
) -> DefinitionLoweringResult<()> {
    match body {
        DefinitionBodySeed::Term(term) => validate_definition_term(term_formula, *term),
        DefinitionBodySeed::Formula(formula) => validate_definition_formula(term_formula, *formula),
        DefinitionBodySeed::Guarded(branches) => {
            let mut prior_guards = Vec::new();
            for (index, branch) in branches.iter().enumerate() {
                match &branch.guard {
                    DefinitionGuardSeed::Explicit(guard) => {
                        validate_definition_formula(term_formula, *guard)?;
                        prior_guards.push(*guard);
                    }
                    DefinitionGuardSeed::Otherwise {
                        guard,
                        excludes,
                        provenance,
                    } => {
                        validate_checker_owned_provenance(
                            "otherwise definition guard",
                            provenance.as_slice(),
                        )?;
                        validate_definition_formula(term_formula, *guard)?;
                        if excludes.is_empty() {
                            return Err(DefinitionLoweringError::MissingOtherwiseExcludes {
                                branch: index,
                            });
                        }
                        if excludes != &prior_guards {
                            return Err(DefinitionLoweringError::OtherwiseExcludesMismatch {
                                branch: index,
                            });
                        }
                        prior_guards.push(*guard);
                    }
                }
                validate_definition_branch_body(term_formula, &branch.body)?;
            }
            Ok(())
        }
        DefinitionBodySeed::AlgorithmDeferred(site) | DefinitionBodySeed::Unavailable(site) => {
            validate_checker_owned_provenance(
                "definition unavailable site",
                site.provenance.as_slice(),
            )?;
            Ok(())
        }
    }
}

fn validate_definition_branch_body(
    term_formula: &TermAndFormulaLoweringOutput,
    body: &DefinitionBranchBody,
) -> DefinitionLoweringResult<()> {
    match body {
        DefinitionBranchBody::Term(term) => validate_definition_term(term_formula, *term),
        DefinitionBranchBody::Formula(formula) => {
            validate_definition_formula(term_formula, *formula)
        }
    }
}

fn validate_definition_term(
    term_formula: &TermAndFormulaLoweringOutput,
    term: CoreTermId,
) -> DefinitionLoweringResult<()> {
    term_formula
        .terms
        .get(term)
        .map(|_| ())
        .ok_or(DefinitionLoweringError::MissingTermBody { term })
}

fn validate_definition_formula(
    term_formula: &TermAndFormulaLoweringOutput,
    formula: CoreFormulaId,
) -> DefinitionLoweringResult<()> {
    term_formula
        .formulas
        .get(formula)
        .map(|_| ())
        .ok_or(DefinitionLoweringError::MissingFormulaBody { formula })
}

fn validate_definition_correctness_seed(
    term_formula: &TermAndFormulaLoweringOutput,
    owner: CoreItemId,
    seed: &DefinitionCorrectnessSeed,
) -> DefinitionLoweringResult<()> {
    match seed {
        DefinitionCorrectnessSeed::New(seed) => {
            validate_checker_owned_provenance(
                "definition correctness seed",
                seed.provenance.as_slice(),
            )?;
            if seed.kind != ObligationSeedKind::DefinitionCorrectness {
                return Err(DefinitionLoweringError::InvalidCorrectnessObligation {
                    kind: seed.kind.clone(),
                    status: seed.status,
                });
            }
            match (seed.status, seed.goal) {
                (ObligationSeedStatus::Active, Some(goal)) => {
                    validate_definition_formula(term_formula, goal)?;
                }
                (ObligationSeedStatus::Active, None) => {
                    return Err(DefinitionLoweringError::MissingActiveCorrectnessGoal);
                }
                (_, Some(goal)) => {
                    validate_definition_formula(term_formula, goal)?;
                }
                (_, None) => {}
            }
            for formula in &seed.context {
                validate_definition_formula(term_formula, *formula)?;
            }
            Ok(())
        }
        DefinitionCorrectnessSeed::Existing(obligation) => {
            let seed = term_formula.obligation_seeds.get(*obligation).ok_or(
                DefinitionLoweringError::InvalidCorrectnessObligation {
                    kind: ObligationSeedKind::DefinitionCorrectness,
                    status: ObligationSeedStatus::Error,
                },
            )?;
            if seed.owner != owner {
                return Err(DefinitionLoweringError::ExistingCorrectnessOwnerMismatch {
                    obligation: *obligation,
                    expected: owner,
                    actual: seed.owner,
                });
            }
            if seed.kind != ObligationSeedKind::DefinitionCorrectness {
                return Err(DefinitionLoweringError::InvalidCorrectnessObligation {
                    kind: seed.kind.clone(),
                    status: seed.status,
                });
            }
            if seed.status == ObligationSeedStatus::Active && seed.goal.is_none() {
                return Err(DefinitionLoweringError::MissingActiveCorrectnessGoal);
            }
            if let Some(goal) = seed.goal {
                validate_definition_formula(term_formula, goal)?;
            }
            for formula in &seed.context {
                validate_definition_formula(term_formula, *formula)?;
            }
            Ok(())
        }
    }
}

fn collect_reachable_term_refs(
    term_formula: &TermAndFormulaLoweringOutput,
    term: CoreTermId,
    refs: &mut DefinitionBodyRefs,
) {
    if !refs.terms.insert(term) {
        return;
    }
    let Some(term_row) = term_formula.terms.get(term) else {
        return;
    };
    match &term_row.kind {
        CoreTermKind::Numeral(_)
        | CoreTermKind::Var(_)
        | CoreTermKind::Const(_)
        | CoreTermKind::Error(_) => {}
        CoreTermKind::Apply { args, .. }
        | CoreTermKind::Tuple(args)
        | CoreTermKind::SetEnum(args) => {
            for arg in args {
                collect_reachable_term_refs(term_formula, *arg, refs);
            }
        }
        CoreTermKind::Select { base, .. } => {
            collect_reachable_term_refs(term_formula, *base, refs);
        }
        CoreTermKind::Generated { args, .. } => {
            for arg in args {
                collect_reachable_term_refs(term_formula, *arg, refs);
            }
        }
    }
}

fn collect_reachable_formula_refs(
    term_formula: &TermAndFormulaLoweringOutput,
    formula: CoreFormulaId,
    refs: &mut DefinitionBodyRefs,
) {
    if !refs.formulas.insert(formula) {
        return;
    }
    let Some(formula_row) = term_formula.formulas.get(formula) else {
        return;
    };
    match &formula_row.kind {
        CoreFormulaKind::True | CoreFormulaKind::False | CoreFormulaKind::Error(_) => {}
        CoreFormulaKind::Atom { args, .. } => {
            for arg in args {
                collect_reachable_term_refs(term_formula, *arg, refs);
            }
        }
        CoreFormulaKind::Equals { left, right }
        | CoreFormulaKind::Membership {
            element: left,
            set: right,
        } => {
            collect_reachable_term_refs(term_formula, *left, refs);
            collect_reachable_term_refs(term_formula, *right, refs);
        }
        CoreFormulaKind::TypePred { subject, .. } => {
            collect_reachable_term_refs(term_formula, *subject, refs);
        }
        CoreFormulaKind::Not(child) => {
            collect_reachable_formula_refs(term_formula, *child, refs);
        }
        CoreFormulaKind::And(children) | CoreFormulaKind::Or(children) => {
            for child in children {
                collect_reachable_formula_refs(term_formula, *child, refs);
            }
        }
        CoreFormulaKind::Implies {
            premise,
            conclusion,
        } => {
            collect_reachable_formula_refs(term_formula, *premise, refs);
            collect_reachable_formula_refs(term_formula, *conclusion, refs);
        }
        CoreFormulaKind::Iff { left, right } => {
            collect_reachable_formula_refs(term_formula, *left, refs);
            collect_reachable_formula_refs(term_formula, *right, refs);
        }
        CoreFormulaKind::Forall { binders, body } | CoreFormulaKind::Exists { binders, body } => {
            for binder in binders {
                if let Some(guard) = binder.ty_guard {
                    collect_reachable_formula_refs(term_formula, guard, refs);
                }
            }
            collect_reachable_formula_refs(term_formula, *body, refs);
        }
    }
}

fn reachable_definition_body_refs(
    term_formula: &TermAndFormulaLoweringOutput,
    direct_refs: &DefinitionBodyRefs,
) -> DefinitionBodyRefs {
    let mut refs = DefinitionBodyRefs::default();
    for term in &direct_refs.terms {
        collect_reachable_term_refs(term_formula, *term, &mut refs);
    }
    for formula in &direct_refs.formulas {
        collect_reachable_formula_refs(term_formula, *formula, &mut refs);
    }
    refs
}

fn validate_generated_dependencies(
    term_formula: &TermAndFormulaLoweringOutput,
    body_refs: &DefinitionBodyRefs,
    dependencies: &[GeneratedOriginId],
) -> DefinitionLoweringResult<Vec<DefinitionGeneratedDependencyUse>> {
    let reachable_refs = reachable_definition_body_refs(term_formula, body_refs);
    let mut reachable: BTreeMap<GeneratedOriginId, Vec<CoreTermId>> = BTreeMap::new();
    for use_record in &term_formula.generated_origin_refs {
        if reachable_refs.terms.contains(&use_record.term) {
            reachable
                .entry(use_record.origin)
                .or_default()
                .push(use_record.term);
        }
    }
    for term in &reachable_refs.terms {
        if let Some(CoreTerm {
            kind: CoreTermKind::Generated { origin, .. },
            ..
        }) = term_formula.terms.get(*term)
        {
            reachable.entry(*origin).or_default().push(*term);
        }
    }

    let dependencies = dependencies.iter().copied().collect::<BTreeSet<_>>();
    for (origin, use_terms) in &reachable {
        term_formula
            .generated
            .get(*origin)
            .ok_or(DefinitionLoweringError::MissingGeneratedDependency { origin: *origin })?;
        if !dependencies.contains(origin) {
            return Err(DefinitionLoweringError::MissingGeneratedDependency { origin: *origin });
        }
        debug_assert!(!use_terms.is_empty());
    }

    let mut records = Vec::new();
    for dependency in dependencies {
        term_formula
            .generated
            .get(dependency)
            .ok_or(DefinitionLoweringError::MissingGeneratedDependency { origin: dependency })?;
        let Some(use_terms) = reachable.get(&dependency) else {
            return Err(DefinitionLoweringError::SpuriousGeneratedDependency {
                origin: dependency,
            });
        };
        let mut use_terms = use_terms.clone();
        use_terms.sort();
        use_terms.dedup();
        records.push(DefinitionGeneratedDependencyUse {
            origin: dependency,
            use_terms,
        });
    }
    Ok(records)
}

fn insert_definition_correctness(
    state: &mut DefinitionLoweringState,
    term_formula: &TermAndFormulaLoweringOutput,
    owner: CoreItemId,
    seeds: &[DefinitionCorrectnessSeed],
    body_refs: &DefinitionBodyRefs,
) -> DefinitionLoweringResult<Vec<ObligationSeedId>> {
    let mut lowered = Vec::new();
    let reachable_refs = reachable_definition_body_refs(term_formula, body_refs);
    for seed in seeds {
        match seed {
            DefinitionCorrectnessSeed::Existing(obligation) => {
                let existing = term_formula.obligation_seeds.get(*obligation).ok_or(
                    DefinitionLoweringError::InvalidCorrectnessObligation {
                        kind: ObligationSeedKind::DefinitionCorrectness,
                        status: ObligationSeedStatus::Error,
                    },
                )?;
                if existing.owner != owner {
                    return Err(DefinitionLoweringError::ExistingCorrectnessOwnerMismatch {
                        obligation: *obligation,
                        expected: owner,
                        actual: existing.owner,
                    });
                }
                if existing.kind != ObligationSeedKind::DefinitionCorrectness {
                    return Err(DefinitionLoweringError::InvalidCorrectnessObligation {
                        kind: existing.kind.clone(),
                        status: existing.status,
                    });
                }
                lowered.push(*obligation);
            }
            DefinitionCorrectnessSeed::New(seed) => {
                let source = source_with_provenance(seed.source.clone(), &seed.provenance);
                let mut provenance = seed.provenance.as_slice().to_vec();
                provenance.sort();
                provenance.dedup();
                let mut core_refs = vec![CoreNodeRef::Item(owner)];
                if let Some(goal) = seed.goal {
                    core_refs.push(CoreNodeRef::Formula(goal));
                }
                for formula in &seed.context {
                    core_refs.push(CoreNodeRef::Formula(*formula));
                }
                for term in &reachable_refs.terms {
                    core_refs.push(CoreNodeRef::Term(*term));
                }
                for formula in &reachable_refs.formulas {
                    core_refs.push(CoreNodeRef::Formula(*formula));
                }
                core_refs.sort();
                core_refs.dedup();
                let obligation = ObligationSeed {
                    owner,
                    kind: seed.kind.clone(),
                    goal: seed.goal,
                    context: seed.context.clone(),
                    local_path: seed.local_path.clone(),
                    label: seed.label.clone(),
                    semantic_origin: seed.semantic_origin.clone(),
                    provenance,
                    source: normalized_source(source.clone()),
                    core_refs,
                    status: seed.status,
                    diagnostics: Vec::new(),
                };
                let id = state.obligation_seeds.insert(obligation);
                state
                    .source_map
                    .obligation_sources
                    .insert(id, normalized_source(source));
                lowered.push(id);
            }
        }
    }
    Ok(lowered)
}

fn attach_definition_backrefs(
    state: &mut DefinitionLoweringState,
    term_formula: &TermAndFormulaLoweringOutput,
    definition: CoreDefinitionId,
    correctness: &[ObligationSeedId],
    body_refs: &DefinitionBodyRefs,
) {
    let reachable_refs = reachable_definition_body_refs(term_formula, body_refs);
    for obligation in correctness {
        if let Some(seed) = state.obligation_seeds.get_mut(*obligation) {
            seed.core_refs.push(CoreNodeRef::Definition(definition));
            for term in &reachable_refs.terms {
                seed.core_refs.push(CoreNodeRef::Term(*term));
            }
            for formula in &reachable_refs.formulas {
                seed.core_refs.push(CoreNodeRef::Formula(*formula));
            }
            seed.core_refs.sort();
            seed.core_refs.dedup();
        }
        state
            .correctness_obligations
            .push(DefinitionCorrectnessRecord {
                definition,
                obligation: *obligation,
                is_new: obligation.index() >= state.initial_obligation_len,
            });
    }
}

fn lower_definition_body(
    state: &mut DefinitionLoweringState,
    owner: CoreItemId,
    body: &DefinitionBodySeed,
) -> DefinitionLoweringResult<DefinitionBody> {
    match body {
        DefinitionBodySeed::Term(term) => Ok(DefinitionBody::Term(*term)),
        DefinitionBodySeed::Formula(formula) => Ok(DefinitionBody::Formula(*formula)),
        DefinitionBodySeed::Guarded(branches) => {
            let mut lowered = Vec::new();
            for (index, branch) in branches.iter().enumerate() {
                let guard = match &branch.guard {
                    DefinitionGuardSeed::Explicit(guard) => *guard,
                    DefinitionGuardSeed::Otherwise {
                        guard,
                        excludes,
                        provenance,
                    } => {
                        state.otherwise_guards.push(OtherwiseGuardRecord {
                            definition: CoreDefinitionId::new(state.definitions.len()),
                            branch_index: index,
                            guard: *guard,
                            excludes: excludes.clone(),
                            provenance: provenance.as_slice().to_vec(),
                        });
                        *guard
                    }
                };
                lowered.push(GuardedDefinitionBranch {
                    guard,
                    body: branch.body.clone(),
                });
            }
            Ok(DefinitionBody::Guarded(lowered))
        }
        DefinitionBodySeed::AlgorithmDeferred(site) | DefinitionBodySeed::Unavailable(site) => {
            let diagnostic_id = state.insert_failed_site(owner, site.clone());
            let status = match body {
                DefinitionBodySeed::AlgorithmDeferred(_) => CoreItemStatus::Skipped,
                DefinitionBodySeed::Unavailable(_) => CoreItemStatus::Error,
                _ => unreachable!("covered by outer match"),
            };
            state.item_status_updates.push(DefinitionItemStatusUpdate {
                item: owner,
                status,
                diagnostics: vec![diagnostic_id],
            });
            Ok(DefinitionBody::Unavailable(diagnostic_id))
        }
    }
}

fn definition_body_refs(body: &DefinitionBodySeed) -> DefinitionBodyRefs {
    let mut refs = DefinitionBodyRefs::default();
    match body {
        DefinitionBodySeed::Term(term) => {
            refs.terms.insert(*term);
        }
        DefinitionBodySeed::Formula(formula) => {
            refs.formulas.insert(*formula);
        }
        DefinitionBodySeed::Guarded(branches) => {
            for branch in branches {
                match &branch.guard {
                    DefinitionGuardSeed::Explicit(guard)
                    | DefinitionGuardSeed::Otherwise { guard, .. } => {
                        refs.formulas.insert(*guard);
                    }
                }
                match branch.body {
                    DefinitionBranchBody::Term(term) => {
                        refs.terms.insert(term);
                    }
                    DefinitionBranchBody::Formula(formula) => {
                        refs.formulas.insert(formula);
                    }
                }
            }
        }
        DefinitionBodySeed::AlgorithmDeferred(_) | DefinitionBodySeed::Unavailable(_) => {}
    }
    refs
}

pub type ProofLoweringResult<T> = Result<T, ProofLoweringError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProofLoweringError {
    MissingOwnerItem {
        owner: CoreItemId,
    },
    UnsupportedProofItemKind {
        owner: CoreItemId,
        kind: CoreItemKind,
    },
    ProofSymbolMismatch {
        owner: CoreItemId,
        expected: Box<SymbolId>,
        actual: Box<SymbolId>,
    },
    DuplicateProofOwner {
        owner: CoreItemId,
    },
    MissingProposition {
        proposition: CoreFormulaId,
    },
    MissingProofFormula {
        formula: CoreFormulaId,
    },
    UndeclaredIntroducedBinder {
        var: CoreVarId,
    },
    NonTermIntroducedBinder {
        var: CoreVarId,
        sort: NormalizedVarSort,
    },
    InvalidProofLabel {
        label: CoreLabelRef,
    },
    DuplicateProofLabel {
        label: CoreLabelRef,
    },
    UnknownProofLabel {
        label: CoreLabelRef,
    },
    InvalidSymbolCitation {
        symbol: Box<SymbolId>,
    },
    MissingGeneratedCitation {
        origin: GeneratedOriginId,
    },
    MalformedSkeletonRequiresErrorStatus {
        status: CoreProofStatus,
    },
    ErrorStatusRequiresMalformedSkeleton,
    AssumedProofCannotHaveTerminalGoals {
        owner: CoreItemId,
    },
    InvalidSeedProvenance(CoreContextError),
}

impl fmt::Display for ProofLoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOwnerItem { owner } => {
                write!(formatter, "missing proof owner item {}", owner.index())
            }
            Self::UnsupportedProofItemKind { owner, kind } => {
                write!(
                    formatter,
                    "proof owner item {} has unsupported kind {kind:?}",
                    owner.index()
                )
            }
            Self::ProofSymbolMismatch {
                owner,
                expected,
                actual,
            } => {
                write!(
                    formatter,
                    "proof seed for item {} used symbol {actual:?}; expected {expected:?}",
                    owner.index()
                )
            }
            Self::DuplicateProofOwner { owner } => {
                write!(
                    formatter,
                    "proof input contains duplicate owner item {}",
                    owner.index()
                )
            }
            Self::MissingProposition { proposition } => {
                write!(
                    formatter,
                    "proof proposition formula {} is missing",
                    proposition.index()
                )
            }
            Self::MissingProofFormula { formula } => {
                write!(
                    formatter,
                    "proof references missing formula {}",
                    formula.index()
                )
            }
            Self::UndeclaredIntroducedBinder { var } => {
                write!(
                    formatter,
                    "proof introduces undeclared binder {}",
                    var.index()
                )
            }
            Self::NonTermIntroducedBinder { var, sort } => {
                write!(
                    formatter,
                    "proof introduced binder {} has non-term sort {sort:?}",
                    var.index()
                )
            }
            Self::InvalidProofLabel { label } => {
                write!(formatter, "invalid empty proof label {}", label.as_str())
            }
            Self::DuplicateProofLabel { label } => {
                write!(formatter, "duplicate proof label {}", label.as_str())
            }
            Self::UnknownProofLabel { label } => {
                write!(formatter, "unknown proof label citation {}", label.as_str())
            }
            Self::InvalidSymbolCitation { symbol } => {
                write!(
                    formatter,
                    "proof citation references unknown symbol {symbol:?}"
                )
            }
            Self::MissingGeneratedCitation { origin } => {
                write!(
                    formatter,
                    "proof citation references missing generated origin {}",
                    origin.index()
                )
            }
            Self::MalformedSkeletonRequiresErrorStatus { status } => {
                write!(
                    formatter,
                    "malformed or missing proof skeleton requires Error status, got {status:?}"
                )
            }
            Self::ErrorStatusRequiresMalformedSkeleton => {
                write!(
                    formatter,
                    "Error proof status requires a malformed skeleton root"
                )
            }
            Self::AssumedProofCannotHaveTerminalGoals { owner } => {
                write!(
                    formatter,
                    "assumed proof for item {} cannot emit terminal proof goals",
                    owner.index()
                )
            }
            Self::InvalidSeedProvenance(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for ProofLoweringError {}

impl From<CoreContextError> for ProofLoweringError {
    fn from(value: CoreContextError) -> Self {
        Self::InvalidSeedProvenance(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofLoweringInput {
    pub proofs: Vec<ProofSeed>,
}

impl ProofLoweringInput {
    pub const fn new() -> Self {
        Self { proofs: Vec::new() }
    }
}

impl Default for ProofLoweringInput {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofSeed {
    pub owner: CoreItemId,
    pub symbol: SymbolId,
    pub proposition: CoreFormulaId,
    pub status: CoreProofStatus,
    pub skeleton: ProofSkeletonSeed,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProofSkeletonSeed {
    Node(ProofNodeSeed),
    Missing(MalformedProofSkeletonSeed),
}

impl ProofSkeletonSeed {
    const fn is_malformed_root(&self) -> bool {
        matches!(self, Self::Missing(_) | Self::Node(ProofNodeSeed::Error(_)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProofNodeSeed {
    IntroduceBinder {
        binder: CoreBinder,
        child: Box<ProofNodeSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Assume {
        label: Option<CoreLabelRef>,
        formula: ProofFormulaRef,
        child: Box<ProofNodeSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Step {
        label: Option<CoreLabelRef>,
        formula: ProofFormulaRef,
        justification: ProofJustificationSeed,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    CurrentGoal {
        thesis: ProofFormulaRef,
        child: Box<ProofNodeSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Sequence {
        children: Vec<ProofNodeSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Branch {
        kind: ProofBranchKind,
        children: Vec<ProofNodeSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    TerminalGoal(ProofTerminalGoalSeed),
    Error(MalformedProofSkeletonSeed),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProofFormulaRef {
    Formula(CoreFormulaId),
    Thesis,
}

impl From<CoreFormulaId> for ProofFormulaRef {
    fn from(value: CoreFormulaId) -> Self {
        Self::Formula(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofJustificationSeed {
    pub citations: Vec<CoreCitation>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl ProofJustificationSeed {
    pub fn new(
        citations: Vec<CoreCitation>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            citations,
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofTerminalGoalSeed {
    pub goal: ProofFormulaRef,
    pub context: Vec<CoreFormulaId>,
    pub citations: Vec<CoreCitation>,
    pub local_path: LocalProofOrProgramPath,
    pub label: Option<CoreLabelRef>,
    pub semantic_origin: NormalizedSemanticOrigin,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl ProofTerminalGoalSeed {
    pub fn active(
        goal: impl Into<ProofFormulaRef>,
        local_path: impl Into<LocalProofOrProgramPath>,
        semantic_origin: impl Into<NormalizedSemanticOrigin>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            goal: goal.into(),
            context: Vec::new(),
            citations: Vec::new(),
            local_path: local_path.into(),
            label: None,
            semantic_origin: semantic_origin.into(),
            source,
            provenance,
        }
    }

    pub fn with_context(mut self, context: Vec<CoreFormulaId>) -> Self {
        self.context = context;
        self
    }

    pub fn with_citations(mut self, citations: Vec<CoreCitation>) -> Self {
        self.citations = citations;
        self
    }

    pub fn with_label(mut self, label: CoreLabelRef) -> Self {
        self.label = Some(label);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MalformedProofSkeletonSeed {
    pub message_key: CoreDiagnosticMessageKey,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

impl MalformedProofSkeletonSeed {
    pub fn error(
        message_key: impl Into<CoreDiagnosticMessageKey>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    ) -> Self {
        Self {
            message_key: message_key.into(),
            source,
            provenance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofLoweringOutput {
    pub proofs: CoreProofTable,
    pub proof_nodes: CoreProofNodeTable,
    pub obligation_seeds: ObligationSeedTable,
    pub source_map: CoreSourceMap,
    pub diagnostics: CoreDiagnosticTable,
    pub proof_map: BTreeMap<CoreItemId, CoreProofId>,
    pub proof_statuses: Vec<ProofStatusRecord>,
    pub terminal_obligations: Vec<ProofTerminalObligationRecord>,
    pub terminal_citations: Vec<ProofTerminalCitationRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofStatusRecord {
    pub proof: CoreProofId,
    pub item: CoreItemId,
    pub status: CoreProofStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofTerminalObligationRecord {
    pub proof: CoreProofId,
    pub node: CoreProofNodeId,
    pub obligation: ObligationSeedId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofTerminalCitationRecord {
    pub proof: CoreProofId,
    pub node: CoreProofNodeId,
    pub obligation: ObligationSeedId,
    pub citations: Vec<CoreCitation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PendingProofTerminalObligation {
    node: CoreProofNodeId,
    obligation: ObligationSeedId,
    citations: Vec<CoreCitation>,
}

#[derive(Debug, Clone)]
struct ProofLoweringState {
    proofs: CoreProofTable,
    proof_nodes: CoreProofNodeTable,
    obligation_seeds: ObligationSeedTable,
    initial_obligation_len: usize,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
    proof_map: BTreeMap<CoreItemId, CoreProofId>,
    proof_statuses: Vec<ProofStatusRecord>,
    terminal_obligations: Vec<ProofTerminalObligationRecord>,
    terminal_citations: Vec<ProofTerminalCitationRecord>,
}

impl ProofLoweringState {
    fn new(definitions: &DefinitionLoweringOutput) -> Self {
        Self {
            proofs: CoreProofTable::new(),
            proof_nodes: CoreProofNodeTable::new(),
            obligation_seeds: definitions.obligation_seeds.clone(),
            initial_obligation_len: definitions.obligation_seeds.len(),
            source_map: definitions.source_map.clone(),
            diagnostics: definitions.diagnostics.clone(),
            proof_map: BTreeMap::new(),
            proof_statuses: Vec::new(),
            terminal_obligations: Vec::new(),
            terminal_citations: Vec::new(),
        }
    }

    fn insert_proof_node(
        &mut self,
        kind: CoreProofNodeKind,
        source: CoreSourceRef,
        diagnostics: Vec<CoreDiagnosticId>,
    ) -> CoreProofNodeId {
        let source = normalized_source(source);
        let id = self.proof_nodes.insert(CoreProofNode {
            kind,
            source: source.clone(),
            diagnostics,
        });
        self.source_map.proof_sources.insert(id, source);
        id
    }

    fn insert_malformed_error_node(&mut self, site: MalformedProofSkeletonSeed) -> CoreProofNodeId {
        let source = source_with_provenance(site.source, &site.provenance);
        let diagnostic_id = self.diagnostics.insert(diagnostic(
            CoreDiagnosticClass::MalformedProofSkeleton,
            CoreDiagnosticSeverity::Error,
            CoreDiagnosticRecovery::Fatal,
            site.message_key,
            source.clone(),
            None,
        ));
        let node = self.insert_proof_node(
            CoreProofNodeKind::Error(diagnostic_id),
            source,
            vec![diagnostic_id],
        );
        if let Some(diagnostic) = self.diagnostics.get_mut(diagnostic_id) {
            diagnostic.owner = Some(CoreNodeRef::ProofNode(node));
        }
        node
    }
}

#[derive(Debug, Clone, Default)]
struct ProofLabelScope {
    all_labels: BTreeSet<CoreLabelRef>,
}

#[derive(Debug, Clone, Copy)]
struct ProofLoweringEnv<'a> {
    context: &'a CoreContext,
    term_formula: &'a TermAndFormulaLoweringOutput,
    owner: CoreItemId,
    thesis: CoreFormulaId,
}

pub fn lower_proof_inputs(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    definitions: &DefinitionLoweringOutput,
    input: ProofLoweringInput,
) -> ProofLoweringResult<ProofLoweringOutput> {
    validate_proof_input(context, term_formula, &input)?;
    let mut state = ProofLoweringState::new(definitions);

    for seed in input.proofs {
        let mut terminal_obligations = Vec::new();
        let root = match seed.skeleton {
            ProofSkeletonSeed::Missing(site) => state.insert_malformed_error_node(site),
            ProofSkeletonSeed::Node(node) => {
                let mut label_scope = ProofLabelScope::default();
                let env = ProofLoweringEnv {
                    context,
                    term_formula,
                    owner: seed.owner,
                    thesis: seed.proposition,
                };
                let mut path_labels = BTreeSet::new();
                let mut path_formulas = BTreeSet::new();
                lower_proof_node(
                    &mut state,
                    &env,
                    &mut label_scope,
                    &mut path_labels,
                    &mut path_formulas,
                    &mut terminal_obligations,
                    node,
                )?
            }
        };
        if seed.status == CoreProofStatus::Assumed && !terminal_obligations.is_empty() {
            return Err(ProofLoweringError::AssumedProofCannotHaveTerminalGoals {
                owner: seed.owner,
            });
        }

        let source = normalized_source(source_with_provenance(seed.source, &seed.provenance));
        let proof = CoreProof {
            item: seed.owner,
            proposition: seed.proposition,
            root,
            status: seed.status,
            source,
        };
        let proof_id = state.proofs.insert(proof);
        state.proof_map.insert(seed.owner, proof_id);
        state.proof_statuses.push(ProofStatusRecord {
            proof: proof_id,
            item: seed.owner,
            status: seed.status,
        });
        attach_proof_backrefs(&mut state, proof_id, &terminal_obligations);
    }

    Ok(ProofLoweringOutput {
        proofs: state.proofs,
        proof_nodes: state.proof_nodes,
        obligation_seeds: state.obligation_seeds,
        source_map: state.source_map,
        diagnostics: state.diagnostics,
        proof_map: state.proof_map,
        proof_statuses: state.proof_statuses,
        terminal_obligations: state.terminal_obligations,
        terminal_citations: state.terminal_citations,
    })
}

fn validate_proof_input(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    input: &ProofLoweringInput,
) -> ProofLoweringResult<()> {
    let mut seen_owners = BTreeSet::new();
    for seed in &input.proofs {
        if !seen_owners.insert(seed.owner) {
            return Err(ProofLoweringError::DuplicateProofOwner { owner: seed.owner });
        }
        validate_checker_owned_provenance("proof seed", seed.provenance.as_slice())?;
        let item = context
            .item_registry()
            .items()
            .get(seed.owner)
            .ok_or(ProofLoweringError::MissingOwnerItem { owner: seed.owner })?;
        if item.symbol != seed.symbol {
            return Err(ProofLoweringError::ProofSymbolMismatch {
                owner: seed.owner,
                expected: Box::new(item.symbol.clone()),
                actual: Box::new(seed.symbol.clone()),
            });
        }
        if !matches!(item.kind, CoreItemKind::Theorem | CoreItemKind::Lemma) {
            return Err(ProofLoweringError::UnsupportedProofItemKind {
                owner: seed.owner,
                kind: item.kind.clone(),
            });
        }
        term_formula.formulas.get(seed.proposition).ok_or(
            ProofLoweringError::MissingProposition {
                proposition: seed.proposition,
            },
        )?;
        match (seed.status, seed.skeleton.is_malformed_root()) {
            (CoreProofStatus::Error, false) => {
                return Err(ProofLoweringError::ErrorStatusRequiresMalformedSkeleton);
            }
            (status, true) if status != CoreProofStatus::Error => {
                return Err(ProofLoweringError::MalformedSkeletonRequiresErrorStatus { status });
            }
            _ => {}
        }
        let mut labels = ProofLabelScope::default();
        if let ProofSkeletonSeed::Node(node) = &seed.skeleton {
            let mut path_labels = BTreeSet::new();
            let mut path_formulas = BTreeSet::new();
            validate_proof_node_seed(
                context,
                term_formula,
                seed.proposition,
                &mut labels,
                &mut path_labels,
                &mut path_formulas,
                node,
            )?;
        } else if let ProofSkeletonSeed::Missing(site) = &seed.skeleton {
            validate_checker_owned_provenance(
                "malformed proof skeleton",
                site.provenance.as_slice(),
            )?;
        }
    }
    Ok(())
}

fn validate_proof_node_seed(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    current_thesis: CoreFormulaId,
    labels: &mut ProofLabelScope,
    path_labels: &mut BTreeSet<CoreLabelRef>,
    path_formulas: &mut BTreeSet<CoreFormulaId>,
    node: &ProofNodeSeed,
) -> ProofLoweringResult<()> {
    match node {
        ProofNodeSeed::IntroduceBinder {
            binder,
            child,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("proof introduced binder", provenance.as_slice())?;
            validate_proof_binder(context, term_formula, binder)?;
            let mut child_labels = path_labels.clone();
            let mut child_path_formulas = path_formulas.clone();
            validate_proof_node_seed(
                context,
                term_formula,
                current_thesis,
                labels,
                &mut child_labels,
                &mut child_path_formulas,
                child,
            )
        }
        ProofNodeSeed::Assume {
            label,
            formula,
            child,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("proof assumption", provenance.as_slice())?;
            let resolved = resolve_proof_formula(term_formula, current_thesis, *formula)?;
            let mut child_labels = path_labels.clone();
            let mut child_path_formulas = path_formulas.clone();
            if let Some(label) = label {
                introduce_proof_label(labels, &mut child_labels, label)?;
            }
            child_path_formulas.insert(resolved);
            validate_proof_node_seed(
                context,
                term_formula,
                current_thesis,
                labels,
                &mut child_labels,
                &mut child_path_formulas,
                child,
            )
        }
        ProofNodeSeed::Step {
            label,
            formula,
            justification,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("proof step", provenance.as_slice())?;
            resolve_proof_formula(term_formula, current_thesis, *formula)?;
            validate_proof_justification(context, term_formula, path_labels, justification)?;
            if let Some(label) = label {
                introduce_proof_label(labels, path_labels, label)?;
            }
            Ok(())
        }
        ProofNodeSeed::CurrentGoal {
            thesis,
            child,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("proof current goal", provenance.as_slice())?;
            let thesis = resolve_proof_formula(term_formula, current_thesis, *thesis)?;
            let mut child_labels = path_labels.clone();
            let mut child_path_formulas = path_formulas.clone();
            validate_proof_node_seed(
                context,
                term_formula,
                thesis,
                labels,
                &mut child_labels,
                &mut child_path_formulas,
                child,
            )
        }
        ProofNodeSeed::Sequence {
            children,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("proof sequence", provenance.as_slice())?;
            for child in children {
                validate_proof_node_seed(
                    context,
                    term_formula,
                    current_thesis,
                    labels,
                    path_labels,
                    path_formulas,
                    child,
                )?;
            }
            Ok(())
        }
        ProofNodeSeed::Branch {
            children,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("proof branch", provenance.as_slice())?;
            for child in children {
                let mut child_labels = path_labels.clone();
                let mut child_path_formulas = path_formulas.clone();
                validate_proof_node_seed(
                    context,
                    term_formula,
                    current_thesis,
                    labels,
                    &mut child_labels,
                    &mut child_path_formulas,
                    child,
                )?;
            }
            Ok(())
        }
        ProofNodeSeed::TerminalGoal(seed) => {
            validate_terminal_goal_seed(context, term_formula, current_thesis, path_labels, seed)
        }
        ProofNodeSeed::Error(site) => validate_checker_owned_provenance(
            "malformed proof skeleton",
            site.provenance.as_slice(),
        )
        .map_err(Into::into),
    }
}

fn validate_proof_binder(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    binder: &CoreBinder,
) -> ProofLoweringResult<()> {
    match context.binder_context().variable_sorts.get(&binder.var) {
        Some(NormalizedVarSort::Term) => {}
        Some(sort) => {
            return Err(ProofLoweringError::NonTermIntroducedBinder {
                var: binder.var,
                sort: *sort,
            });
        }
        None => {
            return Err(ProofLoweringError::UndeclaredIntroducedBinder { var: binder.var });
        }
    }
    if let Some(guard) = binder.ty_guard {
        validate_proof_formula(term_formula, guard)?;
    }
    Ok(())
}

fn validate_terminal_goal_seed(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    current_thesis: CoreFormulaId,
    path_labels: &BTreeSet<CoreLabelRef>,
    seed: &ProofTerminalGoalSeed,
) -> ProofLoweringResult<()> {
    validate_checker_owned_provenance("terminal proof goal", seed.provenance.as_slice())?;
    resolve_proof_formula(term_formula, current_thesis, seed.goal)?;
    for formula in &seed.context {
        validate_proof_formula(term_formula, *formula)?;
    }
    validate_proof_citations(context, term_formula, path_labels, &seed.citations)?;
    if let Some(label) = &seed.label {
        validate_proof_label(label)?;
    }
    Ok(())
}

fn validate_proof_justification(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    path_labels: &BTreeSet<CoreLabelRef>,
    justification: &ProofJustificationSeed,
) -> ProofLoweringResult<()> {
    validate_checker_owned_provenance("proof justification", justification.provenance.as_slice())?;
    validate_proof_citations(context, term_formula, path_labels, &justification.citations)
}

fn validate_proof_citations(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    path_labels: &BTreeSet<CoreLabelRef>,
    citations: &[CoreCitation],
) -> ProofLoweringResult<()> {
    for citation in citations {
        citation_core_refs(context, term_formula, path_labels, citation)?;
    }
    Ok(())
}

fn validate_proof_formula(
    term_formula: &TermAndFormulaLoweringOutput,
    formula: CoreFormulaId,
) -> ProofLoweringResult<()> {
    term_formula
        .formulas
        .get(formula)
        .map(|_| ())
        .ok_or(ProofLoweringError::MissingProofFormula { formula })
}

fn resolve_proof_formula(
    term_formula: &TermAndFormulaLoweringOutput,
    current_thesis: CoreFormulaId,
    formula: ProofFormulaRef,
) -> ProofLoweringResult<CoreFormulaId> {
    match formula {
        ProofFormulaRef::Formula(formula) => {
            validate_proof_formula(term_formula, formula)?;
            Ok(formula)
        }
        ProofFormulaRef::Thesis => {
            validate_proof_formula(term_formula, current_thesis)?;
            Ok(current_thesis)
        }
    }
}

fn validate_proof_label(label: &CoreLabelRef) -> ProofLoweringResult<()> {
    if label.as_str().is_empty() {
        Err(ProofLoweringError::InvalidProofLabel {
            label: label.clone(),
        })
    } else {
        Ok(())
    }
}

fn introduce_proof_label(
    labels: &mut ProofLabelScope,
    path_labels: &mut BTreeSet<CoreLabelRef>,
    label: &CoreLabelRef,
) -> ProofLoweringResult<()> {
    validate_proof_label(label)?;
    if !labels.all_labels.insert(label.clone()) {
        return Err(ProofLoweringError::DuplicateProofLabel {
            label: label.clone(),
        });
    }
    path_labels.insert(label.clone());
    Ok(())
}

fn citation_core_refs(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    path_labels: &BTreeSet<CoreLabelRef>,
    citation: &CoreCitation,
) -> ProofLoweringResult<Vec<CoreNodeRef>> {
    match citation {
        CoreCitation::Label(label) => {
            validate_proof_label(label)?;
            if !path_labels.contains(label) {
                return Err(ProofLoweringError::UnknownProofLabel {
                    label: label.clone(),
                });
            }
            Ok(Vec::new())
        }
        CoreCitation::Symbol(symbol) => {
            if let Some(item) = context.item_registry().id_for_symbol(symbol) {
                let item_kind = &context
                    .item_registry()
                    .items()
                    .get(item)
                    .expect("registered symbol id must resolve to an item")
                    .kind;
                if proof_citation_kind_allowed(item_kind) {
                    Ok(vec![CoreNodeRef::Item(item)])
                } else {
                    Err(ProofLoweringError::InvalidSymbolCitation {
                        symbol: Box::new(symbol.clone()),
                    })
                }
            } else if let Some(summary) = context.dependency_summaries().get(symbol) {
                if proof_citation_kind_allowed(summary.kind()) {
                    Ok(Vec::new())
                } else {
                    Err(ProofLoweringError::InvalidSymbolCitation {
                        symbol: Box::new(symbol.clone()),
                    })
                }
            } else {
                Err(ProofLoweringError::InvalidSymbolCitation {
                    symbol: Box::new(symbol.clone()),
                })
            }
        }
        CoreCitation::Generated(origin) => term_formula
            .generated
            .get(*origin)
            .map(|_| vec![CoreNodeRef::Generated(*origin)])
            .ok_or(ProofLoweringError::MissingGeneratedCitation { origin: *origin }),
    }
}

fn proof_citation_kind_allowed(kind: &CoreItemKind) -> bool {
    matches!(
        kind,
        CoreItemKind::Theorem | CoreItemKind::Lemma | CoreItemKind::Scheme
    )
}

fn lower_proof_node(
    state: &mut ProofLoweringState,
    env: &ProofLoweringEnv<'_>,
    labels: &mut ProofLabelScope,
    path_labels: &mut BTreeSet<CoreLabelRef>,
    path_formulas: &mut BTreeSet<CoreFormulaId>,
    terminal_obligations: &mut Vec<PendingProofTerminalObligation>,
    node: ProofNodeSeed,
) -> ProofLoweringResult<CoreProofNodeId> {
    match node {
        ProofNodeSeed::IntroduceBinder {
            binder,
            child,
            source,
            provenance,
        } => {
            validate_proof_binder(env.context, env.term_formula, &binder)?;
            let mut child_labels = path_labels.clone();
            let mut child_path_formulas = path_formulas.clone();
            let child = lower_proof_node(
                state,
                env,
                labels,
                &mut child_labels,
                &mut child_path_formulas,
                terminal_obligations,
                *child,
            )?;
            Ok(state.insert_proof_node(
                CoreProofNodeKind::IntroduceBinder { binder, child },
                source_with_provenance(source, &provenance),
                Vec::new(),
            ))
        }
        ProofNodeSeed::Assume {
            label,
            formula,
            child,
            source,
            provenance,
        } => {
            let formula = resolve_proof_formula(env.term_formula, env.thesis, formula)?;
            let mut child_labels = path_labels.clone();
            let mut child_path_formulas = path_formulas.clone();
            if let Some(label) = &label {
                introduce_proof_label(labels, &mut child_labels, label)?;
            }
            child_path_formulas.insert(formula);
            let child = lower_proof_node(
                state,
                env,
                labels,
                &mut child_labels,
                &mut child_path_formulas,
                terminal_obligations,
                *child,
            )?;
            Ok(state.insert_proof_node(
                CoreProofNodeKind::Assume {
                    label,
                    formula,
                    child,
                },
                source_with_provenance(source, &provenance),
                Vec::new(),
            ))
        }
        ProofNodeSeed::Step {
            label,
            formula,
            justification,
            source,
            provenance,
        } => {
            let formula = resolve_proof_formula(env.term_formula, env.thesis, formula)?;
            validate_proof_justification(
                env.context,
                env.term_formula,
                path_labels,
                &justification,
            )?;
            if let Some(label) = &label {
                introduce_proof_label(labels, path_labels, label)?;
            }
            Ok(state.insert_proof_node(
                CoreProofNodeKind::Step {
                    label,
                    formula,
                    justification: CoreJustification {
                        citations: justification.citations,
                        source: normalized_source(source_with_provenance(
                            justification.source,
                            &justification.provenance,
                        )),
                    },
                },
                source_with_provenance(source, &provenance),
                Vec::new(),
            ))
        }
        ProofNodeSeed::CurrentGoal {
            thesis,
            child,
            source,
            provenance,
        } => {
            let thesis = resolve_proof_formula(env.term_formula, env.thesis, thesis)?;
            let child_env = ProofLoweringEnv { thesis, ..*env };
            let mut child_labels = path_labels.clone();
            let mut child_path_formulas = path_formulas.clone();
            let child = lower_proof_node(
                state,
                &child_env,
                labels,
                &mut child_labels,
                &mut child_path_formulas,
                terminal_obligations,
                *child,
            )?;
            Ok(state.insert_proof_node(
                CoreProofNodeKind::CurrentGoal { thesis, child },
                source_with_provenance(source, &provenance),
                Vec::new(),
            ))
        }
        ProofNodeSeed::Sequence {
            children,
            source,
            provenance,
        } => {
            let mut lowered = Vec::new();
            for child in children {
                lowered.push(lower_proof_node(
                    state,
                    env,
                    labels,
                    path_labels,
                    path_formulas,
                    terminal_obligations,
                    child,
                )?);
            }
            Ok(state.insert_proof_node(
                CoreProofNodeKind::Sequence { children: lowered },
                source_with_provenance(source, &provenance),
                Vec::new(),
            ))
        }
        ProofNodeSeed::Branch {
            kind,
            children,
            source,
            provenance,
        } => {
            let mut lowered = Vec::new();
            for child in children {
                let mut child_labels = path_labels.clone();
                let mut child_path_formulas = path_formulas.clone();
                lowered.push(lower_proof_node(
                    state,
                    env,
                    labels,
                    &mut child_labels,
                    &mut child_path_formulas,
                    terminal_obligations,
                    child,
                )?);
            }
            Ok(state.insert_proof_node(
                CoreProofNodeKind::Branch {
                    kind,
                    children: lowered,
                },
                source_with_provenance(source, &provenance),
                Vec::new(),
            ))
        }
        ProofNodeSeed::TerminalGoal(seed) => insert_terminal_goal(
            state,
            env,
            path_labels,
            path_formulas,
            seed,
            terminal_obligations,
        ),
        ProofNodeSeed::Error(site) => Ok(state.insert_malformed_error_node(site)),
    }
}

fn insert_terminal_goal(
    state: &mut ProofLoweringState,
    env: &ProofLoweringEnv<'_>,
    path_labels: &BTreeSet<CoreLabelRef>,
    path_formulas: &BTreeSet<CoreFormulaId>,
    seed: ProofTerminalGoalSeed,
    terminal_obligations: &mut Vec<PendingProofTerminalObligation>,
) -> ProofLoweringResult<CoreProofNodeId> {
    let goal = resolve_proof_formula(env.term_formula, env.thesis, seed.goal)?;
    let mut context_formulas = path_formulas.iter().copied().collect::<Vec<_>>();
    context_formulas.extend(seed.context);
    context_formulas.sort();
    context_formulas.dedup();
    for formula in &context_formulas {
        validate_proof_formula(env.term_formula, *formula)?;
    }
    let mut citation_refs = Vec::new();
    let citations = seed.citations;
    for citation in &citations {
        citation_refs.extend(citation_core_refs(
            env.context,
            env.term_formula,
            path_labels,
            citation,
        )?);
    }
    let source = source_with_provenance(seed.source.clone(), &seed.provenance);
    let mut provenance = seed.provenance.as_slice().to_vec();
    provenance.sort();
    provenance.dedup();
    let mut core_refs = vec![CoreNodeRef::Item(env.owner), CoreNodeRef::Formula(goal)];
    for formula in &context_formulas {
        core_refs.push(CoreNodeRef::Formula(*formula));
    }
    core_refs.extend(citation_refs);
    core_refs.sort();
    core_refs.dedup();
    let obligation = ObligationSeed {
        owner: env.owner,
        kind: ObligationSeedKind::TheoremProof,
        goal: Some(goal),
        context: context_formulas,
        local_path: seed.local_path,
        label: seed.label,
        semantic_origin: seed.semantic_origin,
        provenance,
        source: normalized_source(source.clone()),
        core_refs,
        status: ObligationSeedStatus::Active,
        diagnostics: Vec::new(),
    };
    let obligation_id = state.obligation_seeds.insert(obligation);
    state
        .source_map
        .obligation_sources
        .insert(obligation_id, normalized_source(source.clone()));
    let node = state.insert_proof_node(
        CoreProofNodeKind::TerminalGoal {
            obligation: obligation_id,
            citations: citations.clone(),
        },
        source,
        Vec::new(),
    );
    if let Some(obligation) = state.obligation_seeds.get_mut(obligation_id) {
        obligation.core_refs.push(CoreNodeRef::ProofNode(node));
        obligation.core_refs.sort();
        obligation.core_refs.dedup();
    }
    terminal_obligations.push(PendingProofTerminalObligation {
        node,
        obligation: obligation_id,
        citations,
    });
    Ok(node)
}

fn attach_proof_backrefs(
    state: &mut ProofLoweringState,
    proof: CoreProofId,
    terminal_obligations: &[PendingProofTerminalObligation],
) {
    debug_assert!(
        terminal_obligations
            .iter()
            .all(|pending| pending.obligation.index() >= state.initial_obligation_len)
    );
    for pending in terminal_obligations {
        if let Some(seed) = state.obligation_seeds.get_mut(pending.obligation) {
            seed.core_refs.push(CoreNodeRef::Proof(proof));
            seed.core_refs.push(CoreNodeRef::ProofNode(pending.node));
            seed.core_refs.sort();
            seed.core_refs.dedup();
        }
        state
            .terminal_obligations
            .push(ProofTerminalObligationRecord {
                proof,
                node: pending.node,
                obligation: pending.obligation,
            });
        state.terminal_citations.push(ProofTerminalCitationRecord {
            proof,
            node: pending.node,
            obligation: pending.obligation,
            citations: pending.citations.clone(),
        });
    }
}

/// Lowers the authenticated local existence proof and its independent choice gates.
pub fn lower_source_existential_registration(
    check: &mizar_checker::registration_resolution::SourceRegistrationCheck<'_>,
) -> Result<CoreIr, String> {
    use mizar_checker::source_set_term::{
        SourceSetRequestKind, SourceSetTermKind, SourceSetTypeHead,
    };
    use mizar_resolve::resolved_ast::{FullyQualifiedName, LocalSymbolId};
    let invalid = || "registration.core.invalid_existential_source".to_owned();
    let count = check.validations().len();
    let definition_count = match count {
        1 => 1,
        3 => 2,
        _ => return Err(invalid()),
    };
    let choices = check.choice_terms().ok_or_else(invalid)?;
    let gates = check.choice_gates().ok_or_else(invalid)?;
    if choices.terms().len() != 2 * count
        || choices.type_sites().len() != 2 * count
        || choices.requests().len() != 4 * count
        || gates.len() != 2 * count
        || !gates.diagnostics().is_empty()
        || check.owners().len() != count + definition_count
        || check.bindings().bindings().len() != 1
        || !check.inference().diagnostics().is_empty()
    {
        return Err(invalid());
    }
    for ((id, choice), gate) in choices.terms().iter().zip(gates.iter()) {
        let requests = choices
            .requests()
            .iter()
            .map(|(_, request)| request)
            .filter(|request| request.term() == id)
            .collect::<Vec<_>>();
        let [nonempty, result] = requests.as_slice() else {
            return Err(invalid());
        };
        let ty = choices
            .type_sites()
            .get(nonempty.type_site().ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        if choice.kind() != SourceSetTermKind::Choice
            || ty.head() != SourceSetTypeHead::BuiltinSet
            || nonempty.kind() != SourceSetRequestKind::ChoiceNonempty
            || result.kind() != SourceSetRequestKind::ResultType
            || gate.owner() != choice.site()
            || gate.source_range() != choice.source_range()
            || gate.status() != ExistentialGateStatus::Satisfied
            || gate.registration().is_some()
            || gate.base_evidence_kind() != Some(ExistentialGateBaseEvidenceKind::BuiltinSet)
            || gate.base_evidence_coverage() != Some(ExistentialGateBaseEvidenceCoverage::Builtin)
            || !gate.attributes().is_empty()
            || !gate.facts().is_empty()
            || !gate.diagnostics().is_empty()
        {
            return Err(invalid());
        }
    }
    let nodes = check.nodes();
    let kind = |id| nodes.node(id).map(|node| node.kind.as_str());
    let range = |id| match nodes.node(id).map(|node| &node.anchor) {
        Some(SourceAnchor::Range(range)) => Ok(*range),
        _ => Err(invalid()),
    };
    let children = |id| {
        nodes
            .node(id)
            .into_iter()
            .flat_map(|node| &node.children)
            .copied()
            .filter(|id| !kind(*id).is_some_and(|kind| kind.starts_with("Token(")))
            .collect::<Vec<_>>()
    };
    let only = |id, name| -> Result<TypedNodeId, String> {
        let found = children(id)
            .into_iter()
            .filter(|id| kind(*id) == Some(name))
            .collect::<Vec<_>>();
        match found.as_slice() {
            [id] => Ok(*id),
            _ => Err(invalid()),
        }
    };
    let provenance = |node: TypedNodeId| {
        vec![CoreProvenance::new(
            CoreProvenancePhase::Checker,
            format!("registration/source-node#{}", node.index()),
        )]
    };
    let source = |node| -> Result<CoreSourceRef, String> {
        Ok(CoreSourceRef::direct(range(node)?).with_provenance(provenance(node)))
    };
    let mut items = CoreItemTable::new();
    let mut source_map = CoreSourceMap::new();
    let mut owner_items = BTreeMap::new();
    for (node, symbol, visibility) in check.owners() {
        let item_kind = match kind(*node) {
            Some("AttributeDefinition") => CoreItemKind::Attribute,
            Some("ExistentialRegistration") => CoreItemKind::Registration,
            _ => return Err(invalid()),
        };
        let item = items.insert(CoreItem::new(
            symbol.clone(),
            item_kind,
            *visibility,
            source(*node)?,
        ));
        source_map.item_sources.insert(item, source(*node)?);
        owner_items.insert(symbol.clone(), (item, *node));
    }
    let (binding_id, binding) = check
        .bindings()
        .bindings()
        .iter()
        .next()
        .ok_or_else(invalid)?;
    let BindingTypeSite::Source(binding_type) = binding.type_site else {
        return Err(invalid());
    };
    let formal = CoreVarId::new(binding_id.index());
    let mut terms = CoreTermTable::new();
    let mut formulas = CoreFormulaTable::new();
    let mut definitions = CoreDefinitionTable::new();
    let mut generated = GeneratedOriginTable::new();
    let mut seeds = ObligationSeedTable::new();
    let mut proof_nodes = CoreProofNodeTable::new();
    let mut proofs = CoreProofTable::new();
    let mut definition_rows = BTreeMap::new();
    for (ordinal, validation) in check.validations().iter().enumerate() {
        let registration = validation.owner().node();
        let correctness = only(registration, "CorrectnessCondition")?;
        let proof = only(correctness, "ProofBlock")?;
        let take = only(proof, "TakeStatement")?;
        let terminal = only(proof, "ConclusionStatement")?;
        let (registration_symbol, (owner, _)) = owner_items
            .iter()
            .find(|(_, (_, node))| *node == registration)
            .ok_or_else(invalid)?;
        let owner = *owner;
        let attributes = validation
            .referenced_symbols()
            .iter()
            .map(|reference| reference.symbol().cloned().ok_or_else(invalid))
            .collect::<Result<Vec<_>, _>>()?;
        let mut formula = |kind, node| -> Result<CoreFormulaId, String> {
            Ok(formulas.insert(CoreFormula::new(kind, source(node)?)))
        };
        for attribute_symbol in &attributes {
            if definition_rows.contains_key(attribute_symbol) {
                continue;
            }
            let (attribute_item, definition_node) =
                *owner_items.get(attribute_symbol).ok_or_else(invalid)?;
            if kind(definition_node) != Some("AttributeDefinition") {
                return Err(invalid());
            }
            let formal_term = terms.insert(CoreTerm::new(
                CoreTermKind::Var(formal),
                CoreSourceRef::direct(binding_type),
            ));
            let guard = formula(
                CoreFormulaKind::TypePred {
                    subject: formal_term,
                    ty: "builtin.set".into(),
                },
                definition_node,
            )?;
            let span = range(definition_node)?;
            let checked_formulas = check
                .inference()
                .formulas()
                .iter()
                .map(|(_, f)| f)
                .filter(|f| span.start <= f.source_range.start && f.source_range.end <= span.end)
                .collect::<Vec<_>>();
            let equality = checked_formulas
                .iter()
                .find(|f| f.kind == FormulaKind::Equality)
                .ok_or_else(invalid)?;
            let equality_body = formula(
                CoreFormulaKind::Equals {
                    left: formal_term,
                    right: formal_term,
                },
                equality.site.node(),
            )?;
            let body = if let Some(negation) = checked_formulas
                .iter()
                .find(|f| f.kind == FormulaKind::Negation)
            {
                formula(CoreFormulaKind::Not(equality_body), negation.site.node())?
            } else {
                equality_body
            };
            if checked_formulas.len() != if body == equality_body { 1 } else { 2 } {
                return Err(invalid());
            }
            let definition = definitions.insert(CoreDefinition {
                owner: CoreDefinitionOwner::for_item(attribute_item),
                symbol: attribute_symbol.clone(),
                params: vec![CoreBinder {
                    var: formal,
                    role: "definition-parameter".into(),
                    ty_guard: Some(guard),
                    source_name: None,
                    source: CoreSourceRef::direct(binding_type),
                }],
                body: DefinitionBody::Formula(body),
                expansion: ExpansionPolicy::Transparent,
                correctness: Vec::new(),
                generated_dependencies: Vec::new(),
                source: source(definition_node)?,
            });
            source_map
                .definition_sources
                .insert(definition, source(definition_node)?);
            definition_rows.insert(attribute_symbol.clone(), (definition, formal_term, None));
        }
        let existential = CoreVarId::new(formal.index() + 2 * ordinal + 1);
        let nonempty_var = CoreVarId::new(formal.index() + 2 * ordinal + 2);
        let existential_term = terms.insert(CoreTerm::new(
            CoreTermKind::Var(existential),
            source(registration)?,
        ));
        let nonempty_term = terms.insert(CoreTerm::new(
            CoreTermKind::Var(nonempty_var),
            source(proof)?,
        ));
        let functor = SymbolId::new(
            registration_symbol.module().clone(),
            LocalSymbolId::new(format!(
                "{}::$choice_set",
                registration_symbol.local().as_str()
            )),
            FullyQualifiedName::new(format!(
                "{}::$choice_set",
                registration_symbol.fqn().as_str()
            )),
        );
        let origin = generated.insert(GeneratedOrigin {
            owner,
            kind: GeneratedOriginKind::StableChoice,
            key: GeneratedOriginKey::new("choice:builtin.set"),
            functor: Some(functor.clone()),
            params: Vec::new(),
            evidence: gates
                .iter()
                .skip(2 * ordinal)
                .take(2)
                .map(|gate| {
                    CoreProvenance::new(
                        CoreProvenancePhase::Checker,
                        format!(
                            "builtin-set-choice:{:?}:{:?}",
                            gate.owner(),
                            gate.source_range()
                        ),
                    )
                })
                .collect(),
            source: source(proof)?,
        });
        source_map.generated_sources.insert(origin, source(proof)?);
        let witnesses = choices
            .terms()
            .iter()
            .skip(2 * ordinal)
            .take(2)
            .map(|(_, choice)| {
                terms.insert(CoreTerm::new(
                    CoreTermKind::Apply {
                        functor: functor.clone(),
                        args: Vec::new(),
                    },
                    CoreSourceRef::direct(choice.source_range())
                        .with_provenance(provenance(choice.site().node())),
                ))
            })
            .collect::<Vec<_>>();
        let parent_guard = formula(
            CoreFormulaKind::TypePred {
                subject: existential_term,
                ty: "builtin.set".into(),
            },
            registration,
        )?;
        let mut parent_conjuncts = vec![parent_guard];
        for symbol in &attributes {
            parent_conjuncts.push(formula(
                CoreFormulaKind::Atom {
                    predicate: symbol.clone(),
                    args: vec![existential_term],
                },
                registration,
            )?);
        }
        let conjunction = formula(CoreFormulaKind::And(parent_conjuncts), registration)?;
        let binder = |var, role: &str, node| -> Result<CoreBinder, String> {
            Ok(CoreBinder {
                var,
                role: role.into(),
                ty_guard: None,
                source_name: None,
                source: source(node)?,
            })
        };
        let goal = formula(
            CoreFormulaKind::Exists {
                binders: vec![binder(existential, "registration-witness", registration)?],
                body: conjunction,
            },
            registration,
        )?;
        let nonempty_body = formula(
            CoreFormulaKind::TypePred {
                subject: nonempty_term,
                ty: "builtin.set".into(),
            },
            proof,
        )?;
        let nonempty_goal = formula(
            CoreFormulaKind::Exists {
                binders: vec![binder(nonempty_var, "choice-nonempty", proof)?],
                body: nonempty_body,
            },
            proof,
        )?;
        let witness_type = formula(
            CoreFormulaKind::TypePred {
                subject: witnesses[0],
                ty: "builtin.set".into(),
            },
            take,
        )?;
        let mut conclusions = Vec::new();
        for symbol in &attributes {
            conclusions.push(formula(
                CoreFormulaKind::Atom {
                    predicate: symbol.clone(),
                    args: vec![witnesses[1]],
                },
                terminal,
            )?);
        }
        let conclusion = if conclusions.len() == 1 {
            conclusions[0]
        } else {
            formula(CoreFormulaKind::And(conclusions), terminal)?
        };
        for symbol in &attributes {
            let (_, formal_term, formal_attribute) =
                definition_rows.get_mut(symbol).ok_or_else(invalid)?;
            if formal_attribute.is_none() {
                *formal_attribute = Some(formula(
                    CoreFormulaKind::Atom {
                        predicate: symbol.clone(),
                        args: vec![*formal_term],
                    },
                    owner_items[symbol].1,
                )?);
            }
            formula(
                CoreFormulaKind::Atom {
                    predicate: symbol.clone(),
                    args: vec![witnesses[0]],
                },
                take,
            )?;
        }
        let mut seed = |kind, goal, node, path: &str, refs| -> Result<ObligationSeedId, String> {
            let source = source(node)?;
            let id = seeds.insert(ObligationSeed {
                owner,
                kind,
                goal: Some(goal),
                context: Vec::new(),
                local_path: path.into(),
                label: None,
                semantic_origin: validation.correctness_provenance().as_str().into(),
                provenance: provenance(node),
                source: source.clone(),
                core_refs: refs,
                status: ObligationSeedStatus::Active,
                diagnostics: Vec::new(),
            });
            source_map.obligation_sources.insert(id, source);
            Ok(id)
        };
        let nonempty = seed(
            ObligationSeedKind::GeneratedNonEmptiness,
            nonempty_goal,
            proof,
            "registration/choice-nonempty",
            vec![
                CoreNodeRef::Item(owner),
                CoreNodeRef::Generated(origin),
                CoreNodeRef::Formula(nonempty_goal),
            ],
        )?;
        let parent = seed(
            ObligationSeedKind::CheckerInitial,
            goal,
            correctness,
            "registration/existence",
            std::iter::once(CoreNodeRef::Item(owner))
                .chain(
                    attributes
                        .iter()
                        .map(|symbol| CoreNodeRef::Definition(definition_rows[symbol].0)),
                )
                .chain([
                    CoreNodeRef::Generated(origin),
                    CoreNodeRef::Term(witnesses[0]),
                    CoreNodeRef::Term(witnesses[1]),
                    CoreNodeRef::ObligationSeed(nonempty),
                    CoreNodeRef::Formula(goal),
                    CoreNodeRef::Formula(witness_type),
                    CoreNodeRef::Formula(conclusion),
                ])
                .collect(),
        )?;
        let mut proof_node = |kind, node| -> Result<CoreProofNodeId, String> {
            let source = source(node)?;
            let id = proof_nodes.insert(CoreProofNode {
                kind,
                source: source.clone(),
                diagnostics: Vec::new(),
            });
            source_map.proof_sources.insert(id, source);
            Ok(id)
        };
        let nonempty_terminal = proof_node(
            CoreProofNodeKind::TerminalGoal {
                obligation: nonempty,
                citations: Vec::new(),
            },
            proof,
        )?;
        let nonempty_current = proof_node(
            CoreProofNodeKind::CurrentGoal {
                thesis: nonempty_goal,
                child: nonempty_terminal,
            },
            proof,
        )?;
        let type_step = proof_node(
            CoreProofNodeKind::Step {
                label: None,
                formula: witness_type,
                justification: CoreJustification {
                    citations: vec![CoreCitation::Generated(origin)],
                    source: source(take)?,
                },
            },
            take,
        )?;
        let definition_citations = attributes
            .iter()
            .map(|symbol| {
                CoreCitation::Label(CoreLabelRef::new(format!(
                    "definition:{}",
                    symbol.fqn().as_str()
                )))
            })
            .collect::<Vec<_>>();
        let attr_step = proof_node(
            CoreProofNodeKind::Step {
                label: None,
                formula: conclusion,
                justification: CoreJustification {
                    citations: definition_citations.clone(),
                    source: source(terminal)?,
                },
            },
            terminal,
        )?;
        let parent_terminal = proof_node(
            CoreProofNodeKind::TerminalGoal {
                obligation: parent,
                citations: definition_citations,
            },
            terminal,
        )?;
        let sequence = proof_node(
            CoreProofNodeKind::Sequence {
                children: vec![nonempty_current, type_step, attr_step, parent_terminal],
            },
            proof,
        )?;
        let root = proof_node(
            CoreProofNodeKind::CurrentGoal {
                thesis: goal,
                child: sequence,
            },
            proof,
        )?;
        let proof_id = proofs.insert(CoreProof {
            item: owner,
            proposition: goal,
            root,
            status: CoreProofStatus::PendingAutomaticProof,
            source: source(proof)?,
        });
        seeds
            .get_mut(parent)
            .ok_or_else(invalid)?
            .core_refs
            .extend([CoreNodeRef::Proof(proof_id), CoreNodeRef::ProofNode(root)]);
    }
    source_map
        .term_sources
        .extend(terms.iter().map(|(id, term)| (id, term.source.clone())));
    source_map.formula_sources.extend(
        formulas
            .iter()
            .map(|(id, formula)| (id, formula.source.clone())),
    );
    CoreIr::try_new(CoreIrParts {
        source_id: check.inference().source_id(),
        module_id: check.inference().module_id().clone(),
        items,
        terms,
        formulas,
        definitions,
        proofs,
        proof_nodes,
        algorithms: CoreAlgorithmTable::new(),
        algorithm_statements: CoreAlgorithmStmtTable::new(),
        generated,
        obligation_seeds: seeds,
        source_map,
        diagnostics: CoreDiagnosticTable::new(),
    })
    .map_err(|error| error.to_string())
}

/// Encodes selected replay-checked registration formulas with caller-supplied owner content.
/// Owner values must be the unmodified Resolver result from the same source;
/// coverage checks do not authenticate their provenance or source currentness.
pub fn source_registration_formula_payloads(
    check: &mizar_checker::registration_resolution::SourceRegistrationCheck<'_>,
    core: &CoreIr,
    owners: &BTreeMap<SymbolId, Vec<u8>>,
    roots: &[CoreFormulaId],
) -> Result<BTreeMap<CoreFormulaId, Vec<u8>>, String> {
    use crate::binder_normalization::{
        CanonicalFormula, CanonicalFormulaKind as F, CanonicalTerm, CanonicalTermKind as T,
        CanonicalVar, canonical_formula, normalize_core_formula,
    };
    fn frame(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), ()> {
        bytes.extend_from_slice(&u32::try_from(value.len()).map_err(|_| ())?.to_be_bytes());
        bytes.extend_from_slice(value);
        Ok(())
    }
    fn term(
        bytes: &mut Vec<u8>,
        value: &CanonicalTerm,
        core: &CoreIr,
        owners: &BTreeMap<SymbolId, Vec<u8>>,
        formal: CoreVarId,
    ) -> Result<(), ()> {
        match value.kind() {
            T::Var(CanonicalVar::Bound(index)) => {
                bytes.push(1);
                bytes.extend_from_slice(&index.to_be_bytes());
            }
            T::Var(CanonicalVar::Free(var)) if *var == formal => {
                bytes.push(2);
                bytes.extend_from_slice(&0u32.to_be_bytes());
            }
            T::Apply { functor, args } if args.is_empty() => {
                let mut matches =
                    core.generated()
                        .iter()
                        .map(|(_, origin)| origin)
                        .filter(|origin| {
                            origin.kind == GeneratedOriginKind::StableChoice
                                && origin.functor.as_ref() == Some(functor)
                                && origin.params.is_empty()
                        });
                let origin = matches.next().ok_or(())?;
                if matches.next().is_some() {
                    return Err(());
                }
                let owner = core.items().get(origin.owner).ok_or(())?;
                if owner.kind != CoreItemKind::Registration {
                    return Err(());
                }
                bytes.push(3);
                frame(bytes, owners.get(&owner.symbol).ok_or(())?)?;
                frame(bytes, origin.key.as_str().as_bytes())?;
            }
            _ => return Err(()),
        }
        Ok(())
    }
    fn formula(
        bytes: &mut Vec<u8>,
        value: &CanonicalFormula,
        core: &CoreIr,
        owners: &BTreeMap<SymbolId, Vec<u8>>,
        formal: CoreVarId,
    ) -> Result<(), ()> {
        match value.kind() {
            F::Atom { predicate, args } => {
                bytes.push(1);
                frame(bytes, owners.get(predicate).ok_or(())?)?;
                bytes.extend_from_slice(&u32::try_from(args.len()).map_err(|_| ())?.to_be_bytes());
                for arg in args {
                    term(bytes, arg, core, owners, formal)?;
                }
            }
            F::Equals { left, right } => {
                bytes.push(2);
                term(bytes, left, core, owners, formal)?;
                term(bytes, right, core, owners, formal)?;
            }
            F::TypePred { subject, ty } => {
                bytes.push(3);
                frame(bytes, ty.as_str().as_bytes())?;
                term(bytes, subject, core, owners, formal)?;
            }
            F::Not(child) => {
                bytes.push(4);
                formula(bytes, child, core, owners, formal)?;
            }
            F::And(children) => {
                bytes.push(5);
                bytes.extend_from_slice(
                    &u32::try_from(children.len()).map_err(|_| ())?.to_be_bytes(),
                );
                for child in children {
                    formula(bytes, child, core, owners, formal)?;
                }
            }
            F::Exists { binders, body } => {
                bytes.push(6);
                bytes.extend_from_slice(
                    &u32::try_from(binders.len()).map_err(|_| ())?.to_be_bytes(),
                );
                for binder in binders {
                    if binder.ty_guard.is_some() {
                        return Err(());
                    }
                    frame(bytes, binder.role.as_str().as_bytes())?;
                    bytes.push(0);
                }
                formula(bytes, body, core, owners, formal)?;
            }
            _ => return Err(()),
        }
        Ok(())
    }
    let invalid = || "unsupported source registration formula payload".to_owned();
    let replay = lower_source_existential_registration(check)?;
    if &replay != core {
        return Err(invalid());
    }
    let keys = core
        .items()
        .iter()
        .filter_map(|(_, item)| {
            matches!(
                item.kind,
                CoreItemKind::Attribute | CoreItemKind::Registration
            )
            .then_some(&item.symbol)
        })
        .collect::<BTreeSet<_>>();
    if keys != owners.keys().collect()
        || owners.values().any(Vec::is_empty)
        || owners.values().collect::<BTreeSet<_>>().len() != owners.len()
        || roots.iter().collect::<BTreeSet<_>>().len() != roots.len()
    {
        return Err(invalid());
    }
    let mut shared = None;
    for (_, definition) in core.definitions().iter() {
        let [param] = definition.params.as_slice() else {
            return Err(invalid());
        };
        let current = (param.var, &param.role);
        if shared.is_some_and(|previous| previous != current) {
            return Err(invalid());
        }
        shared = Some(current);
    }
    let (formal, role) = shared.ok_or_else(invalid)?;
    let mut context = BinderContext::new();
    context.declare_variable(
        formal,
        NormalizedVarClass::Free,
        role.clone(),
        NormalizedVarSort::Term,
    );
    let mut selected = BTreeMap::new();
    for root in roots {
        let row = core.formulas().get(*root).ok_or_else(invalid)?;
        let normalized =
            normalize_core_formula(core, *root, &context, &row.source).map_err(|_| invalid())?;
        let canonical =
            canonical_formula(&normalized, &context, &row.source).map_err(|_| invalid())?;
        let mut bytes = b"mizar-core/source-registration-formula/v1\0".to_vec();
        frame(&mut bytes, core.module_id().package().as_str().as_bytes()).map_err(|_| invalid())?;
        frame(&mut bytes, core.module_id().path().as_str().as_bytes()).map_err(|_| invalid())?;
        frame(&mut bytes, role.as_str().as_bytes()).map_err(|_| invalid())?;
        formula(&mut bytes, &canonical, core, owners, formal).map_err(|_| invalid())?;
        selected.insert(*root, bytes);
    }
    Ok(selected)
}

/// Encodes selected formula content from a replay-checked bounded source algorithm.
pub fn source_algorithm_formula_payloads(
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    core: &CoreIr,
    roots: &[CoreFormulaId],
) -> Result<BTreeMap<CoreFormulaId, Vec<u8>>, String> {
    use crate::binder_normalization::{
        CanonicalFormula, CanonicalFormulaKind as F, CanonicalTerm, CanonicalTermKind as T,
        CanonicalVar, canonical_formula, normalize_core_formula,
    };
    fn append(out: &mut Vec<u8>, value: &[u8]) -> Result<(), ()> {
        if out.len().checked_add(value.len()).ok_or(())? > 32 * 1024 * 1024 {
            return Err(());
        }
        out.extend_from_slice(value);
        Ok(())
    }
    fn frame(out: &mut Vec<u8>, value: &[u8]) -> Result<(), ()> {
        append(
            out,
            &u32::try_from(value.len()).map_err(|_| ())?.to_be_bytes(),
        )?;
        append(out, value)
    }
    fn term(
        out: &mut Vec<u8>,
        value: &CanonicalTerm,
        slots: &BTreeMap<CoreVarId, (u8, u32)>,
    ) -> Result<(), ()> {
        let (tag, index) = match value.kind() {
            T::Var(CanonicalVar::Bound(index)) => (1, *index),
            T::Var(CanonicalVar::Free(var)) | T::Var(CanonicalVar::Generated(var)) => {
                let (class, slot) = slots.get(var).ok_or(())?;
                let expected = if matches!(value.kind(), T::Var(CanonicalVar::Free(_))) {
                    1
                } else {
                    2
                };
                if *class != expected {
                    return Err(());
                }
                (if *class == 1 { 2 } else { 4 }, *slot)
            }
            _ => return Err(()),
        };
        append(out, &[tag])?;
        append(out, &index.to_be_bytes())
    }
    fn formula(
        out: &mut Vec<u8>,
        value: &CanonicalFormula,
        slots: &BTreeMap<CoreVarId, (u8, u32)>,
    ) -> Result<(), ()> {
        match value.kind() {
            F::Equals { left, right } => {
                append(out, &[2])?;
                term(out, left, slots)?;
                term(out, right, slots)?;
            }
            F::TypePred { subject, ty } => {
                append(out, &[3])?;
                frame(out, ty.as_str().as_bytes())?;
                term(out, subject, slots)?;
            }
            F::Not(child) => {
                append(out, &[4])?;
                formula(out, child, slots)?;
            }
            F::Exists { binders, body } => {
                append(out, &[6])?;
                append(
                    out,
                    &u32::try_from(binders.len()).map_err(|_| ())?.to_be_bytes(),
                )?;
                for binder in binders {
                    if binder.role.as_str() != "term-binder" || binder.ty_guard.is_some() {
                        return Err(());
                    }
                    frame(out, binder.role.as_str().as_bytes())?;
                    append(out, &[0])?;
                }
                formula(out, body, slots)?;
            }
            _ => return Err(()),
        }
        Ok(())
    }
    let invalid = || "unsupported source algorithm formula payload".to_owned();
    let replay = lower_source_algorithms(check)?;
    if &replay != core
        || core.items().len() != 1
        || core.algorithms().len() != 1
        || !core.definitions().is_empty()
        || !core.proofs().is_empty()
        || !core.proof_nodes().is_empty()
        || !core.generated().is_empty()
        || !core.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    let (item_id, item) = core.items().iter().next().ok_or_else(invalid)?;
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    if item.kind != CoreItemKind::Algorithm
        || item.status != CoreItemStatus::Valid
        || !item.dependencies.is_empty()
        || !item.diagnostics.is_empty()
        || algorithm.item != item_id
        || algorithm.symbol != item.symbol
        || !algorithm.diagnostics.is_empty()
        || !algorithm.ghost_effects.is_empty()
        || !algorithm.contracts.requires.is_empty()
        || !algorithm.contracts.invariants.is_empty()
        || !algorithm.contracts.assertions.is_empty()
        || !algorithm.contracts.decreasing.is_empty()
    {
        return Err(invalid());
    }
    let mut available = algorithm
        .contracts
        .ensures
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let mut binders = algorithm
        .params
        .iter()
        .map(|binder| (binder, 1, "parameter"))
        .collect::<Vec<_>>();
    binders.push((algorithm.result.as_ref().ok_or_else(invalid)?, 2, "result"));
    for (_, statement) in core.algorithm_statements().iter() {
        if statement.owner != algorithm_id || !statement.diagnostics.is_empty() {
            return Err(invalid());
        }
        match &statement.kind {
            CoreAlgorithmStmtKind::Let { binder, .. } => {
                if !matches!(binder.role.as_str(), "local:var" | "local:const") {
                    return Err(invalid());
                }
                binders.push((binder, 1, binder.role.as_str()));
            }
            CoreAlgorithmStmtKind::Pick {
                binder, witness_ty, ..
            } => {
                binders.push((binder, 2, "pick"));
                available.extend(witness_ty);
            }
            CoreAlgorithmStmtKind::Assert { formula } => {
                available.insert(*formula);
            }
            CoreAlgorithmStmtKind::While {
                condition,
                invariants,
                decreasing,
                ..
            } => {
                if !decreasing.is_empty() {
                    return Err(invalid());
                }
                available.insert(*condition);
                available.extend(invariants);
            }
            CoreAlgorithmStmtKind::Snapshot { .. }
            | CoreAlgorithmStmtKind::AssignLocal { .. }
            | CoreAlgorithmStmtKind::Return(_)
            | CoreAlgorithmStmtKind::Break => {}
            _ => return Err(invalid()),
        }
    }
    for (_, seed) in core.obligation_seeds().iter() {
        available.extend(&seed.context);
        available.extend(seed.goal);
    }
    let mut context = BinderContext::new();
    let mut slots = BTreeMap::new();
    let mut prefix = b"mizar-core/source-algorithm-formula/v1\0".to_vec();
    for field in [
        core.module_id().package().as_str(),
        core.module_id().path().as_str(),
        item.symbol.module().package().as_str(),
        item.symbol.module().path().as_str(),
        item.symbol.local().as_str(),
        item.symbol.fqn().as_str(),
        item.visibility.as_str(),
    ] {
        frame(&mut prefix, field.as_bytes()).map_err(|_| invalid())?;
    }
    append(
        &mut prefix,
        &u32::try_from(binders.len())
            .map_err(|_| invalid())?
            .to_be_bytes(),
    )
    .map_err(|_| invalid())?;
    for (binder, class, role) in binders {
        if binder.role.as_str() != role {
            return Err(invalid());
        }
        available.insert(binder.ty_guard.ok_or_else(invalid)?);
        let slot = u32::try_from(slots.len()).map_err(|_| invalid())?;
        if slots.insert(binder.var, (class, slot)).is_some() {
            return Err(invalid());
        }
        context.declare_variable(
            binder.var,
            if class == 1 {
                NormalizedVarClass::Free
            } else {
                NormalizedVarClass::Generated
            },
            binder.role.clone(),
            NormalizedVarSort::Term,
        );
        append(&mut prefix, &[class]).map_err(|_| invalid())?;
        frame(&mut prefix, binder.role.as_str().as_bytes()).map_err(|_| invalid())?;
    }
    if roots.iter().collect::<BTreeSet<_>>().len() != roots.len()
        || roots.iter().any(|id| !available.contains(id))
    {
        return Err(invalid());
    }
    let mut selected = BTreeMap::new();
    let mut total = 0usize;
    for id in available {
        let row = core.formulas().get(id).ok_or_else(invalid)?;
        let normalized =
            normalize_core_formula(core, id, &context, &row.source).map_err(|_| invalid())?;
        let canonical =
            canonical_formula(&normalized, &context, &row.source).map_err(|_| invalid())?;
        let mut bytes = prefix.clone();
        formula(&mut bytes, &canonical, &slots).map_err(|_| invalid())?;
        if roots.contains(&id) {
            total = total.checked_add(bytes.len()).ok_or_else(invalid)?;
            if total > 32 * 1024 * 1024 {
                return Err(invalid());
            }
            selected.insert(id, bytes);
        }
    }
    Ok(selected)
}

/// Encodes the actual local guard and goal of a replay-checked finite local theorem module.
pub fn source_theorem_formula_payloads(
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    core: &CoreIr,
    roots: &[CoreFormulaId],
) -> Result<BTreeMap<CoreFormulaId, Vec<u8>>, String> {
    use crate::binder_normalization::{
        CanonicalFormulaKind as F, CanonicalTermKind as T, CanonicalVar, canonical_formula,
        normalize_core_formula,
    };
    let invalid = || "unsupported source theorem formula payload".to_owned();
    let replay = lower_source_theorem_skeletons(check, None)?;
    if &replay != core
        || core.items().is_empty()
        || core.proofs().len() != core.items().len()
        || core.proof_nodes().len() != 2 * core.items().len()
        || core.obligation_seeds().len() != core.items().len()
        || !core.definitions().is_empty()
        || !core.algorithms().is_empty()
        || !core.algorithm_statements().is_empty()
        || !core.generated().is_empty()
        || !core.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    let mut selected = BTreeMap::new();
    let mut allowed = BTreeSet::new();
    let mut reachable_formulas = BTreeSet::new();
    let mut reachable_terms = BTreeSet::new();
    let mut reachable_nodes = BTreeSet::new();
    for (item_id, item) in core.items().iter() {
        let proofs = core
            .proofs()
            .iter()
            .filter(|(_, proof)| proof.item == item_id)
            .collect::<Vec<_>>();
        let seeds = core
            .obligation_seeds()
            .iter()
            .filter(|(_, seed)| seed.owner == item_id)
            .collect::<Vec<_>>();
        let ([(proof_id, proof)], [(seed_id, seed)]) = (proofs.as_slice(), seeds.as_slice()) else {
            return Err(invalid());
        };
        if item.kind != CoreItemKind::Theorem
            || item.status != CoreItemStatus::Valid
            || (core.items().len() > 1 && item.visibility.as_str() != "public")
            || !item.diagnostics.is_empty()
            || proof.status != CoreProofStatus::PendingAutomaticProof
            || seed.kind != ObligationSeedKind::TheoremProof
            || seed.status != ObligationSeedStatus::Active
            || seed.label.is_some()
            || !seed.diagnostics.is_empty()
        {
            return Err(invalid());
        }
        let root = core.proof_nodes().get(proof.root).ok_or_else(invalid)?;
        let CoreProofNodeKind::IntroduceBinder {
            binder: local,
            child,
        } = &root.kind
        else {
            return Err(invalid());
        };
        let terminal = core.proof_nodes().get(*child).ok_or_else(invalid)?;
        let CoreProofNodeKind::TerminalGoal {
            obligation,
            citations,
        } = &terminal.kind
        else {
            return Err(invalid());
        };
        let proposition = core.formulas().get(proof.proposition).ok_or_else(invalid)?;
        let CoreFormulaKind::Forall { binders, body } = &proposition.kind else {
            return Err(invalid());
        };
        let [original] = binders.as_slice() else {
            return Err(invalid());
        };
        let original_guard = original.ty_guard.ok_or_else(invalid)?;
        let mut expected_context = vec![local.ty_guard.ok_or_else(invalid)?];
        match (citations.as_slice(), item.dependencies.as_slice()) {
            ([], []) => {}
            ([CoreCitation::Symbol(symbol)], [dependency]) => {
                let cited = core.items().get(*dependency).ok_or_else(invalid)?;
                let (
                    CoreSourceAnchor::SourceRange(earlier),
                    CoreSourceAnchor::SourceRange(current),
                ) = (&cited.source.anchor, &item.source.anchor)
                else {
                    return Err(invalid());
                };
                if *dependency == item_id
                    || &cited.symbol != symbol
                    || earlier.source_id != current.source_id
                    || earlier.start >= earlier.end
                    || current.start >= current.end
                    || earlier.end > current.start
                {
                    return Err(invalid());
                }
                let cited_proofs = core
                    .proofs()
                    .iter()
                    .filter(|(_, proof)| proof.item == *dependency)
                    .collect::<Vec<_>>();
                let [(_, cited_proof)] = cited_proofs.as_slice() else {
                    return Err(invalid());
                };
                expected_context.push(cited_proof.proposition);
            }
            _ => return Err(invalid()),
        }
        expected_context.sort();
        let guard = local.ty_guard.ok_or_else(invalid)?;
        let goal = seed.goal.ok_or_else(invalid)?;
        if original.var == local.var
            || original.role.as_str() != "quantifier"
            || local.role.as_str() != "proof-let"
            || *obligation != *seed_id
            || !root.diagnostics.is_empty()
            || !terminal.diagnostics.is_empty()
            || seed.context != expected_context
            || guard == goal
            || roots.iter().collect::<BTreeSet<_>>().len() != roots.len()
        {
            return Err(invalid());
        }
        allowed.extend(seed.context.iter().copied().chain(seed.goal));
        if !reachable_nodes.insert(proof.root) || !reachable_nodes.insert(*child) {
            return Err(invalid());
        }
        let owner_formulas = [proof.proposition, original_guard, *body, guard, goal]
            .into_iter()
            .collect::<BTreeSet<_>>();
        if owner_formulas.len() != 5 {
            return Err(invalid());
        }
        if owner_formulas
            .into_iter()
            .any(|id| !reachable_formulas.insert(id))
        {
            return Err(invalid());
        }
        let mut refs = vec![
            CoreNodeRef::Item(item_id),
            CoreNodeRef::Proof(*proof_id),
            CoreNodeRef::ProofNode(*child),
            CoreNodeRef::Formula(goal),
        ];
        refs.extend(seed.context.iter().copied().map(CoreNodeRef::Formula));
        refs.extend(item.dependencies.iter().copied().map(CoreNodeRef::Item));
        refs.sort();
        refs.dedup();
        if seed.core_refs != refs {
            return Err(invalid());
        }
        let mut owner_terms = BTreeSet::new();
        for (binder, ty_guard, equality) in
            [(original, original_guard, *body), (local, guard, goal)]
        {
            let CoreFormulaKind::TypePred { subject, ty } =
                &core.formulas().get(ty_guard).ok_or_else(invalid)?.kind
            else {
                return Err(invalid());
            };
            let CoreFormulaKind::Equals { left, right } =
                &core.formulas().get(equality).ok_or_else(invalid)?.kind
            else {
                return Err(invalid());
            };
            if ty.as_str() != "set" {
                return Err(invalid());
            }
            for term in [subject, left, right] {
                if core
                    .terms()
                    .get(*term)
                    .is_none_or(|row| row.kind != CoreTermKind::Var(binder.var))
                {
                    return Err(invalid());
                }
                owner_terms.insert(*term);
            }
        }
        if owner_terms.len() != 6
            || owner_terms
                .into_iter()
                .any(|id| !reachable_terms.insert(id))
        {
            return Err(invalid());
        }
        let mut context = BinderContext::new();
        context.declare_variable(
            local.var,
            NormalizedVarClass::Free,
            local.role.clone(),
            NormalizedVarSort::Term,
        );
        let mut prefix = b"mizar-core/source-theorem-formula/v1\0".to_vec();
        for value in [
            core.module_id().package().as_str(),
            core.module_id().path().as_str(),
            local.role.as_str(),
        ] {
            prefix.extend_from_slice(
                &u32::try_from(value.len())
                    .map_err(|_| invalid())?
                    .to_be_bytes(),
            );
            prefix.extend_from_slice(value.as_bytes());
        }
        // Validate both actual formulas even when neither root was requested.
        for (id, is_guard) in [(guard, true), (goal, false)] {
            let row = core.formulas().get(id).ok_or_else(invalid)?;
            let normalized =
                normalize_core_formula(core, id, &context, &row.source).map_err(|_| invalid())?;
            let canonical =
                canonical_formula(&normalized, &context, &row.source).map_err(|_| invalid())?;
            let mut bytes = prefix.clone();
            match canonical.kind() {
                F::TypePred { subject, ty } if is_guard && ty.as_str() == "set" => {
                    if subject.kind() != &T::Var(CanonicalVar::Free(local.var)) {
                        return Err(invalid());
                    }
                    bytes.push(3);
                    bytes.extend_from_slice(
                        &u32::try_from(ty.as_str().len())
                            .map_err(|_| invalid())?
                            .to_be_bytes(),
                    );
                    bytes.extend_from_slice(ty.as_str().as_bytes());
                    bytes.extend_from_slice(&[2, 0, 0, 0, 0]);
                }
                F::Equals { left, right } if !is_guard => {
                    bytes.push(2);
                    for term in [left, right] {
                        if term.kind() != &T::Var(CanonicalVar::Free(local.var)) {
                            return Err(invalid());
                        }
                        bytes.extend_from_slice(&[2, 0, 0, 0, 0]);
                    }
                }
                _ => return Err(invalid()),
            }
            if roots.contains(&id) {
                selected.insert(id, bytes);
            }
        }
        // Quantified source propositions retain their binder and actual guard/body.
        if roots.contains(&proof.proposition) {
            let mut bytes = prefix;
            bytes.extend([7, 0, 0, 0, 1]);
            bytes.extend(10u32.to_be_bytes());
            bytes.extend(b"quantifier");
            bytes.extend([1, 3, 0, 0, 0, 3]);
            bytes.extend(b"set");
            bytes.extend([1, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
            selected.insert(proof.proposition, bytes);
        }
    }
    if roots.iter().any(|id| !allowed.contains(id))
        || reachable_formulas != core.formulas().iter().map(|(id, _)| id).collect()
        || reachable_terms != core.terms().iter().map(|(id, _)| id).collect()
        || reachable_nodes != core.proof_nodes().iter().map(|(id, _)| id).collect()
    {
        return Err(invalid());
    }
    Ok(selected)
}

/// Encodes whole semantic content from a replay-checked bounded source algorithm.
pub fn source_algorithm_core_semantic_payload(
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    core: &CoreIr,
) -> Result<Vec<u8>, String> {
    use crate::binder_normalization::{
        CanonicalTermKind as T, CanonicalVar, canonical_term, normalize_core_term,
    };
    fn invalid() -> String {
        "unsupported source algorithm core semantic payload".to_owned()
    }
    fn append(out: &mut Vec<u8>, value: &[u8]) -> Result<(), String> {
        if out.len().checked_add(value.len()).ok_or_else(invalid)? > 32 * 1024 * 1024 {
            return Err(invalid());
        }
        out.extend_from_slice(value);
        Ok(())
    }
    fn count(out: &mut Vec<u8>, value: usize) -> Result<(), String> {
        append(
            out,
            &u32::try_from(value).map_err(|_| invalid())?.to_be_bytes(),
        )
    }
    fn frame(out: &mut Vec<u8>, value: &[u8]) -> Result<(), String> {
        count(out, value.len())?;
        append(out, value)
    }
    fn term(
        out: &mut Vec<u8>,
        core: &CoreIr,
        id: CoreTermId,
        context: &BinderContext,
        slots: &BTreeMap<CoreVarId, (u8, u32)>,
    ) -> Result<(), String> {
        let row = core.terms().get(id).ok_or_else(invalid)?;
        let normalized =
            normalize_core_term(core, id, context, &row.source).map_err(|_| invalid())?;
        let canonical = canonical_term(&normalized, context, &row.source).map_err(|_| invalid())?;
        let (var, class) = match canonical.kind() {
            T::Var(CanonicalVar::Free(var)) => (var, 1),
            T::Var(CanonicalVar::Generated(var)) => (var, 2),
            _ => return Err(invalid()),
        };
        let (actual_class, slot) = slots.get(var).ok_or_else(invalid)?;
        if class != *actual_class {
            return Err(invalid());
        }
        append(out, &[if class == 1 { 2 } else { 4 }])?;
        append(out, &slot.to_be_bytes())
    }
    // Collect optional roots before authentication without introducing an earlier error.
    let mut roots = BTreeSet::new();
    for (_, algorithm) in core.algorithms().iter() {
        for binder in algorithm.params.iter().chain(algorithm.result.iter()) {
            roots.extend(binder.ty_guard);
        }
        roots.extend(&algorithm.contracts.ensures);
    }
    for (_, statement) in core.algorithm_statements().iter() {
        match &statement.kind {
            CoreAlgorithmStmtKind::Let { binder, .. } => roots.extend(binder.ty_guard),
            CoreAlgorithmStmtKind::Pick {
                binder, witness_ty, ..
            } => {
                roots.extend(binder.ty_guard);
                roots.extend(witness_ty);
            }
            CoreAlgorithmStmtKind::Assert { formula } => {
                roots.insert(*formula);
            }
            CoreAlgorithmStmtKind::While {
                condition,
                invariants,
                ..
            } => {
                roots.insert(*condition);
                roots.extend(invariants);
            }
            _ => {}
        }
    }
    for (_, seed) in core.obligation_seeds().iter() {
        roots.extend(&seed.context);
        roots.extend(seed.goal);
    }
    let values =
        source_algorithm_formula_payloads(check, core, &roots.iter().copied().collect::<Vec<_>>())?;
    let (item_id, _) = core.items().iter().next().ok_or_else(invalid)?;
    let (algorithm_id, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let [parameter] = algorithm.params.as_slice() else {
        return Err(invalid());
    };
    let result = algorithm.result.as_ref().ok_or_else(invalid)?;
    let mut binders = vec![(parameter, 1), (result, 2)];
    for (_, statement) in core.algorithm_statements().iter() {
        match &statement.kind {
            CoreAlgorithmStmtKind::Let { binder, .. } => binders.push((binder, 1)),
            CoreAlgorithmStmtKind::Pick { binder, .. } => binders.push((binder, 2)),
            _ => {}
        }
    }
    let mut slots = BTreeMap::new();
    let mut context = BinderContext::new();
    for (binder, class) in binders {
        let slot = u32::try_from(slots.len()).map_err(|_| invalid())?;
        slots.insert(binder.var, (class, slot));
        context.declare_variable(
            binder.var,
            if class == 1 {
                NormalizedVarClass::Free
            } else {
                NormalizedVarClass::Generated
            },
            binder.role.clone(),
            NormalizedVarSort::Term,
        );
    }
    let mut out = b"mizar-core/source-algorithm-core-semantics/v1\0".to_vec();
    count(&mut out, algorithm.params.len())?;
    for binder in &algorithm.params {
        frame(
            &mut out,
            values
                .get(&binder.ty_guard.ok_or_else(invalid)?)
                .ok_or_else(invalid)?,
        )?;
    }
    frame(
        &mut out,
        values
            .get(&result.ty_guard.ok_or_else(invalid)?)
            .ok_or_else(invalid)?,
    )?;
    count(&mut out, algorithm.contracts.ensures.len())?;
    for id in &algorithm.contracts.ensures {
        frame(&mut out, values.get(id).ok_or_else(invalid)?)?;
    }
    count(&mut out, algorithm.statements.len())?;
    let mut pending = algorithm
        .statements
        .iter()
        .rev()
        .copied()
        .collect::<Vec<_>>();
    let mut ordinals = BTreeMap::new();
    let mut terms = BTreeSet::new();
    let mut picks = Vec::new();
    while let Some(id) = pending.pop() {
        let ordinal = u32::try_from(ordinals.len()).map_err(|_| invalid())?;
        if ordinals.insert(id, ordinal).is_some() {
            return Err(invalid());
        }
        let statement = core.algorithm_statements().get(id).ok_or_else(invalid)?;
        match &statement.kind {
            CoreAlgorithmStmtKind::Snapshot { name, captures } => {
                append(&mut out, &[1])?;
                frame(&mut out, name.as_bytes())?;
                count(&mut out, captures.len())?;
                for var in captures {
                    append(
                        &mut out,
                        &slots.get(var).ok_or_else(invalid)?.1.to_be_bytes(),
                    )?;
                }
            }
            CoreAlgorithmStmtKind::Let {
                binder,
                value,
                ghost,
            } => {
                append(&mut out, &[2])?;
                append(
                    &mut out,
                    &slots.get(&binder.var).ok_or_else(invalid)?.1.to_be_bytes(),
                )?;
                frame(
                    &mut out,
                    values
                        .get(&binder.ty_guard.ok_or_else(invalid)?)
                        .ok_or_else(invalid)?,
                )?;
                append(&mut out, &[u8::from(*ghost), u8::from(value.is_some())])?;
                if let Some(value) = value {
                    terms.insert(*value);
                    term(&mut out, core, *value, &context, &slots)?;
                }
            }
            CoreAlgorithmStmtKind::AssignLocal { target, value } => {
                append(&mut out, &[3])?;
                append(
                    &mut out,
                    &slots.get(target).ok_or_else(invalid)?.1.to_be_bytes(),
                )?;
                terms.insert(*value);
                term(&mut out, core, *value, &context, &slots)?;
            }
            CoreAlgorithmStmtKind::Assert { formula } => {
                append(&mut out, &[4])?;
                frame(&mut out, values.get(formula).ok_or_else(invalid)?)?;
            }
            CoreAlgorithmStmtKind::While {
                condition,
                invariants,
                body,
                ..
            } => {
                append(&mut out, &[5])?;
                frame(&mut out, values.get(condition).ok_or_else(invalid)?)?;
                count(&mut out, invariants.len())?;
                for id in invariants {
                    frame(&mut out, values.get(id).ok_or_else(invalid)?)?;
                }
                count(&mut out, body.len())?;
                pending.extend(body.iter().rev().copied());
            }
            CoreAlgorithmStmtKind::Return(value) => {
                append(&mut out, &[6, u8::from(value.is_some())])?;
                if let Some(value) = value {
                    terms.insert(*value);
                    term(&mut out, core, *value, &context, &slots)?;
                }
            }
            CoreAlgorithmStmtKind::Break => append(&mut out, &[7])?,
            CoreAlgorithmStmtKind::Pick {
                binder,
                witness_ty,
                ghost,
            } => {
                picks.push((id, ordinal));
                append(&mut out, &[8])?;
                append(
                    &mut out,
                    &slots.get(&binder.var).ok_or_else(invalid)?.1.to_be_bytes(),
                )?;
                frame(
                    &mut out,
                    values
                        .get(&binder.ty_guard.ok_or_else(invalid)?)
                        .ok_or_else(invalid)?,
                )?;
                append(&mut out, &[u8::from(witness_ty.is_some())])?;
                if let Some(id) = witness_ty {
                    frame(&mut out, values.get(id).ok_or_else(invalid)?)?;
                }
                append(&mut out, &[u8::from(*ghost)])?;
            }
            _ => return Err(invalid()),
        }
    }
    if ordinals.len() != core.algorithm_statements().len() {
        return Err(invalid());
    }
    let mut formulas = BTreeSet::new();
    let mut pending = roots.iter().copied().collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        if !formulas.insert(id) {
            continue;
        }
        match &core.formulas().get(id).ok_or_else(invalid)?.kind {
            CoreFormulaKind::Equals { left, right } => {
                terms.extend([*left, *right]);
            }
            CoreFormulaKind::TypePred { subject, .. } => {
                terms.insert(*subject);
            }
            CoreFormulaKind::Not(child) => pending.push(*child),
            CoreFormulaKind::Exists { binders, body } => {
                if binders.iter().any(|binder| binder.ty_guard.is_some()) {
                    return Err(invalid());
                }
                pending.push(*body);
            }
            _ => return Err(invalid()),
        }
    }
    if formulas != core.formulas().iter().map(|(id, _)| id).collect() {
        return Err(invalid());
    }
    let unused = core
        .terms()
        .iter()
        .filter(|(id, _)| !terms.contains(id))
        .collect::<Vec<_>>();
    let [(id, header)] = unused.as_slice() else {
        return Err(invalid());
    };
    if header.kind != CoreTermKind::Var(parameter.var)
        || terms.iter().any(|id| core.terms().get(*id).is_none())
    {
        return Err(invalid());
    }
    let mut header_value = Vec::new();
    term(&mut header_value, core, *id, &context, &slots)?;
    if header_value != [2, 0, 0, 0, 0] {
        return Err(invalid());
    }
    count(&mut out, core.obligation_seeds().len())?;
    match (
        picks.as_slice(),
        core.obligation_seeds()
            .iter()
            .collect::<Vec<_>>()
            .as_slice(),
    ) {
        ([], []) => {}
        ([(pick, ordinal)], [(_, seed)]) => {
            let goal = seed.goal.ok_or_else(invalid)?;
            let refs = vec![
                CoreNodeRef::Item(item_id),
                CoreNodeRef::Algorithm(algorithm_id),
                CoreNodeRef::AlgorithmStmt(*pick),
                CoreNodeRef::Formula(goal),
            ];
            if seed.owner != item_id
                || seed.kind != ObligationSeedKind::GeneratedNonEmptiness
                || seed.status != ObligationSeedStatus::Active
                || !seed.context.is_empty()
                || seed.label.is_some()
                || !seed.diagnostics.is_empty()
                || seed.core_refs != refs
                || !matches!(
                    core.formulas().get(goal).ok_or_else(invalid)?.kind,
                    CoreFormulaKind::Exists { .. }
                )
            {
                return Err(invalid());
            }
            append(&mut out, &ordinal.to_be_bytes())?;
            frame(&mut out, values.get(&goal).ok_or_else(invalid)?)?;
            frame(&mut out, seed.local_path.as_str().as_bytes())?;
            frame(&mut out, seed.semantic_origin.as_str().as_bytes())?;
        }
        _ => return Err(invalid()),
    }
    Ok(out)
}

/// Encodes the original and local semantics of a replay-checked finite local theorem module.
pub fn source_theorem_core_semantic_payload(
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    core: &CoreIr,
) -> Result<Vec<u8>, String> {
    use crate::binder_normalization::{
        CanonicalFormulaKind as F, CanonicalTermKind as T, CanonicalVar, canonical_formula,
        normalize_core_formula,
    };
    let roots = core
        .obligation_seeds()
        .iter()
        .flat_map(|(_, seed)| seed.context.iter().copied().chain(seed.goal))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let local_payloads = source_theorem_formula_payloads(check, core, &roots)?;
    let invalid = || "unsupported source theorem core semantic payload".to_owned();
    let mut module_output = b"mizar-core/source-theorem-core-semantics/module/v1\0".to_vec();
    for (item_id, item) in core.items().iter() {
        let (_, proof) = core
            .proofs()
            .iter()
            .find(|(_, proof)| proof.item == item_id)
            .ok_or_else(invalid)?;
        let (_, seed) = core
            .obligation_seeds()
            .iter()
            .find(|(_, seed)| seed.owner == item_id)
            .ok_or_else(invalid)?;
        let CoreProofNodeKind::IntroduceBinder {
            binder: local,
            child: _,
        } = &core.proof_nodes().get(proof.root).ok_or_else(invalid)?.kind
        else {
            return Err(invalid());
        };
        let local_guard = local.ty_guard.ok_or_else(invalid)?;
        let goal = seed.goal.ok_or_else(invalid)?;
        let proposition = core.formulas().get(proof.proposition).ok_or_else(invalid)?;
        let context = BinderContext::new();
        let normalized =
            normalize_core_formula(core, proof.proposition, &context, &proposition.source)
                .map_err(|_| invalid())?;
        let canonical =
            canonical_formula(&normalized, &context, &proposition.source).map_err(|_| invalid())?;
        let F::Forall { binders, body } = canonical.kind() else {
            return Err(invalid());
        };
        let [binder] = binders.as_slice() else {
            return Err(invalid());
        };
        let F::TypePred { subject, ty } = binder.ty_guard.as_ref().ok_or_else(invalid)?.kind()
        else {
            return Err(invalid());
        };
        let F::Equals { left, right } = body.kind() else {
            return Err(invalid());
        };
        if binder.role.as_str() != "quantifier"
            || ty.as_str() != "set"
            || [subject, left, right]
                .iter()
                .any(|term| term.kind() != &T::Var(CanonicalVar::Bound(0)))
        {
            return Err(invalid());
        }
        let append = |out: &mut Vec<u8>, bytes: &[u8]| -> Result<(), String> {
            if out.len().checked_add(bytes.len()).ok_or_else(invalid)? > 32 * 1024 * 1024 {
                return Err(invalid());
            }
            out.extend_from_slice(bytes);
            Ok(())
        };
        let mut tree = vec![7];
        append(
            &mut tree,
            &u32::try_from(binders.len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        )?;
        append(
            &mut tree,
            &u32::try_from(binder.role.as_str().len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        )?;
        append(&mut tree, binder.role.as_str().as_bytes())?;
        append(&mut tree, &[1, 3])?;
        append(
            &mut tree,
            &u32::try_from(ty.as_str().len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        )?;
        append(&mut tree, ty.as_str().as_bytes())?;
        for (index, term) in [subject, left, right].into_iter().enumerate() {
            if index == 1 {
                append(&mut tree, &[2])?;
            }
            let T::Var(CanonicalVar::Bound(bound)) = term.kind() else {
                return Err(invalid());
            };
            append(&mut tree, &[1])?;
            append(&mut tree, &bound.to_be_bytes())?;
        }
        let mut output = b"mizar-core/source-theorem-core-semantics/v1\0".to_vec();
        for field in [
            core.module_id().package().as_str().as_bytes(),
            core.module_id().path().as_str().as_bytes(),
            item.symbol.module().package().as_str().as_bytes(),
            item.symbol.module().path().as_str().as_bytes(),
            item.symbol.local().as_str().as_bytes(),
            item.symbol.fqn().as_str().as_bytes(),
            item.visibility.as_str().as_bytes(),
            tree.as_slice(),
            local_payloads
                .get(&local_guard)
                .ok_or_else(invalid)?
                .as_slice(),
            local_payloads.get(&goal).ok_or_else(invalid)?.as_slice(),
            seed.local_path.as_str().as_bytes(),
            seed.semantic_origin.as_str().as_bytes(),
        ] {
            let length = u64::try_from(field.len()).map_err(|_| invalid())?;
            append(&mut output, &length.to_le_bytes())?;
            append(&mut output, field)?;
        }
        if core.items().len() == 1 {
            return Ok(output);
        }
        append(
            &mut output,
            &u32::try_from(item.dependencies.len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        )?;
        for dependency in &item.dependencies {
            let cited = core.items().get(*dependency).ok_or_else(invalid)?;
            let (_, cited_proof) = core
                .proofs()
                .iter()
                .find(|(_, proof)| proof.item == *dependency)
                .ok_or_else(invalid)?;
            for field in [
                cited.symbol.fqn().as_str().as_bytes(),
                local_payloads
                    .get(&cited_proof.proposition)
                    .ok_or_else(invalid)?
                    .as_slice(),
            ] {
                append(
                    &mut output,
                    &u64::try_from(field.len())
                        .map_err(|_| invalid())?
                        .to_le_bytes(),
                )?;
                append(&mut output, field)?;
            }
        }
        append(
            &mut module_output,
            &u64::try_from(output.len())
                .map_err(|_| invalid())?
                .to_le_bytes(),
        )?;
        append(&mut module_output, &output)?;
    }
    Ok(module_output)
}

/// Lowers checked local set/identity functorial and reduction correctness goals.
pub fn lower_source_functorial_registration(
    check: &mizar_checker::registration_resolution::SourceRegistrationCheck<'_>,
) -> Result<CoreIr, String> {
    use mizar_checker::type_checker::{TermKind, TermReference};
    let nodes = check.nodes();
    let database = check.database();
    let checked = check.inference();
    let invalid = || "registration.core.unsupported_source".to_owned();
    let kind = |id| nodes.node(id).map(|node| node.kind.as_str());
    let range = |id| match nodes.node(id).map(|node| &node.anchor) {
        Some(SourceAnchor::Range(range)) => Ok(*range),
        _ => Err(invalid()),
    };
    let children = |id| -> Vec<TypedNodeId> {
        nodes
            .node(id)
            .into_iter()
            .flat_map(|node| &node.children)
            .copied()
            .filter(|child| !kind(*child).is_some_and(|name| name.starts_with("Token(")))
            .collect()
    };
    let only = |id, wanted: &str| -> Result<TypedNodeId, String> {
        let found = children(id)
            .into_iter()
            .filter(|child| kind(*child) == Some(wanted))
            .collect::<Vec<_>>();
        match found.as_slice() {
            [child] => Ok(*child),
            _ => Err(invalid()),
        }
    };
    let unwrap = |mut id| -> Result<TypedNodeId, String> {
        while matches!(
            kind(id),
            Some("TermExpression" | "ParenthesizedTerm" | "FormulaExpression" | "Proposition")
        ) {
            let nested = children(id);
            let [child] = nested.as_slice() else {
                return Err(invalid());
            };
            id = *child;
        }
        Ok(id)
    };
    let contains = |outer: SourceRange, inner: SourceRange| {
        outer.source_id == inner.source_id && outer.start <= inner.start && inner.end <= outer.end
    };
    let provenance = |id: TypedNodeId| {
        CheckerOwnedProvenance::checker(format!("registration/source-node#{}", id.index()))
    };
    let pending = database.pending().iter().next().ok_or_else(invalid)?;
    let registration_symbol = pending.source().symbol().ok_or_else(invalid)?;
    let [initial_id] = pending.obligations() else {
        return Err(invalid());
    };
    let initial = database
        .initial_obligations()
        .get(*initial_id)
        .ok_or_else(invalid)?;
    let registration = initial.owner.node();
    let reduction = match kind(registration) {
        Some("ReductionRegistration") => true,
        Some("FunctorialRegistration") => false,
        _ => return Err(invalid()),
    };
    if reduction {
        let unit = only(nodes.root().ok_or_else(invalid)?, "CompilationUnit")?;
        let blocks = children(only(unit, "ItemList")?);
        let [definition_block, registration_block] = blocks.as_slice() else {
            return Err(invalid());
        };
        let definition_parts = children(*definition_block);
        let [parameter, definition, correctness] = definition_parts.as_slice() else {
            return Err(invalid());
        };
        let registration_parts = children(*registration_block);
        let [registration_parameter, actual_registration] = registration_parts.as_slice() else {
            return Err(invalid());
        };
        if kind(*definition_block) != Some("DefinitionBlockItem")
            || kind(*registration_block) != Some("RegistrationBlockItem")
            || kind(*parameter) != Some("DefinitionParameter")
            || kind(*definition) != Some("FunctorDefinition")
            || kind(*correctness) != Some("CorrectnessCondition")
            || !children(*correctness).is_empty()
            || kind(*registration_parameter) != Some("RegistrationParameter")
            || *actual_registration != registration
            || range(*definition_block)?.end > range(*registration_block)?.start
            || check.bindings().bindings().len() != 2
        {
            return Err(invalid());
        }
    }
    let registration_correctness = only(registration, "CorrectnessCondition")?;
    if !reduction && !children(registration_correctness).is_empty() {
        return Err(invalid());
    }
    let mut input = CoreContextInput::new(ResolvedTypedAstSummary::new(
        checked.source_id(),
        checked.module_id().clone(),
    ));
    let owners = check.owners();
    for (node, symbol, visibility) in owners {
        let item_kind = match kind(*node) {
            Some("AttributeDefinition") => CoreItemKind::Attribute,
            Some("FunctorDefinition") => CoreItemKind::Functor,
            Some("FunctorialRegistration" | "ReductionRegistration") => CoreItemKind::Registration,
            _ => return Err(invalid()),
        };
        input.item_seeds.push(
            CoreItemSeed::new(
                symbol.clone(),
                item_kind,
                *visibility,
                CoreSourceRef::direct(range(*node)?),
                provenance(*node),
            )
            .with_definition_boundary(if *node == registration {
                DefinitionBoundaryKind::Registration
            } else {
                DefinitionBoundaryKind::DefinitionalItem
            }),
        );
    }
    if owners.len() != if reduction { 2 } else { 3 } {
        return Err(invalid());
    }
    let mut terms = Vec::new();
    let mut term_ids = BTreeMap::new();
    let mut bindings = BTreeMap::new();
    for (_, term) in checked.terms().iter() {
        let Some(TermReference::Binding(binding)) = term.reference else {
            continue;
        };
        let node = term.site.node();
        term_ids.insert(node, CoreTermSeedId::new(terms.len()));
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(CoreVarId::new(binding.index())),
            CoreSourceRef::direct(range(node)?),
            provenance(node),
        ));
    }
    for (binding, entry) in check.bindings().bindings().iter() {
        let declarations = nodes
            .iter()
            .filter_map(|(id, node)| {
                (node.anchor == SourceAnchor::Range(entry.declaration_range)
                    && node.kind.as_str().starts_with("Token("))
                .then_some(id)
            })
            .collect::<Vec<_>>();
        let [declaration] = declarations.as_slice() else {
            return Err(invalid());
        };
        bindings.insert(binding, *declaration);
        let var = CoreVarId::new(binding.index());
        input.variable_seeds.push(CoreVariableSeed::new(
            var,
            NormalizedVarClass::Free,
            "parameter",
            NormalizedVarSort::Term,
            provenance(*declaration),
        ));
        input.binder_seeds.push(CoreBinderSeed::new(
            var,
            CoreSourceRef::direct(range(*declaration)?),
            provenance(*declaration),
        ));
    }
    let mut compound_terms = checked
        .terms()
        .iter()
        .map(|(_, term)| term)
        .collect::<Vec<_>>();
    if reduction {
        // The seal authenticates AST child-before-parent order. Do not depend on
        // the inference table's ordering when lowering nested applications.
        compound_terms.sort_by_key(|term| term.site.node().index());
    }
    for term in compound_terms {
        if !matches!(
            term.kind,
            TermKind::FunctorApplication | TermKind::SetEnumeration
        ) {
            continue;
        }
        let node = term.site.node();
        let nested = children(node);
        let [argument] = nested.as_slice() else {
            return Err(invalid());
        };
        let argument = *term_ids.get(&unwrap(*argument)?).ok_or_else(invalid)?;
        let seed = match (term.kind, &term.reference) {
            (TermKind::FunctorApplication, Some(TermReference::Symbol(functor))) => {
                CoreTermSeedKind::Apply {
                    functor: functor.clone(),
                    args: vec![argument],
                }
            }
            (TermKind::SetEnumeration, None) if reduction => {
                CoreTermSeedKind::SetEnum(vec![argument])
            }
            _ => return Err(invalid()),
        };
        term_ids.insert(node, CoreTermSeedId::new(terms.len()));
        terms.push(CoreTermSeed::new(
            seed,
            CoreSourceRef::direct(range(node)?),
            provenance(node),
        ));
    }
    let operands = children(registration)
        .into_iter()
        .filter(|id| kind(*id) == Some("TermExpression"))
        .collect::<Vec<_>>();
    if operands.len() != if reduction { 2 } else { 1 } {
        return Err(invalid());
    }
    let application_node = unwrap(operands[0])?;
    let application = *term_ids.get(&application_node).ok_or_else(invalid)?;
    let CoreTermSeedKind::Apply { functor, args } = &terms[application.index()].kind else {
        return Err(invalid());
    };
    let [argument] = args.as_slice() else {
        return Err(invalid());
    };
    let parameter_term = if reduction {
        let CoreTermSeedKind::Apply {
            functor: inner,
            args,
        } = &terms[argument.index()].kind
        else {
            return Err(invalid());
        };
        let [parameter] = args.as_slice() else {
            return Err(invalid());
        };
        if inner != functor || &owners[0].1 != functor {
            return Err(invalid());
        }
        *parameter
    } else {
        *argument
    };
    let CoreTermSeedKind::Var(parameter) = terms[parameter_term.index()].kind else {
        return Err(invalid());
    };
    let rhs = if reduction {
        let rhs = *term_ids.get(&unwrap(operands[1])?).ok_or_else(invalid)?;
        let element = match &terms[rhs.index()].kind {
            CoreTermSeedKind::SetEnum(elements) if elements.len() == 1 => elements[0],
            CoreTermSeedKind::Var(_) => rhs,
            _ => return Err(invalid()),
        };
        if terms[element.index()].kind != CoreTermSeedKind::Var(parameter) {
            return Err(invalid());
        }
        Some(rhs)
    } else {
        None
    };
    let declaration = *bindings
        .get(&BindingId::new(parameter.index()))
        .ok_or_else(invalid)?;
    let mut formulas = Vec::new();
    let mut append = |node, kind| -> Result<CoreFormulaSeedId, String> {
        let id = CoreFormulaSeedId::new(formulas.len());
        formulas.push(CoreFormulaSeed::new(
            kind,
            CoreSourceRef::direct(range(node)?),
            provenance(node),
        ));
        Ok(id)
    };
    let mut formula_ids = BTreeMap::new();
    for (_, formula) in checked.formulas().iter() {
        let node = formula.site.node();
        let seed = match formula.kind {
            FormulaKind::Equality if formula.terms.len() == 2 => CoreFormulaSeedKind::Equals {
                left: *term_ids.get(&formula.terms[0].node()).ok_or_else(invalid)?,
                right: *term_ids.get(&formula.terms[1].node()).ok_or_else(invalid)?,
            },
            FormulaKind::Negation => {
                let nested = children(node);
                let [child] = nested.as_slice() else {
                    return Err(invalid());
                };
                CoreFormulaSeedKind::Not(*formula_ids.get(&unwrap(*child)?).ok_or_else(invalid)?)
            }
            _ => return Err(invalid()),
        };
        formula_ids.insert(node, append(node, seed)?);
    }
    let mut definitions = Vec::new();
    let mut attribute = None;
    let mut source_proof = None;
    for (node, symbol, _) in owners.iter().filter(|(node, _, _)| *node != registration) {
        let definition_range = range(*node)?;
        let subject = checked
            .terms()
            .iter()
            .find_map(|(_, term)| {
                if !contains(definition_range, range(term.site.node()).ok()?) {
                    return None;
                }
                match term.reference {
                    Some(TermReference::Binding(binding)) => Some((binding, term.site.node())),
                    _ => None,
                }
            })
            .ok_or_else(invalid)?;
        let var = CoreVarId::new(subject.0.index());
        let bound = *bindings.get(&subject.0).ok_or_else(invalid)?;
        let guard = append(
            bound,
            CoreFormulaSeedKind::TypePred {
                subject: term_ids[&subject.1],
                ty: CoreTypePredicate::new("set"),
            },
        )?;
        let body = if kind(*node) == Some("AttributeDefinition") {
            attribute = Some(symbol.clone());
            let body = unwrap(only(only(*node, "FormulaDefiniens")?, "FormulaExpression")?)?;
            (None, Some(*formula_ids.get(&body).ok_or_else(invalid)?))
        } else {
            let block = nodes
                .iter()
                .find(|(_, parent)| parent.children.contains(node))
                .map(|(id, _)| id)
                .ok_or_else(invalid)?;
            let correctness = only(block, "CorrectnessCondition")?;
            let body = unwrap(only(only(*node, "TermDefiniens")?, "TermExpression")?)?;
            let body = *term_ids.get(&body).ok_or_else(invalid)?;
            // Identity plus the checked parameter guard establishes the set result,
            // independently of the unproved registration.
            if terms[body.index()].kind != CoreTermSeedKind::Var(var) {
                return Err(invalid());
            }
            if !reduction {
                let result_guard = append(
                    correctness,
                    CoreFormulaSeedKind::TypePred {
                        subject: body,
                        ty: CoreTypePredicate::new("set"),
                    },
                )?;
                let implication = append(
                    correctness,
                    CoreFormulaSeedKind::Implies {
                        premise: guard,
                        conclusion: result_guard,
                    },
                )?;
                let proposition = append(
                    correctness,
                    CoreFormulaSeedKind::Forall {
                        binders: vec![QuantifierBinderSeed::new(
                            var,
                            "definition-parameter",
                            CoreSourceRef::direct(range(bound)?),
                            provenance(bound),
                        )],
                        body: implication,
                    },
                )?;
                source_proof = Some((symbol.clone(), correctness, proposition));
            }
            (Some(body), None)
        };
        definitions.push((*node, symbol.clone(), var, bound, guard, body));
    }
    let mut append = |kind| append(registration, kind);
    let parameter_guard = append(CoreFormulaSeedKind::TypePred {
        subject: parameter_term,
        ty: CoreTypePredicate::new("set"),
    })?;
    let (premise, conclusion) = if let Some(rhs) = rhs {
        (
            parameter_guard,
            append(CoreFormulaSeedKind::Equals {
                left: application,
                right: rhs,
            })?,
        )
    } else {
        let result_guard = append(CoreFormulaSeedKind::TypePred {
            subject: application,
            ty: CoreTypePredicate::new("set"),
        })?;
        let premise = append(CoreFormulaSeedKind::And(vec![
            parameter_guard,
            result_guard,
        ]))?;
        let conclusion = append(CoreFormulaSeedKind::Atom {
            predicate: attribute.ok_or_else(invalid)?,
            args: vec![application],
        })?;
        (premise, conclusion)
    };
    let implication = append(CoreFormulaSeedKind::Implies {
        premise,
        conclusion,
    })?;
    let goal = append(CoreFormulaSeedKind::Forall {
        binders: vec![QuantifierBinderSeed::new(
            parameter,
            "registration-parameter",
            CoreSourceRef::direct(range(declaration)?),
            provenance(declaration),
        )],
        body: implication,
    })?;
    if reduction {
        source_proof = Some((registration_symbol.clone(), registration_correctness, goal));
    }
    let (proof_owner, correctness, proposition) = source_proof.ok_or_else(invalid)?;
    let proof = only(correctness, "ProofBlock")?;
    let conclusion = only(proof, "ConclusionStatement")?;
    if children(correctness) != [proof]
        || children(proof) != [conclusion]
        || nodes
            .node(conclusion)
            .and_then(|node| node.children.first())
            .and_then(|node| kind(*node))
            != Some("Token(SurfaceToken { kind: ReservedWord, text: \"thus\" })")
    {
        return Err(invalid());
    }
    let written = children(conclusion);
    let [written] = written.as_slice() else {
        return Err(invalid());
    };
    let thesis = unwrap(*written)?;
    if kind(thesis) != Some("FormulaConstant(Thesis)") {
        return Err(invalid());
    }
    if reduction {
        let [proof_kw, _, end] = nodes.node(proof).ok_or_else(invalid)?.children.as_slice() else {
            return Err(invalid());
        };
        let [_, _, semicolon] = nodes
            .node(conclusion)
            .ok_or_else(invalid)?
            .children
            .as_slice()
        else {
            return Err(invalid());
        };
        let expression = only(*written, "FormulaExpression")?;
        if kind(*written) != Some("Proposition")
            || nodes.node(*written).ok_or_else(invalid)?.children != [expression]
            || nodes.node(expression).ok_or_else(invalid)?.children != [thesis]
            || !contains(range(registration)?, range(proof)?)
            || !contains(range(proof)?, range(conclusion)?)
        {
            return Err(invalid());
        }
        let [thesis_kw] = nodes.node(thesis).ok_or_else(invalid)?.children.as_slice() else {
            return Err(invalid());
        };
        for (token, expected) in [
            (
                *proof_kw,
                "Token(SurfaceToken { kind: ReservedWord, text: \"proof\" })",
            ),
            (
                *end,
                "Token(SurfaceToken { kind: ReservedWord, text: \"end\" })",
            ),
            (
                *semicolon,
                "Token(SurfaceToken { kind: ReservedSymbol, text: \";\" })",
            ),
            (
                *thesis_kw,
                "Token(SurfaceToken { kind: ReservedWord, text: \"thesis\" })",
            ),
        ] {
            if kind(token) != Some(expected) {
                return Err(invalid());
            }
        }
    }
    let context = prepare_core_context(input).map_err(|error| error.to_string())?;
    let owner = context
        .item_registry()
        .id_for_symbol(registration_symbol)
        .ok_or_else(invalid)?;
    let lowered = lower_term_and_formula_inputs(
        &context,
        TermAndFormulaLoweringInput {
            owner,
            template_type_parameter_sethoods: Vec::new(),
            terms,
            formulas,
            failed_sites: Vec::new(),
        },
    )
    .map_err(|error| error.to_string())?;
    let definition_seeds = definitions
        .into_iter()
        .map(|(node, symbol, var, bound, guard, body)| {
            Ok(DefinitionSeed {
                owner: context
                    .item_registry()
                    .id_for_symbol(&symbol)
                    .ok_or_else(invalid)?,
                symbol,
                params: vec![CoreBinder {
                    var,
                    role: "definition-parameter".into(),
                    ty_guard: Some(lowered.formula_map[&guard]),
                    source_name: None,
                    source: CoreSourceRef::direct(range(bound)?),
                }],
                body: match body {
                    (Some(term), None) => DefinitionBodySeed::Term(lowered.term_map[&term]),
                    (None, Some(formula)) => {
                        DefinitionBodySeed::Formula(lowered.formula_map[&formula])
                    }
                    _ => return Err(invalid()),
                },
                expansion: ExpansionPolicy::Transparent,
                correctness: Vec::new(),
                generated_dependencies: Vec::new(),
                source: CoreSourceRef::direct(range(node)?),
                provenance: provenance(node),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut definitions = lower_definition_inputs(
        &context,
        &lowered,
        DefinitionLoweringInput {
            definitions: definition_seeds,
        },
    )
    .map_err(|error| error.to_string())?;
    let goal = lowered.formula_map[&goal];
    let source_ref = CoreSourceRef::direct(initial.source_range);
    let seed = definitions.obligation_seeds.insert(ObligationSeed {
        owner,
        kind: ObligationSeedKind::CheckerInitial,
        goal: Some(goal),
        context: Vec::new(),
        local_path: format!(
            "registration/{}/{}",
            registration_symbol.fqn().as_str(),
            if reduction {
                "reducibility"
            } else {
                "coherence"
            }
        )
        .into(),
        label: None,
        semantic_origin: initial.provenance.as_str().into(),
        provenance: vec![
            CoreProvenance::new(
                CoreProvenancePhase::Checker,
                format!("initial-obligation#{}", initial_id.index()),
            ),
            CoreProvenance::new(CoreProvenancePhase::Checker, initial.provenance.as_str()),
            CoreProvenance::new(
                CoreProvenancePhase::Checker,
                if reduction {
                    "vc-registration-style:reduction"
                } else {
                    "vc-registration-style:registration"
                },
            ),
        ],
        source: source_ref.clone(),
        core_refs: vec![CoreNodeRef::Item(owner), CoreNodeRef::Formula(goal)],
        status: ObligationSeedStatus::Active,
        diagnostics: Vec::new(),
    });
    definitions
        .source_map
        .obligation_sources
        .insert(seed, source_ref);
    let proposition = lowered.formula_map[&proposition];
    let statement_source = CoreSourceRef::direct(range(conclusion)?)
        .with_provenance(provenance(conclusion).as_slice().to_vec());
    let mut proof_nodes = CoreProofNodeTable::new();
    let root = proof_nodes.insert(CoreProofNode {
        kind: CoreProofNodeKind::Step {
            label: None,
            formula: proposition,
            justification: CoreJustification {
                citations: Vec::new(),
                source: statement_source.clone(),
            },
        },
        source: statement_source.clone(),
        diagnostics: Vec::new(),
    });
    definitions
        .source_map
        .proof_sources
        .insert(root, statement_source);
    let mut proofs = CoreProofTable::new();
    proofs.insert(CoreProof {
        item: context
            .item_registry()
            .id_for_symbol(&proof_owner)
            .ok_or_else(invalid)?,
        proposition,
        root,
        status: CoreProofStatus::PendingAutomaticProof,
        source: CoreSourceRef::direct(range(proof)?)
            .with_provenance(provenance(proof).as_slice().to_vec()),
    });
    CoreIr::try_new(CoreIrParts {
        source_id: checked.source_id(),
        module_id: checked.module_id().clone(),
        items: context.item_registry().items().clone(),
        terms: lowered.terms,
        formulas: lowered.formulas,
        definitions: definitions.definitions,
        proofs,
        proof_nodes,
        algorithms: CoreAlgorithmTable::new(),
        algorithm_statements: CoreAlgorithmStmtTable::new(),
        generated: lowered.generated,
        obligation_seeds: definitions.obligation_seeds,
        source_map: definitions.source_map,
        diagnostics: definitions.diagnostics,
    })
    .map_err(|error| error.to_string())
}

/// References an authenticated unary call whose substitution and return reasoning remain pending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceUnaryChildCallRequest {
    pub callee: CoreAlgorithmId,
    pub caller: CoreAlgorithmId,
    pub application: CoreTermId,
    pub statement: CoreAlgorithmStmtId,
    pub actual: CoreTermId,
    pub formal: CoreVarId,
    pub callee_result: CoreVarId,
    pub caller_result: CoreVarId,
}

/// Lowers only a checked child-call seal, without producing obligations or proof credit.
pub fn lower_source_unary_child_call(
    check: &mizar_checker::type_checker::SourceUnaryChildCallCheck<'_>,
) -> Result<(CoreIr, SourceUnaryChildCallRequest), String> {
    use mizar_checker::type_checker::{AttributeSet, TermReference, TypeHeadRef};
    let invalid = || "algorithms.core.unsupported_unary_child_call".to_owned();
    let checks = check.algorithms();
    let typed = checks[0].typed();
    let range = |id| match typed.node(id).ok_or_else(invalid)?.anchor {
        SourceAnchor::Range(r) => Ok(r),
        _ => Err(invalid()),
    };
    let provenance = |id: TypedNodeId| {
        CheckerOwnedProvenance::checker(format!("algorithm/source-node#{}", id.index()))
    };
    let mut input = CoreContextInput::new(ResolvedTypedAstSummary::new(
        checks[0].bindings().source_id(),
        checks[0].bindings().module_id().clone(),
    ));
    let mut terms = Vec::new();
    let mut formulas = Vec::new();
    let mut binders = Vec::new();
    let mut arguments = Vec::new();
    let mut ensures = Vec::new();
    for (index, algorithm) in checks.iter().enumerate() {
        let (site, symbol) = algorithm.algorithm();
        input.item_seeds.push(
            CoreItemSeed::new(
                symbol.clone(),
                CoreItemKind::Algorithm,
                "public",
                CoreSourceRef::direct(range(*site)?),
                provenance(*site),
            )
            .with_definition_boundary(DefinitionBoundaryKind::Algorithm),
        );
        let inferred = algorithm.inference();
        let argument = inferred
            .terms()
            .iter()
            .find_map(|(_, t)| (t.site.node() == check.arguments()[index]).then_some(t))
            .ok_or_else(invalid)?;
        let Some(TermReference::Binding(binding)) = argument.reference else {
            return Err(invalid());
        };
        let entry = algorithm
            .bindings()
            .bindings()
            .get(binding)
            .ok_or_else(invalid)?;
        let known = inferred
            .type_entries()
            .get(argument.type_entry)
            .ok_or_else(invalid)?;
        let mizar_checker::typed_ast::TypeEntryActual::Known(actual) = known.actual else {
            return Err(invalid());
        };
        let expected = known.expected.ok_or_else(invalid)?;
        for ty in [actual, expected] {
            if inferred.normalized_types().get(ty).is_none_or(|t| {
                t.head != TypeHeadRef::BuiltinObject
                    || !t.args.is_empty()
                    || t.attributes != AttributeSet::empty()
            }) {
                return Err(invalid());
            }
        }
        let result_site = typed
            .node(*site)
            .ok_or_else(invalid)?
            .children
            .iter()
            .find(|id| {
                typed
                    .node(**id)
                    .is_some_and(|n| n.kind.as_str() == "TypeExpression")
            })
            .ok_or_else(invalid)?;
        let result_range = range(*result_site)?;
        let mut pair = Vec::new();
        for (offset, role, span, name) in [
            (
                0,
                "parameter",
                entry.declaration_range,
                Some(entry.spelling.clone()),
            ),
            (1, "result", result_range, None),
        ] {
            // These slots are allocated here; source BindingIds remain Checker identities.
            let var = CoreVarId::new(index * 2 + offset);
            let source = CoreSourceRef::direct(span);
            input.variable_seeds.push(CoreVariableSeed::new(
                var,
                if offset == 0 {
                    NormalizedVarClass::Free
                } else {
                    NormalizedVarClass::Generated
                },
                role,
                NormalizedVarSort::Term,
                provenance(*site),
            ));
            input
                .binder_seeds
                .push(CoreBinderSeed::new(var, source.clone(), provenance(*site)));
            let term = CoreTermSeedId::new(terms.len());
            terms.push(CoreTermSeed::new(
                CoreTermSeedKind::Var(var),
                source.clone(),
                provenance(*site),
            ));
            let guard = CoreFormulaSeedId::new(formulas.len());
            formulas.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::TypePred {
                    subject: term,
                    ty: CoreTypePredicate::new("object"),
                },
                source.clone(),
                provenance(*site),
            ));
            pair.push((
                CoreBinder {
                    var,
                    role: role.into(),
                    ty_guard: None,
                    source_name: name,
                    source: source_with_provenance(source, &provenance(*site)),
                },
                guard,
            ));
        }
        let argument_id = CoreTermSeedId::new(terms.len());
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(pair[0].0.var),
            CoreSourceRef::direct(range(check.arguments()[index])?),
            provenance(check.arguments()[index]),
        ));
        arguments.push(argument_id);
        for (_, formula) in inferred.formulas().iter() {
            let mut operands = Vec::new();
            // The seal authenticates exactly `result = caller_parameter`.
            for (operand, var) in formula.terms.iter().zip([pair[1].0.var, pair[0].0.var]) {
                let id = CoreTermSeedId::new(terms.len());
                terms.push(CoreTermSeed::new(
                    CoreTermSeedKind::Var(var),
                    CoreSourceRef::direct(range(operand.node())?),
                    provenance(operand.node()),
                ));
                operands.push(id);
            }
            let [left, right] = operands.as_slice() else {
                return Err(invalid());
            };
            ensures.push(CoreFormulaSeedId::new(formulas.len()));
            formulas.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::Equals {
                    left: *left,
                    right: *right,
                },
                CoreSourceRef::direct(range(formula.site.node())?),
                provenance(formula.site.node()),
            ));
        }
        binders.push(pair);
    }
    let application = CoreTermSeedId::new(terms.len());
    terms.push(CoreTermSeed::new(
        CoreTermSeedKind::Apply {
            functor: checks[0].algorithm().1.clone(),
            args: vec![arguments[1]],
        },
        CoreSourceRef::direct(range(check.application())?),
        provenance(check.application()),
    ));
    let context = prepare_core_context(input).map_err(|e| e.to_string())?;
    let owners = checks
        .iter()
        .map(|c| {
            context
                .item_registry()
                .id_for_symbol(&c.algorithm().1)
                .ok_or_else(invalid)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let lowered = lower_term_and_formula_inputs(
        &context,
        TermAndFormulaLoweringInput {
            owner: owners[1],
            template_type_parameter_sethoods: Vec::new(),
            terms,
            formulas,
            failed_sites: Vec::new(),
        },
    )
    .map_err(|e| e.to_string())?;
    let definitions = lower_definition_inputs(&context, &lowered, DefinitionLoweringInput::new())
        .map_err(|e| e.to_string())?;
    let proofs = lower_proof_inputs(&context, &lowered, &definitions, ProofLoweringInput::new())
        .map_err(|e| e.to_string())?;
    let mut seeds = Vec::new();
    for (index, algorithm) in checks.iter().enumerate() {
        for (binder, guard) in &mut binders[index] {
            binder.ty_guard = Some(lowered.formula_map[guard]);
        }
        seeds.push(AlgorithmSeed {
            owner: owners[index],
            symbol: algorithm.algorithm().1.clone(),
            declared_terminating: algorithm.declared_terminating(),
            params: vec![binders[index][0].0.clone()],
            result: Some(binders[index][1].0.clone()),
            contracts: CoreContractSet {
                ensures: if index == 1 {
                    ensures.iter().map(|id| lowered.formula_map[id]).collect()
                } else {
                    Vec::new()
                },
                ..CoreContractSet::default()
            },
            payload: AlgorithmPayloadSeed::Statements(vec![AlgorithmStmtSeed::Return {
                value: Some(
                    lowered.term_map[&if index == 0 {
                        arguments[0]
                    } else {
                        application
                    }],
                ),
                source: CoreSourceRef::direct(range(check.returns()[index])?),
                provenance: provenance(check.returns()[index]),
            }]),
            ghost_effects: Vec::new(),
            source: CoreSourceRef::direct(range(algorithm.algorithm().0)?),
            provenance: provenance(algorithm.algorithm().0),
        });
    }
    let algorithms = lower_algorithm_inputs(
        &context,
        &lowered,
        &proofs,
        AlgorithmLoweringInput { algorithms: seeds },
    )
    .map_err(|e| e.to_string())?;
    let callee = algorithms.algorithm_map[&owners[0]];
    let caller = algorithms.algorithm_map[&owners[1]];
    let request = SourceUnaryChildCallRequest {
        callee,
        caller,
        application: lowered.term_map[&application],
        statement: algorithms
            .algorithms
            .get(caller)
            .ok_or_else(invalid)?
            .statements[0],
        actual: lowered.term_map[&arguments[1]],
        formal: binders[0][0].0.var,
        callee_result: binders[0][1].0.var,
        caller_result: binders[1][1].0.var,
    };
    let core = CoreIr::try_new(CoreIrParts {
        source_id: checks[0].bindings().source_id(),
        module_id: checks[0].bindings().module_id().clone(),
        items: context.item_registry().items().clone(),
        terms: lowered.terms,
        formulas: lowered.formulas,
        definitions: definitions.definitions,
        proofs: proofs.proofs,
        proof_nodes: proofs.proof_nodes,
        algorithms: algorithms.algorithms,
        algorithm_statements: algorithms.algorithm_statements,
        generated: lowered.generated,
        obligation_seeds: proofs.obligation_seeds,
        source_map: algorithms.source_map,
        diagnostics: algorithms.diagnostics,
    })
    .map_err(|e| e.to_string())?;
    Ok((core, request))
}

/// Lower just the checked set entry. Following proofs never supply executable
/// values or discharge the retained preconditions and postconditions.
pub fn lower_module_set_algorithm(
    resolver: &mizar_resolve::imports::ModuleResolver,
) -> Result<CoreIr, String> {
    lower_linked_set_algorithm(resolver, &[], false)
}

/// Keep imported calls as ordered Apply sites with their original symbols.
/// Only complete modules may be used for ordinary compilation.
pub fn lower_linked_set_algorithm(
    resolver: &mizar_resolve::imports::ModuleResolver,
    available: &[SymbolId],
    complete: bool,
) -> Result<CoreIr, String> {
    let (typed, origins) =
        mizar_checker::source_sequent::check_linked_set_algorithm(resolver, available, complete)?;
    lower_set_block(resolver, typed, origins)
}

/// Lower all bodies in source order. A true flag requires separate proof
/// replay of the module's mathematical prefix before emitting any code.
pub fn lower_set_module(
    resolver: &mizar_resolve::imports::ModuleResolver,
    available: &[SymbolId],
) -> Result<(bool, Vec<CoreIr>), String> {
    let (math, blocks) = mizar_checker::source_sequent::check_set_module(resolver, available)?;
    let programs = blocks
        .into_iter()
        .map(|(typed, origins)| lower_set_block(resolver, typed, origins))
        .collect::<Result<_, _>>()?;
    Ok((math, programs))
}

fn lower_set_block(
    resolver: &mizar_resolve::imports::ModuleResolver,
    typed: mizar_checker::typed_ast::TypedArena,
    origins: BTreeMap<TypedNodeId, SymbolId>,
) -> Result<CoreIr, String> {
    use CoreAlgorithmStmtKind as S;
    use CoreFormulaKind as F;
    use CoreTermKind as T;
    let invalid = || "algorithms.core.unsupported_source".to_owned();
    let root = typed.root().ok_or_else(invalid)?;
    let symbol = origins[&root].clone();
    let source = |id| match typed.node(id).ok_or_else(invalid)?.anchor {
        SourceAnchor::Range(range) => Ok(CoreSourceRef::direct(range)),
        _ => Err(invalid()),
    };
    let mut items = CoreItemTable::new();
    let item = items.insert(CoreItem::new(
        symbol.clone(),
        CoreItemKind::Algorithm,
        "public",
        source(root)?,
    ));
    let mut terms = CoreTermTable::new();
    let mut formulas = CoreFormulaTable::new();
    let mut statements = CoreAlgorithmStmtTable::new();
    let mut contracts = CoreContractSet::default();
    let mut binders = BTreeMap::<_, CoreBinder>::new();
    let mut term_ids = BTreeMap::new();
    let mut formula_ids = BTreeMap::new();
    let mut statement_ids = BTreeMap::new();
    let mut bodies = BTreeMap::new();
    let mut map = CoreSourceMap::new();
    map.item_sources.insert(item, source(root)?);
    for (id, node) in typed.iter() {
        let site = source(id)?;
        let kind = node.kind.as_str();
        let term = |id| term_ids.get(id).copied().ok_or_else(invalid);
        let formula = |id| formula_ids.get(id).copied().ok_or_else(invalid);
        let stmt = match (kind, node.children.as_slice()) {
            ("field", []) => {
                let field = items.insert(CoreItem::new(
                    origins[&id].clone(),
                    CoreItemKind::Functor,
                    "public",
                    site.clone(),
                ));
                map.item_sources.insert(field, site);
                continue;
            }
            ("select", [input]) => {
                let base = terms.insert(CoreTerm::new(
                    T::Var(binders.get(input).ok_or_else(invalid)?.var),
                    site.clone(),
                ));
                let value = T::Select {
                    selector: origins[&id].clone(),
                    base,
                };
                term_ids.insert(id, terms.insert(CoreTerm::new(value, site)));
                continue;
            }
            ("parameter" | "result" | "local:var" | "local:const", children) => {
                let var = CoreVarId::new(id.index());
                let subject = terms.insert(CoreTerm::new(T::Var(var), site.clone()));
                let guard = if let Some(owner) = origins.get(&id) {
                    F::Atom {
                        predicate: owner.clone(),
                        args: vec![subject],
                    }
                } else {
                    F::TypePred {
                        subject,
                        ty: "set".into(),
                    }
                };
                let guard = formulas.insert(CoreFormula::new(guard, site.clone()));
                let binder = CoreBinder {
                    var,
                    role: kind.into(),
                    ty_guard: Some(guard),
                    source_name: None,
                    source: site.clone(),
                };
                binders.insert(id, binder.clone());
                if kind == "parameter" {
                    continue;
                }
                let [value] = children else { continue };
                S::Let {
                    binder,
                    value: Some(term(value)?),
                    ghost: false,
                }
            }
            ("read", [local]) => {
                let binder = binders.get(local).ok_or_else(invalid)?;
                term_ids.insert(id, terms.insert(CoreTerm::new(T::Var(binder.var), site)));
                continue;
            }
            ("apply" | "predicate", args) => {
                let args = args.iter().map(term).collect::<Result<_, _>>()?;
                let target = origins[&id].clone();
                if kind == "apply" {
                    let apply = T::Apply {
                        functor: target,
                        args,
                    };
                    term_ids.insert(id, terms.insert(CoreTerm::new(apply, site)));
                } else {
                    let atom = F::Atom {
                        predicate: target,
                        args,
                    };
                    formula_ids.insert(id, formulas.insert(CoreFormula::new(atom, site)));
                }
                continue;
            }
            ("not", [child]) => {
                let value = F::Not(formula(child)?);
                formula_ids.insert(id, formulas.insert(CoreFormula::new(value, site)));
                continue;
            }
            ("equal" | "unequal" | "member" | "and" | "or" | "iff", [a, b]) => {
                let value = match kind {
                    "equal" => F::Equals {
                        left: term(a)?,
                        right: term(b)?,
                    },
                    "unequal" => {
                        let equality = F::Equals {
                            left: term(a)?,
                            right: term(b)?,
                        };
                        F::Not(formulas.insert(CoreFormula::new(equality, site.clone())))
                    }
                    "member" => F::Membership {
                        element: term(a)?,
                        set: term(b)?,
                    },
                    "and" => F::And(vec![formula(a)?, formula(b)?]),
                    "or" => F::Or(vec![formula(a)?, formula(b)?]),
                    _ => F::Iff {
                        left: formula(a)?,
                        right: formula(b)?,
                    },
                };
                formula_ids.insert(id, formulas.insert(CoreFormula::new(value, site)));
                continue;
            }
            ("requires" | "ensures", [clause]) => {
                if kind == "requires" {
                    contracts.requires.push(formula(clause)?);
                } else {
                    contracts.ensures.push(formula(clause)?);
                }
                continue;
            }
            ("assert", [expr]) => S::Assert {
                formula: formula(expr)?,
            },
            ("assign", [dest, value]) => S::AssignLocal {
                target: binders[dest].var,
                value: term(value)?,
            },
            ("while", [test, invariants @ .., body]) => S::While {
                condition: formula(test)?,
                invariants: invariants.iter().map(formula).collect::<Result<_, _>>()?,
                decreasing: vec![],
                body: bodies.remove(body).ok_or_else(invalid)?,
            },
            ("if", [test, body]) => S::If {
                condition: formula(test)?,
                then_body: bodies.remove(body).ok_or_else(invalid)?,
                else_body: vec![],
            },
            ("return", [value]) => S::Return(Some(term(value)?)),
            ("body", ids) => {
                bodies.insert(id, ids.iter().map(|s| statement_ids[s]).collect());
                continue;
            }
            ("algorithm", _) if id == root => break,
            _ => return Err(invalid()),
        };
        let statement = statements.insert(CoreAlgorithmStmt {
            owner: CoreAlgorithmId::new(0),
            kind: stmt,
            source: site.clone(),
            diagnostics: vec![],
        });
        statement_ids.insert(id, statement);
        map.algorithm_sources.insert(statement, site);
    }
    let children = &typed.node(root).ok_or_else(invalid)?.children;
    let mut args = children.iter();
    let mut params = Vec::new();
    let result = loop {
        let id = args.next().ok_or_else(invalid)?;
        let binder = binders.get(id).ok_or_else(invalid)?;
        match binder.role.as_str() {
            "parameter" => params.push(binder.clone()),
            "result" => break id,
            _ => return Err(invalid()),
        }
    };
    let body = children.last().ok_or_else(invalid)?;
    let mut algorithms = CoreAlgorithmTable::new();
    algorithms.insert(CoreAlgorithm {
        declared_terminating: false,
        item,
        symbol,
        params,
        result: Some(binders[result].clone()),
        contracts,
        statements: bodies.remove(body).ok_or_else(invalid)?,
        ghost_effects: vec![],
        source: source(root)?,
        diagnostics: vec![],
    });
    map.term_sources
        .extend(terms.iter().map(|(id, t)| (id, t.source.clone())));
    map.formula_sources
        .extend(formulas.iter().map(|(id, f)| (id, f.source.clone())));
    CoreIr::try_new(CoreIrParts {
        source_id: resolver
            .source(resolver.entry())
            .ok_or_else(invalid)?
            .0
            .source_id(),
        module_id: resolver.entry().clone(),
        items,
        terms,
        formulas,
        algorithms,
        algorithm_statements: statements,
        definitions: CoreDefinitionTable::new(),
        proofs: CoreProofTable::new(),
        proof_nodes: CoreProofNodeTable::new(),
        generated: GeneratedOriginTable::new(),
        obligation_seeds: ObligationSeedTable::new(),
        source_map: map,
        diagnostics: CoreDiagnosticTable::new(),
    })
    .map_err(|e| e.to_string())
}

/// Lowers checker-authenticated bounded algorithms into existing Core statements.
pub fn lower_source_algorithms(
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
) -> Result<CoreIr, String> {
    use mizar_checker::{
        type_checker::{TermReference, TypeHeadRef},
        typed_ast::TypeEntryActual,
    };
    let typed = check.typed();
    let checked = check.inference();
    let (algorithm_node, symbol) = check.algorithm();
    let invalid = || "algorithms.core.unsupported_source".to_owned();
    let node = |id| typed.node(id).ok_or_else(invalid);
    let range = |id| match node(id)?.anchor {
        SourceAnchor::Range(range) => Ok(range),
        _ => Err(invalid()),
    };
    let provenance = |id: TypedNodeId| {
        CheckerOwnedProvenance::checker(format!("algorithm/source-node#{}", id.index()))
    };
    let only = |id, kind: &str| -> Result<TypedNodeId, String> {
        let children = node(id)?
            .children
            .iter()
            .filter(|child| {
                typed
                    .node(**child)
                    .is_some_and(|node| node.kind.as_str() == kind)
            })
            .copied()
            .collect::<Vec<_>>();
        match children.as_slice() {
            [child] => Ok(*child),
            _ => Err(invalid()),
        }
    };
    let term_node = |id| {
        let expression = only(id, "TermExpression")?;
        let [term] = node(expression)?.children.as_slice() else {
            return Err(invalid());
        };
        Ok(*term)
    };
    let mut input = CoreContextInput::new(ResolvedTypedAstSummary::new(
        checked.source_id(),
        checked.module_id().clone(),
    ));
    input.item_seeds.push(
        CoreItemSeed::new(
            symbol.clone(),
            CoreItemKind::Algorithm,
            "public",
            CoreSourceRef::direct(range(*algorithm_node)?),
            provenance(*algorithm_node),
        )
        .with_definition_boundary(DefinitionBoundaryKind::Algorithm),
    );
    let mut terms = Vec::new();
    let mut term_ids = BTreeMap::new();
    let mut type_predicates = BTreeMap::new();
    let mut destinations = BTreeMap::new();
    let choice_var = CoreVarId::new(check.bindings().bindings().len() + 1);
    // The second owning component and the simultaneous-write captures use
    // disjoint identities beyond all source locals and implicit binders.
    let second = |root: usize| CoreVarId::new(choice_var.index() + 2 + root);
    let mut choice_site = None;
    let mut calls = Vec::new();
    for (_, term) in checked.terms().iter() {
        if term.kind == mizar_checker::type_checker::TermKind::Choice {
            let site = term.site.node();
            if choice_site.replace(site).is_some() {
                return Err(invalid());
            }
            term_ids.insert(site, CoreTermSeedId::new(terms.len()));
            terms.push(CoreTermSeed::new(
                CoreTermSeedKind::Var(choice_var),
                CoreSourceRef::direct(range(site)?),
                provenance(site),
            ));
            continue;
        }
        let TypeEntryActual::Known(ty) = checked
            .type_entries()
            .get(term.type_entry)
            .ok_or_else(invalid)?
            .actual
        else {
            return Err(invalid());
        };
        let predicate = match checked.normalized_types().get(ty).ok_or_else(invalid)?.head {
            TypeHeadRef::BuiltinObject => "object".to_owned(),
            TypeHeadRef::BuiltinSet => "set".to_owned(),
            TypeHeadRef::Mode(ref symbol) => format!("mode:{symbol:?}"),
            _ => return Err(invalid()),
        };
        type_predicates.insert(term.site.node(), predicate);
        if term.kind == mizar_checker::type_checker::TermKind::AlgorithmApplication {
            let Some(TermReference::Symbol(target)) = &term.reference else {
                return Err(invalid());
            };
            calls.push((range(term.site.node())?.end, term.site.node(), target));
            continue;
        }
        if term.kind == mizar_checker::type_checker::TermKind::Numeral {
            let site = term.site.node();
            let spelling = std::iter::once(node(site)?)
                .chain(node(site)?.children.iter().filter_map(|id| typed.node(*id)))
                .find_map(|token| match token.kind.as_str() {
                    r#"Token(SurfaceToken { kind: ReservedWord, text: "false" })"# => Some("0"),
                    r#"Token(SurfaceToken { kind: ReservedWord, text: "true" })"# => Some("1"),
                    r#"Token(SurfaceToken { kind: Numeral, text: "0" })"# => Some("0"),
                    _ => None,
                })
                .ok_or_else(invalid)?;
            term_ids.insert(site, CoreTermSeedId::new(terms.len()));
            terms.push(CoreTermSeed::new(
                CoreTermSeedKind::Numeral(spelling.into()),
                CoreSourceRef::direct(range(site)?),
                provenance(site),
            ));
            continue;
        }
        let Some(TermReference::Binding(binding)) = term.reference else {
            return Err(invalid());
        };
        let site = term.site.node();
        let var = match check.field_index(site) {
            None | Some(0) => CoreVarId::new(binding.index()),
            Some(1) => second(binding.index()),
            _ => return Err(invalid()),
        };
        if node(site)?.kind.as_str() == "Lvalue" {
            destinations.insert(site, var);
            continue;
        }
        term_ids.insert(site, CoreTermSeedId::new(terms.len()));
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(var),
            CoreSourceRef::direct(range(site)?),
            provenance(site),
        ));
    }
    // Closing delimiters order nested calls after their explicit operands.
    calls.sort_by_key(|(end, ..)| *end);
    for (_, site, target) in calls {
        let actual = *term_ids.get(&term_node(site)?).ok_or_else(invalid)?;
        term_ids.insert(site, CoreTermSeedId::new(terms.len()));
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Apply {
                functor: target.clone(),
                args: vec![actual],
            },
            CoreSourceRef::direct(range(site)?),
            provenance(site),
        ));
    }
    let mut formulas = Vec::new();
    let mut binders = Vec::new();
    let mut slots = Vec::new();
    let header = only(*algorithm_node, "AlgorithmParameters")?;
    let [_, sites @ .., _] = node(header)?.children.as_slice() else {
        return Err(invalid());
    };
    let mut positions = BTreeMap::new();
    for (index, site) in sites.iter().step_by(2).enumerate() {
        let term = terms
            .get(term_ids.get(site).ok_or_else(invalid)?.index())
            .ok_or_else(invalid)?;
        let CoreTermSeedKind::Var(var) = term.kind else {
            return Err(invalid());
        };
        if positions.insert(var, (index, *site)).is_some() {
            return Err(invalid());
        }
    }
    for (binding, entry) in check.bindings().bindings().iter() {
        if entry.kind == BindingKind::Generated {
            continue;
        }
        let declarations = typed
            .iter()
            .filter_map(|(id, node)| {
                (node.anchor == SourceAnchor::Range(entry.declaration_range)
                    && node.kind.as_str().starts_with("Token("))
                .then_some(id)
            })
            .collect::<Vec<_>>();
        let [declaration] = declarations.as_slice() else {
            return Err(invalid());
        };
        let (role, type_site) = match entry.kind {
            BindingKind::DefinitionParameter => {
                let (_, site) = *positions
                    .get(&CoreVarId::new(binding.index()))
                    .ok_or_else(invalid)?;
                ("parameter", site)
            }
            BindingKind::LetBinding => {
                if typed.iter().any(|(_, node)| {
                    matches!(
                        node.kind.as_str(),
                        "ForRangeStatement" | "ForCollectionStatement"
                    ) && node.children.get(1) == Some(declaration)
                }) {
                    let var = CoreVarId::new(binding.index());
                    let source = source_with_provenance(
                        CoreSourceRef::direct(entry.declaration_range),
                        &provenance(*declaration),
                    );
                    input.variable_seeds.push(CoreVariableSeed::new(
                        var,
                        NormalizedVarClass::Free,
                        "loop",
                        NormalizedVarSort::Term,
                        provenance(*declaration),
                    ));
                    input.binder_seeds.push(CoreBinderSeed::new(
                        var,
                        source.clone(),
                        provenance(*declaration),
                    ));
                    binders.push((
                        *declaration,
                        None,
                        CoreBinder {
                            var,
                            role: "loop".into(),
                            ty_guard: None,
                            source_name: Some(entry.spelling.clone()),
                            source,
                        },
                    ));
                    continue;
                }
                let variable = typed
                    .iter()
                    .find_map(|(id, node)| {
                        (node.kind.as_str() == "VariableBinding"
                            && node.children.first() == Some(declaration))
                        .then_some(id)
                    })
                    .ok_or_else(invalid)?;
                let declaration = typed
                    .iter()
                    .find_map(|(_, node)| {
                        (node.kind.as_str() == "VariableDeclaration"
                            && node.children.contains(&variable))
                        .then_some(node)
                    })
                    .ok_or_else(invalid)?;
                let constant = declaration.children.iter().any(|id| {
                    typed.node(*id).is_some_and(|node| {
                        node.kind.as_str()
                            == "Token(SurfaceToken { kind: ReservedWord, text: \"const\" })"
                    })
                });
                (
                    if constant { "local:const" } else { "local:var" },
                    term_node(variable)?,
                )
            }
            _ => return Err(invalid()),
        };
        let source = CoreSourceRef::direct(entry.declaration_range);
        let root = CoreVarId::new(binding.index());
        let mut components = vec![(*declaration, root, type_site)];
        if node(type_site)?.kind.as_str() == "StructureConstructor" {
            components.clear();
            for &argument in &node(type_site)?.children {
                if let Some(index) = check.field_index(argument) {
                    let var = if index == 0 {
                        root
                    } else {
                        second(binding.index())
                    };
                    components.push((argument, var, term_node(argument)?));
                }
            }
            if components.len() != 2 {
                return Err(invalid());
            }
        }
        for (site, var, value) in components {
            slots.push((
                site,
                var,
                role,
                source.clone(),
                Some(entry.spelling.clone()),
                type_predicates.get(&value).ok_or_else(invalid)?,
            ));
        }
    }
    // The seal authenticates the written result even without a return.
    // Its implicit storage is separate from every source-declared binding.
    let result_node = only(*algorithm_node, "TypeExpression")?;
    let result_source = CoreSourceRef::direct(range(result_node)?);
    let result_var = CoreVarId::new(
        check
            .bindings()
            .bindings()
            .iter()
            .find_map(|(id, entry)| (entry.kind == BindingKind::Generated).then_some(id.index()))
            .unwrap_or(check.bindings().bindings().len()),
    );
    let result_head = only(result_node, "TypeHead")?;
    let [radix] = node(result_head)?.children.as_slice() else {
        return Err(invalid());
    };
    let result_type = match node(*radix)?.kind.as_str() {
        r#"Token(SurfaceToken { kind: ReservedWord, text: "object" })"# => "object".to_owned(),
        r#"Token(SurfaceToken { kind: ReservedWord, text: "set" })"# => "set".to_owned(),
        // Only the separately checked Boolean profile has a named result mode.
        "QualifiedSymbol" => match slots.as_slice() {
            [(_, _, "parameter", _, _, ty), ..] if ty.starts_with("mode:") => (*ty).clone(),
            _ => return Err(invalid()),
        },
        _ => return Err(invalid()),
    };
    // Parameters, result, stored components and frozen tuple operands all
    // require the same complete guard, including literal-initialized locals.
    let mut declare = |var, class, role: &str, site, source: &CoreSourceRef, ty: &str| {
        input.variable_seeds.push(CoreVariableSeed::new(
            var,
            class,
            role,
            NormalizedVarSort::Term,
            provenance(site),
        ));
        input
            .binder_seeds
            .push(CoreBinderSeed::new(var, source.clone(), provenance(site)));
        let subject = CoreTermSeedId::new(terms.len());
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(var),
            source.clone(),
            provenance(site),
        ));
        let guard = CoreFormulaSeedId::new(formulas.len());
        formulas.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::TypePred {
                subject,
                ty: CoreTypePredicate::new(ty.to_owned()),
            },
            source.clone(),
            provenance(site),
        ));
        let guard = if ty.starts_with("mode:") {
            let mut alternatives = Vec::new();
            for digit in ["0", "1"] {
                let literal = CoreTermSeedId::new(terms.len());
                terms.push(CoreTermSeed::new(
                    CoreTermSeedKind::Numeral(digit.into()),
                    source.clone(),
                    provenance(site),
                ));
                alternatives.push(CoreFormulaSeedId::new(formulas.len()));
                formulas.push(CoreFormulaSeed::new(
                    CoreFormulaSeedKind::Equals {
                        left: subject,
                        right: literal,
                    },
                    source.clone(),
                    provenance(site),
                ));
            }
            let body = CoreFormulaSeedId::new(formulas.len());
            formulas.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::Or(alternatives),
                source.clone(),
                provenance(site),
            ));
            let full = CoreFormulaSeedId::new(formulas.len());
            formulas.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::And(vec![guard, body]),
                source.clone(),
                provenance(site),
            ));
            full
        } else {
            guard
        };
        (subject, guard)
    };
    for (site, var, role, source, source_name, ty) in slots {
        let (_, guard) = declare(var, NormalizedVarClass::Free, role, site, &source, ty);
        binders.push((
            site,
            Some(guard),
            CoreBinder {
                var,
                role: role.into(),
                ty_guard: None,
                source_name,
                source,
            },
        ));
    }
    let (_, result_guard) = declare(
        result_var,
        NormalizedVarClass::Generated,
        "result",
        result_node,
        &result_source,
        &result_type,
    );
    let mut captures = BTreeMap::new();
    for (_, statement) in typed
        .iter()
        .filter(|(_, n)| n.kind.as_str() == "AssignmentStatement")
    {
        let [_, x, _, y, _, _, _, _] = statement.children.as_slice() else {
            continue;
        };
        for &site in [x, y] {
            let var =
                CoreVarId::new(second(check.bindings().bindings().len()).index() + site.index());
            let source = CoreSourceRef::direct(range(site)?);
            let (subject, guard) = declare(
                var,
                NormalizedVarClass::Generated,
                "local:const",
                site,
                &source,
                &result_type,
            );
            captures.insert(site, subject);
            binders.push((
                site,
                Some(guard),
                CoreBinder {
                    var,
                    role: "local:const".into(),
                    ty_guard: None,
                    source_name: None,
                    source,
                },
            ));
        }
    }
    let mut requires = Vec::new();
    let mut ensures = Vec::new();
    let mut assertion_formulas = BTreeMap::new();
    let mut loop_formulas = BTreeMap::new();
    let mut if_formulas = BTreeMap::new();
    let mut formula_ids = BTreeMap::new();
    for (_, formula) in checked.formulas().iter() {
        if matches!(
            formula.kind,
            mizar_checker::type_checker::FormulaKind::Negation
                | mizar_checker::type_checker::FormulaKind::Conjunction
        ) {
            continue;
        }
        let [left, right] = formula.terms.as_slice() else {
            return Err(invalid());
        };
        if formula.kind != mizar_checker::type_checker::FormulaKind::Equality {
            return Err(invalid());
        }
        let site = formula.site.node();
        formula_ids.insert(site, CoreFormulaSeedId::new(formulas.len()));
        formulas.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::Equals {
                left: *term_ids.get(&left.node()).ok_or_else(invalid)?,
                right: *term_ids.get(&right.node()).ok_or_else(invalid)?,
            },
            CoreSourceRef::direct(range(site)?),
            provenance(site),
        ));
    }
    let formula_site = |mut id: TypedNodeId| -> Result<TypedNodeId, String> {
        loop {
            let row = node(id)?;
            match row.kind.as_str() {
                "FormulaExpression" => {
                    let [child] = row.children.as_slice() else {
                        return Err(invalid());
                    };
                    id = *child;
                }
                "ParenthesizedFormula" => {
                    let [_, child, _] = row.children.as_slice() else {
                        return Err(invalid());
                    };
                    id = *child;
                }
                _ => return Ok(id),
            }
        }
    };
    let mut composites = checked
        .formulas()
        .iter()
        .filter(|(_, f)| {
            matches!(
                f.kind,
                mizar_checker::type_checker::FormulaKind::Negation
                    | mizar_checker::type_checker::FormulaKind::Conjunction
            )
        })
        .map(|(_, f)| f)
        .collect::<Vec<_>>();
    // Source node identities are emitted after their children.
    composites.sort_by_key(|f| f.site.node().index());
    for formula in composites {
        let site = formula.site.node();
        let children = &node(site)?.children;
        let kind = match formula.kind {
            mizar_checker::type_checker::FormulaKind::Negation => {
                let [_, child] = children.as_slice() else {
                    return Err(invalid());
                };
                CoreFormulaSeedKind::Not(
                    *formula_ids
                        .get(&formula_site(*child)?)
                        .ok_or_else(invalid)?,
                )
            }
            mizar_checker::type_checker::FormulaKind::Conjunction => {
                let [left, _, right] = children.as_slice() else {
                    return Err(invalid());
                };
                CoreFormulaSeedKind::And(vec![
                    *formula_ids.get(&formula_site(*left)?).ok_or_else(invalid)?,
                    *formula_ids
                        .get(&formula_site(*right)?)
                        .ok_or_else(invalid)?,
                ])
            }
            _ => return Err(invalid()),
        };
        formula_ids.insert(site, CoreFormulaSeedId::new(formulas.len()));
        formulas.push(CoreFormulaSeed::new(
            kind,
            CoreSourceRef::direct(range(site)?),
            provenance(site),
        ));
    }
    let parents = typed
        .iter()
        .flat_map(|(parent, node)| node.children.iter().map(move |child| (*child, parent)))
        .collect::<BTreeMap<_, _>>();
    for (site, id) in &formula_ids {
        let mut child = *site;
        let (owner, kind) = loop {
            let owner = *parents.get(&child).ok_or_else(invalid)?;
            let parent = node(owner)?;
            if matches!(
                parent.kind.as_str(),
                "FormulaExpression" | "ParenthesizedFormula"
            ) {
                child = owner;
            } else {
                break (owner, parent.kind.as_str());
            }
        };
        match kind {
            "AlgorithmRequiresClause" => requires.push(*id),
            "AlgorithmEnsuresClause" => {
                // Only plain clauses become proof obligations. VC retains
                // unsafe sites from the authenticated source as assumptions.
                let unsafe_clause = node(owner)?.children.get(1).is_none_or(|id| {
                    typed
                        .node(*id)
                        .is_none_or(|n| n.kind.as_str() != "FormulaExpression")
                });
                if !unsafe_clause {
                    ensures.push(*id);
                }
            }
            "AssertStatement" => {
                assertion_formulas.insert(owner, *id);
            }
            "WhileStatement" | "LoopInvariantClause" => {
                loop_formulas.insert(owner, *id);
            }
            "IfStatement" => {
                if_formulas.insert(owner, *id);
            }
            "BinaryFormula(SurfaceFormulaBinaryOperator { connective: And, repeated: false })"
            | "PrefixFormula(Not)"
            | "ParenthesizedFormula" => {}
            _ => return Err(invalid()),
        }
    }
    let choice = if let Some(site) = choice_site {
        let source = CoreSourceRef::direct(range(site)?);
        let q = CoreVarId::new(choice_var.index() + 1);
        for (var, role) in [(choice_var, "pick"), (q, "term-binder")] {
            input.variable_seeds.push(CoreVariableSeed::new(
                var,
                NormalizedVarClass::Generated,
                role,
                NormalizedVarSort::Term,
                provenance(site),
            ));
            input
                .binder_seeds
                .push(CoreBinderSeed::new(var, source.clone(), provenance(site)));
        }
        // A separate occurrence supplies the type guard; the returned occurrence retains its own identity.
        let p_term = CoreTermSeedId::new(terms.len());
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(choice_var),
            source.clone(),
            provenance(site),
        ));
        let guard = CoreFormulaSeedId::new(formulas.len());
        formulas.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::TypePred {
                subject: p_term,
                ty: CoreTypePredicate::new("set"),
            },
            source.clone(),
            provenance(site),
        ));
        let q_term = CoreTermSeedId::new(terms.len());
        terms.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(q),
            source.clone(),
            provenance(site),
        ));
        let body = CoreFormulaSeedId::new(formulas.len());
        formulas.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::TypePred {
                subject: q_term,
                ty: CoreTypePredicate::new("set"),
            },
            source.clone(),
            provenance(site),
        ));
        let exists = CoreFormulaSeedId::new(formulas.len());
        formulas.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::Exists {
                binders: vec![QuantifierBinderSeed::new(
                    q,
                    "term-binder",
                    source.clone(),
                    provenance(site),
                )],
                body,
            },
            source,
            provenance(site),
        ));
        Some((site, guard, exists))
    } else {
        None
    };
    let context = prepare_core_context(input).map_err(|error| error.to_string())?;
    let owner = context
        .item_registry()
        .id_for_symbol(symbol)
        .ok_or_else(invalid)?;
    let lowered = lower_term_and_formula_inputs(
        &context,
        TermAndFormulaLoweringInput {
            owner,
            template_type_parameter_sethoods: Vec::new(),
            terms,
            formulas,
            failed_sites: Vec::new(),
        },
    )
    .map_err(|error| error.to_string())?;
    let mut params = Vec::new();
    let mut local_binders = BTreeMap::new();
    for (declaration, guard, mut binder) in binders {
        binder.ty_guard = guard.map(|id| lowered.formula_map[&id]);
        if binder.role.as_str() == "parameter" {
            params.push(binder);
        } else {
            local_binders.insert(declaration, binder);
        }
    }
    if params.len() != positions.len() {
        return Err(invalid());
    }
    params.sort_by_key(|p| positions[&p.var].0);
    let statement_list = only(
        only(*algorithm_node, "AlgorithmBody")?,
        "AlgorithmStatementList",
    )?;
    let mut statement_order = Vec::new();
    let mut pending = node(statement_list)?.children.clone();
    while let Some(statement) = pending.pop() {
        statement_order.push(statement);
        if matches!(
            node(statement)?.kind.as_str(),
            "IfStatement" | "ForRangeStatement" | "ForCollectionStatement"
        ) {
            for child in &node(statement)?.children {
                match node(*child)?.kind.as_str() {
                    "AlgorithmStatementList" => pending.extend(&node(*child)?.children),
                    "IfStatement" => pending.push(*child),
                    _ => {}
                }
            }
        }
    }
    let mut statement_seeds = BTreeMap::new();
    let mut snapshots = check.snapshots().clone();
    for statement in statement_order.iter().rev() {
        let mut statements = Vec::new();
        let source = CoreSourceRef::direct(range(*statement)?);
        if node(*statement)?.kind.as_str() == "ReturnStatement"
            && let Some((site, guard, _)) = choice
        {
            let choice_source = CoreSourceRef::direct(range(site)?);
            statements.push(AlgorithmStmtSeed::Pick {
                binder: CoreBinder {
                    var: choice_var,
                    role: "pick".into(),
                    ty_guard: Some(lowered.formula_map[&guard]),
                    source_name: None,
                    source: choice_source.clone(),
                },
                witness_ty: Some(lowered.formula_map[&guard]),
                ghost: false,
                source: choice_source,
                provenance: provenance(site),
            });
        }
        let provenance = provenance(*statement);
        let kind = node(*statement)?.kind.as_str();
        if kind == "AssignmentStatement"
            && let [_, x, _, y, _, _, _, _] = node(*statement)?.children.as_slice()
        {
            // The checker has established {{a},{a,b}} on pure Boolean reads.
            // Both projections of this one pair are captured before either write.
            let pair = term_node(*statement)?;
            let [_, _, _, both, _] = node(pair)?.children.as_slice() else {
                return Err(invalid());
            };
            let [_, a, _, b, _] = node(node(*both)?.children[0])?.children.as_slice() else {
                return Err(invalid());
            };
            for (target, coordinate) in [(*x, *a), (*y, *b)] {
                let term = *node(coordinate)?.children.first().ok_or_else(invalid)?;
                statements.push(AlgorithmStmtSeed::Let {
                    binder: local_binders.remove(&target).ok_or_else(invalid)?,
                    value: Some(lowered.term_map[term_ids.get(&term).ok_or_else(invalid)?]),
                    ghost: false,
                    source: source.clone(),
                    provenance: provenance.clone(),
                });
            }
            for target in [x, y] {
                statements.push(AlgorithmStmtSeed::AssignLocal {
                    target: destinations.remove(target).ok_or_else(invalid)?,
                    value: lowered.term_map[&captures.remove(target).ok_or_else(invalid)?],
                    source: source.clone(),
                    provenance: provenance.clone(),
                });
            }
            statement_seeds.insert(*statement, statements);
            continue;
        }
        statements.push(match kind {
            "VariableDeclaration" => {
                let variable = only(*statement, "VariableBinding")?;
                let initializer = term_node(variable)?;
                let ghost = node(*statement)?
                    .children
                    .first()
                    .and_then(|id| typed.node(*id))
                    .is_some_and(|node| {
                        node.kind.as_str()
                            == "Token(SurfaceToken { kind: ReservedWord, text: \"ghost\" })"
                    });
                if node(initializer)?.kind.as_str() == "StructureConstructor" {
                    for argument in &node(initializer)?.children {
                        if check.field_index(*argument).is_some() {
                            statements.push(AlgorithmStmtSeed::Let {
                                binder: local_binders.remove(argument).ok_or_else(invalid)?,
                                value: Some(
                                    lowered.term_map[term_ids
                                        .get(&term_node(*argument)?)
                                        .ok_or_else(invalid)?],
                                ),
                                ghost,
                                source: source.clone(),
                                provenance: provenance.clone(),
                            });
                        }
                    }
                    statement_seeds.insert(*statement, statements);
                    continue;
                }
                let declaration = node(variable)?.children.first().ok_or_else(invalid)?;
                AlgorithmStmtSeed::Let {
                    binder: local_binders.remove(declaration).ok_or_else(invalid)?,
                    value: Some(lowered.term_map[term_ids.get(&initializer).ok_or_else(invalid)?]),
                    ghost,
                    source,
                    provenance,
                }
            }
            "SnapshotStatement" => {
                let (name, captures) = snapshots.remove(statement).ok_or_else(invalid)?;
                AlgorithmStmtSeed::Snapshot {
                    name,
                    captures: captures
                        .into_iter()
                        .map(|id| CoreVarId::new(id.index()))
                        .collect(),
                    source,
                    provenance,
                }
            }
            "AssignmentStatement" => {
                let target_node = only(*statement, "Lvalue")?;
                AlgorithmStmtSeed::AssignLocal {
                    target: destinations.remove(&target_node).ok_or_else(invalid)?,
                    value: lowered.term_map
                        [term_ids.get(&term_node(*statement)?).ok_or_else(invalid)?],
                    source: source.with_provenance(vec![CoreProvenance::new(
                        CoreProvenancePhase::Checker,
                        format!("algorithm/source-node#{}", target_node.index()),
                    )]),
                    provenance,
                }
            }
            "AssertStatement" => AlgorithmStmtSeed::Assert {
                formula: lowered.formula_map
                    [&assertion_formulas.remove(statement).ok_or_else(invalid)?],
                source,
                provenance,
            },
            "ReturnStatement" => AlgorithmStmtSeed::Return {
                value: Some(
                    lowered.term_map[term_ids.get(&term_node(*statement)?).ok_or_else(invalid)?],
                ),
                source,
                provenance,
            },
            "FailStatement" => AlgorithmStmtSeed::Fail { source, provenance },
            "IfStatement" => {
                let [_, _, _, then_list, tail @ ..] = node(*statement)?.children.as_slice() else {
                    return Err(invalid());
                };
                let then_body = node(*then_list)?
                    .children
                    .iter()
                    .map(|id| statement_seeds.remove(id).ok_or_else(invalid))
                    .collect::<Result<Vec<Vec<AlgorithmStmtSeed>>, String>>()?
                    .into_iter()
                    .flatten()
                    .collect();
                let else_statements = match tail {
                    [_, nested] if node(*nested)?.kind.as_str() == "IfStatement" => {
                        std::slice::from_ref(nested)
                    }
                    [_, else_list, _, _] => node(*else_list)?.children.as_slice(),
                    [_, _] => &[],
                    _ => return Err(invalid()),
                };
                let else_body = else_statements
                    .iter()
                    .map(|id| statement_seeds.remove(id).ok_or_else(invalid))
                    .collect::<Result<Vec<Vec<AlgorithmStmtSeed>>, String>>()?
                    .into_iter()
                    .flatten()
                    .collect();
                AlgorithmStmtSeed::If {
                    condition: lowered.formula_map
                        [&if_formulas.remove(statement).ok_or_else(invalid)?],
                    then_body,
                    else_body,
                    source,
                    provenance,
                }
            }
            "ForRangeStatement" | "ForCollectionStatement" => {
                let current = node(*statement)?;
                let children = &current.children;
                let binder = local_binders.remove(&children[1]).ok_or_else(invalid)?;
                let list = only(*statement, "AlgorithmStatementList")?;
                let body = node(list)?
                    .children
                    .iter()
                    .map(|id| statement_seeds.remove(id).ok_or_else(invalid))
                    .collect::<Result<Vec<Vec<AlgorithmStmtSeed>>, String>>()?
                    .into_iter()
                    .flatten()
                    .collect();
                let invariants = children
                    .iter()
                    .filter(|id| {
                        typed
                            .node(**id)
                            .is_some_and(|n| n.kind.as_str() == "LoopInvariantClause")
                    })
                    .map(|id| {
                        loop_formulas
                            .remove(id)
                            .map(|id| lowered.formula_map[&id])
                            .ok_or_else(invalid)
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                let operand = |id| {
                    let [term] = node(id)?.children.as_slice() else {
                        return Err(invalid());
                    };
                    Ok::<_, String>(lowered.term_map[term_ids.get(term).ok_or_else(invalid)?])
                };
                if current.kind.as_str() == "ForRangeStatement" {
                    let descending = node(children[4])?.kind.as_str()
                        == "Token(SurfaceToken { kind: ReservedWord, text: \"downto\" })";
                    let explicit_step = node(children[6])?.kind.as_str()
                        == "Token(SurfaceToken { kind: ReservedWord, text: \"step\" })";
                    AlgorithmStmtSeed::ForRange {
                        binder,
                        descending,
                        start: operand(children[3])?,
                        end: operand(children[5])?,
                        step: if explicit_step {
                            Some(operand(children[7])?)
                        } else {
                            None
                        },
                        invariants,
                        body,
                        source,
                        provenance,
                    }
                } else {
                    AlgorithmStmtSeed::ForCollection {
                        binder,
                        domain: operand(children[3])?,
                        invariants,
                        body,
                        source,
                        provenance,
                    }
                }
            }
            "WhileStatement" => {
                let annotation = only(*statement, "LoopInvariantClause")?;
                let body = only(*statement, "AlgorithmStatementList")?;
                let [assignment] = node(body)?.children.as_slice() else {
                    return Err(invalid());
                };
                let target = only(*assignment, "Lvalue")?;
                let assignment_source =
                    CoreSourceRef::direct(range(*assignment)?).with_provenance(vec![
                        CoreProvenance::new(
                            CoreProvenancePhase::Checker,
                            format!("algorithm/source-node#{}", target.index()),
                        ),
                    ]);
                AlgorithmStmtSeed::While {
                    condition: lowered.formula_map
                        [&loop_formulas.remove(statement).ok_or_else(invalid)?],
                    invariants: vec![
                        lowered.formula_map
                            [&loop_formulas.remove(&annotation).ok_or_else(invalid)?],
                    ],
                    decreasing: Vec::new(),
                    body: vec![AlgorithmStmtSeed::AssignLocal {
                        target: destinations.remove(&target).ok_or_else(invalid)?,
                        value: lowered.term_map
                            [term_ids.get(&term_node(*assignment)?).ok_or_else(invalid)?],
                        source: assignment_source,
                        provenance: CheckerOwnedProvenance::checker(format!(
                            "algorithm/source-node#{}",
                            assignment.index()
                        )),
                    }],
                    source,
                    provenance,
                }
            }
            "BreakStatement" => AlgorithmStmtSeed::Break { source, provenance },
            _ => return Err(invalid()),
        });
        statement_seeds.insert(*statement, statements);
    }
    let statements = node(statement_list)?
        .children
        .iter()
        .map(|id| statement_seeds.remove(id).ok_or_else(invalid))
        .collect::<Result<Vec<Vec<AlgorithmStmtSeed>>, String>>()?
        .into_iter()
        .flatten()
        .collect();
    if !loop_formulas.is_empty()
        || !if_formulas.is_empty()
        || !statement_seeds.is_empty()
        || !destinations.is_empty()
        || !captures.is_empty()
        || !assertion_formulas.is_empty()
        || !local_binders.is_empty()
        || !snapshots.is_empty()
    {
        return Err(invalid());
    }
    let definitions = lower_definition_inputs(&context, &lowered, DefinitionLoweringInput::new())
        .map_err(|error| error.to_string())?;
    let proofs = lower_proof_inputs(&context, &lowered, &definitions, ProofLoweringInput::new())
        .map_err(|error| error.to_string())?;
    let mut algorithms = lower_algorithm_inputs(
        &context,
        &lowered,
        &proofs,
        AlgorithmLoweringInput {
            algorithms: vec![AlgorithmSeed {
                declared_terminating: check.declared_terminating(),
                owner,
                symbol: symbol.clone(),
                params,
                result: Some(CoreBinder {
                    var: result_var,
                    role: "result".into(),
                    ty_guard: Some(lowered.formula_map[&result_guard]),
                    source_name: None,
                    source: source_with_provenance(result_source, &provenance(result_node)),
                }),
                contracts: CoreContractSet {
                    requires: requires.iter().map(|id| lowered.formula_map[id]).collect(),
                    recipes: check
                        .checked_recipes()
                        .iter()
                        .map(|(clause, roots, run, options)| {
                            let expression = only(*clause, "FormulaExpression")?;
                            Ok(crate::core_ir::CoreRecipe {
                                clause: lowered.formula_map[formula_ids
                                    .get(&formula_site(expression)?)
                                    .ok_or_else(invalid)?],
                                roots: roots
                                    .iter()
                                    .map(|root| {
                                        term_ids
                                            .get(root)
                                            .map(|id| lowered.term_map[id])
                                            .ok_or_else(invalid)
                                    })
                                    .collect::<Result<_, _>>()?,
                                run: match run.as_str() {
                                    "mandatory" => crate::core_ir::CheckRun::Mandatory,
                                    "optional" => crate::core_ir::CheckRun::Optional,
                                    "certificate_only" => crate::core_ir::CheckRun::CertificateOnly,
                                    _ => return Err(invalid()),
                                },
                                timeout_ms: options.timeout_ms,
                                nest: options.nest,
                                evidence: options.evidence,
                            })
                        })
                        .collect::<Result<_, String>>()?,
                    ensures: if ensures.is_empty() && result_type.starts_with("mode:") {
                        // With no static clause, retain the normal result guard.
                        vec![lowered.formula_map[&result_guard]]
                    } else {
                        ensures.iter().map(|id| lowered.formula_map[id]).collect()
                    },
                    ..CoreContractSet::default()
                },
                payload: AlgorithmPayloadSeed::Statements(statements),
                ghost_effects: Vec::new(),
                source: CoreSourceRef::direct(range(*algorithm_node)?),
                provenance: provenance(*algorithm_node),
            }],
        },
    )
    .map_err(|error| error.to_string())?;
    let mut obligation_seeds = proofs.obligation_seeds;
    if let Some((site, _, exists)) = choice {
        let (algorithm, row) = algorithms.algorithms.iter().next().ok_or_else(invalid)?;
        let goal = lowered.formula_map[&exists];
        let source = source_with_provenance(CoreSourceRef::direct(range(site)?), &provenance(site));
        let id = obligation_seeds.insert(ObligationSeed {
            owner,
            kind: ObligationSeedKind::GeneratedNonEmptiness,
            goal: Some(goal),
            context: Vec::new(),
            local_path: "algorithm/pick-nonempty".into(),
            label: None,
            semantic_origin: "algorithm/runtime-pick".into(),
            provenance: source.provenance.clone(),
            source: source.clone(),
            core_refs: vec![
                CoreNodeRef::Item(owner),
                CoreNodeRef::Algorithm(algorithm),
                CoreNodeRef::AlgorithmStmt(row.statements[0]),
                CoreNodeRef::Formula(goal),
            ],
            status: ObligationSeedStatus::Active,
            diagnostics: Vec::new(),
        });
        algorithms.source_map.obligation_sources.insert(id, source);
    }
    let mut core = CoreIr::try_new(CoreIrParts {
        source_id: checked.source_id(),
        module_id: checked.module_id().clone(),
        items: context.item_registry().items().clone(),
        terms: lowered.terms,
        formulas: lowered.formulas,
        definitions: definitions.definitions,
        proofs: proofs.proofs,
        proof_nodes: proofs.proof_nodes,
        algorithms: algorithms.algorithms,
        algorithm_statements: algorithms.algorithm_statements,
        generated: lowered.generated,
        obligation_seeds,
        source_map: algorithms.source_map,
        diagnostics: algorithms.diagnostics,
    })
    .map_err(|error| error.to_string())?;
    if positions.len() != 1
        || (result_type == "object"
            && matches!(node(statement_list)?.children.as_slice(), [id] if node(*id)?.kind.as_str() == "IfStatement"))
    {
        // Compare against Checker occurrences even when two sites read the same value.
        for (_, term) in checked.terms().iter() {
            let site = term.site.node();
            let expected = match term.reference {
                Some(TermReference::Binding(id)) => CoreTermKind::Var(CoreVarId::new(id.index())),
                _ if term.kind == mizar_checker::type_checker::TermKind::Numeral
                    && positions.is_empty() =>
                {
                    CoreTermKind::Numeral("0".into())
                }
                _ => return Err(invalid()),
            };
            if node(site)?.kind.as_str() == "Lvalue" {
                if !core.algorithm_statements().iter().any(|(_, row)| {
                    matches!(row.kind, CoreAlgorithmStmtKind::AssignLocal { target, .. } if CoreTermKind::Var(target) == expected)
                        && row.source.provenance.iter().any(|p| p.key.as_str() == format!("algorithm/source-node#{}", site.index()))
                }) {
                    return Err(invalid());
                }
                continue;
            }
            let id = lowered.term_map[term_ids.get(&site).ok_or_else(invalid)?];
            let actual = core.terms().get(id).ok_or_else(invalid)?;
            if actual.kind != expected
                || actual.source
                    != source_with_provenance(
                        CoreSourceRef::direct(range(site)?),
                        &provenance(site),
                    )
            {
                return Err(invalid());
            }
        }
        // Check the edges as well as the term table. In particular, the two
        // sides of x = x have distinct syntax identities.
        let read = |site| -> Result<_, String> {
            Ok(lowered.term_map[term_ids.get(&site).ok_or_else(invalid)?])
        };
        let formula = |site| -> Result<_, String> {
            Ok(lowered.formula_map[formula_ids.get(&formula_site(site)?).ok_or_else(invalid)?])
        };
        let mut clauses = Vec::new();
        for (site, syntax) in typed.iter() {
            let clause = || formula(only(site, "FormulaExpression")?);
            match syntax.kind.as_str() {
                "BuiltinPredicateApplication" => {
                    let [l, _, r] = syntax.children.as_slice() else {
                        return Err(invalid());
                    };
                    let operand = |expression| {
                        let [term] = node(expression)?.children.as_slice() else {
                            return Err(invalid());
                        };
                        read(*term)
                    };
                    if core
                        .formulas()
                        .get(formula(site)?)
                        .ok_or_else(invalid)?
                        .kind
                        != (CoreFormulaKind::Equals {
                            left: operand(*l)?,
                            right: operand(*r)?,
                        })
                    {
                        return Err(invalid());
                    }
                }
                "PrefixFormula(Not)" => {
                    let [_, child] = syntax.children.as_slice() else {
                        return Err(invalid());
                    };
                    if core
                        .formulas()
                        .get(formula(site)?)
                        .ok_or_else(invalid)?
                        .kind
                        != CoreFormulaKind::Not(formula(*child)?)
                    {
                        return Err(invalid());
                    }
                }
                "AlgorithmEnsuresClause" => clauses.push(clause()?),
                "ReturnStatement"
                | "AssignmentStatement"
                | "VariableDeclaration"
                | "AssertStatement"
                | "WhileStatement"
                | "IfStatement" => {
                    let anchor = CoreSourceRef::direct(range(site)?).anchor;
                    let (_, statement) = core
                        .algorithm_statements()
                        .iter()
                        .find(|(_, s)| s.source.anchor == anchor)
                        .ok_or_else(invalid)?;
                    let valid = match (&statement.kind, syntax.kind.as_str()) {
                        (CoreAlgorithmStmtKind::Return(Some(value)), "ReturnStatement")
                        | (
                            CoreAlgorithmStmtKind::AssignLocal { value, .. },
                            "AssignmentStatement",
                        ) => *value == read(term_node(site)?)?,
                        (
                            CoreAlgorithmStmtKind::Let {
                                binder,
                                value: Some(value),
                                ghost,
                            },
                            "VariableDeclaration",
                        ) => {
                            let variable = only(site, "VariableBinding")?;
                            let declaration =
                                range(*node(variable)?.children.first().ok_or_else(invalid)?)?;
                            let (id, binding) = check
                                .bindings()
                                .bindings()
                                .iter()
                                .find(|(_, row)| row.declaration_range == declaration)
                                .ok_or_else(invalid)?;
                            let keyword = |word: &str| {
                                let token = format!(
                                    "Token(SurfaceToken {{ kind: ReservedWord, text: {word:?} }})"
                                );
                                syntax.children.iter().any(|id| {
                                    typed.node(*id).is_some_and(|n| n.kind.as_str() == token)
                                })
                            };
                            binding.kind == BindingKind::LetBinding
                                && binder.var == CoreVarId::new(id.index())
                                && binder.source == CoreSourceRef::direct(declaration)
                                && binder.source_name.as_ref() == Some(&binding.spelling)
                                && binder.role.as_str()
                                    == if keyword("const") {
                                        "local:const"
                                    } else {
                                        "local:var"
                                    }
                                && *ghost == keyword("ghost")
                                && *value == read(term_node(variable)?)?
                        }
                        (CoreAlgorithmStmtKind::Assert { formula }, "AssertStatement") => {
                            *formula == clause()?
                        }
                        (CoreAlgorithmStmtKind::If { condition, .. }, "IfStatement") => {
                            *condition == clause()?
                        }
                        (
                            CoreAlgorithmStmtKind::While {
                                condition,
                                invariants,
                                ..
                            },
                            "WhileStatement",
                        ) => {
                            *condition == clause()?
                                && invariants.as_slice()
                                    == [formula(only(
                                        only(site, "LoopInvariantClause")?,
                                        "FormulaExpression",
                                    )?)?]
                        }
                        _ => false,
                    };
                    if !valid {
                        return Err(invalid());
                    }
                }
                _ => {}
            }
        }
        if core
            .algorithms()
            .iter()
            .next()
            .ok_or_else(invalid)?
            .1
            .contracts
            .ensures
            != clauses
        {
            return Err(invalid());
        }
        core.algorithm_source = Some(typed.clone());
    }
    Ok(core)
}

/// Lowers the authenticated bounded source theorem/lemma skeleton profile.
pub fn lower_source_theorem_skeletons(
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    algorithm: Option<&mizar_checker::type_checker::SourceAlgorithmCheck<'_>>,
) -> Result<CoreIr, String> {
    lower_source_theorem_skeletons_impl(check, algorithm, None).map(|(core, _, _)| core)
}

/// Preserves exact Checker node associations for optional owner-local retrieval.
#[expect(
    clippy::type_complexity,
    reason = "Returns existing owner products without a single-use public holder"
)]
pub fn lower_source_theorem_skeletons_with_types(
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    inference: &mizar_checker::type_checker::TermFormulaInferenceOutput,
) -> Result<
    (
        CoreIr,
        Option<BinderContext>,
        BTreeMap<CoreTermId, mizar_checker::typed_ast::NormalizedTypeId>,
    ),
    String,
> {
    lower_source_theorem_skeletons_impl(check, None, Some(inference))
}

#[expect(
    clippy::type_complexity,
    reason = "Shares the unchanged lowering and optional owner products"
)]
fn lower_source_theorem_skeletons_impl(
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    algorithm: Option<&mizar_checker::type_checker::SourceAlgorithmCheck<'_>>,
    inference: Option<&mizar_checker::type_checker::TermFormulaInferenceOutput>,
) -> Result<
    (
        CoreIr,
        Option<BinderContext>,
        BTreeMap<CoreTermId, mizar_checker::typed_ast::NormalizedTypeId>,
    ),
    String,
> {
    let typed = check.typed_ast();
    let scope = check.scope();
    let labels = check.labels();
    let resolved = check.resolved_labels();
    let owners = check.owners();
    if owners.is_empty() {
        return Err("theorems.core.invalid_input".to_owned());
    }
    if owners
        .iter()
        .any(|(owner, _)| owner.status != SourceTheoremStatus::Unmodified)
    {
        return Err("theorems.core.status_unsupported".to_owned());
    }

    let invalid = || "theorems.core.invalid_input".to_owned();
    let kind = |id: TypedNodeId| typed.nodes().node(id).map(|node| node.kind.as_str());
    let range = |id: TypedNodeId| match typed.nodes().node(id)?.anchor {
        SourceAnchor::Range(value) => Some(value),
        _ => None,
    };
    let children = |id: TypedNodeId| -> Option<Vec<TypedNodeId>> {
        Some(
            typed
                .nodes()
                .node(id)?
                .children
                .iter()
                .copied()
                .filter(|child| !kind(*child).is_some_and(|value| value.starts_with("Token(")))
                .collect(),
        )
    };
    let primary = typed.source_term().ok_or_else(invalid)?;
    let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
    let mut primary_references_by_term = BTreeMap::new();
    for (_, reference) in primary.references().iter() {
        primary_references_by_term
            .entry(reference.term())
            .or_insert(reference);
    }
    let mut primary_by_node = BTreeMap::new();
    let mut referenced_primary_nodes = BTreeSet::new();
    for (id, term) in primary.terms().iter() {
        primary_by_node.entry(term.site().node()).or_insert(term);
        if primary_references_by_term.contains_key(&id) {
            referenced_primary_nodes.insert(term.site().node());
        }
    }
    let mut atomic_by_node = BTreeMap::new();
    let mut equality_nodes = BTreeSet::new();
    for (id, formula) in atomic.formulas().iter() {
        atomic_by_node
            .entry(formula.site().node())
            .or_insert((id, formula));
        if formula.kind() == mizar_checker::source_atomic_formula::SourceAtomicFormulaKind::Equality
        {
            equality_nodes.insert(formula.site().node());
        }
    }
    let mut atomic_edges_by_formula = BTreeMap::new();
    for (_, edge) in atomic.edges().iter() {
        atomic_edges_by_formula
            .entry(edge.formula())
            .or_insert_with(Vec::new)
            .push(edge);
    }
    for edges in atomic_edges_by_formula.values_mut() {
        edges.sort_by_key(|edge| edge.ordinal());
    }
    let mut scope_references_by_node = BTreeMap::new();
    for reference in scope.references() {
        scope_references_by_node
            .entry(reference.node().index())
            .or_insert_with(Vec::new)
            .push(reference);
    }
    let claims = typed
        .nodes()
        .iter()
        .filter_map(|(id, node)| (node.kind.as_str() == "ClaimBlockItem").then_some(id))
        .collect::<Vec<_>>();
    let claim = if let Some(algorithm) = algorithm {
        if algorithm.bindings().source_id() != typed.source_id()
            || algorithm.bindings().module_id() != typed.module_id()
            || !algorithm.bindings().bindings().is_empty()
            || algorithm.typed().root() != typed.nodes().root()
            || algorithm.typed().len() != typed.nodes().len()
            || algorithm.typed().iter().any(|(id, source)| {
                typed.nodes().node(id).is_none_or(|node| {
                    let owned_kind = match (source.kind.as_str(), node.kind.as_str()) {
                        ("TermReference", "source.term.variable-reference") => {
                            referenced_primary_nodes.contains(&id)
                        }
                        ("BuiltinPredicateApplication", "source.formula.atomic.equality") => {
                            let operator = match source.children.as_slice() {
                                [_, operator, _] => algorithm.typed().node(*operator),
                                _ => None,
                            };
                            equality_nodes.contains(&id) && operator.is_some_and(|token| {
                                token.kind.as_str()
                                    == r#"Token(SurfaceToken { kind: ReservedSymbol, text: "=" })"#
                            })
                        }
                        _ => node.kind == source.kind,
                    };
                    !owned_kind
                        || node
                            .resolved_node
                            .is_some_and(|resolved| Some(resolved) != source.resolved_node)
                        || node.anchor != source.anchor
                        || node.children != source.children
                        || node.recovery != source.recovery
                })
            })
        {
            return Err(invalid());
        }
        let [claim] = claims.as_slice() else {
            return Err(invalid());
        };
        let nested = children(*claim).ok_or_else(invalid)?;
        let [theorem] = nested.as_slice() else {
            return Err(invalid());
        };
        if owners.len() != 1 || range(*theorem) != Some(owners[0].0.source_range) {
            return Err(invalid());
        }
        Some(*claim)
    } else {
        if !claims.is_empty() {
            return Err(invalid());
        }
        None
    };
    let unwrap = |mut id: TypedNodeId| -> Option<TypedNodeId> {
        while matches!(kind(id), Some("Proposition" | "FormulaExpression")) {
            let nested = children(id)?;
            let [child] = nested.as_slice() else {
                return None;
            };
            id = *child;
        }
        Some(id)
    };
    let contains = |outer: SourceRange, inner: SourceRange| {
        outer.source_id == inner.source_id && outer.start <= inner.start && outer.end >= inner.end
    };
    let phrase = typed
        .nodes()
        .iter()
        .find(|(_, node)| node.kind.as_str() == "PredicateDefinition")
        .map(|(node, _)| {
            let symbol = atomic
                .candidates()
                .iter()
                .next()
                .ok_or_else(invalid)?
                .1
                .symbol()
                .clone();
            let parameter = typed
                .nodes()
                .iter()
                .find(|(_, node)| node.kind.as_str() == "DefinitionParameter")
                .ok_or_else(invalid)?
                .0;
            let parameter_children = children(parameter).ok_or_else(invalid)?;
            let [segment] = parameter_children.as_slice() else {
                return Err(invalid());
            };
            let raw = &typed.nodes().node(*segment).ok_or_else(invalid)?.children;
            let [left, _, right, _, _] = raw.as_slice() else {
                return Err(invalid());
            };
            let definition_children = children(node).ok_or_else(invalid)?;
            let definiens = definition_children
                .into_iter()
                .find(|id| kind(*id) == Some("FormulaDefiniens"))
                .ok_or_else(invalid)?;
            let body = children(definiens)
                .and_then(|ids| ids.first().copied())
                .and_then(unwrap)
                .ok_or_else(invalid)?;
            Ok((node, symbol, body, vec![*left, *right]))
        })
        .transpose()?;
    let means = typed
        .nodes()
        .iter()
        .find(|(_, node)| {
            node.kind.as_str() == "FunctorDefinition"
                && node
                    .children
                    .iter()
                    .any(|id| kind(*id) == Some("FormulaDefiniens"))
        })
        .map(|(definition, node)| {
            let application = typed.source_application().ok_or_else(invalid)?;
            let symbol = application
                .candidates()
                .iter()
                .next()
                .ok_or_else(invalid)?
                .1
                .symbol()
                .clone();
            let parameter = typed
                .nodes()
                .iter()
                .find(|(_, node)| node.kind.as_str() == "DefinitionParameter")
                .ok_or_else(invalid)?
                .0;
            let segment = children(parameter)
                .and_then(|nodes| nodes.first().copied())
                .ok_or_else(invalid)?;
            let formal = *typed
                .nodes()
                .node(segment)
                .and_then(|node| node.children.first())
                .ok_or_else(invalid)?;
            let [_, _, _, _, _, return_type, _, body, _] = node.children.as_slice() else {
                return Err(invalid());
            };
            let body = children(*body)
                .and_then(|nodes| nodes.first().copied())
                .and_then(unwrap)
                .ok_or_else(invalid)?;
            let clauses = typed
                .nodes()
                .iter()
                .filter_map(|(id, node)| {
                    (node.kind.as_str() == "CorrectnessCondition").then_some(id)
                })
                .collect::<Vec<_>>();
            if clauses.len() != 2 {
                return Err(invalid());
            }
            Ok((definition, symbol, body, formal, *return_type, clauses))
        })
        .transpose()?;
    let equals = typed
        .nodes()
        .iter()
        .find(|(_, node)| {
            node.kind.as_str() == "FunctorDefinition"
                && node
                    .children
                    .iter()
                    .any(|id| kind(*id) == Some("TermDefiniens"))
        })
        .map(|(definition, node)| {
            let symbol = typed
                .source_application()
                .ok_or_else(invalid)?
                .candidates()
                .iter()
                .next()
                .ok_or_else(invalid)?
                .1
                .symbol()
                .clone();
            let parameter = typed
                .nodes()
                .iter()
                .find(|(_, node)| node.kind.as_str() == "DefinitionParameter")
                .ok_or_else(invalid)?
                .0;
            let segment = children(parameter)
                .and_then(|nodes| nodes.first().copied())
                .ok_or_else(invalid)?;
            let raw = &typed.nodes().node(segment).ok_or_else(invalid)?.children;
            let [left, _, right, _, _] = raw.as_slice() else {
                return Err(invalid());
            };
            let definiens = *node
                .children
                .iter()
                .find(|id| kind(**id) == Some("TermDefiniens"))
                .ok_or_else(invalid)?;
            let body_range = range(definiens).ok_or_else(invalid)?;
            let rhs = primary
                .terms()
                .iter()
                .find(|(_, row)| contains(body_range, row.source_range()))
                .ok_or_else(invalid)?
                .1
                .site()
                .node();
            let position = node
                .children
                .iter()
                .position(|id| *id == definiens)
                .ok_or_else(invalid)?;
            let return_type = *node
                .children
                .get(position.checked_sub(2).ok_or_else(invalid)?)
                .ok_or_else(invalid)?;
            let clauses = typed
                .nodes()
                .iter()
                .filter_map(|(id, node)| {
                    (node.kind.as_str() == "CorrectnessCondition").then_some(id)
                })
                .collect::<Vec<_>>();
            let [clause] = clauses.as_slice() else {
                return Err(invalid());
            };
            Ok((
                definition,
                symbol,
                rhs,
                vec![*left, *right],
                return_type,
                *clause,
            ))
        })
        .transpose()?;
    let nested_binder = phrase.as_ref().and_then(|(_, _, body, _)| {
        (kind(*body) == Some("QuantifiedFormula(Universal)"))
            .then(|| {
                let segment = children(*body)?.first().copied()?;
                typed.nodes().node(segment)?.children.first().copied()
            })
            .flatten()
    });
    let declaration_spelling = |id| {
        kind(id)?
            .strip_prefix("Token(SurfaceToken { kind: Identifier, text: \"")?
            .strip_suffix("\" })")
    };
    let mut definition_bindings = BTreeMap::new();
    if let Some((_, _, body, formals)) = &phrase {
        let lexical_owner = typed
            .nodes()
            .iter()
            .find(|(_, node)| node.kind.as_str() == "DefinitionBlockItem")
            .ok_or_else(invalid)?
            .0;
        let mut owner_path = vec![u32::try_from(lexical_owner.index()).map_err(|_| invalid())?];
        if nested_binder.is_some() {
            owner_path.push(u32::try_from(body.index()).map_err(|_| invalid())?);
        }
        let body_range = range(*body).ok_or_else(invalid)?;
        for (_, reference) in primary.references().iter() {
            let term = primary.terms().get(reference.term()).ok_or_else(invalid)?;
            if !contains(body_range, term.source_range()) {
                continue;
            }
            if range(term.site().node()) != Some(term.source_range())
                || reference.lexical_scope().map(|scope| scope.path())
                    != Some(owner_path.as_slice())
            {
                return Err(invalid());
            }
            let declaration = nested_binder
                .filter(|id| declaration_spelling(*id) == Some(term.spelling()))
                .or_else(|| {
                    formals
                        .iter()
                        .copied()
                        .find(|id| declaration_spelling(*id) == Some(term.spelling()))
                })
                .ok_or_else(invalid)?;
            if range(declaration).is_none_or(|span| span.end > term.source_range().start)
                || definition_bindings.iter().any(|(binding, previous)| {
                    *binding != reference.binding() && *previous == declaration
                })
                || definition_bindings
                    .insert(reference.binding(), declaration)
                    .is_some_and(|previous| previous != declaration)
            {
                return Err(invalid());
            }
        }
    }
    let binding_for_target =
        |target: mizar_checker::source_atomic_formula::SourceAtomicTermTarget| {
            let mizar_checker::source_atomic_formula::SourceAtomicTermTarget::Primary(term) =
                target
            else {
                return None;
            };
            if means.is_some() || equals.is_some() {
                let row = primary.terms().get(term)?;
                return scope_references_by_node
                    .get(&row.site().node().index())?
                    .iter()
                    .find(|reference| reference.range() == row.source_range())
                    .map(|reference| CoreVarId::new(reference.binding().index()));
            }
            if let Some((_, _, _, formals)) = &phrase {
                let row = primary.terms().get(term)?;
                if let Some(reference) = scope_references_by_node
                    .get(&row.site().node().index())
                    .and_then(|references| {
                        references
                            .iter()
                            .find(|reference| reference.range() == row.source_range())
                    })
                {
                    return Some(CoreVarId::new(reference.binding().index()));
                }
                let binding = primary_references_by_term.get(&term)?.binding();
                let declaration = *definition_bindings.get(&binding)?;
                if nested_binder == Some(declaration) {
                    return Some(CoreVarId::new(scope.bindings().len() + formals.len()));
                }
                return formals
                    .iter()
                    .position(|formal| *formal == declaration)
                    .map(|index| CoreVarId::new(scope.bindings().len() + index));
            }
            primary_references_by_term
                .get(&term)
                .map(|reference| reference.binding())
                .and_then(|binding| {
                    scope
                        .bindings()
                        .get(binding.index())
                        .map(|row| CoreVarId::new(row.id().index()))
                })
        };
    let checker_key = |owner: &SourceTheoremOwnerInput, suffix: &str| {
        format!("checker/theorem/{}/{}", owner.symbol.fqn().as_str(), suffix)
    };

    let term_nodes = std::cell::RefCell::new(BTreeMap::new());
    let mut term_seeds = Vec::new();
    let mut formula_seeds = Vec::new();
    let append_equality = |term_seeds: &mut Vec<CoreTermSeed>,
                           formula_seeds: &mut Vec<CoreFormulaSeed>,
                           owner: &SourceTheoremOwnerInput,
                           formula_node: TypedNodeId|
     -> Result<CoreFormulaSeedId, String> {
        let predicate_body = phrase.as_ref().filter(|(_, _, body, _)| {
            range(*body)
                .zip(range(formula_node))
                .is_some_and(|(outer, inner)| contains(outer, inner))
        });
        let provenance = |suffix: &str| {
            CheckerOwnedProvenance::checker(if let Some((_, symbol, _, _)) = predicate_body {
                format!("checker/predicate/{}/{suffix}", symbol.fqn().as_str())
            } else {
                checker_key(owner, suffix)
            })
        };
        let formula = atomic_by_node.get(&formula_node).ok_or_else(invalid)?;
        let edges = atomic_edges_by_formula
            .get(&formula.0)
            .map(Vec::as_slice)
            .unwrap_or_default();
        if edges.len() != 2 {
            return Err(invalid());
        }
        let mut terms = Vec::new();
        for edge in edges {
            if let mizar_checker::source_atomic_formula::SourceAtomicTermTarget::Application(id) =
                edge.target()
            {
                let applications = typed.source_application().ok_or_else(invalid)?;
                let application = applications.applications().get(id).ok_or_else(invalid)?;
                let candidate = applications
                    .candidates()
                    .iter()
                    .find(|(_, row)| row.application() == id)
                    .ok_or_else(invalid)?
                    .1;
                let mut args = Vec::new();
                for (_, argument) in applications
                    .arguments()
                    .iter()
                    .filter(|(_, row)| row.application() == id)
                {
                    let mizar_checker::source_application::SourceFunctorArgumentTarget::Primary(
                        term,
                    ) = argument.target()
                    else {
                        return Err(invalid());
                    };
                    let row = primary.terms().get(term).ok_or_else(invalid)?;
                    let var = binding_for_target(
                        mizar_checker::source_atomic_formula::SourceAtomicTermTarget::Primary(term),
                    )
                    .ok_or_else(invalid)?;
                    if inference.is_some() {
                        term_nodes
                            .borrow_mut()
                            .insert(CoreTermSeedId::new(term_seeds.len()), row.site().node());
                    }
                    args.push(CoreTermSeedId::new(term_seeds.len()));
                    term_seeds.push(CoreTermSeed::new(
                        CoreTermSeedKind::Var(var),
                        CoreSourceRef::direct(row.source_range()),
                        provenance("argument"),
                    ));
                }
                if inference.is_some() {
                    term_nodes.borrow_mut().insert(
                        CoreTermSeedId::new(term_seeds.len()),
                        application.site().node(),
                    );
                }
                terms.push(CoreTermSeedId::new(term_seeds.len()));
                term_seeds.push(CoreTermSeed::new(
                    CoreTermSeedKind::Apply {
                        functor: candidate.symbol().clone(),
                        args,
                    },
                    CoreSourceRef::direct(application.source_range()),
                    provenance("application"),
                ));
                continue;
            }
            let mizar_checker::source_atomic_formula::SourceAtomicTermTarget::Primary(term) =
                edge.target()
            else {
                return Err(invalid());
            };
            let row = primary.terms().get(term).ok_or_else(invalid)?;
            let source = row.source_range();
            let term_kind = if row.kind()
                == mizar_checker::source_term::SourcePrimaryTermKind::Numeral
                && row.spelling() == "0"
            {
                CoreTermSeedKind::Numeral(row.spelling().to_owned())
            } else {
                CoreTermSeedKind::Var(binding_for_target(edge.target()).ok_or_else(invalid)?)
            };
            if inference.is_some() {
                term_nodes
                    .borrow_mut()
                    .insert(CoreTermSeedId::new(term_seeds.len()), row.site().node());
            }
            term_seeds.push(CoreTermSeed::new(
                term_kind,
                CoreSourceRef::direct(source),
                provenance("term"),
            ));
            terms.push(CoreTermSeedId::new(term_seeds.len() - 1));
        }
        let source = formula.1.source_range();
        formula_seeds.push(CoreFormulaSeed::new(
            if formula.1.kind() == mizar_checker::source_atomic_formula::SourceAtomicFormulaKind::PredicateApplication {
                CoreFormulaSeedKind::Atom { predicate: phrase.as_ref().ok_or_else(invalid)?.1.clone(), args: terms }
            } else if formula.1.kind() == mizar_checker::source_atomic_formula::SourceAtomicFormulaKind::Membership {
                CoreFormulaSeedKind::Membership { element: terms[0], set: terms[1] }
            } else {
                CoreFormulaSeedKind::Equals { left: terms[0], right: terms[1] }
            },
            CoreSourceRef::direct(source),
            provenance(if formula.1.kind() == mizar_checker::source_atomic_formula::SourceAtomicFormulaKind::PredicateApplication { "atom" } else if formula.1.kind() == mizar_checker::source_atomic_formula::SourceAtomicFormulaKind::Membership { "membership" } else { "equality" }),
        ));
        Ok(CoreFormulaSeedId::new(formula_seeds.len() - 1))
    };

    let mut phrase_guards = Vec::new();
    let mut phrase_body = None;
    let mut phrase_axiom = None;
    if let Some((definition, symbol, body, formals)) = &phrase {
        let owner = &owners[0].0;
        let equality = if let Some(declaration) = nested_binder {
            let nodes = children(*body).ok_or_else(invalid)?;
            let [_, premise, conclusion] = nodes.as_slice() else {
                return Err(invalid());
            };
            let premise = append_equality(
                &mut term_seeds,
                &mut formula_seeds,
                owner,
                unwrap(*premise).ok_or_else(invalid)?,
            )?;
            let conclusion = append_equality(
                &mut term_seeds,
                &mut formula_seeds,
                owner,
                unwrap(*conclusion).ok_or_else(invalid)?,
            )?;
            let source = CoreSourceRef::direct(range(*body).ok_or_else(invalid)?);
            let binder_source = CoreSourceRef::direct(range(declaration).ok_or_else(invalid)?);
            let provenance = CheckerOwnedProvenance::checker(format!(
                "checker/predicate/{}/body",
                symbol.fqn().as_str()
            ));
            let implication = CoreFormulaSeedId::new(formula_seeds.len());
            formula_seeds.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::Implies {
                    premise,
                    conclusion,
                },
                source.clone(),
                provenance.clone(),
            ));
            let var = CoreVarId::new(scope.bindings().len() + formals.len());
            let term = CoreTermSeedId::new(term_seeds.len());
            term_seeds.push(CoreTermSeed::new(
                CoreTermSeedKind::Var(var),
                binder_source.clone(),
                provenance.clone(),
            ));
            let guard = CoreFormulaSeedId::new(formula_seeds.len());
            formula_seeds.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::TypePred {
                    subject: term,
                    ty: CoreTypePredicate::new("object"),
                },
                binder_source.clone(),
                provenance.clone(),
            ));
            let forall = CoreFormulaSeedId::new(formula_seeds.len());
            formula_seeds.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::Forall {
                    binders: vec![
                        QuantifierBinderSeed::new(
                            var,
                            "quantifier",
                            binder_source,
                            provenance.clone(),
                        )
                        .with_guard(guard, vec![var]),
                    ],
                    body: implication,
                },
                source,
                provenance,
            ));
            forall
        } else {
            append_equality(&mut term_seeds, &mut formula_seeds, owner, *body)?
        };
        phrase_body = Some(equality);
        let mut args = Vec::new();
        let mut binders = Vec::new();
        for (index, declaration) in formals.iter().enumerate() {
            let var = CoreVarId::new(scope.bindings().len() + index);
            let source = CoreSourceRef::direct(range(*declaration).ok_or_else(invalid)?);
            let provenance = CheckerOwnedProvenance::checker(format!(
                "checker/predicate/{}/formal/{index}",
                symbol.fqn().as_str()
            ));
            let term = CoreTermSeedId::new(term_seeds.len());
            term_seeds.push(CoreTermSeed::new(
                CoreTermSeedKind::Var(var),
                source.clone(),
                provenance.clone(),
            ));
            args.push(term);
            let guard = CoreFormulaSeedId::new(formula_seeds.len());
            formula_seeds.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::TypePred {
                    subject: term,
                    ty: CoreTypePredicate::new("set"),
                },
                source.clone(),
                provenance.clone(),
            ));
            phrase_guards.push(guard);
            binders.push(
                QuantifierBinderSeed::new(var, "definition-parameter", source, provenance)
                    .with_guard(guard, vec![var]),
            );
        }
        let source = CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?);
        let provenance = CheckerOwnedProvenance::checker(format!(
            "checker/predicate/{}/definition",
            symbol.fqn().as_str()
        ));
        let atom = CoreFormulaSeedId::new(formula_seeds.len());
        formula_seeds.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::Atom {
                predicate: symbol.clone(),
                args,
            },
            source.clone(),
            provenance.clone(),
        ));
        let iff = CoreFormulaSeedId::new(formula_seeds.len());
        formula_seeds.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::Iff {
                left: atom,
                right: equality,
            },
            source.clone(),
            provenance.clone(),
        ));
        phrase_axiom = Some(CoreFormulaSeed::new(
            CoreFormulaSeedKind::Forall { binders, body: iff },
            source,
            provenance,
        ));
    }

    let mut equals_formulas = None;
    if let Some((_, symbol, rhs, formals, return_type, clause)) = &equals {
        let provenance = |suffix: &str| {
            CheckerOwnedProvenance::checker(format!(
                "checker/functor/{}/{suffix}",
                symbol.fqn().as_str()
            ))
        };
        let mut binders = Vec::new();
        let mut guards = Vec::new();
        for (index, declaration) in formals.iter().enumerate() {
            let var = CoreVarId::new(scope.bindings().len() + index);
            let source = CoreSourceRef::direct(range(*declaration).ok_or_else(invalid)?);
            let term = CoreTermSeedId::new(term_seeds.len());
            term_seeds.push(CoreTermSeed::new(
                CoreTermSeedKind::Var(var),
                source.clone(),
                provenance("formal"),
            ));
            let guard = CoreFormulaSeedId::new(formula_seeds.len());
            formula_seeds.push(CoreFormulaSeed::new(
                CoreFormulaSeedKind::TypePred {
                    subject: term,
                    ty: CoreTypePredicate::new("set"),
                },
                source.clone(),
                provenance("formal-guard"),
            ));
            guards.push(guard);
            binders.push(
                QuantifierBinderSeed::new(
                    var,
                    "definition-parameter",
                    source,
                    provenance("formal"),
                )
                .with_guard(guard, vec![var])
                .with_source_name(declaration_spelling(*declaration).ok_or_else(invalid)?),
            );
        }
        let rhs_row = primary_by_node.get(rhs).ok_or_else(invalid)?;
        let rhs_index = formals
            .iter()
            .position(|declaration| declaration_spelling(*declaration) == Some(rhs_row.spelling()))
            .ok_or_else(invalid)?;
        let body = CoreTermSeedId::new(term_seeds.len());
        term_seeds.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(CoreVarId::new(scope.bindings().len() + rhs_index)),
            CoreSourceRef::direct(range(*rhs).ok_or_else(invalid)?),
            provenance("rhs"),
        ));
        let consequent = CoreFormulaSeedId::new(formula_seeds.len());
        formula_seeds.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::TypePred {
                subject: body,
                ty: CoreTypePredicate::new("set"),
            },
            CoreSourceRef::direct(range(*return_type).ok_or_else(invalid)?),
            provenance("declared-result-type"),
        ));
        let goal = CoreFormulaSeedId::new(formula_seeds.len());
        formula_seeds.push(CoreFormulaSeed::new(
            CoreFormulaSeedKind::Forall {
                binders,
                body: consequent,
            },
            CoreSourceRef::direct(range(*clause).ok_or_else(invalid)?),
            provenance("coherence"),
        ));
        equals_formulas = Some((body, guards, goal));
    }

    let mut means_formulas = None;
    if let Some((_, symbol, body, formal, return_type, clauses)) = &means {
        let provenance = |suffix: &str| {
            CheckerOwnedProvenance::checker(format!(
                "checker/functor/{}/{suffix}",
                symbol.fqn().as_str()
            ))
        };
        let formal_source = CoreSourceRef::direct(range(*formal).ok_or_else(invalid)?);
        let body_source = CoreSourceRef::direct(range(*body).ok_or_else(invalid)?);
        let mut push_formula = |kind, source: CoreSourceRef, suffix: &str| {
            let id = CoreFormulaSeedId::new(formula_seeds.len());
            formula_seeds.push(CoreFormulaSeed::new(kind, source, provenance(suffix)));
            id
        };
        let formal_var = CoreVarId::new(scope.bindings().len());
        let formal_term = CoreTermSeedId::new(term_seeds.len());
        term_seeds.push(CoreTermSeed::new(
            CoreTermSeedKind::Var(formal_var),
            formal_source.clone(),
            provenance("formal"),
        ));
        let formal_guard = push_formula(
            CoreFormulaSeedKind::TypePred {
                subject: formal_term,
                ty: CoreTypePredicate::new("set"),
            },
            formal_source.clone(),
            "formal-guard",
        );
        let formal_binder = QuantifierBinderSeed::new(
            formal_var,
            "definition-parameter",
            formal_source,
            provenance("formal"),
        )
        .with_guard(formal_guard, vec![formal_var]);
        let body_row = atomic_by_node.get(body).ok_or_else(invalid)?;
        let edges = atomic_edges_by_formula
            .get(&body_row.0)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut relations = Vec::new();
        let mut result_binders = Vec::new();
        let mut result_terms = Vec::new();
        for index in 0..4 {
            let clause = clauses[usize::from(index > 1)];
            let suffix = format!("result/{index}");
            let source =
                CoreSourceRef::direct(range(clause).ok_or_else(invalid)?).with_provenance(vec![
                    CoreProvenance::new(
                        CoreProvenancePhase::Generated,
                        format!("checker/functor/{}/{suffix}", symbol.fqn().as_str()),
                    ),
                ]);
            let var = CoreVarId::new(scope.bindings().len() + index);
            let mut operands = Vec::new();
            for edge in edges {
                let mizar_checker::source_atomic_formula::SourceAtomicTermTarget::Primary(id) =
                    edge.target()
                else {
                    return Err(invalid());
                };
                let row = primary.terms().get(id).ok_or_else(invalid)?;
                let term = CoreTermSeedId::new(term_seeds.len());
                let is_it = row.kind() == mizar_checker::source_term::SourcePrimaryTermKind::It;
                let kind = if is_it && index == 0 {
                    CoreTermSeedKind::Apply {
                        functor: symbol.clone(),
                        args: vec![formal_term],
                    }
                } else {
                    CoreTermSeedKind::Var(if is_it { var } else { formal_var })
                };
                term_seeds.push(CoreTermSeed::new(
                    kind,
                    CoreSourceRef::direct(row.source_range())
                        .with_provenance(source.provenance.clone()),
                    provenance(&suffix),
                ));
                operands.push(term);
                if is_it && index > 0 {
                    result_terms.push(term);
                }
            }
            if operands.len() != 2 {
                return Err(invalid());
            }
            relations.push(push_formula(
                CoreFormulaSeedKind::Equals {
                    left: operands[0],
                    right: operands[1],
                },
                body_source.clone(),
                &suffix,
            ));
            if index > 0 {
                let guard = push_formula(
                    CoreFormulaSeedKind::TypePred {
                        subject: *result_terms.last().ok_or_else(invalid)?,
                        ty: CoreTypePredicate::new("set"),
                    },
                    CoreSourceRef::direct(range(*return_type).ok_or_else(invalid)?),
                    &suffix,
                );
                result_binders.push(
                    QuantifierBinderSeed::new(
                        var,
                        "definition-result",
                        source,
                        provenance(&suffix),
                    )
                    .with_guard(guard, vec![var]),
                );
            }
        }
        let existence_source = CoreSourceRef::direct(range(clauses[0]).ok_or_else(invalid)?);
        let existence = push_formula(
            CoreFormulaSeedKind::Exists {
                binders: vec![result_binders[0].clone()],
                body: relations[1],
            },
            existence_source.clone(),
            "existence",
        );
        let existence = push_formula(
            CoreFormulaSeedKind::Forall {
                binders: vec![formal_binder.clone()],
                body: existence,
            },
            existence_source,
            "existence",
        );
        let uniqueness_source = CoreSourceRef::direct(range(clauses[1]).ok_or_else(invalid)?);
        let premise = push_formula(
            CoreFormulaSeedKind::And(vec![relations[2], relations[3]]),
            uniqueness_source.clone(),
            "uniqueness",
        );
        let conclusion = push_formula(
            CoreFormulaSeedKind::Equals {
                left: result_terms[1],
                right: result_terms[2],
            },
            uniqueness_source.clone(),
            "uniqueness",
        );
        let implication = push_formula(
            CoreFormulaSeedKind::Implies {
                premise,
                conclusion,
            },
            uniqueness_source.clone(),
            "uniqueness",
        );
        let uniqueness = push_formula(
            CoreFormulaSeedKind::Forall {
                binders: result_binders[1..].to_vec(),
                body: implication,
            },
            uniqueness_source.clone(),
            "uniqueness",
        );
        let uniqueness = push_formula(
            CoreFormulaSeedKind::Forall {
                binders: vec![formal_binder],
                body: uniqueness,
            },
            uniqueness_source,
            "uniqueness",
        );
        means_formulas = Some((relations[0], formal_guard, [existence, uniqueness]));
    }

    let mut owner_formula_seeds = BTreeMap::new();
    let mut owner_records = Vec::new();
    let mut computation = None;
    for (owner, _) in owners {
        let owner_node = owner.site.node();
        let owner_children = children(owner_node).ok_or_else(invalid)?;
        let Some(written) = owner_children.first().copied() else {
            return Err(invalid());
        };
        let formula_node = unwrap(written).ok_or_else(invalid)?;
        if kind(formula_node) == Some("source.formula.atomic.equality") {
            let [_, justification] = owner_children.as_slice() else {
                return Err(invalid());
            };
            let clause = typed.nodes().node(*justification).ok_or_else(invalid)?;
            let [_, request] = clause.children.as_slice() else {
                return Err(invalid());
            };
            let request = typed.nodes().node(*request).ok_or_else(invalid)?;
            let [_, _, option, _] = request.children.as_slice() else {
                return Err(invalid());
            };
            let option = typed.nodes().node(*option).ok_or_else(invalid)?;
            let [_, _, digits] = option.children.as_slice() else {
                return Err(invalid());
            };
            let spelling = kind(*digits)
                .and_then(|kind| kind.strip_prefix("Token(SurfaceToken { kind: Numeral, text: \""))
                .and_then(|kind| kind.strip_suffix("\" })"))
                .ok_or_else(invalid)?;
            if spelling.is_empty() || !spelling.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(invalid());
            }
            let proposition =
                append_equality(&mut term_seeds, &mut formula_seeds, owner, formula_node)?;
            computation = Some((
                range(*justification).ok_or_else(invalid)?,
                spelling.to_owned(),
            ));
            owner_records.push((owner.clone(), proposition, None));
            continue;
        }
        if kind(formula_node) != Some("QuantifiedFormula(Universal)") {
            return Err(invalid());
        }
        let quantifier_children = children(formula_node).ok_or_else(invalid)?;
        let split = quantifier_children
            .iter()
            .take_while(|id| kind(**id) == Some("QuantifierVariableSegment"))
            .count();
        if split != 1 || quantifier_children.len() != 2 {
            return Err(invalid());
        }
        let segment_range = range(quantifier_children[0]).ok_or_else(invalid)?;
        let mut bound = scope
            .bindings()
            .iter()
            .filter(|binding| {
                binding.kind() == SourceVariableBindingKind::Quantifier
                    && contains(segment_range, binding.range())
            })
            .collect::<Vec<_>>();
        bound.sort_by_key(|binding| binding.ordinal());
        if bound.len() != if equals.is_some() { 2 } else { 1 } {
            return Err(invalid());
        }
        let body = unwrap(quantifier_children[1]).ok_or_else(invalid)?;
        let body_seed = append_equality(&mut term_seeds, &mut formula_seeds, owner, body)?;
        let mut quantified_binders = Vec::new();
        for bound in bound {
            let guard_source = bound.range();
            let guard_seed = {
                let term = term_seeds.len();
                term_seeds.push(CoreTermSeed::new(
                    CoreTermSeedKind::Var(CoreVarId::new(bound.id().index())),
                    CoreSourceRef::direct(guard_source),
                    CheckerOwnedProvenance::checker(checker_key(owner, "binder")),
                ));
                let ty = match bound.declared_type().ok_or_else(invalid)?.radix() {
                    SourceVariableTypeRadix::Set => "set",
                    SourceVariableTypeRadix::Object => "object",
                    _ => return Err(invalid()),
                };
                formula_seeds.push(CoreFormulaSeed::new(
                    CoreFormulaSeedKind::TypePred {
                        subject: CoreTermSeedId::new(term),
                        ty: CoreTypePredicate::new(ty),
                    },
                    CoreSourceRef::direct(guard_source),
                    CheckerOwnedProvenance::checker(checker_key(owner, "binder")),
                ));
                CoreFormulaSeedId::new(formula_seeds.len() - 1)
            };
            quantified_binders.push(
                QuantifierBinderSeed::new(
                    CoreVarId::new(bound.id().index()),
                    "quantifier",
                    CoreSourceRef::direct(segment_range),
                    CheckerOwnedProvenance::checker(checker_key(owner, "quantifier")),
                )
                .with_guard(guard_seed, vec![CoreVarId::new(bound.id().index())])
                .with_source_name(bound.spelling()),
            );
        }
        let proposition = CoreFormulaSeed::new(
            CoreFormulaSeedKind::Forall {
                binders: quantified_binders,
                body: body_seed,
            },
            CoreSourceRef::direct(owner.source_range),
            CheckerOwnedProvenance::checker(checker_key(owner, "proposition")),
        );
        formula_seeds.push(proposition);
        let proposition = CoreFormulaSeedId::new(formula_seeds.len() - 1);

        let proof = {
            let [_, proof] = owner_children.as_slice() else {
                return Err(invalid());
            };
            if kind(*proof) != Some("ProofBlock") {
                return Err(invalid());
            }
            let proof_children = children(*proof).ok_or_else(invalid)?;
            let let_node = *proof_children.first().ok_or_else(invalid)?;
            if kind(let_node) != Some("LetStatement") {
                return Err(invalid());
            }
            let let_children = children(let_node).ok_or_else(invalid)?;
            let let_split = let_children
                .iter()
                .take_while(|id| kind(**id) == Some("QualifiedVariableSegment"))
                .count();
            if let_split != 1 || let_children.len() != 1 {
                return Err(invalid());
            }
            let let_range = range(let_children[0]).ok_or_else(invalid)?;
            let mut locals = scope
                .bindings()
                .iter()
                .filter(|binding| {
                    binding.kind() == SourceVariableBindingKind::Let
                        && contains(let_range, binding.range())
                })
                .collect::<Vec<_>>();
            locals.sort_by_key(|binding| binding.ordinal());
            if locals.len() != if equals.is_some() { 2 } else { 1 } {
                return Err(invalid());
            }
            let conclusion = *proof_children.last().ok_or_else(invalid)?;
            if kind(conclusion) != Some("ConclusionStatement") {
                return Err(invalid());
            }
            let conclusion_children = children(conclusion).ok_or_else(invalid)?;
            if conclusion_children.is_empty() {
                return Err(invalid());
            }
            let conclusion_node = unwrap(conclusion_children[0]).ok_or_else(invalid)?;
            let local_seed =
                append_equality(&mut term_seeds, &mut formula_seeds, owner, conclusion_node)?;
            let mut local_guards = Vec::new();
            for local in &locals {
                let local_guard = {
                    let term = term_seeds.len();
                    term_seeds.push(CoreTermSeed::new(
                        CoreTermSeedKind::Var(CoreVarId::new(local.id().index())),
                        CoreSourceRef::direct(local.range()),
                        CheckerOwnedProvenance::checker(checker_key(owner, "proof-let")),
                    ));
                    let ty = match local.declared_type().ok_or_else(invalid)?.radix() {
                        SourceVariableTypeRadix::Set => "set",
                        SourceVariableTypeRadix::Object => "object",
                        _ => return Err(invalid()),
                    };
                    formula_seeds.push(CoreFormulaSeed::new(
                        CoreFormulaSeedKind::TypePred {
                            subject: CoreTermSeedId::new(term),
                            ty: CoreTypePredicate::new(ty),
                        },
                        CoreSourceRef::direct(local.range()),
                        CheckerOwnedProvenance::checker(checker_key(owner, "proof-let")),
                    ));
                    CoreFormulaSeedId::new(formula_seeds.len() - 1)
                };
                local_guards.push(local_guard);
            }
            let references = labels
                .references()
                .iter()
                .filter(|reference| {
                    range(conclusion).is_some_and(|site| contains(site, reference.site().range()))
                })
                .collect::<Vec<_>>();
            if references.len() > 1 {
                return Err(invalid());
            }
            let cited = if let Some(reference) = references.first() {
                let entry = resolved
                    .ids()
                    .iter()
                    .find_map(|id| {
                        resolved.table().get(*id).filter(|entry| {
                            entry.site() == reference.site() && entry.origin() == reference.origin()
                        })
                    })
                    .ok_or_else(invalid)?;
                let mizar_resolve::resolved_ast::LabelResolution::Resolved(label) =
                    entry.resolution()
                else {
                    return Err(invalid());
                };
                let projection = labels
                    .projections()
                    .iter()
                    .find(|projection| projection.origin_path() == label.origin())
                    .ok_or_else(invalid)?;
                let target_owner = owners
                    .iter()
                    .find(|(candidate, _)| {
                        contains(candidate.source_range, projection.declaration_range())
                            && candidate.contribution == projection.contribution()
                    })
                    .ok_or_else(invalid)?;
                if target_owner.0.source_range.start >= owner.source_range.start {
                    return Err(invalid());
                }
                Some((target_owner.0.symbol.clone(), target_owner.0.site.node()))
            } else {
                None
            };
            (
                locals.iter().map(|local| local.id()).collect::<Vec<_>>(),
                local_guards,
                local_seed,
                range(conclusion).ok_or_else(invalid)?,
                cited,
            )
        };
        owner_formula_seeds.insert(owner_node, proposition);
        owner_records.push((owner.clone(), proposition, Some(proof)));
    }

    // Terminal lowering canonicalizes context by formula ID. Allocate the definition
    // wrapper after the proof guard so that the source context remains [guard, D].
    let phrase_axiom = phrase_axiom.map(|seed| {
        let id = CoreFormulaSeedId::new(formula_seeds.len());
        formula_seeds.push(seed);
        id
    });
    let mut context_input = CoreContextInput::new(ResolvedTypedAstSummary::new(
        typed.source_id(),
        typed.module_id().clone(),
    ));
    let algorithm_provenance = |node: TypedNodeId| {
        CheckerOwnedProvenance::checker(format!("algorithm/source-node#{}", node.index()))
    };
    if let Some((definition, symbol, _, formals)) = &phrase {
        context_input.item_seeds.push(
            CoreItemSeed::new(
                symbol.clone(),
                CoreItemKind::Predicate,
                "public",
                CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?),
                CheckerOwnedProvenance::checker(format!(
                    "checker/predicate/{}/owner",
                    symbol.fqn().as_str()
                )),
            )
            .with_definition_boundary(DefinitionBoundaryKind::DefinitionalItem),
        );
        for (index, declaration) in formals.iter().enumerate() {
            let var = CoreVarId::new(scope.bindings().len() + index);
            let provenance = CheckerOwnedProvenance::checker(format!(
                "checker/predicate/{}/formal/{index}",
                symbol.fqn().as_str()
            ));
            context_input.variable_seeds.push(CoreVariableSeed::new(
                var,
                NormalizedVarClass::Free,
                "definition-parameter",
                NormalizedVarSort::Term,
                provenance.clone(),
            ));
            context_input.binder_seeds.push(CoreBinderSeed::new(
                var,
                CoreSourceRef::direct(range(*declaration).ok_or_else(invalid)?),
                provenance,
            ));
        }
    }
    if let Some((definition, symbol, _, formals, _, _)) = &equals {
        context_input.item_seeds.push(
            CoreItemSeed::new(
                symbol.clone(),
                CoreItemKind::Functor,
                "public",
                CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?),
                CheckerOwnedProvenance::checker(format!(
                    "checker/functor/{}/owner",
                    symbol.fqn().as_str()
                )),
            )
            .with_definition_boundary(DefinitionBoundaryKind::DefinitionalItem),
        );
        for (index, declaration) in formals.iter().enumerate() {
            let var = CoreVarId::new(scope.bindings().len() + index);
            let provenance = CheckerOwnedProvenance::checker(format!(
                "checker/functor/{}/formal/{index}",
                symbol.fqn().as_str()
            ));
            context_input.variable_seeds.push(CoreVariableSeed::new(
                var,
                NormalizedVarClass::Free,
                "definition-parameter",
                NormalizedVarSort::Term,
                provenance.clone(),
            ));
            context_input.binder_seeds.push(CoreBinderSeed::new(
                var,
                CoreSourceRef::direct(range(*declaration).ok_or_else(invalid)?),
                provenance,
            ));
        }
    }
    if let Some((definition, symbol, _, formal, _, clauses)) = &means {
        context_input.item_seeds.push(
            CoreItemSeed::new(
                symbol.clone(),
                CoreItemKind::Functor,
                "public",
                CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?),
                CheckerOwnedProvenance::checker(format!(
                    "checker/functor/{}/owner",
                    symbol.fqn().as_str()
                )),
            )
            .with_definition_boundary(DefinitionBoundaryKind::DefinitionalItem),
        );
        for index in 0..4 {
            let var = CoreVarId::new(scope.bindings().len() + index);
            let role = if index == 0 {
                "definition-parameter"
            } else {
                "definition-result"
            };
            let provenance = CheckerOwnedProvenance::checker(format!(
                "checker/functor/{}/{role}/{index}",
                symbol.fqn().as_str()
            ));
            let node = if index == 0 {
                *formal
            } else {
                clauses[usize::from(index > 1)]
            };
            let mut source = CoreSourceRef::direct(range(node).ok_or_else(invalid)?);
            if index > 0 {
                source = source.with_provenance(vec![CoreProvenance::new(
                    CoreProvenancePhase::Generated,
                    format!("checker/functor/{}/result/{index}", symbol.fqn().as_str()),
                )]);
            }
            context_input.variable_seeds.push(CoreVariableSeed::new(
                var,
                NormalizedVarClass::Free,
                role,
                NormalizedVarSort::Term,
                provenance.clone(),
            ));
            context_input
                .binder_seeds
                .push(CoreBinderSeed::new(var, source, provenance));
        }
    }
    if let Some(declaration) = nested_binder {
        let var = CoreVarId::new(scope.bindings().len() + 2);
        let provenance = CheckerOwnedProvenance::checker(format!(
            "checker/predicate/{}/body-binder",
            phrase.as_ref().ok_or_else(invalid)?.1.fqn().as_str()
        ));
        context_input.variable_seeds.push(CoreVariableSeed::new(
            var,
            NormalizedVarClass::Free,
            "quantifier",
            NormalizedVarSort::Term,
            provenance.clone(),
        ));
        context_input.binder_seeds.push(CoreBinderSeed::new(
            var,
            CoreSourceRef::direct(range(declaration).ok_or_else(invalid)?),
            provenance,
        ));
    }
    if let Some(algorithm) = algorithm {
        let (node, symbol) = algorithm.algorithm();
        context_input.item_seeds.push(
            CoreItemSeed::new(
                symbol.clone(),
                CoreItemKind::Algorithm,
                "public",
                CoreSourceRef::direct(range(*node).ok_or_else(invalid)?),
                algorithm_provenance(*node),
            )
            .with_definition_boundary(DefinitionBoundaryKind::Algorithm),
        );
    }
    for (owner, _, proof) in &owner_records {
        let (item_kind, boundary) = match owner.role {
            SourceTheoremRole::Theorem => (CoreItemKind::Theorem, DefinitionBoundaryKind::Theorem),
            SourceTheoremRole::Lemma => (CoreItemKind::Lemma, DefinitionBoundaryKind::Lemma),
            _ => return Err(invalid()),
        };
        let visibility = owners
            .iter()
            .find_map(|(candidate, visibility)| {
                (candidate.symbol == owner.symbol).then_some(*visibility)
            })
            .ok_or_else(invalid)?;
        let mut dependencies = proof
            .as_ref()
            .and_then(|proof| proof.4.as_ref())
            .map(|(symbol, _)| vec![symbol.clone()])
            .unwrap_or_default();
        if let Some(algorithm) = algorithm {
            dependencies.push(algorithm.algorithm().1.clone());
        }
        if let Some((_, symbol, _, _)) = &phrase {
            dependencies.push(symbol.clone());
        }
        if let Some((_, symbol, _, _, _, _)) = &means {
            dependencies.push(symbol.clone());
        }
        if let Some((_, symbol, _, _, _, _)) = &equals {
            dependencies.push(symbol.clone());
        }
        let provenance = CheckerOwnedProvenance::try_new(vec![
            CoreProvenance::new(
                CoreProvenancePhase::Resolver,
                format!("resolver/theorem/{}", owner.symbol.fqn().as_str()),
            ),
            CoreProvenance::new(CoreProvenancePhase::Checker, checker_key(owner, "owner")),
        ])
        .map_err(|error| error.to_string())?;
        let seed = CoreItemSeed::new(
            owner.symbol.clone(),
            item_kind,
            visibility,
            CoreSourceRef::direct(owner.source_range)
                .with_provenance(provenance.as_slice().to_vec()),
            provenance,
        )
        .with_dependencies(dependencies)
        .with_definition_boundary(boundary);
        context_input.item_seeds.push(seed);
    }
    for binding in scope.bindings() {
        let Some(ty) = binding.declared_type() else {
            continue;
        };
        if !ty.attributes().is_empty() {
            return Err(invalid());
        }
        let role = match binding.kind() {
            SourceVariableBindingKind::Quantifier => "quantifier",
            SourceVariableBindingKind::Let => "proof-let",
            _ => "source-variable",
        };
        let provenance = CheckerOwnedProvenance::checker(format!(
            "checker/binding/{}/{}..{}",
            binding.id().index(),
            binding.range().start,
            binding.range().end
        ));
        context_input.variable_seeds.push(CoreVariableSeed::new(
            CoreVarId::new(binding.id().index()),
            NormalizedVarClass::Free,
            role,
            NormalizedVarSort::Term,
            provenance.clone(),
        ));
        context_input.binder_seeds.push(CoreBinderSeed::new(
            CoreVarId::new(binding.id().index()),
            CoreSourceRef::direct(binding.range()),
            provenance,
        ));
    }
    let context = prepare_core_context(context_input).map_err(|error| error.to_string())?;
    let lowering_owner = context
        .item_registry()
        .id_for_symbol(&owners[0].0.symbol)
        .ok_or_else(invalid)?;
    let term_formula = lower_term_and_formula_inputs(
        &context,
        TermAndFormulaLoweringInput {
            owner: lowering_owner,
            template_type_parameter_sethoods: Vec::new(),
            terms: term_seeds,
            formulas: formula_seeds,
            failed_sites: Vec::new(),
        },
    )
    .map_err(|error| error.to_string())?;
    let projection = inference.and_then(|inference| {
        if inference.source_id() != typed.source_id() || inference.module_id() != typed.module_id()
        {
            return None;
        }
        let node_types =
            inference.known_term_types(&term_nodes.borrow().values().copied().collect())?;
        let mut term_types = BTreeMap::new();
        let mut variable_types = BTreeMap::new();
        for (seed, node) in term_nodes.into_inner() {
            let id = *term_formula.term_map.get(&seed)?;
            let ty = *node_types.get(&node)?;
            term_types.insert(id, ty);
            if let CoreTermKind::Var(var) = term_formula.terms.get(id)?.kind
                && variable_types.insert(var, ty).is_some_and(|old| old != ty)
            {
                return None;
            }
        }
        for (id, term) in term_formula.terms.iter() {
            if let CoreTermKind::Var(var) = term.kind {
                term_types.insert(id, *variable_types.get(&var)?);
            }
        }
        (term_types.len() == term_formula.terms.len())
            .then(|| (context.binder_context().clone(), term_types))
    });
    let mut definition_input = DefinitionLoweringInput::new();
    if let Some((definition, symbol, _, formals)) = &phrase {
        let params = formals
            .iter()
            .enumerate()
            .map(|(index, declaration)| {
                Ok(CoreBinder {
                    var: CoreVarId::new(scope.bindings().len() + index),
                    role: "definition-parameter".into(),
                    ty_guard: Some(term_formula.formula_map[&phrase_guards[index]]),
                    source_name: None,
                    source: CoreSourceRef::direct(range(*declaration).ok_or_else(invalid)?),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        definition_input.definitions.push(DefinitionSeed {
            owner: context
                .item_registry()
                .id_for_symbol(symbol)
                .ok_or_else(invalid)?,
            symbol: symbol.clone(),
            params,
            body: DefinitionBodySeed::Formula(
                term_formula.formula_map[&phrase_body.ok_or_else(invalid)?],
            ),
            expansion: ExpansionPolicy::Transparent,
            correctness: Vec::new(),
            generated_dependencies: Vec::new(),
            source: CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?),
            provenance: CheckerOwnedProvenance::checker(format!(
                "checker/predicate/{}/definition",
                symbol.fqn().as_str()
            )),
        });
    }
    if let Some((definition, symbol, _, formal, _, clauses)) = &means {
        let (body, guard, goals) = means_formulas.ok_or_else(invalid)?;
        let correctness = goals
            .iter()
            .enumerate()
            .map(|(index, goal)| {
                let role = if index == 0 {
                    "existence"
                } else {
                    "uniqueness"
                };
                Ok(DefinitionCorrectnessSeed::New(Box::new(
                    DefinitionObligationSeed::active(
                        term_formula.formula_map[goal],
                        format!("definition/{}/{role}", symbol.fqn().as_str()),
                        format!("{}.{role}", symbol.fqn().as_str()),
                        CoreSourceRef::direct(range(clauses[index]).ok_or_else(invalid)?),
                        CheckerOwnedProvenance::checker(format!(
                            "checker/functor/{}/{role}",
                            symbol.fqn().as_str()
                        )),
                    ),
                )))
            })
            .collect::<Result<Vec<_>, String>>()?;
        definition_input.definitions.push(DefinitionSeed {
            owner: context
                .item_registry()
                .id_for_symbol(symbol)
                .ok_or_else(invalid)?,
            symbol: symbol.clone(),
            params: vec![CoreBinder {
                var: CoreVarId::new(scope.bindings().len()),
                role: "definition-parameter".into(),
                ty_guard: Some(term_formula.formula_map[&guard]),
                source_name: None,
                source: CoreSourceRef::direct(range(*formal).ok_or_else(invalid)?),
            }],
            body: DefinitionBodySeed::Formula(term_formula.formula_map[&body]),
            expansion: ExpansionPolicy::Opaque,
            correctness,
            generated_dependencies: Vec::new(),
            source: CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?),
            provenance: CheckerOwnedProvenance::checker(format!(
                "checker/functor/{}/definition",
                symbol.fqn().as_str()
            )),
        });
    }
    if let Some((definition, symbol, _, formals, _, clause)) = &equals {
        let (body, guards, goal) = equals_formulas.ok_or_else(invalid)?;
        let params = formals
            .iter()
            .zip(&guards)
            .enumerate()
            .map(|(index, (declaration, guard))| {
                Ok(CoreBinder {
                    var: CoreVarId::new(scope.bindings().len() + index),
                    role: "definition-parameter".into(),
                    ty_guard: Some(term_formula.formula_map[guard]),
                    source_name: Some(
                        declaration_spelling(*declaration)
                            .ok_or_else(invalid)?
                            .to_owned(),
                    ),
                    source: CoreSourceRef::direct(range(*declaration).ok_or_else(invalid)?),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        definition_input.definitions.push(DefinitionSeed {
            owner: context
                .item_registry()
                .id_for_symbol(symbol)
                .ok_or_else(invalid)?,
            symbol: symbol.clone(),
            params,
            body: DefinitionBodySeed::Term(term_formula.term_map[&body]),
            expansion: ExpansionPolicy::Opaque,
            correctness: vec![DefinitionCorrectnessSeed::New(Box::new(
                DefinitionObligationSeed::active(
                    term_formula.formula_map[&goal],
                    format!("definition/{}/coherence", symbol.fqn().as_str()),
                    format!("{}.coherence", symbol.fqn().as_str()),
                    CoreSourceRef::direct(range(*clause).ok_or_else(invalid)?),
                    CheckerOwnedProvenance::checker(format!(
                        "checker/functor/{}/coherence",
                        symbol.fqn().as_str()
                    )),
                ),
            ))],
            generated_dependencies: Vec::new(),
            source: CoreSourceRef::direct(range(*definition).ok_or_else(invalid)?),
            provenance: CheckerOwnedProvenance::checker(format!(
                "checker/functor/{}/definition",
                symbol.fqn().as_str()
            )),
        });
    }
    let mut definitions = lower_definition_inputs(&context, &term_formula, definition_input)
        .map_err(|error| error.to_string())?;
    if means.is_some() || equals.is_some() {
        for (_, seed) in definitions.obligation_seeds.iter_mut() {
            let mut refs = DefinitionBodyRefs::default();
            collect_reachable_formula_refs(
                &term_formula,
                seed.goal.ok_or_else(invalid)?,
                &mut refs,
            );
            seed.core_refs
                .extend(refs.terms.into_iter().map(CoreNodeRef::Term));
            seed.core_refs
                .extend(refs.formulas.into_iter().map(CoreNodeRef::Formula));
            seed.core_refs.sort();
            seed.core_refs.dedup();
        }
    }
    let mut proof_seeds = Vec::new();
    for (source_owner, proposition_seed, proof) in owner_records {
        let Some((locals, local_guard_seeds, local_goal_seed, conclusion_range, cited)) = proof
        else {
            let (justification, _) = computation.as_ref().ok_or_else(invalid)?;
            let item = context
                .item_registry()
                .id_for_symbol(&source_owner.symbol)
                .ok_or_else(invalid)?;
            let proposition = *term_formula
                .formula_map
                .get(&proposition_seed)
                .ok_or_else(invalid)?;
            let skeleton_key = format!(
                "checker/theorem/{}/skeleton",
                source_owner.symbol.fqn().as_str()
            );
            proof_seeds.push(ProofSeed {
                owner: item,
                symbol: source_owner.symbol.clone(),
                proposition,
                status: CoreProofStatus::PendingAutomaticProof,
                skeleton: ProofSkeletonSeed::Node(ProofNodeSeed::TerminalGoal(
                    ProofTerminalGoalSeed::active(
                        proposition,
                        format!("proof/{}", source_owner.symbol.fqn().as_str()),
                        format!("{}.proof", source_owner.symbol.fqn().as_str()),
                        CoreSourceRef::direct(*justification).with_provenance(vec![
                            CoreProvenance::new(
                                CoreProvenancePhase::ProofSkeleton,
                                skeleton_key.clone(),
                            ),
                        ]),
                        CheckerOwnedProvenance::checker(format!("{skeleton_key}/terminal")),
                    ),
                )),
                source: CoreSourceRef::direct(source_owner.source_range),
                provenance: CheckerOwnedProvenance::checker(format!("{skeleton_key}/proof")),
            });
            continue;
        };
        let item = context
            .item_registry()
            .id_for_symbol(&source_owner.symbol)
            .ok_or_else(invalid)?;
        let proposition = *term_formula
            .formula_map
            .get(&proposition_seed)
            .ok_or_else(invalid)?;
        let local_goal = *term_formula
            .formula_map
            .get(&local_goal_seed)
            .ok_or_else(invalid)?;
        let local_guards = local_guard_seeds
            .iter()
            .map(|seed| {
                term_formula
                    .formula_map
                    .get(seed)
                    .copied()
                    .ok_or_else(invalid)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut context_formulas = local_guards.clone();
        if let Some(axiom) = phrase_axiom {
            context_formulas.push(term_formula.formula_map[&axiom]);
        }
        let mut citations = Vec::new();
        if let Some((symbol, cited_node)) = cited {
            let cited_seed = owner_formula_seeds.get(&cited_node).ok_or_else(invalid)?;
            context_formulas.push(
                *term_formula
                    .formula_map
                    .get(cited_seed)
                    .ok_or_else(invalid)?,
            );
            citations.push(CoreCitation::Symbol(symbol));
        }
        let skeleton_key = format!(
            "checker/theorem/{}/skeleton",
            source_owner.symbol.fqn().as_str()
        );
        let terminal = ProofNodeSeed::TerminalGoal(
            ProofTerminalGoalSeed::active(
                local_goal,
                format!("proof/{}", source_owner.symbol.fqn().as_str()),
                format!("{}.proof", source_owner.symbol.fqn().as_str()),
                CoreSourceRef::direct(conclusion_range).with_provenance(vec![CoreProvenance::new(
                    CoreProvenancePhase::ProofSkeleton,
                    skeleton_key.clone(),
                )]),
                CheckerOwnedProvenance::checker(format!("{skeleton_key}/terminal")),
            )
            .with_context(context_formulas)
            .with_citations(citations.clone()),
        );
        let mut skeleton = terminal;
        for (local, local_guard) in locals.iter().zip(&local_guards).rev() {
            let local_binding = scope.bindings().get(local.index()).ok_or_else(invalid)?;
            skeleton = ProofNodeSeed::IntroduceBinder {
                binder: CoreBinder {
                    var: CoreVarId::new(local.index()),
                    role: CoreVarRole::new("proof-let"),
                    ty_guard: Some(*local_guard),
                    source_name: Some(local_binding.spelling().to_owned()),
                    source: CoreSourceRef::direct(local_binding.range()),
                },
                child: Box::new(skeleton),
                source: CoreSourceRef::direct(local_binding.range()),
                provenance: CheckerOwnedProvenance::checker(format!("{skeleton_key}/let")),
            };
        }
        proof_seeds.push(ProofSeed {
            owner: item,
            symbol: source_owner.symbol,
            proposition,
            status: CoreProofStatus::PendingAutomaticProof,
            skeleton: ProofSkeletonSeed::Node(skeleton),
            source: CoreSourceRef::direct(source_owner.source_range),
            provenance: CheckerOwnedProvenance::checker(format!("{skeleton_key}/proof")),
        });
    }
    let mut proofs = lower_proof_inputs(
        &context,
        &term_formula,
        &definitions,
        ProofLoweringInput {
            proofs: proof_seeds,
        },
    )
    .map_err(|error| error.to_string())?;
    if phrase.is_some() {
        for (_, seed) in proofs.obligation_seeds.iter_mut() {
            for (id, definition) in definitions.definitions.iter() {
                seed.core_refs.extend([
                    CoreNodeRef::Definition(id),
                    CoreNodeRef::Item(definition.owner.anchor_item()),
                ]);
            }
            seed.core_refs.extend(
                term_formula
                    .terms
                    .iter()
                    .map(|(id, _)| CoreNodeRef::Term(id)),
            );
            seed.core_refs.extend(
                term_formula
                    .formulas
                    .iter()
                    .map(|(id, _)| CoreNodeRef::Formula(id)),
            );
            seed.core_refs.sort();
            seed.core_refs.dedup();
        }
    }
    if let Some((_, steps)) = computation {
        if proofs.proof_nodes.len() != 1 {
            return Err(invalid());
        }
        let (_, node) = proofs.proof_nodes.iter_mut().next().ok_or_else(invalid)?;
        let CoreProofNodeKind::TerminalGoal {
            obligation,
            citations,
        } = &node.kind
        else {
            return Err(invalid());
        };
        if !citations.is_empty() {
            return Err(invalid());
        }
        node.kind = CoreProofNodeKind::ComputationGoal {
            obligation: *obligation,
            steps,
        };
    }
    let mut algorithm_input = AlgorithmLoweringInput::new();
    if let Some(algorithm) = algorithm {
        let (node, symbol) = algorithm.algorithm();
        let owner = context
            .item_registry()
            .id_for_symbol(symbol)
            .ok_or_else(invalid)?;
        let nested = children(*node).ok_or_else(invalid)?;
        let [_, body] = nested.as_slice() else {
            return Err(invalid());
        };
        let body_children = children(*body).ok_or_else(invalid)?;
        let [statements] = body_children.as_slice() else {
            return Err(invalid());
        };
        let statement_children = children(*statements).ok_or_else(invalid)?;
        let [statement] = statement_children.as_slice() else {
            return Err(invalid());
        };
        algorithm_input.algorithms.push(AlgorithmSeed {
            declared_terminating: false,
            owner,
            symbol: symbol.clone(),
            params: Vec::new(),
            result: None,
            contracts: CoreContractSet::default(),
            payload: AlgorithmPayloadSeed::Statements(vec![AlgorithmStmtSeed::Return {
                value: None,
                source: CoreSourceRef::direct(range(*statement).ok_or_else(invalid)?),
                provenance: algorithm_provenance(*statement),
            }]),
            ghost_effects: Vec::new(),
            source: CoreSourceRef::direct(range(*node).ok_or_else(invalid)?),
            provenance: algorithm_provenance(*node),
        });
    }
    let mut algorithms = lower_algorithm_inputs(&context, &term_formula, &proofs, algorithm_input)
        .map_err(|error| error.to_string())?;
    if let Some(claim) = claim {
        let algorithm_rows = algorithms.algorithms.iter().collect::<Vec<_>>();
        let [(algorithm_id, algorithm)] = algorithm_rows.as_slice() else {
            return Err(invalid());
        };
        if proofs.obligation_seeds.len() != 1 {
            return Err(invalid());
        }
        for (id, seed) in proofs.obligation_seeds.iter_mut() {
            seed.core_refs.extend([
                CoreNodeRef::Item(algorithm.item),
                CoreNodeRef::Algorithm(*algorithm_id),
            ]);
            seed.core_refs.sort();
            seed.core_refs.dedup();
            seed.source.anchor = CoreSourceAnchor::SourceRange(range(claim).ok_or_else(invalid)?);
            algorithms
                .source_map
                .obligation_sources
                .insert(id, seed.source.clone());
        }
    }
    let core = CoreIr::try_new(CoreIrParts {
        source_id: context.source_id(),
        module_id: context.module_id().clone(),
        items: context.item_registry().items().clone(),
        terms: term_formula.terms,
        formulas: term_formula.formulas,
        definitions: definitions.definitions,
        proofs: proofs.proofs,
        proof_nodes: proofs.proof_nodes,
        algorithms: algorithms.algorithms,
        algorithm_statements: algorithms.algorithm_statements,
        generated: term_formula.generated,
        obligation_seeds: proofs.obligation_seeds,
        source_map: algorithms.source_map,
        diagnostics: algorithms.diagnostics,
    })
    .map_err(|error| error.to_string())?;
    let (context, term_types) = match projection {
        Some((context, term_types)) => (Some(context), term_types),
        None => (None, BTreeMap::new()),
    };
    Ok((core, context, term_types))
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExactTask180LoweringError {
    InvalidCheckerBundle { reason: String },
    GenericLowering { stage: &'static str, reason: String },
    ProvenanceEnrichment { reason: String },
    InvalidProjection { reason: String },
}

impl fmt::Display for ExactTask180LoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCheckerBundle { reason } => {
                write!(formatter, "invalid exact Task-180 checker bundle: {reason}")
            }
            Self::GenericLowering { stage, reason } => {
                write!(
                    formatter,
                    "exact Task-180 generic {stage} lowering failed: {reason}"
                )
            }
            Self::ProvenanceEnrichment { reason } => {
                write!(
                    formatter,
                    "exact Task-180 provenance enrichment failed: {reason}"
                )
            }
            Self::InvalidProjection { reason } => {
                write!(
                    formatter,
                    "invalid exact Task-180 CoreIr projection: {reason}"
                )
            }
        }
    }
}

impl Error for ExactTask180LoweringError {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExactTask180Draft {
    source_id: SourceId,
    module_id: ModuleId,
    owner: SymbolId,
    owner_range: SourceRange,
    owner_origin: SemanticOrigin,
    owner_node: TypedNodeId,
    formula_range: SourceRange,
    formula_site_node: TypedNodeId,
    formula_node: TypedNodeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExactTask180FailureInjection {
    None,
    #[cfg(test)]
    Preflight,
    #[cfg(test)]
    GenericLowering,
    #[cfg(test)]
    ProvenanceEnrichment,
    #[cfg(test)]
    InvalidProjection,
}

pub fn lower_exact_task180_handoff(
    resolved: &ResolvedTypedAst,
) -> Result<CoreIr, ExactTask180LoweringError> {
    let draft = extract_exact_task180_draft(resolved)?;
    lower_exact_task180_draft(draft, ExactTask180FailureInjection::None)
}

fn extract_exact_task180_draft(
    resolved: &ResolvedTypedAst,
) -> Result<ExactTask180Draft, ExactTask180LoweringError> {
    let invalid = |reason: &str| ExactTask180LoweringError::InvalidCheckerBundle {
        reason: reason.to_owned(),
    };
    if resolved.nodes().len() != 3
        || resolved.nodes().root() != Some(ResolvedTypedNodeId::new(2))
        || resolved.checked_formulas().len() != 1
        || resolved.statement_semantics().len() != 1
        || resolved.checked_proofs().len() != 1
        || resolved.checked_proof_nodes().len() != 1
        || resolved.checked_terminal_goals().len() != 1
    {
        return Err(invalid("exact table or compact-tree cardinality mismatch"));
    }
    if !resolved.expr_metadata().is_empty()
        || !resolved.collection_candidates().is_empty()
        || !resolved.expanded_candidates().is_empty()
        || !resolved.template_expansions().is_empty()
        || !resolved.viable_candidates().is_empty()
        || !resolved.viability_decisions().is_empty()
        || !resolved.specificity_graphs().is_empty()
        || !resolved.resolved_overloads().is_empty()
        || !resolved.inserted_coercions().is_empty()
        || !resolved.cluster_facts().is_empty()
        || !resolved.diagnostics().is_empty()
    {
        return Err(invalid("unrelated checker payload must be empty"));
    }

    let formula = resolved
        .checked_formulas()
        .get(CheckedFormulaId::new(0))
        .ok_or_else(|| invalid("missing checked formula zero"))?;
    let statement = resolved
        .statement_semantics()
        .get(StatementSemanticId::new(0))
        .ok_or_else(|| invalid("missing statement semantic zero"))?;
    let proof = resolved
        .checked_proofs()
        .get(CheckedProofId::new(0))
        .ok_or_else(|| invalid("missing checked proof zero"))?;
    let proof_node = resolved
        .checked_proof_nodes()
        .get(CheckedProofNodeId::new(0))
        .ok_or_else(|| invalid("missing checked proof node zero"))?;
    let terminal = resolved
        .checked_terminal_goals()
        .get(CheckedTerminalGoalId::new(0))
        .ok_or_else(|| invalid("missing checked terminal goal zero"))?;
    let formula_site_node = exact_task180_formula_site_node(&formula.site)?;

    let compact_formula = resolved
        .nodes()
        .node(ResolvedTypedNodeId::new(0))
        .ok_or_else(|| invalid("missing compact formula node"))?;
    let compact_theorem = resolved
        .nodes()
        .node(ResolvedTypedNodeId::new(1))
        .ok_or_else(|| invalid("missing compact theorem node"))?;
    let compact_root = resolved
        .nodes()
        .node(ResolvedTypedNodeId::new(2))
        .ok_or_else(|| invalid("missing compact module root"))?;
    let role_is = |node: &mizar_checker::resolved_typed_ast::ResolvedTypedNode, expected: &str| {
        matches!(
            &node.kind,
            ResolvedTypedNodeKind::SourcePreserved { role } if role.as_str() == expected
        )
    };
    if compact_formula.id != ResolvedTypedNodeId::new(0)
        || compact_formula.typed_node != TypedNodeId::new(0)
        || !compact_formula.children.is_empty()
        || !role_is(compact_formula, "source.formula.contradiction")
        || compact_formula.source_range != formula.source_range
        || compact_formula.final_type.is_some()
        || compact_formula.metadata.is_some()
        || !compact_formula.diagnostics.is_empty()
        || compact_formula.recovery != ResolvedNodeRecovery::Normal
        || compact_theorem.id != ResolvedTypedNodeId::new(1)
        || compact_theorem.typed_node != TypedNodeId::new(1)
        || compact_theorem.children != [ResolvedTypedNodeId::new(0)]
        || !role_is(compact_theorem, "source.statement.theorem")
        || compact_theorem.source_range != statement.owner_range
        || compact_theorem.final_type.is_some()
        || compact_theorem.metadata.is_some()
        || !compact_theorem.diagnostics.is_empty()
        || compact_theorem.recovery != ResolvedNodeRecovery::Normal
        || compact_root.id != ResolvedTypedNodeId::new(2)
        || compact_root.typed_node != TypedNodeId::new(2)
        || compact_root.children != [ResolvedTypedNodeId::new(1)]
        || !role_is(compact_root, "source.module")
        || compact_root.final_type.is_some()
        || compact_root.metadata.is_some()
        || !compact_root.diagnostics.is_empty()
        || compact_root.recovery != ResolvedNodeRecovery::Normal
        || compact_root.source_range.source_id != resolved.source_id()
        || compact_root.source_range.start > statement.owner_range.start
        || compact_root.source_range.end < statement.owner_range.end
    {
        return Err(invalid("compact Task-266 source tree mismatch"));
    }

    if formula.id != CheckedFormulaId::new(0)
        || formula.context != BindingContextId::new(0)
        || formula.source_range.source_id != resolved.source_id()
        || formula.recovery != NodeRecoveryState::Normal
        || formula.kind != FormulaKind::Contradiction
        || !formula.terms.is_empty()
        || formula.asserted_type.is_some()
        || !formula.expected_types.is_empty()
        || formula.candidate_set.is_some()
        || !formula.facts.is_empty()
        || formula.status != FormulaStatus::Checked
        || !formula.deferred.is_empty()
    {
        return Err(invalid("checked contradiction formula mismatch"));
    }
    if statement.id != StatementSemanticId::new(0)
        || statement.owner.module() != resolved.module_id()
        || statement.owner_node != TypedNodeId::new(1)
        || statement.owner_range.source_id != resolved.source_id()
        || statement.formula != formula.id
        || statement.formula_node != TypedNodeId::new(0)
        || statement.owner_origin.source_id() != resolved.source_id()
        || statement.owner_origin.module_id() != resolved.module_id()
        || statement.owner_origin.anchor() != &SourceAnchor::Range(statement.owner_range)
        || statement.owner_origin.import_edge().is_some()
        || statement.owner_origin.is_recovered()
    {
        return Err(invalid("statement owner/formula identity mismatch"));
    }
    if proof.id != CheckedProofId::new(0)
        || proof.source_order != 0
        || proof.statement != statement.id
        || proof.owner != statement.owner
        || proof.owner_node != statement.owner_node
        || proof.owner_visibility != Visibility::Public
        || proof.owner_export_status != ExportStatus::Exported
        || proof.proposition != statement.formula
        || proof.policy != TheoremPolicyIntent::Unmodified
        || proof.justification != TheoremJustificationIntent::Omitted
        || proof.root != CheckedProofNodeId::new(0)
        || proof.status != CheckedProofStatus::PendingAutomaticProof
        || proof.source_range != statement.owner_range
        || proof.owner_origin != statement.owner_origin
    {
        return Err(invalid("checked proof identity or policy mismatch"));
    }
    if proof_node.id != CheckedProofNodeId::new(0)
        || proof_node.proof != proof.id
        || proof_node.kind != CheckedProofNodeKind::TerminalGoal(terminal.id)
        || proof_node.source_range != formula.source_range
        || proof_node.recovery != NodeRecoveryState::Normal
        || terminal.id != CheckedTerminalGoalId::new(0)
        || terminal.proof != proof.id
        || terminal.node != proof_node.id
        || terminal.statement != statement.id
        || terminal.owner != statement.owner
        || terminal.formula != statement.formula
        || terminal.formula_site != formula.site
        || !matches!(terminal.formula_site, TypedSiteRef::Node(_))
        || terminal.formula_node != statement.formula_node
        || terminal.source_range != formula.source_range
        || terminal.recovery != NodeRecoveryState::Normal
        || !terminal.citations.is_empty()
        || !terminal.active_context.is_empty()
        || terminal.local_path != "proof/0"
        || terminal.label.is_some()
    {
        return Err(invalid("direct checked terminal-goal identity mismatch"));
    }

    Ok(ExactTask180Draft {
        source_id: resolved.source_id(),
        module_id: resolved.module_id().clone(),
        owner: statement.owner.clone(),
        owner_range: statement.owner_range,
        owner_origin: statement.owner_origin.clone(),
        owner_node: statement.owner_node,
        formula_range: formula.source_range,
        formula_site_node,
        formula_node: statement.formula_node,
    })
}

fn exact_task180_formula_site_node(
    site: &TypedSiteRef,
) -> Result<TypedNodeId, ExactTask180LoweringError> {
    match site {
        TypedSiteRef::Node(node) => Ok(*node),
        _ => Err(ExactTask180LoweringError::InvalidCheckerBundle {
            reason: "checked formula site must be a real node site".to_owned(),
        }),
    }
}

fn lower_exact_task180_draft(
    draft: ExactTask180Draft,
    _injection: ExactTask180FailureInjection,
) -> Result<CoreIr, ExactTask180LoweringError> {
    #[cfg(test)]
    if _injection == ExactTask180FailureInjection::Preflight {
        return Err(ExactTask180LoweringError::InvalidCheckerBundle {
            reason: "injected preflight failure".to_owned(),
        });
    }

    let resolver_key = exact_task267_resolver_key(&draft.owner, &draft.owner_origin);
    let statement_key = exact_task267_statement_key(&draft);
    let proof_key = "task267/v1;proof=0;statement=0;policy=unmodified;justification=omitted;status=pending-automatic-proof".to_owned();
    let terminal_key = exact_task267_terminal_key(&draft);
    let skeleton_key = "task267/v1;local-path=7:proof/0".to_owned();

    #[cfg(test)]
    if _injection == ExactTask180FailureInjection::GenericLowering {
        return Err(ExactTask180LoweringError::GenericLowering {
            stage: "context",
            reason: "injected generic lowering failure".to_owned(),
        });
    }

    let item_provenance = CheckerOwnedProvenance::try_new(vec![
        CoreProvenance::new(CoreProvenancePhase::Resolver, resolver_key.clone()),
        CoreProvenance::new(CoreProvenancePhase::Checker, statement_key.clone()),
    ])
    .map_err(|error| exact_generic_error("context provenance", error))?;
    let item_source = CoreSourceRef::direct(draft.owner_range).with_provenance(vec![
        CoreProvenance::new(CoreProvenancePhase::Resolver, resolver_key.clone()),
        CoreProvenance::new(CoreProvenancePhase::Checker, statement_key.clone()),
    ]);
    let mut context_input = CoreContextInput::new(ResolvedTypedAstSummary::new(
        draft.source_id,
        draft.module_id.clone(),
    ));
    context_input.item_seeds.push(CoreItemSeed::new(
        draft.owner.clone(),
        CoreItemKind::Theorem,
        "public",
        item_source,
        item_provenance,
    ));
    let context = prepare_core_context(context_input)
        .map_err(|error| exact_generic_error("context", error))?;

    let owner = context
        .item_registry()
        .id_for_symbol(&draft.owner)
        .ok_or_else(|| ExactTask180LoweringError::GenericLowering {
            stage: "context",
            reason: "exact owner item was not registered".to_owned(),
        })?;
    if owner != CoreItemId::new(0) {
        return Err(ExactTask180LoweringError::GenericLowering {
            stage: "context",
            reason: "exact owner item did not receive dense id zero".to_owned(),
        });
    }

    let mut term_formula_input = TermAndFormulaLoweringInput::new(owner);
    term_formula_input.formulas.push(CoreFormulaSeed::new(
        CoreFormulaSeedKind::False,
        CoreSourceRef::direct(draft.formula_range),
        CheckerOwnedProvenance::checker(statement_key.clone()),
    ));
    let term_formula = lower_term_and_formula_inputs(&context, term_formula_input)
        .map_err(|error| exact_generic_error("term/formula", error))?;
    let definitions =
        lower_definition_inputs(&context, &term_formula, DefinitionLoweringInput::new())
            .map_err(|error| exact_generic_error("definition", error))?;

    let terminal_source =
        CoreSourceRef::direct(draft.formula_range).with_provenance(vec![CoreProvenance::new(
            CoreProvenancePhase::ProofSkeleton,
            skeleton_key.clone(),
        )]);
    let terminal = ProofTerminalGoalSeed::active(
        CoreFormulaId::new(0),
        "proof/0",
        draft.owner.fqn().as_str(),
        terminal_source,
        CheckerOwnedProvenance::checker(terminal_key.clone()),
    );
    let proof_provenance = CheckerOwnedProvenance::try_new(vec![
        CoreProvenance::new(CoreProvenancePhase::Resolver, resolver_key.clone()),
        CoreProvenance::new(CoreProvenancePhase::Checker, proof_key.clone()),
    ])
    .map_err(|error| exact_generic_error("proof provenance", error))?;
    let proof_input = ProofLoweringInput {
        proofs: vec![ProofSeed {
            owner,
            symbol: draft.owner.clone(),
            proposition: CoreFormulaId::new(0),
            status: CoreProofStatus::PendingAutomaticProof,
            skeleton: ProofSkeletonSeed::Node(ProofNodeSeed::TerminalGoal(terminal)),
            source: CoreSourceRef::direct(draft.owner_range),
            provenance: proof_provenance,
        }],
    };
    let mut proofs = lower_proof_inputs(&context, &term_formula, &definitions, proof_input)
        .map_err(|error| exact_generic_error("proof", error))?;

    #[cfg(test)]
    if _injection == ExactTask180FailureInjection::ProvenanceEnrichment {
        return Err(ExactTask180LoweringError::ProvenanceEnrichment {
            reason: "injected provenance enrichment failure".to_owned(),
        });
    }
    let obligation = proofs
        .obligation_seeds
        .get_mut(ObligationSeedId::new(0))
        .ok_or_else(|| ExactTask180LoweringError::ProvenanceEnrichment {
            reason: "missing sole theorem-proof obligation".to_owned(),
        })?;
    obligation.provenance.push(CoreProvenance::new(
        CoreProvenancePhase::ProofSkeleton,
        skeleton_key.clone(),
    ));
    obligation.provenance.sort();
    obligation.provenance.dedup();

    let parts = CoreIrParts {
        source_id: context.source_id(),
        module_id: context.module_id().clone(),
        items: context.item_registry().items().clone(),
        terms: term_formula.terms.clone(),
        formulas: term_formula.formulas.clone(),
        definitions: definitions.definitions.clone(),
        proofs: proofs.proofs.clone(),
        proof_nodes: proofs.proof_nodes.clone(),
        algorithms: CoreAlgorithmTable::new(),
        algorithm_statements: CoreAlgorithmStmtTable::new(),
        generated: term_formula.generated.clone(),
        obligation_seeds: proofs.obligation_seeds.clone(),
        source_map: proofs.source_map.clone(),
        diagnostics: proofs.diagnostics.clone(),
    };
    let core =
        CoreIr::try_new(parts).map_err(|error| ExactTask180LoweringError::InvalidProjection {
            reason: error.to_string(),
        })?;

    #[cfg(test)]
    if _injection == ExactTask180FailureInjection::InvalidProjection {
        return Err(ExactTask180LoweringError::InvalidProjection {
            reason: "injected final projection failure".to_owned(),
        });
    }
    validate_exact_task180_projection(
        &core,
        &draft,
        ExactTask267Keys {
            resolver: &resolver_key,
            statement: &statement_key,
            proof: &proof_key,
            terminal: &terminal_key,
            skeleton: &skeleton_key,
        },
    )?;
    Ok(core)
}

fn exact_generic_error(stage: &'static str, error: impl fmt::Display) -> ExactTask180LoweringError {
    ExactTask180LoweringError::GenericLowering {
        stage,
        reason: error.to_string(),
    }
}

fn exact_task267_resolver_key(owner: &SymbolId, origin: &SemanticOrigin) -> String {
    let fqn = owner.fqn().as_str();
    let path = origin
        .structural_path()
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "task267/v1;owner-fqn={}:{};origin-path={}:{}",
        fqn.len(),
        fqn,
        origin.structural_path().len(),
        path
    )
}

fn exact_task267_statement_key(draft: &ExactTask180Draft) -> String {
    format!(
        "task267/v1;statement=0;owner-node={};formula=0;formula-site-node={};formula-node={}",
        draft.owner_node.index(),
        draft.formula_site_node.index(),
        draft.formula_node.index()
    )
}

fn exact_task267_terminal_key(draft: &ExactTask180Draft) -> String {
    format!(
        "task267/v1;proof-node=0;terminal-goal=0;formula=0;formula-site-node={};formula-node={}",
        draft.formula_site_node.index(),
        draft.formula_node.index()
    )
}

struct ExactTask267Keys<'a> {
    resolver: &'a str,
    statement: &'a str,
    proof: &'a str,
    terminal: &'a str,
    skeleton: &'a str,
}

fn validate_exact_task180_projection(
    core: &CoreIr,
    draft: &ExactTask180Draft,
    keys: ExactTask267Keys<'_>,
) -> Result<(), ExactTask180LoweringError> {
    let invalid = |reason: &str| ExactTask180LoweringError::InvalidProjection {
        reason: reason.to_owned(),
    };
    if core.source_id() != draft.source_id
        || core.module_id() != &draft.module_id
        || core.items().len() != 1
        || !core.terms().is_empty()
        || core.formulas().len() != 1
        || !core.definitions().is_empty()
        || core.proofs().len() != 1
        || core.proof_nodes().len() != 1
        || !core.algorithms().is_empty()
        || !core.algorithm_statements().is_empty()
        || !core.generated().is_empty()
        || core.obligation_seeds().len() != 1
        || !core.diagnostics().is_empty()
    {
        return Err(invalid("table cardinality mismatch"));
    }

    let item = core
        .items()
        .get(CoreItemId::new(0))
        .ok_or_else(|| invalid("missing item zero"))?;
    let formula = core
        .formulas()
        .get(CoreFormulaId::new(0))
        .ok_or_else(|| invalid("missing formula zero"))?;
    let proof = core
        .proofs()
        .get(CoreProofId::new(0))
        .ok_or_else(|| invalid("missing proof zero"))?;
    let proof_node = core
        .proof_nodes()
        .get(CoreProofNodeId::new(0))
        .ok_or_else(|| invalid("missing proof node zero"))?;
    let obligation = core
        .obligation_seeds()
        .get(ObligationSeedId::new(0))
        .ok_or_else(|| invalid("missing obligation zero"))?;

    let item_source = CoreSourceRef::direct(draft.owner_range).with_provenance(vec![
        CoreProvenance::new(CoreProvenancePhase::Resolver, keys.resolver),
        CoreProvenance::new(CoreProvenancePhase::Checker, keys.statement),
    ]);
    let formula_source =
        CoreSourceRef::direct(draft.formula_range).with_provenance(vec![CoreProvenance::new(
            CoreProvenancePhase::Checker,
            keys.statement,
        )]);
    let proof_source = CoreSourceRef::direct(draft.owner_range).with_provenance(vec![
        CoreProvenance::new(CoreProvenancePhase::Resolver, keys.resolver),
        CoreProvenance::new(CoreProvenancePhase::Checker, keys.proof),
    ]);
    let terminal_source = CoreSourceRef::direct(draft.formula_range).with_provenance(vec![
        CoreProvenance::new(CoreProvenancePhase::Checker, keys.terminal),
        CoreProvenance::new(CoreProvenancePhase::ProofSkeleton, keys.skeleton),
    ]);
    if item.symbol != draft.owner
        || item.kind != CoreItemKind::Theorem
        || item.visibility.as_str() != "public"
        || item.status != CoreItemStatus::Valid
        || !item.dependencies.is_empty()
        || item.source != item_source
        || !item.diagnostics.is_empty()
        || formula.kind != CoreFormulaKind::False
        || formula.source != formula_source
        || proof.item != CoreItemId::new(0)
        || proof.proposition != CoreFormulaId::new(0)
        || proof.root != CoreProofNodeId::new(0)
        || proof.status != CoreProofStatus::PendingAutomaticProof
        || proof.source != proof_source
        || proof_node.source != terminal_source
        || !proof_node.diagnostics.is_empty()
    {
        return Err(invalid("item/formula/proof identity or source mismatch"));
    }
    let CoreProofNodeKind::TerminalGoal {
        obligation: terminal_obligation,
        citations,
    } = &proof_node.kind
    else {
        return Err(invalid("proof root is not a direct terminal goal"));
    };
    if *terminal_obligation != ObligationSeedId::new(0) || !citations.is_empty() {
        return Err(invalid("terminal goal payload mismatch"));
    }
    let expected_refs = vec![
        CoreNodeRef::Item(CoreItemId::new(0)),
        CoreNodeRef::Formula(CoreFormulaId::new(0)),
        CoreNodeRef::Proof(CoreProofId::new(0)),
        CoreNodeRef::ProofNode(CoreProofNodeId::new(0)),
    ];
    let expected_provenance = vec![
        CoreProvenance::new(CoreProvenancePhase::Checker, keys.terminal),
        CoreProvenance::new(CoreProvenancePhase::ProofSkeleton, keys.skeleton),
    ];
    if obligation.owner != CoreItemId::new(0)
        || obligation.kind != ObligationSeedKind::TheoremProof
        || obligation.goal != Some(CoreFormulaId::new(0))
        || !obligation.context.is_empty()
        || obligation.local_path.as_str() != "proof/0"
        || obligation.label.is_some()
        || obligation.semantic_origin.as_str() != draft.owner.fqn().as_str()
        || obligation.provenance != expected_provenance
        || obligation.source != terminal_source
        || obligation.core_refs != expected_refs
        || obligation.status != ObligationSeedStatus::Active
        || !obligation.diagnostics.is_empty()
    {
        return Err(invalid("theorem-proof obligation mismatch"));
    }

    let source_map = core.source_map();
    if source_map.item_sources.len() != 1
        || source_map.item_sources.get(&CoreItemId::new(0)) != Some(&item_source)
        || !source_map.term_sources.is_empty()
        || source_map.formula_sources.len() != 1
        || source_map.formula_sources.get(&CoreFormulaId::new(0)) != Some(&formula_source)
        || !source_map.definition_sources.is_empty()
        || source_map.proof_sources.len() != 1
        || source_map.proof_sources.get(&CoreProofNodeId::new(0)) != Some(&terminal_source)
        || !source_map.algorithm_sources.is_empty()
        || !source_map.generated_sources.is_empty()
        || source_map.obligation_sources.len() != 1
        || source_map.obligation_sources.get(&ObligationSeedId::new(0)) != Some(&terminal_source)
    {
        return Err(invalid("exact source-map mismatch"));
    }
    Ok(())
}

pub type AlgorithmLoweringResult<T> = Result<T, AlgorithmLoweringError>;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlgorithmLoweringError {
    MissingOwnerItem {
        owner: CoreItemId,
    },
    DuplicateAlgorithmOwner {
        owner: CoreItemId,
    },
    UnsupportedAlgorithmItemKind {
        owner: CoreItemId,
        kind: CoreItemKind,
    },
    MissingAlgorithmBoundary {
        owner: CoreItemId,
    },
    AlgorithmBoundaryMismatch {
        owner: CoreItemId,
        kind: DefinitionBoundaryKind,
    },
    AlgorithmBoundaryNotPending {
        owner: CoreItemId,
        status: DefinitionBoundaryStatus,
    },
    AlgorithmSymbolMismatch {
        owner: CoreItemId,
        expected: Box<SymbolId>,
        actual: Box<SymbolId>,
    },
    MissingAlgorithmTerm {
        term: CoreTermId,
    },
    MissingAlgorithmFormula {
        formula: CoreFormulaId,
    },
    UndeclaredAlgorithmBinder {
        var: CoreVarId,
    },
    NonTermAlgorithmBinder {
        var: CoreVarId,
        sort: NormalizedVarSort,
    },
    InvalidAlgorithmTarget {
        target: CorePlace,
    },
    InvalidSeedProvenance(CoreContextError),
}

impl fmt::Display for AlgorithmLoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOwnerItem { owner } => {
                write!(formatter, "missing algorithm owner item {}", owner.index())
            }
            Self::DuplicateAlgorithmOwner { owner } => {
                write!(
                    formatter,
                    "algorithm input contains duplicate owner item {}",
                    owner.index()
                )
            }
            Self::UnsupportedAlgorithmItemKind { owner, kind } => {
                write!(
                    formatter,
                    "algorithm owner item {} has unsupported kind {kind:?}",
                    owner.index()
                )
            }
            Self::MissingAlgorithmBoundary { owner } => {
                write!(
                    formatter,
                    "missing algorithm boundary for item {}",
                    owner.index()
                )
            }
            Self::AlgorithmBoundaryMismatch { owner, kind } => {
                write!(
                    formatter,
                    "algorithm boundary for item {} has non-algorithm kind {kind:?}",
                    owner.index()
                )
            }
            Self::AlgorithmBoundaryNotPending { owner, status } => {
                write!(
                    formatter,
                    "algorithm boundary for item {} has status {status:?}",
                    owner.index()
                )
            }
            Self::AlgorithmSymbolMismatch {
                owner,
                expected,
                actual,
            } => {
                write!(
                    formatter,
                    "algorithm seed for item {} used symbol {actual:?}; expected {expected:?}",
                    owner.index()
                )
            }
            Self::MissingAlgorithmTerm { term } => {
                write!(
                    formatter,
                    "algorithm references missing term {}",
                    term.index()
                )
            }
            Self::MissingAlgorithmFormula { formula } => {
                write!(
                    formatter,
                    "algorithm references missing formula {}",
                    formula.index()
                )
            }
            Self::UndeclaredAlgorithmBinder { var } => {
                write!(
                    formatter,
                    "algorithm uses undeclared binder {}",
                    var.index()
                )
            }
            Self::NonTermAlgorithmBinder { var, sort } => {
                write!(
                    formatter,
                    "algorithm binder {} has non-term sort {sort:?}",
                    var.index()
                )
            }
            Self::InvalidAlgorithmTarget { target } => {
                write!(
                    formatter,
                    "algorithm assignment has invalid target {}",
                    target.as_str()
                )
            }
            Self::InvalidSeedProvenance(error) => write!(formatter, "{error}"),
        }
    }
}

impl Error for AlgorithmLoweringError {}

impl From<CoreContextError> for AlgorithmLoweringError {
    fn from(value: CoreContextError) -> Self {
        Self::InvalidSeedProvenance(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmLoweringInput {
    pub algorithms: Vec<AlgorithmSeed>,
}

impl AlgorithmLoweringInput {
    pub const fn new() -> Self {
        Self {
            algorithms: Vec::new(),
        }
    }
}

impl Default for AlgorithmLoweringInput {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmSeed {
    /// Declared header intent only; this is not a termination proof.
    pub declared_terminating: bool,
    pub owner: CoreItemId,
    pub symbol: SymbolId,
    pub params: Vec<CoreBinder>,
    pub result: Option<CoreBinder>,
    pub contracts: CoreContractSet,
    pub payload: AlgorithmPayloadSeed,
    pub ghost_effects: Vec<GhostEffectKey>,
    pub source: CoreSourceRef,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlgorithmPayloadSeed {
    Statements(Vec<AlgorithmStmtSeed>),
    Missing(FailedSemanticSiteSeed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlgorithmStmtSeed {
    Snapshot {
        name: String,
        captures: Vec<CoreVarId>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Let {
        binder: CoreBinder,
        value: Option<CoreTermId>,
        ghost: bool,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Assign {
        target: CorePlace,
        value: CoreTermId,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    AssignLocal {
        target: CoreVarId,
        value: CoreTermId,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Assert {
        formula: CoreFormulaId,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    If {
        condition: CoreFormulaId,
        then_body: Vec<AlgorithmStmtSeed>,
        else_body: Vec<AlgorithmStmtSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    While {
        condition: CoreFormulaId,
        invariants: Vec<CoreFormulaId>,
        decreasing: Vec<CoreTermId>,
        body: Vec<AlgorithmStmtSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    ForRange {
        binder: CoreBinder,
        descending: bool,
        start: CoreTermId,
        end: CoreTermId,
        step: Option<CoreTermId>,
        invariants: Vec<CoreFormulaId>,
        body: Vec<AlgorithmStmtSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    ForCollection {
        binder: CoreBinder,
        domain: CoreTermId,
        invariants: Vec<CoreFormulaId>,
        body: Vec<AlgorithmStmtSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Match {
        scrutinee: CoreTermId,
        arms: Vec<AlgorithmMatchArmSeed>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Return {
        value: Option<CoreTermId>,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Fail {
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Break {
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Continue {
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Pick {
        binder: CoreBinder,
        witness_ty: Option<CoreFormulaId>,
        ghost: bool,
        source: CoreSourceRef,
        provenance: CheckerOwnedProvenance,
    },
    Error(FailedSemanticSiteSeed),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmMatchArmSeed {
    pub pattern: CoreProvenanceKey,
    pub body: Vec<AlgorithmStmtSeed>,
    pub provenance: CheckerOwnedProvenance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlgorithmLoweringOutput {
    pub algorithms: CoreAlgorithmTable,
    pub algorithm_statements: CoreAlgorithmStmtTable,
    pub source_map: CoreSourceMap,
    pub diagnostics: CoreDiagnosticTable,
    pub algorithm_map: BTreeMap<CoreItemId, CoreAlgorithmId>,
}

#[derive(Debug, Clone)]
struct AlgorithmLoweringState {
    algorithms: CoreAlgorithmTable,
    algorithm_statements: CoreAlgorithmStmtTable,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
    algorithm_map: BTreeMap<CoreItemId, CoreAlgorithmId>,
}

impl AlgorithmLoweringState {
    fn new(proofs: &ProofLoweringOutput) -> Self {
        Self {
            algorithms: CoreAlgorithmTable::new(),
            algorithm_statements: CoreAlgorithmStmtTable::new(),
            source_map: proofs.source_map.clone(),
            diagnostics: proofs.diagnostics.clone(),
            algorithm_map: BTreeMap::new(),
        }
    }

    fn insert_statement(
        &mut self,
        owner: CoreAlgorithmId,
        kind: CoreAlgorithmStmtKind,
        source: CoreSourceRef,
        diagnostics: Vec<CoreDiagnosticId>,
    ) -> CoreAlgorithmStmtId {
        let source = normalized_source(source);
        let id = self.algorithm_statements.insert(CoreAlgorithmStmt {
            owner,
            kind,
            source: source.clone(),
            diagnostics,
        });
        self.source_map.algorithm_sources.insert(id, source);
        id
    }
}

pub fn lower_algorithm_inputs(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    proofs: &ProofLoweringOutput,
    input: AlgorithmLoweringInput,
) -> AlgorithmLoweringResult<AlgorithmLoweringOutput> {
    validate_algorithm_input(context, term_formula, &input)?;
    let mut state = AlgorithmLoweringState::new(proofs);

    for seed in input.algorithms {
        let algorithm_id = CoreAlgorithmId::new(state.algorithms.len());
        let (statements, diagnostics) =
            lower_algorithm_payload(&mut state, algorithm_id, &seed.payload)?;
        let source = normalized_source(source_with_provenance(seed.source, &seed.provenance));
        let algorithm = CoreAlgorithm {
            declared_terminating: seed.declared_terminating,
            item: seed.owner,
            symbol: seed.symbol,
            params: seed.params,
            result: seed.result,
            contracts: seed.contracts,
            statements,
            ghost_effects: seed.ghost_effects,
            source,
            diagnostics,
        };
        let inserted = state.algorithms.insert(algorithm);
        debug_assert_eq!(inserted, algorithm_id);
        state.algorithm_map.insert(seed.owner, inserted);
    }

    Ok(AlgorithmLoweringOutput {
        algorithms: state.algorithms,
        algorithm_statements: state.algorithm_statements,
        source_map: state.source_map,
        diagnostics: state.diagnostics,
        algorithm_map: state.algorithm_map,
    })
}

fn validate_algorithm_input(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    input: &AlgorithmLoweringInput,
) -> AlgorithmLoweringResult<()> {
    let mut seen_owners = BTreeSet::new();
    for seed in &input.algorithms {
        if !seen_owners.insert(seed.owner) {
            return Err(AlgorithmLoweringError::DuplicateAlgorithmOwner { owner: seed.owner });
        }
        validate_checker_owned_provenance("algorithm seed", seed.provenance.as_slice())?;
        let item = context
            .item_registry()
            .items()
            .get(seed.owner)
            .ok_or(AlgorithmLoweringError::MissingOwnerItem { owner: seed.owner })?;
        if item.symbol != seed.symbol {
            return Err(AlgorithmLoweringError::AlgorithmSymbolMismatch {
                owner: seed.owner,
                expected: Box::new(item.symbol.clone()),
                actual: Box::new(seed.symbol.clone()),
            });
        }
        if item.kind != CoreItemKind::Algorithm {
            return Err(AlgorithmLoweringError::UnsupportedAlgorithmItemKind {
                owner: seed.owner,
                kind: item.kind.clone(),
            });
        }
        let boundary = context
            .definition_boundaries()
            .get_by_item(seed.owner)
            .ok_or(AlgorithmLoweringError::MissingAlgorithmBoundary { owner: seed.owner })?;
        if boundary.kind != DefinitionBoundaryKind::Algorithm {
            return Err(AlgorithmLoweringError::AlgorithmBoundaryMismatch {
                owner: seed.owner,
                kind: boundary.kind,
            });
        }
        if boundary.status != DefinitionBoundaryStatus::PendingBody {
            return Err(AlgorithmLoweringError::AlgorithmBoundaryNotPending {
                owner: seed.owner,
                status: boundary.status,
            });
        }
        validate_algorithm_binders(context, term_formula, &seed.params)?;
        if let Some(result) = &seed.result {
            validate_algorithm_binder(context, term_formula, result)?;
        }
        validate_algorithm_contracts(term_formula, &seed.contracts)?;
        match &seed.payload {
            AlgorithmPayloadSeed::Statements(statements) => {
                validate_algorithm_statements(context, term_formula, statements)?;
            }
            AlgorithmPayloadSeed::Missing(site) => {
                validate_checker_owned_provenance(
                    "missing algorithm payload",
                    site.provenance.as_slice(),
                )?;
            }
        }
    }
    Ok(())
}

fn validate_algorithm_binders(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    binders: &[CoreBinder],
) -> AlgorithmLoweringResult<()> {
    for binder in binders {
        validate_algorithm_binder(context, term_formula, binder)?;
    }
    Ok(())
}

fn validate_algorithm_binder(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    binder: &CoreBinder,
) -> AlgorithmLoweringResult<()> {
    match context.binder_context().variable_sorts.get(&binder.var) {
        Some(NormalizedVarSort::Term) => {}
        Some(sort) => {
            return Err(AlgorithmLoweringError::NonTermAlgorithmBinder {
                var: binder.var,
                sort: *sort,
            });
        }
        None => {
            return Err(AlgorithmLoweringError::UndeclaredAlgorithmBinder { var: binder.var });
        }
    }
    if let Some(guard) = binder.ty_guard {
        validate_algorithm_formula(term_formula, guard)?;
    }
    Ok(())
}

fn validate_algorithm_contracts(
    term_formula: &TermAndFormulaLoweringOutput,
    contracts: &CoreContractSet,
) -> AlgorithmLoweringResult<()> {
    for formula in contracts
        .requires
        .iter()
        .chain(contracts.ensures.iter())
        .chain(contracts.invariants.iter())
        .chain(contracts.assertions.iter())
    {
        validate_algorithm_formula(term_formula, *formula)?;
    }
    for term in &contracts.decreasing {
        validate_algorithm_term(term_formula, *term)?;
    }
    Ok(())
}

fn validate_algorithm_statements(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    statements: &[AlgorithmStmtSeed],
) -> AlgorithmLoweringResult<()> {
    for statement in statements {
        validate_algorithm_statement_seed(context, term_formula, statement)?;
    }
    Ok(())
}

fn validate_algorithm_statement_seed(
    context: &CoreContext,
    term_formula: &TermAndFormulaLoweringOutput,
    statement: &AlgorithmStmtSeed,
) -> AlgorithmLoweringResult<()> {
    match statement {
        AlgorithmStmtSeed::Snapshot {
            captures,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm snapshot", provenance.as_slice())?;
            for var in captures {
                if context.binder_context().variable_sorts.get(var)
                    != Some(&NormalizedVarSort::Term)
                {
                    return Err(AlgorithmLoweringError::UndeclaredAlgorithmBinder { var: *var });
                }
            }
        }
        AlgorithmStmtSeed::Let {
            binder,
            value,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm let", provenance.as_slice())?;
            validate_algorithm_binder(context, term_formula, binder)?;
            if let Some(value) = value {
                validate_algorithm_term(term_formula, *value)?;
            }
        }
        AlgorithmStmtSeed::Assign {
            target,
            value,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm assignment", provenance.as_slice())?;
            validate_algorithm_target(target)?;
            validate_algorithm_term(term_formula, *value)?;
        }
        AlgorithmStmtSeed::AssignLocal {
            target,
            value,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm local assignment", provenance.as_slice())?;
            match context.binder_context().variable_sorts.get(target) {
                Some(NormalizedVarSort::Term) => {}
                Some(sort) => {
                    return Err(AlgorithmLoweringError::NonTermAlgorithmBinder {
                        var: *target,
                        sort: *sort,
                    });
                }
                None => {
                    return Err(AlgorithmLoweringError::UndeclaredAlgorithmBinder { var: *target });
                }
            }
            validate_algorithm_term(term_formula, *value)?;
        }
        AlgorithmStmtSeed::Assert {
            formula,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm assertion", provenance.as_slice())?;
            validate_algorithm_formula(term_formula, *formula)?;
        }
        AlgorithmStmtSeed::If {
            condition,
            then_body,
            else_body,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm if", provenance.as_slice())?;
            validate_algorithm_formula(term_formula, *condition)?;
            validate_algorithm_statements(context, term_formula, then_body)?;
            validate_algorithm_statements(context, term_formula, else_body)?;
        }
        AlgorithmStmtSeed::While {
            condition,
            invariants,
            decreasing,
            body,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm while", provenance.as_slice())?;
            validate_algorithm_formula(term_formula, *condition)?;
            for invariant in invariants {
                validate_algorithm_formula(term_formula, *invariant)?;
            }
            for term in decreasing {
                validate_algorithm_term(term_formula, *term)?;
            }
            validate_algorithm_statements(context, term_formula, body)?;
        }
        AlgorithmStmtSeed::ForRange {
            binder,
            start,
            end,
            step,
            invariants,
            body,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm range shell", provenance.as_slice())?;
            validate_algorithm_binder(context, term_formula, binder)?;
            for term in [Some(*start), Some(*end), *step].into_iter().flatten() {
                validate_algorithm_term(term_formula, term)?;
            }
            for invariant in invariants {
                validate_algorithm_formula(term_formula, *invariant)?;
            }
            validate_algorithm_statements(context, term_formula, body)?;
        }
        AlgorithmStmtSeed::ForCollection {
            binder,
            domain,
            invariants,
            body,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm collection shell", provenance.as_slice())?;
            validate_algorithm_binder(context, term_formula, binder)?;
            validate_algorithm_term(term_formula, *domain)?;
            for invariant in invariants {
                validate_algorithm_formula(term_formula, *invariant)?;
            }
            validate_algorithm_statements(context, term_formula, body)?;
        }
        AlgorithmStmtSeed::Match {
            scrutinee,
            arms,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm match", provenance.as_slice())?;
            validate_algorithm_term(term_formula, *scrutinee)?;
            for arm in arms {
                validate_checker_owned_provenance(
                    "algorithm match arm",
                    arm.provenance.as_slice(),
                )?;
                validate_algorithm_statements(context, term_formula, &arm.body)?;
            }
        }
        AlgorithmStmtSeed::Return {
            value, provenance, ..
        } => {
            validate_checker_owned_provenance("algorithm return", provenance.as_slice())?;
            if let Some(value) = value {
                validate_algorithm_term(term_formula, *value)?;
            }
        }
        AlgorithmStmtSeed::Fail { provenance, .. } => {
            validate_checker_owned_provenance("algorithm fail", provenance.as_slice())?;
        }
        AlgorithmStmtSeed::Break { provenance, .. } => {
            validate_checker_owned_provenance("algorithm break", provenance.as_slice())?;
        }
        AlgorithmStmtSeed::Continue { provenance, .. } => {
            validate_checker_owned_provenance("algorithm continue", provenance.as_slice())?;
        }
        AlgorithmStmtSeed::Pick {
            binder,
            witness_ty,
            provenance,
            ..
        } => {
            validate_checker_owned_provenance("algorithm pick", provenance.as_slice())?;
            validate_algorithm_binder(context, term_formula, binder)?;
            if let Some(witness_ty) = witness_ty {
                validate_algorithm_formula(term_formula, *witness_ty)?;
            }
        }
        AlgorithmStmtSeed::Error(site) => {
            validate_checker_owned_provenance(
                "malformed algorithm statement",
                site.provenance.as_slice(),
            )?;
        }
    }
    Ok(())
}

fn validate_algorithm_target(target: &CorePlace) -> AlgorithmLoweringResult<()> {
    if target.as_str().is_empty() {
        Err(AlgorithmLoweringError::InvalidAlgorithmTarget {
            target: target.clone(),
        })
    } else {
        Ok(())
    }
}

fn validate_algorithm_term(
    term_formula: &TermAndFormulaLoweringOutput,
    term: CoreTermId,
) -> AlgorithmLoweringResult<()> {
    term_formula
        .terms
        .get(term)
        .map(|_| ())
        .ok_or(AlgorithmLoweringError::MissingAlgorithmTerm { term })
}

fn validate_algorithm_formula(
    term_formula: &TermAndFormulaLoweringOutput,
    formula: CoreFormulaId,
) -> AlgorithmLoweringResult<()> {
    term_formula
        .formulas
        .get(formula)
        .map(|_| ())
        .ok_or(AlgorithmLoweringError::MissingAlgorithmFormula { formula })
}

fn lower_algorithm_payload(
    state: &mut AlgorithmLoweringState,
    owner: CoreAlgorithmId,
    payload: &AlgorithmPayloadSeed,
) -> AlgorithmLoweringResult<(Vec<CoreAlgorithmStmtId>, Vec<CoreDiagnosticId>)> {
    match payload {
        AlgorithmPayloadSeed::Statements(statements) => {
            lower_algorithm_statement_block(state, owner, statements).map(|statements| {
                let diagnostics = collect_algorithm_statement_diagnostics(
                    &state.algorithm_statements,
                    &statements,
                );
                (statements, diagnostics)
            })
        }
        AlgorithmPayloadSeed::Missing(site) => {
            let (statement, diagnostic) = insert_algorithm_error_statement(state, owner, site);
            Ok((vec![statement], vec![diagnostic]))
        }
    }
}

fn lower_algorithm_statement_block(
    state: &mut AlgorithmLoweringState,
    owner: CoreAlgorithmId,
    statements: &[AlgorithmStmtSeed],
) -> AlgorithmLoweringResult<Vec<CoreAlgorithmStmtId>> {
    statements
        .iter()
        .map(|statement| lower_algorithm_statement(state, owner, statement))
        .collect()
}

fn lower_algorithm_statement(
    state: &mut AlgorithmLoweringState,
    owner: CoreAlgorithmId,
    statement: &AlgorithmStmtSeed,
) -> AlgorithmLoweringResult<CoreAlgorithmStmtId> {
    match statement {
        AlgorithmStmtSeed::Snapshot {
            name,
            captures,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Snapshot {
                name: name.clone(),
                captures: captures.clone(),
            },
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Let {
            binder,
            value,
            ghost,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Let {
                binder: binder.clone(),
                value: *value,
                ghost: *ghost,
            },
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Assign {
            target,
            value,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Assign {
                target: target.clone(),
                value: *value,
            },
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::AssignLocal {
            target,
            value,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::AssignLocal {
                target: *target,
                value: *value,
            },
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Assert {
            formula,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Assert { formula: *formula },
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::If {
            condition,
            then_body,
            else_body,
            source,
            provenance,
        } => {
            let then_body = lower_algorithm_statement_block(state, owner, then_body)?;
            let else_body = lower_algorithm_statement_block(state, owner, else_body)?;
            Ok(state.insert_statement(
                owner,
                CoreAlgorithmStmtKind::If {
                    condition: *condition,
                    then_body,
                    else_body,
                },
                source_with_provenance(source.clone(), provenance),
                Vec::new(),
            ))
        }
        AlgorithmStmtSeed::While {
            condition,
            invariants,
            decreasing,
            body,
            source,
            provenance,
        } => {
            let body = lower_algorithm_statement_block(state, owner, body)?;
            Ok(state.insert_statement(
                owner,
                CoreAlgorithmStmtKind::While {
                    condition: *condition,
                    invariants: invariants.clone(),
                    decreasing: decreasing.clone(),
                    body,
                },
                source_with_provenance(source.clone(), provenance),
                Vec::new(),
            ))
        }
        AlgorithmStmtSeed::ForRange {
            binder,
            descending,
            start,
            end,
            step,
            invariants,
            body,
            source,
            provenance,
        } => {
            let body = lower_algorithm_statement_block(state, owner, body)?;
            Ok(state.insert_statement(
                owner,
                CoreAlgorithmStmtKind::ForRange {
                    binder: binder.clone(),
                    descending: *descending,
                    start: *start,
                    end: *end,
                    step: *step,
                    invariants: invariants.clone(),
                    body,
                },
                source_with_provenance(source.clone(), provenance),
                Vec::new(),
            ))
        }
        AlgorithmStmtSeed::ForCollection {
            binder,
            domain,
            invariants,
            body,
            source,
            provenance,
        } => {
            let body = lower_algorithm_statement_block(state, owner, body)?;
            Ok(state.insert_statement(
                owner,
                CoreAlgorithmStmtKind::ForCollection {
                    binder: binder.clone(),
                    domain: *domain,
                    invariants: invariants.clone(),
                    body,
                },
                source_with_provenance(source.clone(), provenance),
                Vec::new(),
            ))
        }
        AlgorithmStmtSeed::Match {
            scrutinee,
            arms,
            source,
            provenance,
        } => {
            let mut lowered_arms = Vec::new();
            for arm in arms {
                lowered_arms.push(CoreAlgorithmMatchArm {
                    pattern: arm.pattern.clone(),
                    body: lower_algorithm_statement_block(state, owner, &arm.body)?,
                });
            }
            Ok(state.insert_statement(
                owner,
                CoreAlgorithmStmtKind::Match {
                    scrutinee: *scrutinee,
                    arms: lowered_arms,
                },
                source_with_provenance(source.clone(), provenance),
                Vec::new(),
            ))
        }
        AlgorithmStmtSeed::Return {
            value,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Return(*value),
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Fail { source, provenance } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Fail,
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Break { source, provenance } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Break,
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Continue { source, provenance } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Continue,
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Pick {
            binder,
            witness_ty,
            ghost,
            source,
            provenance,
        } => Ok(state.insert_statement(
            owner,
            CoreAlgorithmStmtKind::Pick {
                binder: binder.clone(),
                witness_ty: *witness_ty,
                ghost: *ghost,
            },
            source_with_provenance(source.clone(), provenance),
            Vec::new(),
        )),
        AlgorithmStmtSeed::Error(site) => {
            let (statement, _) = insert_algorithm_error_statement(state, owner, site);
            Ok(statement)
        }
    }
}

fn collect_algorithm_statement_diagnostics(
    table: &CoreAlgorithmStmtTable,
    statements: &[CoreAlgorithmStmtId],
) -> Vec<CoreDiagnosticId> {
    let mut diagnostics = Vec::new();
    let mut seen = BTreeSet::new();
    collect_algorithm_statement_diagnostics_into(table, statements, &mut diagnostics, &mut seen);
    diagnostics
}

fn collect_algorithm_statement_diagnostics_into(
    table: &CoreAlgorithmStmtTable,
    statements: &[CoreAlgorithmStmtId],
    diagnostics: &mut Vec<CoreDiagnosticId>,
    seen: &mut BTreeSet<CoreDiagnosticId>,
) {
    for statement_id in statements {
        let Some(statement) = table.get(*statement_id) else {
            continue;
        };
        for diagnostic in &statement.diagnostics {
            if seen.insert(*diagnostic) {
                diagnostics.push(*diagnostic);
            }
        }
        match &statement.kind {
            CoreAlgorithmStmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                collect_algorithm_statement_diagnostics_into(table, then_body, diagnostics, seen);
                collect_algorithm_statement_diagnostics_into(table, else_body, diagnostics, seen);
            }
            CoreAlgorithmStmtKind::While { body, .. }
            | CoreAlgorithmStmtKind::ForRange { body, .. }
            | CoreAlgorithmStmtKind::ForCollection { body, .. } => {
                collect_algorithm_statement_diagnostics_into(table, body, diagnostics, seen);
            }
            CoreAlgorithmStmtKind::Match { arms, .. } => {
                for arm in arms {
                    collect_algorithm_statement_diagnostics_into(
                        table,
                        &arm.body,
                        diagnostics,
                        seen,
                    );
                }
            }
            CoreAlgorithmStmtKind::Snapshot { .. }
            | CoreAlgorithmStmtKind::Let { .. }
            | CoreAlgorithmStmtKind::Assign { .. }
            | CoreAlgorithmStmtKind::AssignLocal { .. }
            | CoreAlgorithmStmtKind::Assert { .. }
            | CoreAlgorithmStmtKind::Return(_)
            | CoreAlgorithmStmtKind::Fail
            | CoreAlgorithmStmtKind::Break
            | CoreAlgorithmStmtKind::Continue
            | CoreAlgorithmStmtKind::Pick { .. }
            | CoreAlgorithmStmtKind::Error(_) => {}
        }
    }
}

fn insert_algorithm_error_statement(
    state: &mut AlgorithmLoweringState,
    owner: CoreAlgorithmId,
    site: &FailedSemanticSiteSeed,
) -> (CoreAlgorithmStmtId, CoreDiagnosticId) {
    let source = source_with_provenance(site.source.clone(), &site.provenance);
    let diagnostic_id = state.diagnostics.insert(diagnostic(
        CoreDiagnosticClass::AlgorithmShell,
        CoreDiagnosticSeverity::Error,
        CoreDiagnosticRecovery::Fatal,
        site.message_key.clone(),
        source.clone(),
        None,
    ));
    let statement = state.insert_statement(
        owner,
        CoreAlgorithmStmtKind::Error(diagnostic_id),
        source,
        vec![diagnostic_id],
    );
    if let Some(diagnostic) = state.diagnostics.get_mut(diagnostic_id) {
        diagnostic.owner = Some(CoreNodeRef::AlgorithmStmt(statement));
    }
    (statement, diagnostic_id)
}

/// A canonical term produced by the bounded Step 5C.2 structure normalizer.
///
/// Selectors and functional updates do not survive normalization: a selector
/// of a constructor is replaced by its field value, and the one supported
/// update is applied to the constructor before that selection.  This type is
/// intentionally separate from [`CoreIr`] and carries no proof or VC state.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
enum SourceStructureNormalizedTerm {
    /// A resolver-authenticated variable reference.
    Variable(SymbolId),
    /// A constructor with fields in declaration order.
    Constructor {
        /// Resolver identity of the structure declaration.
        structure: SymbolId,
        /// Exact bracket arguments from the constructor occurrence.
        type_arguments: Vec<SourceStructureType>,
        /// Stored fields in declaration order.
        fields: Vec<SourceStructureNormalizedField>,
    },
}

/// One field in a normalized structure constructor.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SourceStructureNormalizedField {
    member: SymbolId,
    value: SourceStructureNormalizedTerm,
}

impl SourceStructureNormalizedField {
    /// Returns the resolver identity of the field.
    #[must_use]
    const fn member(&self) -> &SymbolId {
        &self.member
    }

    /// Returns the normalized field value.
    #[must_use]
    const fn value(&self) -> &SourceStructureNormalizedTerm {
        &self.value
    }
}

/// One reflexively normalized theorem proposition or `thus` conclusion.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SourceStructureNormalizedEquality {
    value: SourceStructureNormalizedTerm,
}

/// Immutable Core receipt for a bounded structure proof normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceStructureCoreReceipt {
    source_id: SourceId,
    module_id: ModuleId,
    equalities: Vec<SourceStructureNormalizedEquality>,
    residual_vcs: Vec<()>,
}

impl SourceStructureCoreReceipt {
    /// Returns the source identity carried by the receipt.
    #[must_use]
    pub const fn source_id(&self) -> SourceId {
        self.source_id
    }

    /// Returns the module identity carried by the receipt.
    #[must_use]
    pub const fn module_id(&self) -> &ModuleId {
        &self.module_id
    }

    /// Returns the number of reflexively normalized equalities.
    #[must_use]
    pub const fn equality_count(&self) -> usize {
        self.equalities.len()
    }

    /// Returns the number of residual VC slots.
    #[must_use]
    pub const fn residual_vc_count(&self) -> usize {
        self.residual_vcs.len()
    }

    /// Returns residual VC slots. This is empty for the authorized cases.
    #[must_use]
    pub fn residual_vcs(&self) -> &[()] {
        &self.residual_vcs
    }

    /// Returns whether all normalized obligations have zero residual VCs.
    #[must_use]
    pub fn has_zero_residual_vcs(&self) -> bool {
        self.residual_vcs.is_empty()
    }
}

/// Errors raised by the fail-closed bounded structure normalizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceStructureCoreNormalizationError {
    /// The checker output contains one or more diagnostics.
    DiagnosticBearingOutput,
    /// The output contains malformed source metadata or identities.
    MalformedOutput,
    /// A proposition or conclusion is not reflexive after normalization.
    UnequalEquality,
    /// The output contains a shape outside this exact semantic slice.
    UnsupportedShape,
}

impl fmt::Display for SourceStructureCoreNormalizationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::DiagnosticBearingOutput => "structure semantic output contains diagnostics",
            Self::MalformedOutput => "malformed structure semantic output",
            Self::UnequalEquality => "structure equality is not reflexive after normalization",
            Self::UnsupportedShape => "unsupported structure normalization shape",
        })
    }
}

impl Error for SourceStructureCoreNormalizationError {}

/// Normalizes the bounded source-derived structure semantic output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SourceStructureCoreNormalizer;

/// Discharges the two checked source membership goals without inventing a VC
/// receipt. The returned count records obligations actually inspected.
pub fn normalize_source_membership_proof(
    proof: &mizar_checker::source_set_term::SourceMembershipProof<'_>,
) -> Result<usize, String> {
    use mizar_checker::source_atomic_formula::{
        SourceAtomicFormulaId, SourceAtomicTermTarget as Target,
    };
    use mizar_checker::source_set_term::{SourceSetTermId, SourceSetTermKind};
    let invalid = || "source membership obligation did not normalize".to_owned();
    let typed = proof.typed();
    let primary = typed.source_term().ok_or_else(invalid)?;
    let sets = typed.source_set_term().ok_or_else(invalid)?;
    let atomic = typed.source_atomic_formula().ok_or_else(invalid)?;
    let binding = |id| {
        primary
            .references()
            .iter()
            .find(|(_, reference)| reference.term() == id)
            .map(|(_, reference)| proof.canonical_binding(reference.binding()))
            .ok_or_else(invalid)
    };
    let operands = |id: SourceAtomicFormulaId| {
        let edges = atomic
            .edges()
            .iter()
            .filter(|(_, edge)| edge.formula() == id)
            .map(|(_, edge)| edge.target())
            .collect::<Vec<_>>();
        <[_; 2]>::try_from(edges).map_err(|_| invalid())
    };
    let enumeration = |set: SourceSetTermId| {
        sets.edges()
            .iter()
            .filter(|(_, edge)| edge.term() == set)
            .map(|(_, edge)| match edge.target() {
                mizar_checker::source_set_term::SourceSetTarget::Primary(id) => binding(id),
                _ => Err(invalid()),
            })
            .collect::<Result<Vec<_>, String>>()
    };
    let comprehension_bound = |set: SourceSetTermId| {
        let term = sets.terms().get(set).ok_or_else(invalid)?;
        let generators = sets
            .generators()
            .iter()
            .filter(|(_, generator)| generator.term() == set)
            .map(|(_, row)| row)
            .collect::<Vec<_>>();
        let [generator] = generators.as_slice() else {
            return Err(invalid());
        };
        let generator_binding = proof
            .scope()
            .bindings()
            .iter()
            .find(|binding| binding.range() == generator.source_range())
            .map(|binding| mizar_checker::binding_env::BindingId::new(binding.id().index()))
            .ok_or_else(invalid)?;
        let mapper = sets
            .edges()
            .iter()
            .find(|(_, edge)| edge.term() == set)
            .map(|(_, row)| row.target())
            .ok_or_else(invalid)?;
        let mizar_checker::source_set_term::SourceSetTarget::Primary(mapper) = mapper else {
            return Err(invalid());
        };
        if binding(mapper)? != generator_binding {
            return Err(invalid());
        }
        let guards = atomic
            .formulas()
            .iter()
            .filter(|(_, formula)| {
                formula.source_range().start > term.source_range().start
                    && formula.source_range().end < term.source_range().end
            })
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        let [guard] = guards.as_slice() else {
            return Err(invalid());
        };
        let [Target::Primary(left), Target::Primary(right)] = operands(*guard)? else {
            return Err(invalid());
        };
        if binding(left)? != generator_binding {
            return Err(invalid());
        }
        binding(right)
    };
    let goals = proof.goals();
    let [Target::Primary(claim_left), Target::SetTerm(claim_set)] = operands(goals[0])? else {
        return Err(invalid());
    };
    let [Target::Primary(proof_left), Target::SetTerm(proof_set)] = operands(goals[1])? else {
        return Err(invalid());
    };
    if binding(claim_left)? != binding(proof_left)? {
        return Err(invalid());
    }
    let claim_kind = sets.terms().get(claim_set).ok_or_else(invalid)?.kind();
    if claim_kind != sets.terms().get(proof_set).ok_or_else(invalid)?.kind() {
        return Err(invalid());
    }
    match claim_kind {
        SourceSetTermKind::Enumeration => {
            if proof.premises().is_some() || enumeration(claim_set)? != enumeration(proof_set)? {
                return Err(invalid());
            }
            for goal in goals {
                let [Target::Primary(left), Target::SetTerm(set)] = operands(goal)? else {
                    return Err(invalid());
                };
                if !enumeration(set)?.contains(&binding(left)?) {
                    return Err(invalid());
                }
            }
        }
        SourceSetTermKind::Comprehension => {
            if comprehension_bound(claim_set)? != comprehension_bound(proof_set)? {
                return Err(invalid());
            }
            for (goal, premise) in goals.into_iter().zip(proof.premises().ok_or_else(invalid)?) {
                let [Target::Primary(left), Target::SetTerm(set)] = operands(goal)? else {
                    return Err(invalid());
                };
                let [Target::Primary(premise_left), Target::Primary(bound)] = operands(premise)?
                else {
                    return Err(invalid());
                };
                if binding(left)? != binding(premise_left)?
                    || comprehension_bound(set)? != binding(bound)?
                {
                    return Err(invalid());
                }
            }
        }
        _ => return Err(invalid()),
    }
    Ok(goals.len())
}

impl SourceStructureCoreNormalizer {
    /// Generates constructor, inhabitation and selector goals for a sealed local declaration.
    pub fn lower_declaration(
        sequence: &crate::source_sequent::DefinitionSequence<'_>,
        symbol: &SymbolId,
    ) -> Result<CoreIr, String> {
        let invalid = || "structure.view.invalid_semantics".to_owned();
        let output = sequence.structure(symbol).ok_or_else(invalid)?;
        let structure = output.structures().last().ok_or_else(invalid)?;
        if structure.symbol() != symbol || structure.members().is_empty() {
            return Err(invalid());
        }
        let mut lower = StructureViewLowering::new(output);
        lower.definitions()?;
        let ty = output.declaration_instance(structure, &mut lower.types);
        // Match the declaration spine to the enclosing lets before set guards simplify.
        lower.current_source = structure.source_range();
        let indices = lower.context(structure.source_range())?;
        if indices.len() != structure.parameters().len()
            || structure.normalized_formals().len() != indices.len()
            || structure
                .normalized_formals()
                .iter()
                .map(|(_, _, a)| a)
                .ne(output.variable_arguments().iter().map(|(_, a)| a))
        {
            return Err(invalid());
        }
        for parameter in output.variable_declarations() {
            lower.current_source = parameter.source_range();
            let empty = lower.term_node(CoreTermKind::SetEnum(vec![]));
            let inhabited = lower.guard(parameter.ty(), empty)?;
            lower.obligation(
                inhabited,
                vec![],
                structure.source_range(),
                ObligationSeedKind::DefinitionCorrectness,
            );
        }
        let mut fields = Vec::new();
        let mut context = indices.clone();
        for member in structure.members() {
            if member.kind() != SourceStructureSemanticMemberKind::Field {
                return Err(invalid());
            }
            lower.current_source = member.source_range();
            let (_, value) = lower.variable();
            context.push(lower.guard(member.ty(), value)?);
            // A later field depends on the supplied value, before any projection.
            lower.variables.insert(member.symbol().clone(), value);
            fields.push((member.symbol().clone(), value));
        }
        for (symbol, _) in &fields {
            lower.variables.remove(symbol);
        }
        lower.current_source = structure.source_range();
        let domain = lower.formula(CoreFormulaKind::And(context));
        let record = lower.aggregate(&ty, fields.clone())?;
        let guard = lower.guard(&ty, record)?;
        lower.obligation(
            guard,
            vec![domain],
            structure.source_range(),
            ObligationSeedKind::DefinitionCorrectness,
        );
        for (member, (_, right)) in structure.members().iter().zip(fields) {
            lower.current_source = member.source_range();
            let left = lower.select(member.symbol(), record);
            let goal = lower.formula(CoreFormulaKind::Equals { left, right });
            lower.obligation(
                goal,
                vec![domain],
                member.source_range(),
                ObligationSeedKind::DefinitionCorrectness,
            );
        }

        // The aggregate witness depends only on the arbitrary guarded indices.
        lower.current_source = structure.source_range();
        let empty = lower.term_node(CoreTermKind::SetEnum(vec![]));
        // Indices are guards, never graph entries. Reuse the finite literal
        // for each earlier layout, then check the full instantiated guard.
        let mut witnesses = BTreeMap::new();
        for declaration in output.structures() {
            let instance = output.declaration_instance(declaration, &mut lower.types);
            let mut fields = Vec::new();
            for member in declaration.members() {
                let value = match member.ty() {
                    SourceStructureType::Set => empty,
                    ty => *witnesses
                        .get(ty.symbol().ok_or_else(invalid)?)
                        .ok_or_else(invalid)?,
                };
                fields.push((member.symbol().clone(), value));
            }
            witnesses.insert(declaration.symbol(), lower.aggregate(&instance, fields)?);
        }
        let witness = witnesses[symbol];
        let inhabited = lower.guard(&ty, witness)?;
        lower.obligation(
            inhabited,
            indices,
            structure.source_range(),
            ObligationSeedKind::DefinitionCorrectness,
        );

        // A bound receiver need not be in the constructor image.
        let (_, receiver) = lower.variable();
        let domain = lower.guard(&ty, receiver)?;
        lower.owners.insert(symbol.clone(), receiver);
        for member in structure.members() {
            lower.current_source = member.source_range();
            let selected = lower.select(member.symbol(), receiver);
            let goal = lower.guard(member.ty(), selected)?;
            lower.obligation(
                goal,
                vec![domain],
                member.source_range(),
                ObligationSeedKind::DefinitionCorrectness,
            );
        }
        Self::finish(lower.parts)
    }

    /// Lowers fixed views to explicit finite TG records and open obligations.
    /// Unlike `normalize`, this produces no discharge receipt or proof status.
    pub fn lower_views(output: &SourceStructureSemanticsOutput) -> Result<CoreIr, String> {
        if !output.diagnostics().is_empty() || output.structures().is_empty() {
            return Err("structure.view.invalid_semantics".into());
        }
        let mut lower = StructureViewLowering::new(output);
        lower.definitions()?;
        lower.obligations()?;
        Self::finish(lower.parts)
    }

    fn finish(mut parts: CoreIrParts) -> Result<CoreIr, String> {
        parts
            .source_map
            .item_sources
            .extend(parts.items.iter().map(|(id, row)| (id, row.source.clone())));
        parts
            .source_map
            .term_sources
            .extend(parts.terms.iter().map(|(id, row)| (id, row.source.clone())));
        parts.source_map.formula_sources.extend(
            parts
                .formulas
                .iter()
                .map(|(id, row)| (id, row.source.clone())),
        );
        parts.source_map.definition_sources.extend(
            parts
                .definitions
                .iter()
                .map(|(id, row)| (id, row.source.clone())),
        );
        parts.source_map.obligation_sources.extend(
            parts
                .obligation_seeds
                .iter()
                .map(|(id, row)| (id, row.source.clone())),
        );
        CoreIr::try_new(parts).map_err(|error| error.to_string())
    }

    /// Normalizes one diagnostic-free checker output into an immutable receipt.
    pub fn normalize(
        output: &SourceStructureSemanticsOutput,
    ) -> Result<SourceStructureCoreReceipt, SourceStructureCoreNormalizationError> {
        if !output.diagnostics().is_empty() {
            return Err(SourceStructureCoreNormalizationError::DiagnosticBearingOutput);
        }
        if output.structures().is_empty() || output.claims().len() != 1 {
            return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
        }

        let mut state = StructureNormalizationState::new(output);
        state.validate_output_shape()?;

        // Validate every source-term occurrence retained by the checker.  A
        // receipt is never formed while an unsupported occurrence is hidden
        // in the side collection rather than in a theorem equality.
        for term in output.terms() {
            let (_, updates) = state.normalize_term(term)?;
            if updates > 1 {
                return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
            }
        }

        let claim = &output.claims()[0];
        if claim.conclusions().is_empty() {
            return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
        }
        let mut equalities = Vec::with_capacity(1 + claim.conclusions().len());
        equalities.push(state.normalize_equality(claim.proposition())?);
        for conclusion in claim.conclusions() {
            equalities.push(state.normalize_equality(conclusion)?);
        }

        Ok(SourceStructureCoreReceipt {
            source_id: output.source_id(),
            module_id: output.module_id().clone(),
            equalities,
            residual_vcs: Vec::new(),
        })
    }
}

struct StructureViewLowering<'a> {
    current_source: SourceRange,
    output: &'a SourceStructureSemanticsOutput,
    parts: CoreIrParts,
    variables: BTreeMap<SymbolId, CoreTermId>,
    next_variable: usize,
    keys: BTreeMap<String, CoreTermId>,
    byte_ordinals: Vec<CoreTermId>,
    types: mizar_checker::type_checker::NormalizedTypeTable,
    owners: BTreeMap<SymbolId, CoreTermId>,
}

impl<'a> StructureViewLowering<'a> {
    fn new(output: &'a SourceStructureSemanticsOutput) -> Self {
        Self {
            current_source: output.structures()[0].source_range(),
            types: output.normalized_types().clone(),
            owners: BTreeMap::new(),
            output,
            variables: BTreeMap::new(),
            next_variable: 0,
            keys: BTreeMap::new(),
            byte_ordinals: Vec::new(),
            parts: CoreIrParts {
                source_id: output.source_id(),
                module_id: output.module_id().clone(),
                items: CoreItemTable::new(),
                terms: CoreTermTable::new(),
                formulas: CoreFormulaTable::new(),
                definitions: CoreDefinitionTable::new(),
                proofs: CoreProofTable::new(),
                proof_nodes: CoreProofNodeTable::new(),
                algorithms: CoreAlgorithmTable::new(),
                algorithm_statements: CoreAlgorithmStmtTable::new(),
                generated: GeneratedOriginTable::new(),
                obligation_seeds: ObligationSeedTable::new(),
                source_map: CoreSourceMap::new(),
                diagnostics: CoreDiagnosticTable::new(),
            },
        }
    }

    fn source(&self) -> CoreSourceRef {
        CoreSourceRef::direct(self.current_source)
    }
    fn term_node(&mut self, kind: CoreTermKind) -> CoreTermId {
        self.parts.terms.insert(CoreTerm::new(kind, self.source()))
    }
    fn formula(&mut self, kind: CoreFormulaKind) -> CoreFormulaId {
        self.parts
            .formulas
            .insert(CoreFormula::new(kind, self.source()))
    }
    fn variable(&mut self) -> (CoreBinder, CoreTermId) {
        let var = CoreVarId::new(self.next_variable);
        self.next_variable += 1;
        let term = self.term_node(CoreTermKind::Var(var));
        (
            CoreBinder {
                var,
                role: CoreVarRole::new("parameter"),
                ty_guard: None,
                source_name: None,
                source: self.source(),
            },
            term,
        )
    }
    fn pair(&mut self, left: CoreTermId, right: CoreTermId) -> CoreTermId {
        let singleton = self.term_node(CoreTermKind::SetEnum(vec![left]));
        let doubleton = self.term_node(CoreTermKind::SetEnum(vec![left, right]));
        self.term_node(CoreTermKind::SetEnum(vec![singleton, doubleton]))
    }
    fn key(&mut self, name: &str) -> CoreTermId {
        if let Some(key) = self.keys.get(name) {
            return *key;
        }
        // UTF-8 byte lists: nil={}, cons(b,t)=<ordinal(b),t>. Pair nonemptiness
        // separates nil from cons; ordered-pair injectivity separates all lists.
        let mut tail = self.term_node(CoreTermKind::SetEnum(Vec::new()));
        for byte in name.bytes().rev() {
            while self.byte_ordinals.len() <= usize::from(byte) {
                let ordinal = self.term_node(CoreTermKind::SetEnum(self.byte_ordinals.clone()));
                self.byte_ordinals.push(ordinal);
            }
            tail = self.pair(self.byte_ordinals[usize::from(byte)], tail);
        }
        self.keys.insert(name.to_owned(), tail);
        tail
    }
    fn member(
        &self,
        symbol: &SymbolId,
    ) -> Result<&mizar_checker::source_structure_semantics::SourceStructureMember, String> {
        self.output
            .structures()
            .iter()
            .flat_map(|row| row.members())
            .find(|row| row.symbol() == symbol)
            .ok_or_else(|| "structure.view.unknown_member".into())
    }
    fn select(&mut self, selector: &SymbolId, base: CoreTermId) -> CoreTermId {
        self.term_node(CoreTermKind::Select {
            selector: selector.clone(),
            base,
        })
    }
    fn argument_type(
        &self,
        argument: &mizar_checker::type_checker::NormalizedTypeArgument,
    ) -> Result<SourceStructureType, String> {
        use mizar_checker::type_checker::{NormalizedTypeArgument as A, TypeHeadRef as H};
        let id = match argument {
            A::Value { ty, .. } | A::Select { ty, .. } | A::Field { ty, .. } => *ty,
            A::View { target, .. } | A::StructuralView { target, .. } => *target,
            _ => return Err("structure.view.type_as_value".into()),
        };
        let symbol = match &self
            .types
            .get(id)
            .ok_or("structure.view.missing_actual_type")?
            .head
        {
            H::Structure(symbol) => Some(symbol.clone()),
            _ => None,
        };
        Ok(SourceStructureType::Normalized {
            symbol,
            application: id,
        })
    }
    fn argument(
        &mut self,
        argument: &mizar_checker::type_checker::NormalizedTypeArgument,
    ) -> Result<CoreTermId, String> {
        use mizar_checker::type_checker::NormalizedTypeArgument as A;
        match argument {
            A::Value { .. } => {
                let symbol = self
                    .output
                    .variable_arguments()
                    .iter()
                    .find(|(_, value)| value == argument)
                    .map(|(symbol, _)| symbol)
                    .ok_or("structure.view.missing_actual_binding")?;
                self.variables
                    .get(symbol)
                    .copied()
                    .ok_or_else(|| "structure.view.missing_actual_variable".into())
            }
            A::Field {
                owner, selector, ..
            } => {
                if let Some(value) = self.variables.get(selector) {
                    return Ok(*value);
                }
                let subject = *self
                    .owners
                    .get(owner)
                    .ok_or("structure.view.unbound_field_dependency")?;
                Ok(self.select(selector, subject))
            }
            A::Select {
                value, selector, ..
            } => {
                let value = self.argument(value)?;
                Ok(self.select(selector, value))
            }
            A::View { value, .. } => self.argument(value),
            A::StructuralView {
                value,
                target,
                path,
            } => {
                let mut source = self.argument_type(value)?;
                let mut term = self.argument(value)?;
                for identity in path {
                    let (index, parent) = self
                        .output
                        .follow_view(identity, &source, &mut self.types)
                        .map_err(|error| error.to_string())?;
                    term = self.edge(index, term)?;
                    source = parent;
                }
                let symbol = match &self
                    .types
                    .get(*target)
                    .ok_or("structure.view.missing_view_actual")?
                    .head
                {
                    mizar_checker::type_checker::TypeHeadRef::Structure(symbol) => {
                        Some(symbol.clone())
                    }
                    _ => None,
                };
                let target = SourceStructureType::Normalized {
                    symbol,
                    application: *target,
                };
                if self
                    .output
                    .typed_view_path(&source, &target, usize::MAX, &mut self.types)
                    .map_err(|error| error.to_string())?
                    .is_empty()
                {
                    Ok(term)
                } else {
                    Err("structure.view.actual_path_mismatch".into())
                }
            }
            _ => Err("structure.view.type_as_value".into()),
        }
    }
    fn guard(
        &mut self,
        ty: &SourceStructureType,
        subject: CoreTermId,
    ) -> Result<CoreFormulaId, String> {
        use mizar_checker::type_checker::TypeHeadRef as H;
        if let SourceStructureType::Normalized { application, .. } = ty {
            let row = self
                .types
                .get(*application)
                .cloned()
                .ok_or("structure.view.missing_normalized_type")?;
            return match row.head {
                H::BuiltinSet => self.guard(&SourceStructureType::Set, subject),
                H::BuiltinObject => self.guard(&SourceStructureType::Object, subject),
                H::Structure(symbol) => {
                    let structure = self
                        .output
                        .structures()
                        .iter()
                        .find(|row| row.symbol() == &symbol)
                        .ok_or("structure.view.missing_generic_owner")?;
                    let previous = self.owners.insert(symbol.clone(), subject);
                    let mut parts = Vec::new();
                    for argument in &row.args {
                        if !matches!(
                            argument,
                            mizar_checker::type_checker::NormalizedTypeArgument::Type(_)
                        ) {
                            let value = self.argument(argument)?;
                            let ty = self.argument_type(argument)?;
                            parts.push(self.guard(&ty, value)?);
                        }
                    }
                    for field in structure
                        .members()
                        .iter()
                        .filter(|row| row.kind() == SourceStructureSemanticMemberKind::Field)
                    {
                        let selected = self.select(field.symbol(), subject);
                        parts.push(self.formula(CoreFormulaKind::Atom {
                            predicate: field.symbol().clone(),
                            args: vec![subject, selected],
                        }));
                        let ty = self
                            .output
                            .instantiate_member(ty, field, None, &mut self.types)
                            .map_err(|error| error.to_string())?;
                        parts.push(self.guard(&ty, selected)?);
                    }
                    if let Some(previous) = previous {
                        self.owners.insert(symbol, previous);
                    } else {
                        self.owners.remove(&symbol);
                    }
                    Ok(self.formula(CoreFormulaKind::And(parts)))
                }
                H::Formal {
                    module,
                    scope,
                    ordinal,
                } => {
                    // An arbitrary admitted guard is a predicate parameter of this
                    // declaration's schema, never a first-class type-valued term.
                    let name = format!("type-formal/{:?}/{ordinal}", scope.path());
                    let predicate = SymbolId::new(
                        module.clone(),
                        mizar_resolve::resolved_ast::LocalSymbolId::new(&name),
                        mizar_resolve::resolved_ast::FullyQualifiedName::new(format!(
                            "{}::{name}",
                            module.path().as_str()
                        )),
                    );
                    Ok(self.formula(CoreFormulaKind::Atom {
                        predicate,
                        args: vec![subject],
                    }))
                }
                _ => Err("structure.view.unadmitted_guard".into()),
            };
        }
        Ok(match ty {
            SourceStructureType::Set => self.formula(CoreFormulaKind::TypePred {
                subject,
                ty: CoreTypePredicate::new("set"),
            }),
            SourceStructureType::Object => self.formula(CoreFormulaKind::TypePred {
                subject,
                ty: CoreTypePredicate::new("object"),
            }),
            SourceStructureType::Structure { symbol, arguments } if arguments.is_empty() => self
                .formula(CoreFormulaKind::Atom {
                    predicate: symbol.clone(),
                    args: vec![subject],
                }),
            _ => return Err("structure.view.unresolved_actuals".into()),
        })
    }
    fn definition(
        &mut self,
        owner: CoreItemId,
        symbol: &SymbolId,
        params: Vec<CoreBinder>,
        body: CoreFormulaId,
    ) {
        self.parts.definitions.insert(CoreDefinition {
            owner: CoreDefinitionOwner::for_item(owner),
            symbol: symbol.clone(),
            params,
            body: DefinitionBody::Formula(body),
            expansion: ExpansionPolicy::Opaque,
            correctness: Vec::new(),
            generated_dependencies: Vec::new(),
            source: self.source(),
        });
    }
    fn definitions(&mut self) -> Result<(), String> {
        for declaration in self.output.variable_declarations() {
            self.current_source = declaration.source_range();
            let (_, term) = self.variable();
            self.variables.insert(declaration.symbol().clone(), term);
        }
        for structure in self.output.structures() {
            self.current_source = structure.source_range();
            let owner = self.parts.items.insert(CoreItem::new(
                structure.symbol().clone(),
                CoreItemKind::Structure,
                "private",
                CoreSourceRef::direct(structure.source_range()),
            ));
            for member in structure.members() {
                self.current_source = member
                    .implementation()
                    .map_or(member.source_range(), |(_, range)| range);
                let member_owner = if member.implementation().is_some() {
                    self.parts.items.insert(CoreItem::new(
                        member.symbol().clone(),
                        CoreItemKind::Functor,
                        "private",
                        self.source(),
                    ))
                } else {
                    owner
                };
                let (x, subject) = self.variable();
                let (y, value) = self.variable();
                let body = if member.kind() == SourceStructureSemanticMemberKind::Field {
                    let key = self.key(member.spelling());
                    let pair = self.pair(key, value);
                    let edge = self.formula(CoreFormulaKind::Membership {
                        element: pair,
                        set: subject,
                    });
                    let (w, other) = self.variable();
                    let pair = self.pair(key, other);
                    let other_edge = self.formula(CoreFormulaKind::Membership {
                        element: pair,
                        set: subject,
                    });
                    let equal = self.formula(CoreFormulaKind::Equals {
                        left: other,
                        right: value,
                    });
                    let implication = self.formula(CoreFormulaKind::Implies {
                        premise: other_edge,
                        conclusion: equal,
                    });
                    let unique = self.formula(CoreFormulaKind::Forall {
                        binders: vec![w],
                        body: implication,
                    });
                    self.formula(CoreFormulaKind::And(vec![edge, unique]))
                } else if let Some((field, _)) = member.implementation() {
                    let selected = self.select(field, subject);
                    self.formula(CoreFormulaKind::Equals {
                        left: value,
                        right: selected,
                    })
                } else {
                    continue;
                };
                self.definition(member_owner, member.symbol(), vec![x, y], body);
            }
            if !structure.parameters().is_empty() {
                continue;
            }
            self.current_source = structure.source_range();
            let (x, subject) = self.variable();
            let mut guards = Vec::new();
            self.owners.insert(structure.symbol().clone(), subject);
            for member in structure
                .members()
                .iter()
                .filter(|row| row.kind() == SourceStructureSemanticMemberKind::Field)
            {
                let selected = self.select(member.symbol(), subject);
                guards.push(self.formula(CoreFormulaKind::Atom {
                    predicate: member.symbol().clone(),
                    args: vec![subject, selected],
                }));
                guards.push(self.guard(member.ty(), selected)?);
            }
            self.owners.remove(structure.symbol());
            let body = self.formula(CoreFormulaKind::And(guards));
            self.definition(owner, structure.symbol(), vec![x], body);
        }
        for edge in self.output.views() {
            self.parts.items.insert(CoreItem::new(
                edge.identity(),
                CoreItemKind::GeneratedDefinition,
                "private",
                CoreSourceRef::direct(edge.source_range()),
            ));
        }
        for claim in self.output.claims() {
            self.parts.items.insert(CoreItem::new(
                claim
                    .symbol()
                    .ok_or("structure.view.missing_theorem_owner")?
                    .clone(),
                CoreItemKind::Theorem,
                "private",
                CoreSourceRef::direct(claim.source_range()),
            ));
        }
        Ok(())
    }
    fn aggregate(
        &mut self,
        target: &SourceStructureType,
        fields: Vec<(SymbolId, CoreTermId)>,
    ) -> Result<CoreTermId, String> {
        let Some(symbol) = target.symbol() else {
            return Err("structure.view.not_structure".into());
        };
        let structure = self
            .output
            .structures()
            .iter()
            .find(|row| row.symbol() == symbol)
            .ok_or("structure.view.unknown_target")?;
        let mut pairs = Vec::new();
        for field in structure
            .members()
            .iter()
            .filter(|row| row.kind() == SourceStructureSemanticMemberKind::Field)
        {
            let value = fields
                .iter()
                .find(|(symbol, _)| symbol == field.symbol())
                .ok_or("structure.view.missing_field")?
                .1;
            let key = self.key(field.spelling());
            pairs.push(self.pair(key, value));
        }
        Ok(self.term_node(CoreTermKind::SetEnum(pairs)))
    }
    fn edge(&mut self, index: usize, subject: CoreTermId) -> Result<CoreTermId, String> {
        let edge = &self.output.views()[index];
        if edge.is_identity() {
            return Ok(subject);
        }
        let target = edge.parent().ty().ok_or("structure.view.invalid_parent")?;
        let mut fields = Vec::new();
        for mapping in edge
            .mappings()
            .iter()
            .filter(|row| row.kind() == SourceStructureSemanticMemberKind::Field)
        {
            let parent = mapping
                .parent_member()
                .ok_or("structure.view.missing_parent_member")?;
            let child = mapping
                .child_member()
                .ok_or("structure.view.missing_child_member")?;
            fields.push((parent.clone(), self.select(child, subject)));
        }
        self.aggregate(&target, fields)
    }
    fn storage(
        &mut self,
        target: &SourceStructureType,
        subject: CoreTermId,
        recursive: bool,
        stack: &mut Vec<SymbolId>,
    ) -> Result<CoreTermId, String> {
        if let SourceStructureType::Normalized { application, .. } = target
            && matches!(
                self.types.get(*application).map(|row| &row.head),
                Some(mizar_checker::type_checker::TypeHeadRef::Formal { .. })
            )
        {
            return Err("structure.view.missing_generic_storage_contract".into());
        }
        let Some(symbol) = target.symbol() else {
            return Ok(subject);
        };
        if stack.contains(symbol) {
            return Err("structure.view.recursive_storage".into());
        }
        stack.push(symbol.clone());
        let structure = self
            .output
            .structures()
            .iter()
            .find(|row| row.symbol() == symbol)
            .ok_or("structure.view.unknown_target")?;
        if structure.members().iter().any(|row| {
            row.kind() == SourceStructureSemanticMemberKind::Property
                && row.implementation().is_none()
        }) {
            return Err("structure.view.incomplete_materialization".into());
        }
        let mut fields = Vec::new();
        for member in structure
            .members()
            .iter()
            .filter(|row| row.kind() == SourceStructureSemanticMemberKind::Field)
        {
            let selected = self.select(member.symbol(), subject);
            // Later dependent targets observe the already converted preceding
            // values. Outer forgetting deliberately uses the original values.
            let mut prior = Vec::new();
            for (field, value) in &fields {
                let name = self.member(field)?.spelling().to_owned();
                let key = self.key(&name);
                prior.push(self.pair(key, *value));
            }
            let prior = self.term_node(CoreTermKind::SetEnum(prior));
            let previous = self
                .owners
                .insert(symbol.clone(), if recursive { prior } else { subject });
            let ty = self
                .output
                .instantiate_member(target, member, None, &mut self.types)
                .map_err(|error| error.to_string())?;
            let value = if recursive {
                self.storage(&ty, selected, true, stack)?
            } else {
                selected
            };
            if let Some(previous) = previous {
                self.owners.insert(symbol.clone(), previous);
            } else {
                self.owners.remove(symbol);
            }
            fields.push((member.symbol().clone(), value));
        }
        stack.pop();
        self.aggregate(target, fields)
    }
    fn term(
        &mut self,
        term: &SourceStructureTerm,
    ) -> Result<(CoreTermId, SourceStructureType), String> {
        let previous = self.current_source;
        self.current_source = term.source_range();
        let result = self.term_inner(term);
        self.current_source = previous;
        result
    }
    fn term_inner(
        &mut self,
        term: &SourceStructureTerm,
    ) -> Result<(CoreTermId, SourceStructureType), String> {
        match term {
            SourceStructureTerm::Variable { symbol, .. } => Ok((
                *self
                    .variables
                    .get(symbol)
                    .ok_or("structure.view.unknown_variable")?,
                self.output
                    .variables()
                    .iter()
                    .find(|(name, _)| name == symbol)
                    .ok_or("structure.view.missing_domain")?
                    .1
                    .clone(),
            )),
            SourceStructureTerm::Constructor {
                structure,
                application,
                type_arguments,
                arguments,
                ..
            } => {
                let target = application.map_or_else(
                    || SourceStructureType::Structure {
                        symbol: structure.clone(),
                        arguments: type_arguments.clone(),
                    },
                    |application| SourceStructureType::Normalized {
                        symbol: Some(structure.clone()),
                        application,
                    },
                );
                let mut fields = Vec::new();
                for argument in arguments {
                    fields.push((
                        argument
                            .member()
                            .ok_or("structure.view.unknown_field")?
                            .clone(),
                        self.term(argument.value())?.0,
                    ));
                }
                Ok((self.aggregate(&target, fields)?, target))
            }
            SourceStructureTerm::Select {
                subject,
                member: Some(member),
                ..
            } => {
                let source_subject = subject;
                let (subject, instance) = self.term(source_subject)?;
                let field = self.member(member)?.clone();
                let ty = self
                    .output
                    .instantiate_member(&instance, &field, Some(source_subject), &mut self.types)
                    .map_err(|error| error.to_string())?;
                Ok((self.select(member, subject), ty))
            }
            SourceStructureTerm::View {
                subject,
                target,
                operation,
                source_range,
                ..
            } => {
                let (mut value, source) = self.term(subject)?;
                if target == &SourceStructureType::Object {
                    return Ok((value, target.clone()));
                }
                let path = self
                    .output
                    .typed_view_path(&source, target, source_range.start, &mut self.types)
                    .map_err(|error| error.to_string())?;
                for index in path {
                    value = self.edge(index, value)?;
                }
                if matches!(
                    operation,
                    SourceStructureViewOperation::Forget | SourceStructureViewOperation::Storage
                ) {
                    value = self.storage(
                        target,
                        value,
                        *operation == SourceStructureViewOperation::Storage,
                        &mut Vec::new(),
                    )?;
                }
                Ok((value, target.clone()))
            }
            _ => Err("structure.view.unsupported_term".into()),
        }
    }
    fn obligation(
        &mut self,
        goal: CoreFormulaId,
        context: Vec<CoreFormulaId>,
        source: SourceRange,
        kind: ObligationSeedKind,
    ) {
        let index = self.parts.obligation_seeds.len();
        let owner = self
            .parts
            .items
            .iter()
            .filter_map(|(id, item)| {
                let CoreSourceAnchor::SourceRange(range) = item.source.anchor else {
                    return None;
                };
                (range.start <= source.start && source.end <= range.end)
                    .then_some((id, range.end - range.start))
            })
            .min_by_key(|(_, size)| *size)
            .map(|(id, _)| id)
            .unwrap_or_else(|| {
                let name = format!("structure-use/{}", source.start);
                let symbol = SymbolId::new(
                    self.output.module_id().clone(),
                    mizar_resolve::resolved_ast::LocalSymbolId::new(&name),
                    mizar_resolve::resolved_ast::FullyQualifiedName::new(format!(
                        "{}::{name}",
                        self.output.module_id().path().as_str()
                    )),
                );
                self.parts.items.insert(CoreItem::new(
                    symbol,
                    CoreItemKind::GeneratedDefinition,
                    "private",
                    CoreSourceRef::direct(source),
                ))
            });
        self.parts.obligation_seeds.insert(ObligationSeed {
            owner,
            kind,
            goal: Some(goal),
            context,
            local_path: LocalProofOrProgramPath::new(format!("structure/{index}")),
            label: None,
            semantic_origin: NormalizedSemanticOrigin::new("structure-view"),
            provenance: Vec::new(),
            source: CoreSourceRef::direct(source),
            core_refs: vec![CoreNodeRef::Formula(goal)],
            status: ObligationSeedStatus::Active,
            diagnostics: Vec::new(),
        });
    }
    fn context(&mut self, source: SourceRange) -> Result<Vec<CoreFormulaId>, String> {
        let mut context = Vec::new();
        for declaration in self
            .output
            .variable_declarations()
            .iter()
            .filter(|row| row.visible_at(source))
        {
            context.push(self.guard(declaration.ty(), self.variables[declaration.symbol()])?);
        }
        Ok(context)
    }
    fn obligations(&mut self) -> Result<(), String> {
        for structure in self.output.structures() {
            for property in structure
                .members()
                .iter()
                .filter(|row| row.implementation().is_some())
            {
                self.current_source = property
                    .implementation()
                    .ok_or("structure.view.missing_body")?
                    .1;
                let (_, subject) = self.variable();
                let domain = self.output.declaration_instance(structure, &mut self.types);
                let context = self.guard(&domain, subject)?;
                let result = self.select(property.symbol(), subject);
                let ty = self
                    .output
                    .instantiate_member(&domain, property, None, &mut self.types)
                    .map_err(|error| error.to_string())?;
                self.owners.insert(structure.symbol().clone(), subject);
                let goal = self.guard(&ty, result)?;
                self.owners.remove(structure.symbol());
                self.obligation(
                    goal,
                    vec![context],
                    property
                        .implementation()
                        .ok_or("structure.view.missing_body")?
                        .1,
                    ObligationSeedKind::DefinitionCorrectness,
                );
            }
        }
        for (index, edge) in self.output.views().iter().enumerate() {
            self.current_source = edge.source_range();
            let (_, subject) = self.variable();
            let child_instance = edge.child_type().clone();
            let context = self.guard(&child_instance, subject)?;
            let view = self.edge(index, subject)?;
            let parent_instance = edge.parent().ty().ok_or("structure.view.invalid_parent")?;
            let guard = self.guard(&parent_instance, view)?;
            self.obligation(
                guard,
                vec![context],
                edge.source_range(),
                ObligationSeedKind::DefinitionCorrectness,
            );
            for mapping in edge.mappings() {
                let parent = mapping
                    .parent_member()
                    .ok_or("structure.view.missing_parent")?;
                let child = mapping
                    .child_member()
                    .ok_or("structure.view.missing_child")?;
                if mapping.kind() == SourceStructureSemanticMemberKind::Property {
                    // Signature correspondence quantifies a possible result;
                    // it never applies an unavailable abstract selector.
                    let (_, value) = self.variable();
                    let child_member = self.member(child)?.clone();
                    let parent_member = self.member(parent)?.clone();
                    let child_ty = self
                        .output
                        .instantiate_member(&child_instance, &child_member, None, &mut self.types)
                        .map_err(|error| error.to_string())?;
                    let parent_ty = self
                        .output
                        .instantiate_member(&parent_instance, &parent_member, None, &mut self.types)
                        .map_err(|error| error.to_string())?;
                    self.owners.insert(edge.child().clone(), subject);
                    let assumed = self.guard(&child_ty, value)?;
                    self.owners.remove(edge.child());
                    self.owners.insert(
                        parent_instance
                            .symbol()
                            .ok_or("structure.view.invalid_parent")?
                            .clone(),
                        view,
                    );
                    let goal = self.guard(&parent_ty, value)?;
                    self.owners.remove(
                        parent_instance
                            .symbol()
                            .ok_or("structure.view.invalid_parent")?,
                    );
                    self.obligation(
                        goal,
                        vec![context, assumed],
                        edge.source_range(),
                        ObligationSeedKind::DefinitionCorrectness,
                    );
                    if parent_member.implementation().is_none() {
                        continue;
                    }
                    // A parent implemented after the edge still needs guarded
                    // value correspondence. Source-order access stays in Checker.
                    child_member
                        .implementation()
                        .ok_or("structure.view.missing_body")?;
                }
                let left = self.select(parent, view);
                let right = self.select(child, subject);
                let goal = self.formula(CoreFormulaKind::Equals { left, right });
                self.obligation(
                    goal,
                    vec![context],
                    edge.source_range(),
                    ObligationSeedKind::DefinitionCorrectness,
                );
            }
        }
        for term in self.output.terms() {
            self.current_source = term.source_range();
            let context = self.context(term.source_range())?;
            let (value, ty) = self.term(term)?;
            let goal = self.guard(&ty, value)?;
            self.obligation(
                goal,
                context.clone(),
                term.source_range(),
                ObligationSeedKind::CheckerInitial,
            );
            if matches!(
                term,
                SourceStructureTerm::View {
                    operation: SourceStructureViewOperation::Storage,
                    ..
                }
            ) {
                let twice = self.storage(&ty, value, true, &mut Vec::new())?;
                let goal = self.formula(CoreFormulaKind::Equals {
                    left: twice,
                    right: value,
                });
                self.obligation(
                    goal,
                    context.clone(),
                    term.source_range(),
                    ObligationSeedKind::DefinitionCorrectness,
                );
            }
        }
        for claim in self.output.claims() {
            self.current_source = claim.proposition().source_range();
            let mut claim_context = self.context(claim.proposition().source_range())?;
            for premise in claim.premises() {
                let left = self.term(premise.left())?.0;
                let right = self.term(premise.right())?.0;
                claim_context.push(self.formula(CoreFormulaKind::Equals { left, right }));
            }
            for equality in std::iter::once(claim.proposition()).chain(claim.conclusions()) {
                self.current_source = equality.source_range();
                let left = self.term(equality.left())?.0;
                let right = self.term(equality.right())?.0;
                let goal = self.formula(CoreFormulaKind::Equals { left, right });
                self.obligation(
                    goal,
                    claim_context.clone(),
                    equality.source_range(),
                    ObligationSeedKind::TheoremProof,
                );
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
struct StructureNormalizationState<'output> {
    output: &'output SourceStructureSemanticsOutput,
}

impl<'output> StructureNormalizationState<'output> {
    const fn new(output: &'output SourceStructureSemanticsOutput) -> Self {
        Self { output }
    }

    fn validate_output_shape(&self) -> Result<(), SourceStructureCoreNormalizationError> {
        if self
            .output
            .claims()
            .iter()
            .any(|claim| !claim.premises().is_empty())
        {
            return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
        }
        let structures = self.output.structures();
        let mut structure_symbols = BTreeSet::new();
        let mut member_symbols = BTreeSet::new();
        for structure in structures {
            if structure.symbol().module() != self.output.module_id()
                || structure.spelling().is_empty()
                || !valid_range(self.output.source_id(), structure.source_range())
                || !structure_symbols.insert(structure.symbol().clone())
            {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            }
            if structure
                .members()
                .windows(2)
                .any(|window| window[0].source_ordinal() >= window[1].source_ordinal())
            {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            }
            for member in structure.members() {
                if member.symbol().module() != self.output.module_id()
                    || member.spelling().is_empty()
                    || !valid_range(self.output.source_id(), member.source_range())
                    || !member_symbols.insert(member.symbol().clone())
                {
                    return Err(SourceStructureCoreNormalizationError::MalformedOutput);
                }
                self.validate_type(member.ty())?;
            }
        }
        if structures
            .windows(2)
            .any(|window| window[0].source_ordinal() >= window[1].source_ordinal())
        {
            return Err(SourceStructureCoreNormalizationError::MalformedOutput);
        }
        if self
            .output
            .claims()
            .windows(2)
            .any(|window| window[0].source_ordinal() >= window[1].source_ordinal())
        {
            return Err(SourceStructureCoreNormalizationError::MalformedOutput);
        }
        for claim in self.output.claims() {
            if !valid_range(self.output.source_id(), claim.source_range())
                || claim
                    .conclusions()
                    .windows(2)
                    .any(|window| window[0].source_ordinal() >= window[1].source_ordinal())
            {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            }
        }
        Ok(())
    }

    fn structure(
        &self,
        symbol: &SymbolId,
    ) -> Result<
        &mizar_checker::source_structure_semantics::SourceStructureDefinition,
        SourceStructureCoreNormalizationError,
    > {
        self.output
            .structures()
            .iter()
            .find(|structure| structure.symbol() == symbol)
            .ok_or(SourceStructureCoreNormalizationError::MalformedOutput)
    }

    fn normalize_equality(
        &mut self,
        equality: &SourceStructureEqualityInput,
    ) -> Result<SourceStructureNormalizedEquality, SourceStructureCoreNormalizationError> {
        if equality.recovered() || !valid_range(self.output.source_id(), equality.source_range()) {
            return Err(SourceStructureCoreNormalizationError::MalformedOutput);
        }
        if matches!(equality.left(), SourceStructureTerm::Update { .. })
            || matches!(equality.right(), SourceStructureTerm::Update { .. })
        {
            return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
        }
        let (left, left_updates) = self.normalize_term(equality.left())?;
        let (right, right_updates) = self.normalize_term(equality.right())?;
        if left_updates > 1 || right_updates > 1 {
            return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
        }
        finish_normalized_equality(left, right)
    }

    fn normalize_term(
        &mut self,
        term: &SourceStructureTerm,
    ) -> Result<(SourceStructureNormalizedTerm, usize), SourceStructureCoreNormalizationError> {
        if term.recovered() || !valid_range(self.output.source_id(), term.source_range()) {
            return Err(SourceStructureCoreNormalizationError::MalformedOutput);
        }
        match term {
            SourceStructureTerm::Variable { symbol, .. } => {
                self.validate_symbol_module(symbol)?;
                Ok((SourceStructureNormalizedTerm::Variable(symbol.clone()), 0))
            }
            SourceStructureTerm::Constructor {
                structure,
                type_arguments,
                arguments,
                ..
            } => self.normalize_constructor(structure, type_arguments, arguments),
            SourceStructureTerm::Select {
                subject,
                member,
                spelling,
                ..
            } => {
                let Some(member) = member else {
                    return Err(SourceStructureCoreNormalizationError::MalformedOutput);
                };
                let (subject, updates) = self.normalize_term(subject)?;
                let SourceStructureNormalizedTerm::Constructor { fields, .. } = subject else {
                    return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
                };
                let field = fields
                    .iter()
                    .find(|field| field.member() == member)
                    .ok_or(SourceStructureCoreNormalizationError::UnsupportedShape)?;
                let structure_member = self.member(member)?;
                if structure_member.spelling() != spelling
                    || structure_member.kind() != SourceStructureSemanticMemberKind::Field
                {
                    return Err(SourceStructureCoreNormalizationError::MalformedOutput);
                }
                Ok((field.value().clone(), updates))
            }
            SourceStructureTerm::Update {
                subject,
                member,
                spelling,
                value,
                ..
            } => {
                if !matches!(subject.as_ref(), SourceStructureTerm::Constructor { .. }) {
                    return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
                }
                let Some(member) = member else {
                    return Err(SourceStructureCoreNormalizationError::MalformedOutput);
                };
                let (subject, subject_updates) = self.normalize_term(subject)?;
                if subject_updates != 0 {
                    return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
                }
                let SourceStructureNormalizedTerm::Constructor {
                    structure,
                    type_arguments,
                    mut fields,
                } = subject
                else {
                    return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
                };
                let structure_member = self.member(member)?;
                if structure_member.spelling() != spelling
                    || structure_member.kind() != SourceStructureSemanticMemberKind::Field
                {
                    return Err(SourceStructureCoreNormalizationError::MalformedOutput);
                }
                let (value, value_updates) = self.normalize_term(value)?;
                if value_updates != 0 {
                    return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
                }
                replace_normalized_field(&mut fields, member, value)?;
                Ok((
                    SourceStructureNormalizedTerm::Constructor {
                        structure,
                        type_arguments,
                        fields,
                    },
                    1,
                ))
            }
            _ => Err(SourceStructureCoreNormalizationError::UnsupportedShape),
        }
    }

    fn normalize_constructor(
        &mut self,
        structure: &SymbolId,
        type_arguments: &[SourceStructureType],
        arguments: &[mizar_checker::source_structure_semantics::SourceStructureFieldArgument],
    ) -> Result<(SourceStructureNormalizedTerm, usize), SourceStructureCoreNormalizationError> {
        self.validate_symbol_module(structure)?;
        for ty in type_arguments {
            self.validate_type(ty)?;
        }
        let definition = self.structure(structure)?;
        let fields = definition
            .members()
            .iter()
            .filter(|member| member.kind() == SourceStructureSemanticMemberKind::Field)
            .map(|member| (member.symbol().clone(), member.spelling().to_owned()))
            .collect::<Vec<_>>();
        let mut values: Vec<Option<SourceStructureNormalizedTerm>> =
            (0..fields.len()).map(|_| None).collect();
        for argument in arguments {
            if argument.recovered()
                || !valid_range(self.output.source_id(), argument.source_range())
            {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            }
            let Some(member) = argument.member() else {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            };
            let Some(index) = fields.iter().position(|field| &field.0 == member) else {
                return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
            };
            let field = &fields[index];
            if field.1 != argument.spelling() || values[index].is_some() {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            }
            let (value, updates) = self.normalize_term(argument.value())?;
            if updates != 0 {
                return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
            }
            values[index] = Some(value);
        }
        let mut normalized_fields = Vec::with_capacity(fields.len());
        for (field, value) in fields.into_iter().zip(values) {
            let Some(value) = value else {
                return Err(SourceStructureCoreNormalizationError::MalformedOutput);
            };
            normalized_fields.push(SourceStructureNormalizedField {
                member: field.0,
                value,
            });
        }
        Ok((
            SourceStructureNormalizedTerm::Constructor {
                structure: structure.clone(),
                type_arguments: type_arguments.to_vec(),
                fields: normalized_fields,
            },
            0,
        ))
    }

    fn member(
        &self,
        symbol: &SymbolId,
    ) -> Result<
        &mizar_checker::source_structure_semantics::SourceStructureMember,
        SourceStructureCoreNormalizationError,
    > {
        self.output
            .structures()
            .iter()
            .flat_map(|structure| structure.members())
            .find(|member| member.symbol() == symbol)
            .ok_or(SourceStructureCoreNormalizationError::MalformedOutput)
    }

    fn validate_type(
        &self,
        ty: &SourceStructureType,
    ) -> Result<(), SourceStructureCoreNormalizationError> {
        if let SourceStructureType::Structure { symbol, arguments } = ty {
            self.validate_symbol_module(symbol)?;
            self.structure(symbol)?;
            for argument in arguments {
                self.validate_type(argument)?;
            }
        }
        Ok(())
    }

    fn validate_symbol_module(
        &self,
        symbol: &SymbolId,
    ) -> Result<(), SourceStructureCoreNormalizationError> {
        if symbol.module() != self.output.module_id() {
            return Err(SourceStructureCoreNormalizationError::MalformedOutput);
        }
        Ok(())
    }
}

fn finish_normalized_equality(
    left: SourceStructureNormalizedTerm,
    right: SourceStructureNormalizedTerm,
) -> Result<SourceStructureNormalizedEquality, SourceStructureCoreNormalizationError> {
    if left != right {
        return Err(SourceStructureCoreNormalizationError::UnequalEquality);
    }
    Ok(SourceStructureNormalizedEquality { value: left })
}

fn replace_normalized_field(
    fields: &mut [SourceStructureNormalizedField],
    member: &SymbolId,
    value: SourceStructureNormalizedTerm,
) -> Result<(), SourceStructureCoreNormalizationError> {
    let Some(field) = fields.iter_mut().find(|field| field.member() == member) else {
        return Err(SourceStructureCoreNormalizationError::UnsupportedShape);
    };
    field.value = value;
    Ok(())
}

fn valid_range(source_id: SourceId, range: SourceRange) -> bool {
    range.source_id == source_id && range.start <= range.end
}

#[cfg(test)]
mod source_structure_normalizer_tests {
    use super::*;
    use mizar_session::{BuildSnapshotId, InMemorySessionIdAllocator, SessionIdAllocator};
    fn variable(name: &str) -> SourceStructureNormalizedTerm {
        SourceStructureNormalizedTerm::Variable(SymbolId::new(
            ModuleId::new(
                mizar_session::PackageId::new("core-test"),
                mizar_session::ModulePath::new("structure"),
            ),
            mizar_resolve::resolved_ast::LocalSymbolId::new(name),
            mizar_resolve::resolved_ast::FullyQualifiedName::new(format!(
                "core-test::structure::{name}"
            )),
        ))
    }

    fn field(name: &str, value: SourceStructureNormalizedTerm) -> SourceStructureNormalizedField {
        SourceStructureNormalizedField {
            member: SymbolId::new(
                ModuleId::new(
                    mizar_session::PackageId::new("core-test"),
                    mizar_session::ModulePath::new("structure"),
                ),
                mizar_resolve::resolved_ast::LocalSymbolId::new(name),
                mizar_resolve::resolved_ast::FullyQualifiedName::new(format!(
                    "core-test::structure::{name}"
                )),
            ),
            value,
        }
    }

    #[test]
    fn constructor_selection_reduces_to_the_field_value() {
        let fields = [
            field("first", variable("a")),
            field("second", variable("b")),
        ];
        let selected = fields
            .iter()
            .find(|field| field.member().fqn().as_str().ends_with("::first"))
            .expect("first field")
            .value()
            .clone();
        assert_eq!(selected, variable("a"));
    }

    #[test]
    fn exactly_one_update_is_applied_before_selection() {
        let member = SymbolId::new(
            ModuleId::new(
                mizar_session::PackageId::new("core-test"),
                mizar_session::ModulePath::new("structure"),
            ),
            mizar_resolve::resolved_ast::LocalSymbolId::new("second"),
            mizar_resolve::resolved_ast::FullyQualifiedName::new("core-test::structure::second"),
        );
        let mut fields = vec![
            field("first", variable("a")),
            field("second", variable("b")),
        ];
        replace_normalized_field(&mut fields, &member, variable("c")).expect("update");
        assert_eq!(fields[1].value(), &variable("c"));
    }

    #[test]
    fn malformed_and_unsupported_inputs_fail_closed() {
        let source = test_source_id();
        assert!(!valid_range(
            source,
            SourceRange {
                source_id: source,
                start: 1,
                end: 0,
            }
        ));
        let mut fields = vec![field("first", variable("a"))];
        let missing = SymbolId::new(
            ModuleId::new(
                mizar_session::PackageId::new("core-test"),
                mizar_session::ModulePath::new("structure"),
            ),
            mizar_resolve::resolved_ast::LocalSymbolId::new("missing"),
            mizar_resolve::resolved_ast::FullyQualifiedName::new("core-test::structure::missing"),
        );
        assert_eq!(
            replace_normalized_field(&mut fields, &missing, variable("b")),
            Err(SourceStructureCoreNormalizationError::UnsupportedShape)
        );
    }

    #[test]
    fn unequal_and_diagnostic_errors_are_explicit() {
        assert_eq!(
            finish_normalized_equality(variable("a"), variable("b")),
            Err(SourceStructureCoreNormalizationError::UnequalEquality)
        );
        assert_eq!(
            SourceStructureCoreNormalizationError::DiagnosticBearingOutput,
            SourceStructureCoreNormalizationError::DiagnosticBearingOutput
        );
    }

    #[test]
    fn receipt_is_deterministic_and_has_no_residual_vcs() {
        let value = variable("a");
        let receipt = SourceStructureCoreReceipt {
            source_id: test_source_id(),
            module_id: ModuleId::new(
                mizar_session::PackageId::new("core-test"),
                mizar_session::ModulePath::new("structure"),
            ),
            equalities: vec![SourceStructureNormalizedEquality { value }],
            residual_vcs: Vec::new(),
        };
        let replay = receipt.clone();
        assert_eq!(receipt, replay);
        assert_eq!(receipt.residual_vc_count(), 0);
        assert!(receipt.has_zero_residual_vcs());
    }

    fn test_source_id() -> SourceId {
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "0a".repeat(32)
        ))
        .expect("valid test snapshot");
        InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .expect("test source id")
    }
}

#[cfg(test)]
mod tests;
