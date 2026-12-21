use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

use crate::{
    certificate_parser::{
        ClauseRef, FinalGoalNamespace, Fingerprint, ImportedFactRef, ParsedCertificate,
        RequiredProofStatus,
    },
    clause::{Clause, ClauseError, ClauseProfile, ClauseValidationContext},
    formula_evidence::{
        FormulaSource, GoalPolarity, IMPORTED_STATEMENT_FINGERPRINT_ALGORITHM_ID,
        ImportedFormulaSource, ImportedStatementProjection, ParsedKernelEvidence,
        SUPPORTED_FORMULA_FINGERPRINT_ALGORITHM_ID,
    },
    rejection::{
        ClauseRef as RejectionClauseRef, ClauseRefNamespace as RejectionClauseRefNamespace,
        RejectionCategory, RejectionDetail, RejectionLocation, RejectionRecord,
        TargetVcFingerprint,
    },
    resolution_trace::{
        CheckedResolutionStep, ImportedClauseContext, ImportedClauseContextError,
        ImportedClauseEntry, ResolutionReplayLimits, ResolutionReplayReport, ResolutionTraceInput,
        checked_resolution_final_goal, replay_resolution_trace,
    },
    sat_checker::{
        SatCheckContext, SatCheckLimits, SatCheckReport, SatCheckResult, check_sat_problem,
    },
    sat_encoding::{
        EncodedSatProblem, SatEncodingContext, SatEncodingLimits, encode_formula_evidence,
    },
    substitution_checker::{
        CheckedSubstitution, SubstitutionCheckInput, SubstitutionContext, SubstitutionReplayLimits,
        checked_substitutions_for_input, replay_substitutions,
    },
};
use mizar_core::core_ir::{
    CoreAlgorithmId, CoreAlgorithmStmtId, CoreAlgorithmStmtKind, CoreFormulaId, CoreFormulaKind,
    CoreIr, CoreTermId, CoreTermKind, CoreVarId,
};
use mizar_session::{Hash, bridge_fingerprint_hash as stable_bridge_hash, lower_hex as hex};

pub const SUPPORTED_NORMALIZED_CLAUSE_FINGERPRINT_ALGORITHM_ID: u8 = 1;
pub const KERNEL_CONTEXT_IDENTITY_SCHEMA_VERSION: u16 = 1;
const KERNEL_CONTEXT_IDENTITY_HASH_DOMAIN: &str = "mizar-vc-kernel-context-identity";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImportedFactCheckLimits {
    pub max_imported_facts: usize,
    pub max_imported_context_entries: usize,
    pub max_imported_clause_literals: usize,
    pub max_imported_clause_canonical_bytes: usize,
    pub max_imported_term_encoding_bytes: usize,
    pub max_imported_term_recursion_depth: usize,
}

impl Default for ImportedFactCheckLimits {
    fn default() -> Self {
        Self {
            max_imported_facts: usize::MAX,
            max_imported_context_entries: usize::MAX,
            max_imported_clause_literals: usize::MAX,
            max_imported_clause_canonical_bytes: usize::MAX,
            max_imported_term_encoding_bytes: usize::MAX,
            max_imported_term_recursion_depth: usize::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImportedFactCheckInput<'a> {
    pub target_vc_fingerprint: &'a TargetVcFingerprint,
    pub certificate: &'a ParsedCertificate,
    pub imported_fact_context: Option<&'a ImportedFactContext>,
    pub policy: ImportedFactPolicy,
    pub limits: ImportedFactCheckLimits,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ImportedFactPolicy {
    pub allow_externally_attested: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImportedFactContextLimits {
    pub max_imported_context_entries: usize,
    pub max_context_identity_entries: usize,
}

impl Default for ImportedFactContextLimits {
    fn default() -> Self {
        Self {
            max_imported_context_entries: usize::MAX,
            max_context_identity_entries: usize::MAX,
        }
    }
}

impl From<ImportedFactCheckLimits> for ImportedFactContextLimits {
    fn from(value: ImportedFactCheckLimits) -> Self {
        Self {
            max_imported_context_entries: value.max_imported_context_entries,
            max_context_identity_entries: usize::MAX,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedFactContext {
    provenance_fingerprint: Option<Vec<u8>>,
    imported_axioms: Vec<ImportedFactEvidence>,
    imported_theorems: Vec<ImportedFactEvidence>,
}

impl ImportedFactContext {
    pub fn new(
        provenance_fingerprint: Option<Vec<u8>>,
        imported_axioms: Vec<ImportedFactEvidence>,
        imported_theorems: Vec<ImportedFactEvidence>,
        limits: ImportedFactContextLimits,
    ) -> Result<Self, ImportedFactContextError> {
        validate_context_entry_count(&imported_axioms, &imported_theorems, limits)?;
        Ok(Self {
            provenance_fingerprint,
            imported_axioms: canonical_imported_evidence(
                ImportedFactNamespace::ImportedAxiom,
                imported_axioms,
            )?,
            imported_theorems: canonical_imported_evidence(
                ImportedFactNamespace::ImportedTheorem,
                imported_theorems,
            )?,
        })
    }

    #[must_use]
    pub fn provenance_fingerprint(&self) -> Option<&[u8]> {
        self.provenance_fingerprint.as_deref()
    }

    #[must_use]
    pub fn imported_axioms(&self) -> &[ImportedFactEvidence] {
        &self.imported_axioms
    }

    #[must_use]
    pub fn imported_theorems(&self) -> &[ImportedFactEvidence] {
        &self.imported_theorems
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormulaEvidenceContext {
    provenance_fingerprint: Option<Vec<u8>>,
    imported_axioms: Vec<FormulaImportedFactEvidence>,
    imported_theorems: Vec<FormulaImportedFactEvidence>,
    context_identity: Option<KernelContextIdentityPayload>,
}

impl FormulaEvidenceContext {
    pub fn new(
        provenance_fingerprint: Option<Vec<u8>>,
        imported_axioms: Vec<FormulaImportedFactEvidence>,
        imported_theorems: Vec<FormulaImportedFactEvidence>,
        limits: ImportedFactContextLimits,
    ) -> Result<Self, ImportedFactContextError> {
        Self::with_context_identity(
            provenance_fingerprint,
            imported_axioms,
            imported_theorems,
            None,
            limits,
        )
    }

    pub fn with_context_identity(
        provenance_fingerprint: Option<Vec<u8>>,
        imported_axioms: Vec<FormulaImportedFactEvidence>,
        imported_theorems: Vec<FormulaImportedFactEvidence>,
        context_identity: Option<KernelContextIdentityPayload>,
        limits: ImportedFactContextLimits,
    ) -> Result<Self, ImportedFactContextError> {
        validate_context_entry_count(&imported_axioms, &imported_theorems, limits)?;
        validate_context_identity_entry_count(context_identity.as_ref(), limits)?;
        Ok(Self {
            provenance_fingerprint,
            imported_axioms: canonical_formula_imports(
                ImportedFactNamespace::ImportedAxiom,
                imported_axioms,
            )?,
            imported_theorems: canonical_formula_imports(
                ImportedFactNamespace::ImportedTheorem,
                imported_theorems,
            )?,
            context_identity,
        })
    }

    #[must_use]
    pub fn provenance_fingerprint(&self) -> Option<&[u8]> {
        self.provenance_fingerprint.as_deref()
    }

    #[must_use]
    pub fn imported_axioms(&self) -> &[FormulaImportedFactEvidence] {
        &self.imported_axioms
    }

    #[must_use]
    pub fn imported_theorems(&self) -> &[FormulaImportedFactEvidence] {
        &self.imported_theorems
    }

    #[must_use]
    pub const fn context_identity(&self) -> Option<&KernelContextIdentityPayload> {
        self.context_identity.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ImportedFactContextError {
    ImportedFactCountExceeded {
        max: usize,
        actual: usize,
    },
    DuplicateImportedFact {
        namespace: ImportedFactNamespace,
        imported_fact_id: u32,
    },
    ContextIdentityCountExceeded {
        max: usize,
        actual: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedFactEvidence {
    pub imported_fact_id: u32,
    pub package_id: Vec<u8>,
    pub module_path: Vec<u8>,
    pub exported_item_id: Vec<u8>,
    pub statement_fingerprint: Fingerprint,
    pub accepted_proof_status: AcceptedProofStatus,
    pub normalized_clause_fingerprint: Fingerprint,
    pub clause: Clause,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FormulaImportedFactEvidence {
    pub imported_fact_id: u32,
    pub package_id: Vec<u8>,
    pub module_path: Vec<u8>,
    pub exported_item_id: Vec<u8>,
    pub statement_fingerprint: Fingerprint,
    pub accepted_proof_status: AcceptedProofStatus,
    pub statement_projection: ImportedStatementProjection,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelContextIdentityPayload {
    schema_version: u16,
    target_vc: TargetVcFingerprint,
    canonical_handoff_hash: Hash,
    context_identity_hash: Hash,
    entries: Vec<KernelContextIdentityEntry>,
}

impl KernelContextIdentityPayload {
    #[must_use]
    pub fn new(
        target_vc: TargetVcFingerprint,
        canonical_handoff_hash: Hash,
        context_identity_hash: Hash,
        mut entries: Vec<KernelContextIdentityEntry>,
    ) -> Self {
        entries.sort();
        Self {
            schema_version: KERNEL_CONTEXT_IDENTITY_SCHEMA_VERSION,
            target_vc,
            canonical_handoff_hash,
            context_identity_hash,
            entries,
        }
    }

    #[must_use]
    pub const fn schema_version(&self) -> u16 {
        self.schema_version
    }

    #[must_use]
    pub const fn target_vc(&self) -> &TargetVcFingerprint {
        &self.target_vc
    }

    #[must_use]
    pub const fn canonical_handoff_hash(&self) -> Hash {
        self.canonical_handoff_hash
    }

    #[must_use]
    pub const fn context_identity_hash(&self) -> Hash {
        self.context_identity_hash
    }

    #[must_use]
    pub fn entries(&self) -> &[KernelContextIdentityEntry] {
        &self.entries
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct KernelContextIdentityEntry {
    source: KernelContextIdentitySource,
    formula_id: u32,
    formula_fingerprint: Fingerprint,
    producer_formula_ref: KernelFormulaProducerRef,
}

impl KernelContextIdentityEntry {
    #[must_use]
    pub fn new(
        source: KernelContextIdentitySource,
        formula_id: u32,
        formula_fingerprint: Fingerprint,
        producer_formula_ref: KernelFormulaProducerRef,
    ) -> Self {
        Self {
            source,
            formula_id,
            formula_fingerprint,
            producer_formula_ref,
        }
    }

    #[must_use]
    pub const fn source(&self) -> KernelContextIdentitySource {
        self.source
    }

    #[must_use]
    pub const fn formula_id(&self) -> u32 {
        self.formula_id
    }

    #[must_use]
    pub const fn formula_fingerprint(&self) -> &Fingerprint {
        &self.formula_fingerprint
    }

    #[must_use]
    pub const fn producer_formula_ref(&self) -> KernelFormulaProducerRef {
        self.producer_formula_ref
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[non_exhaustive]
pub enum KernelContextIdentitySource {
    LocalHypothesis { local_context_id: u32 },
    CitedPremise { local_context_id: u32 },
    GeneratedVcFact { vc_fact_id: u32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[non_exhaustive]
pub enum KernelFormulaProducerRef {
    Core(CoreFormulaId),
    Generated(KernelVcGeneratedFormulaId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct KernelVcGeneratedFormulaId(usize);

impl KernelVcGeneratedFormulaId {
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[non_exhaustive]
pub enum ImportedFactNamespace {
    ImportedAxiom,
    ImportedTheorem,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum AcceptedProofStatus {
    KernelVerified,
    DischargedBuiltin,
    ExternallyAttestedPolicyPermitted,
}

impl Ord for AcceptedProofStatus {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.strength_rank().cmp(&other.strength_rank())
    }
}

impl PartialOrd for AcceptedProofStatus {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl AcceptedProofStatus {
    #[must_use]
    pub const fn satisfies(self, required: RequiredProofStatus) -> bool {
        match required {
            RequiredProofStatus::KernelVerified => matches!(self, Self::KernelVerified),
            RequiredProofStatus::DischargedBuiltin => {
                matches!(self, Self::KernelVerified | Self::DischargedBuiltin)
            }
            RequiredProofStatus::ExternallyAttestedPolicyPermitted => true,
        }
    }

    #[must_use]
    pub const fn policy_taint(self) -> bool {
        matches!(self, Self::ExternallyAttestedPolicyPermitted)
    }

    const fn strength_rank(self) -> u8 {
        match self {
            Self::ExternallyAttestedPolicyPermitted => 0,
            Self::DischargedBuiltin => 1,
            Self::KernelVerified => 2,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportedFactCheckReport {
    checked_imports: Vec<CheckedImportedFact>,
    imported_clause_context: ImportedClauseContext,
    policy_taint: bool,
}

impl ImportedFactCheckReport {
    #[must_use]
    pub fn checked_imports(&self) -> &[CheckedImportedFact] {
        &self.checked_imports
    }

    #[must_use]
    pub const fn imported_clause_context(&self) -> &ImportedClauseContext {
        &self.imported_clause_context
    }

    #[must_use]
    pub const fn policy_taint(&self) -> bool {
        self.policy_taint
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FormulaImportCheckReport {
    checked_imports: Vec<CheckedImportedFact>,
    used_axioms: Vec<UsedAxiom>,
    policy_taint: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedImportedFact {
    pub namespace: ImportedFactNamespace,
    pub imported_fact_id: u32,
    pub statement_fingerprint: Fingerprint,
    pub accepted_proof_status: AcceptedProofStatus,
    pub policy_taint: bool,
}

pub type ImportedFactCheckResult<T> = Result<T, Box<RejectionRecord>>;

pub fn check_imported_facts(
    input: ImportedFactCheckInput<'_>,
) -> ImportedFactCheckResult<ImportedFactCheckReport> {
    let total_imports = total_import_count(input)?;
    if total_imports > input.limits.max_imported_facts {
        return Err(resource_rejection(
            input.target_vc_fingerprint,
            RejectionLocation::new().with_field_path("imported_fact_context.imported_fact_count"),
        ));
    }

    let context = checked_context(input)?;
    let validation_context = imported_clause_validation_context(input.certificate, input.limits);
    let provenance_fingerprint = context
        .provenance_fingerprint()
        .expect("checked_context rejects missing provenance")
        .to_vec();

    let mut checked_imports = Vec::with_capacity(total_imports);
    let mut imported_axiom_clauses = Vec::with_capacity(input.certificate.imported_axioms.len());
    let mut imported_theorem_clauses =
        Vec::with_capacity(input.certificate.imported_theorems.len());

    for imported in &input.certificate.imported_axioms {
        let checked = check_one_imported_fact(
            input,
            context,
            ImportedFactNamespace::ImportedAxiom,
            imported,
            &validation_context,
        )?;
        imported_axiom_clauses.push(ImportedClauseEntry::new(
            imported.imported_fact_id,
            checked.clause,
        ));
        checked_imports.push(checked.report);
    }

    for imported in &input.certificate.imported_theorems {
        let checked = check_one_imported_fact(
            input,
            context,
            ImportedFactNamespace::ImportedTheorem,
            imported,
            &validation_context,
        )?;
        imported_theorem_clauses.push(ImportedClauseEntry::new(
            imported.imported_fact_id,
            checked.clause,
        ));
        checked_imports.push(checked.report);
    }

    let policy_taint = checked_imports.iter().any(|import| import.policy_taint);
    let imported_clause_context = ImportedClauseContext::new(
        Some(provenance_fingerprint),
        imported_axiom_clauses,
        imported_theorem_clauses,
    )
    .map_err(|error| imported_clause_context_rejection(input.target_vc_fingerprint, error))?;

    Ok(ImportedFactCheckReport {
        checked_imports,
        imported_clause_context,
        policy_taint,
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CheckedImportWithClause {
    report: CheckedImportedFact,
    clause: Clause,
}

fn check_one_imported_fact(
    input: ImportedFactCheckInput<'_>,
    context: &ImportedFactContext,
    namespace: ImportedFactNamespace,
    imported: &ImportedFactRef,
    validation_context: &ClauseValidationContext,
) -> ImportedFactCheckResult<CheckedImportWithClause> {
    let location = imported_location(imported.imported_fact_id);
    let evidence =
        lookup_evidence(context, namespace, imported.imported_fact_id).ok_or_else(|| {
            rejection(
                input.target_vc_fingerprint,
                RejectionDetail::UnresolvedSymbol,
                location.clone(),
            )
        })?;

    validate_import_identity(input, imported, evidence, location.clone())?;
    validate_proof_status(input, imported, evidence, location.clone())?;
    validate_imported_clause(input, imported, evidence, validation_context, location)?;

    Ok(CheckedImportWithClause {
        report: CheckedImportedFact {
            namespace,
            imported_fact_id: imported.imported_fact_id,
            statement_fingerprint: imported.statement_fingerprint.clone(),
            accepted_proof_status: evidence.accepted_proof_status,
            policy_taint: evidence.accepted_proof_status.policy_taint(),
        },
        clause: evidence.clause.clone(),
    })
}

fn validate_import_identity(
    input: ImportedFactCheckInput<'_>,
    imported: &ImportedFactRef,
    evidence: &ImportedFactEvidence,
    location: RejectionLocation,
) -> ImportedFactCheckResult<()> {
    if evidence.imported_fact_id != imported.imported_fact_id {
        return Err(unresolved(
            input,
            location.with_field_path("imported_fact_id"),
        ));
    }
    if evidence.package_id != imported.package_id {
        return Err(unresolved(input, location.with_field_path("package_id")));
    }
    if evidence.module_path != imported.module_path {
        return Err(unresolved(input, location.with_field_path("module_path")));
    }
    if evidence.exported_item_id != imported.exported_item_id {
        return Err(unresolved(
            input,
            location.with_field_path("exported_item_id"),
        ));
    }
    if evidence.statement_fingerprint != imported.statement_fingerprint {
        return Err(unresolved(
            input,
            location.with_field_path("statement_fingerprint"),
        ));
    }
    Ok(())
}

fn validate_proof_status(
    input: ImportedFactCheckInput<'_>,
    imported: &ImportedFactRef,
    evidence: &ImportedFactEvidence,
    location: RejectionLocation,
) -> ImportedFactCheckResult<()> {
    if evidence.accepted_proof_status == AcceptedProofStatus::ExternallyAttestedPolicyPermitted {
        if imported.required_proof_status != RequiredProofStatus::ExternallyAttestedPolicyPermitted
            || !input.policy.allow_externally_attested
        {
            return Err(unresolved(
                input,
                location.with_field_path("required_proof_status"),
            ));
        }
        return Ok(());
    }
    if evidence
        .accepted_proof_status
        .satisfies(imported.required_proof_status)
    {
        return Ok(());
    }
    Err(unresolved(
        input,
        location.with_field_path("required_proof_status"),
    ))
}

fn validate_imported_clause(
    input: ImportedFactCheckInput<'_>,
    imported: &ImportedFactRef,
    evidence: &ImportedFactEvidence,
    validation_context: &ClauseValidationContext,
    location: RejectionLocation,
) -> ImportedFactCheckResult<()> {
    if evidence.clause.profile() != &validation_context.profile {
        return Err(missing_provenance(
            input,
            location.clone().with_field_path("clause.profile"),
        ));
    }
    Clause::validate_canonical_parts(
        evidence.clause.form(),
        evidence.clause.literals(),
        validation_context,
    )
    .map_err(|error| {
        clause_error_rejection(
            input,
            error,
            location.clone().with_field_path("clause"),
            RejectionDetail::MissingProvenance,
        )
    })?;

    if imported.statement_fingerprint.algorithm_id
        != SUPPORTED_NORMALIZED_CLAUSE_FINGERPRINT_ALGORITHM_ID
    {
        return Err(unresolved(
            input,
            location
                .clone()
                .with_field_path("statement_fingerprint.algorithm_id"),
        ));
    }
    if evidence.normalized_clause_fingerprint.algorithm_id
        != SUPPORTED_NORMALIZED_CLAUSE_FINGERPRINT_ALGORITHM_ID
    {
        return Err(unresolved(
            input,
            location
                .clone()
                .with_field_path("normalized_clause_fingerprint.algorithm_id"),
        ));
    }
    let canonical_hash_input_len = evidence
        .clause
        .canonical_hash_input_len_for_kernel()
        .map_err(|error| {
            clause_error_rejection(
                input,
                error,
                location
                    .clone()
                    .with_field_path("normalized_clause_fingerprint"),
                RejectionDetail::MissingProvenance,
            )
        })?;
    if canonical_hash_input_len > input.limits.max_imported_clause_canonical_bytes {
        return Err(resource_rejection(
            input.target_vc_fingerprint,
            location
                .clone()
                .with_field_path("normalized_clause_fingerprint"),
        ));
    }
    let canonical_hash_input = evidence.clause.canonical_hash_input().map_err(|error| {
        clause_error_rejection(
            input,
            error,
            location
                .clone()
                .with_field_path("normalized_clause_fingerprint"),
            RejectionDetail::MissingProvenance,
        )
    })?;

    let recomputed = Fingerprint::new(
        SUPPORTED_NORMALIZED_CLAUSE_FINGERPRINT_ALGORITHM_ID,
        canonical_hash_input,
    );
    if evidence.normalized_clause_fingerprint != recomputed {
        return Err(unresolved(
            input,
            location
                .clone()
                .with_field_path("normalized_clause_fingerprint"),
        ));
    }
    if evidence.normalized_clause_fingerprint != imported.statement_fingerprint {
        return Err(unresolved(
            input,
            location.with_field_path("statement_fingerprint"),
        ));
    }

    Ok(())
}

fn lookup_evidence(
    context: &ImportedFactContext,
    namespace: ImportedFactNamespace,
    imported_fact_id: u32,
) -> Option<&ImportedFactEvidence> {
    let entries = match namespace {
        ImportedFactNamespace::ImportedAxiom => context.imported_axioms(),
        ImportedFactNamespace::ImportedTheorem => context.imported_theorems(),
    };
    entries
        .binary_search_by_key(&imported_fact_id, |entry| entry.imported_fact_id)
        .ok()
        .map(|index| &entries[index])
}

fn checked_context<'a>(
    input: ImportedFactCheckInput<'a>,
) -> ImportedFactCheckResult<&'a ImportedFactContext> {
    let location = RejectionLocation::new().with_field_path("imported_fact_context");
    let Some(context) = input.imported_fact_context else {
        return Err(missing_provenance(input, location));
    };
    if context
        .provenance_fingerprint()
        .is_none_or(|fingerprint| fingerprint.is_empty())
    {
        return Err(missing_provenance(input, location));
    }
    Ok(context)
}

fn total_import_count(input: ImportedFactCheckInput<'_>) -> ImportedFactCheckResult<usize> {
    input
        .certificate
        .imported_axioms
        .len()
        .checked_add(input.certificate.imported_theorems.len())
        .ok_or_else(|| {
            resource_rejection(
                input.target_vc_fingerprint,
                RejectionLocation::new()
                    .with_field_path("imported_fact_context.imported_fact_count"),
            )
        })
}

fn imported_clause_validation_context(
    certificate: &ParsedCertificate,
    limits: ImportedFactCheckLimits,
) -> ClauseValidationContext {
    let profile = ClauseProfile::new(
        certificate.kernel_profile.clause_schema_version,
        certificate.kernel_profile.clause_encoding_version,
        certificate.kernel_profile.clause_tautology_policy.into(),
    );
    let mut context = ClauseValidationContext::new(profile)
        .with_limits(
            limits.max_imported_clause_literals,
            limits.max_imported_term_encoding_bytes,
        )
        .with_max_term_recursion_depth(limits.max_imported_term_recursion_depth);
    for symbol in &certificate.symbol_manifest {
        context = context.with_known_symbol(symbol.symbol);
    }
    for variable in &certificate.variable_manifest {
        context = context.with_canonical_variable(variable.variable_id);
    }
    context
}

fn canonical_imported_evidence(
    namespace: ImportedFactNamespace,
    mut evidence: Vec<ImportedFactEvidence>,
) -> Result<Vec<ImportedFactEvidence>, ImportedFactContextError> {
    evidence.sort_by_key(|entry| entry.imported_fact_id);
    for window in evidence.windows(2) {
        if window[0].imported_fact_id == window[1].imported_fact_id {
            return Err(ImportedFactContextError::DuplicateImportedFact {
                namespace,
                imported_fact_id: window[0].imported_fact_id,
            });
        }
    }
    Ok(evidence)
}

fn canonical_formula_imports(
    namespace: ImportedFactNamespace,
    mut evidence: Vec<FormulaImportedFactEvidence>,
) -> Result<Vec<FormulaImportedFactEvidence>, ImportedFactContextError> {
    evidence.sort_by_key(|entry| entry.imported_fact_id);
    for window in evidence.windows(2) {
        if window[0].imported_fact_id == window[1].imported_fact_id {
            return Err(ImportedFactContextError::DuplicateImportedFact {
                namespace,
                imported_fact_id: window[0].imported_fact_id,
            });
        }
    }
    Ok(evidence)
}

fn validate_context_entry_count<T, U>(
    imported_axioms: &[T],
    imported_theorems: &[U],
    limits: ImportedFactContextLimits,
) -> Result<(), ImportedFactContextError> {
    let actual = imported_axioms
        .len()
        .saturating_add(imported_theorems.len());
    if actual > limits.max_imported_context_entries {
        return Err(ImportedFactContextError::ImportedFactCountExceeded {
            max: limits.max_imported_context_entries,
            actual,
        });
    }
    Ok(())
}

fn validate_context_identity_entry_count(
    identity: Option<&KernelContextIdentityPayload>,
    limits: ImportedFactContextLimits,
) -> Result<(), ImportedFactContextError> {
    let actual = identity.map_or(0, |payload| payload.entries().len());
    if actual > limits.max_context_identity_entries {
        return Err(ImportedFactContextError::ContextIdentityCountExceeded {
            max: limits.max_context_identity_entries,
            actual,
        });
    }
    Ok(())
}

fn imported_clause_context_rejection(
    target: &TargetVcFingerprint,
    error: ImportedClauseContextError,
) -> Box<RejectionRecord> {
    let ImportedClauseContextError::DuplicateImportedClause {
        imported_fact_id, ..
    } = error;
    rejection(
        target,
        RejectionDetail::MissingProvenance,
        imported_location(imported_fact_id),
    )
}

fn clause_error_rejection(
    input: ImportedFactCheckInput<'_>,
    error: ClauseError,
    location: RejectionLocation,
    non_resource_detail: RejectionDetail,
) -> Box<RejectionRecord> {
    let detail = if is_resource_clause_error(&error) {
        RejectionDetail::ResourceExhaustion
    } else {
        non_resource_detail
    };
    rejection(input.target_vc_fingerprint, detail, location)
}

fn is_resource_clause_error(error: &ClauseError) -> bool {
    matches!(
        error,
        ClauseError::LiteralCountExceeded { .. }
            | ClauseError::TermSizeExceeded { .. }
            | ClauseError::TermRecursionDepthExceeded { .. }
    )
}

fn unresolved(
    input: ImportedFactCheckInput<'_>,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection(
        input.target_vc_fingerprint,
        RejectionDetail::UnresolvedSymbol,
        location,
    )
}

fn missing_provenance(
    input: ImportedFactCheckInput<'_>,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection(
        input.target_vc_fingerprint,
        RejectionDetail::MissingProvenance,
        location,
    )
}

fn resource_rejection(
    target: &TargetVcFingerprint,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection(target, RejectionDetail::ResourceExhaustion, location)
}

fn rejection(
    target: &TargetVcFingerprint,
    detail: RejectionDetail,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection_with_category(target, RejectionCategory::KernelRejection, detail, location)
}

fn rejection_with_category(
    target: &TargetVcFingerprint,
    category: RejectionCategory,
    detail: RejectionDetail,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    Box::new(
        RejectionRecord::new(target.clone(), category, detail, location)
            .expect("checker uses valid rejection detail mappings"),
    )
}

fn imported_location(imported_fact_id: u32) -> RejectionLocation {
    RejectionLocation::new().with_imported_fact_id(imported_fact_id)
}

#[derive(Clone, Copy, Debug)]
pub struct KernelCheckInput<'a> {
    pub target_vc_fingerprint: &'a TargetVcFingerprint,
    pub certificate: &'a ParsedCertificate,
    pub imported_fact_context: Option<&'a ImportedFactContext>,
    pub substitution_context: Option<&'a SubstitutionContext>,
    pub cluster_trace_context: Option<&'a ClusterTraceContext>,
    pub requested_cluster_trace_steps: &'a [u32],
    pub policy: KernelCheckPolicy,
    pub limits: KernelCheckLimits,
}

#[derive(Clone, Copy, Debug)]
pub struct KernelEvidenceCheckInput<'a> {
    pub target_vc_fingerprint: &'a TargetVcFingerprint,
    pub evidence: &'a ParsedKernelEvidence,
    pub formula_context: Option<&'a FormulaEvidenceContext>,
    pub check_kind: KernelEvidenceCheckKind,
    pub policy: KernelCheckPolicy,
    pub limits: KernelEvidenceCheckLimits,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum KernelEvidenceCheckKind {
    ProofObligation,
    ConsistencyCheck,
}

impl KernelEvidenceCheckKind {
    const fn required_goal_polarity(self) -> GoalPolarity {
        match self {
            Self::ProofObligation => GoalPolarity::AssertFalseForRefutation,
            Self::ConsistencyCheck => GoalPolarity::AssertTrueForConsistency,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct KernelCheckPolicy {
    pub imported_fact_policy: ImportedFactPolicy,
    pub allow_legacy_certificate_audit: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KernelCheckLimits {
    pub imported_facts: ImportedFactCheckLimits,
    pub substitutions: SubstitutionReplayLimits,
    pub resolution: ResolutionReplayLimits,
    pub cluster_trace: ClusterTraceReplayLimits,
    pub max_pipeline_steps: usize,
    pub max_derived_facts: usize,
    pub max_report_records: usize,
}

impl Default for KernelCheckLimits {
    fn default() -> Self {
        Self {
            imported_facts: ImportedFactCheckLimits::default(),
            substitutions: SubstitutionReplayLimits::default(),
            resolution: ResolutionReplayLimits::default(),
            cluster_trace: ClusterTraceReplayLimits::default(),
            max_pipeline_steps: usize::MAX,
            max_derived_facts: usize::MAX,
            max_report_records: usize::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KernelEvidenceCheckLimits {
    pub formula_context: ImportedFactContextLimits,
    pub sat_encoding: SatEncodingLimits,
    pub sat_checker: SatCheckLimits,
    pub max_pipeline_steps: usize,
    pub max_report_records: usize,
}

impl Default for KernelEvidenceCheckLimits {
    fn default() -> Self {
        Self {
            formula_context: ImportedFactContextLimits::default(),
            sat_encoding: SatEncodingLimits::default(),
            sat_checker: SatCheckLimits::default(),
            max_pipeline_steps: usize::MAX,
            max_report_records: usize::MAX,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelCheckResult {
    target_vc_fingerprint: TargetVcFingerprint,
    status: KernelCheckStatus,
    checked_imports: Vec<CheckedImportedFact>,
    checked_substitutions: Vec<CheckedSubstitution>,
    checked_resolution_steps: Vec<CheckedResolutionStep>,
    checked_cluster_steps: Vec<CheckedClusterStep>,
    checked_reduction_steps: Vec<CheckedReductionStep>,
    checked_derived_facts: Vec<CheckedDerivedFact>,
    sat_check_report: Option<SatCheckReport>,
    final_goal: Option<CheckedFinalGoal>,
    evidence_check_kind: Option<KernelEvidenceCheckKind>,
    used_axioms: Vec<UsedAxiom>,
    policy_taint: bool,
    rejections: Vec<RejectionRecord>,
}

impl KernelCheckResult {
    #[must_use]
    pub const fn target_vc_fingerprint(&self) -> &TargetVcFingerprint {
        &self.target_vc_fingerprint
    }

    #[must_use]
    pub const fn status(&self) -> KernelCheckStatus {
        self.status
    }

    #[must_use]
    pub fn checked_imports(&self) -> &[CheckedImportedFact] {
        &self.checked_imports
    }

    #[must_use]
    pub fn checked_substitutions(&self) -> &[CheckedSubstitution] {
        &self.checked_substitutions
    }

    #[must_use]
    pub fn checked_resolution_steps(&self) -> &[CheckedResolutionStep] {
        &self.checked_resolution_steps
    }

    #[must_use]
    pub fn checked_cluster_steps(&self) -> &[CheckedClusterStep] {
        &self.checked_cluster_steps
    }

    #[must_use]
    pub fn checked_reduction_steps(&self) -> &[CheckedReductionStep] {
        &self.checked_reduction_steps
    }

    #[must_use]
    pub fn checked_derived_facts(&self) -> &[CheckedDerivedFact] {
        &self.checked_derived_facts
    }

    #[must_use]
    pub const fn sat_check_report(&self) -> Option<&SatCheckReport> {
        self.sat_check_report.as_ref()
    }

    #[must_use]
    pub const fn final_goal(&self) -> Option<CheckedFinalGoal> {
        self.final_goal
    }

    #[must_use]
    pub const fn evidence_check_kind(&self) -> Option<KernelEvidenceCheckKind> {
        self.evidence_check_kind
    }

    #[must_use]
    pub fn used_axioms(&self) -> &[UsedAxiom] {
        &self.used_axioms
    }

    #[must_use]
    pub const fn policy_taint(&self) -> bool {
        self.policy_taint
    }

    #[must_use]
    pub fn rejections(&self) -> &[RejectionRecord] {
        &self.rejections
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum KernelCheckStatus {
    Accepted,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedDerivedFact {
    pub derived_fact_id: u32,
    pub source_clause_ref: ClauseRef,
    pub payload_fingerprint: Fingerprint,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckedFinalGoal {
    pub namespace: FinalGoalNamespace,
    pub id: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UsedAxiom {
    pub namespace: ImportedFactNamespace,
    pub imported_fact_id: u32,
    pub statement_fingerprint: Fingerprint,
}

pub type KernelCheckServiceResult<T> = Result<T, Box<RejectionRecord>>;

pub fn check_kernel_certificate(input: KernelCheckInput<'_>) -> KernelCheckResult {
    match check_kernel_certificate_inner(input) {
        Ok(result) => result,
        Err(rejection) => rejected_kernel_result(input.target_vc_fingerprint, None, *rejection),
    }
}

/// Derives only local Var/sole-Return evaluation under caller-supplied premises.
///
/// The caller premises that the opaque environment value is initialized and
/// satisfies the named parameter guard. Guard IDs check association, not typing.
/// Success borrows that value unchanged; it provides no evidence or acceptance
/// and does not authenticate source/CFG inputs or check result typing/contracts.
pub fn check_sole_return_var<'a, T>(
    core: &CoreIr,
    algorithm_id: CoreAlgorithmId,
    environment: &'a [(CoreVarId, CoreFormulaId, T)],
) -> Option<(CoreAlgorithmStmtId, CoreTermId, &'a T)> {
    let algorithm = core.algorithms().get(algorithm_id)?;
    let [parameter] = algorithm.params.as_slice() else {
        return None;
    };
    let result = algorithm.result.as_ref()?;
    let guard = parameter.ty_guard?;
    core.formulas().get(guard)?;
    core.formulas().get(result.ty_guard?)?;
    let [(variable, environment_guard, value)] = environment else {
        return None;
    };
    if core.has_error_nodes()
        || !core.diagnostics().is_empty()
        || !algorithm.diagnostics.is_empty()
        || !algorithm.ghost_effects.is_empty()
        || parameter.role.as_str() != "parameter"
        || result.role.as_str() != "result"
        || parameter.var == result.var
        || *variable != parameter.var
        || *environment_guard != guard
    {
        return None;
    }
    let [statement_id] = algorithm.statements.as_slice() else {
        return None;
    };
    let statement = core.algorithm_statements().get(*statement_id)?;
    let CoreAlgorithmStmtKind::Return(Some(term_id)) = statement.kind else {
        return None;
    };
    if statement.owner != algorithm_id
        || !statement.diagnostics.is_empty()
        || core.terms().get(term_id)?.kind != CoreTermKind::Var(parameter.var)
    {
        return None;
    }
    Some((*statement_id, term_id, value))
}

/// Checks only the instantiated symbolic child `returns(a,a)` under `object(a)`.
/// VC authenticates the original relation projection and context association.
/// This supplies no E4 existential introduction, evidence or Proof adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "project the existing relation tuple without a single-use representation"
)]
pub fn check_instantiated_algorithm_returns(
    core: &CoreIr,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    witness: CoreTermId,
    context: &[CoreFormulaId],
) -> bool {
    let (algorithm_id, flow_id, statement_id, input, result) = target;
    let Some(algorithm) = core.algorithms().get(algorithm_id) else {
        return false;
    };
    let ([parameter], Some(output), [assumption]) = (
        algorithm.params.as_slice(),
        algorithm.result.as_ref(),
        context,
    ) else {
        return false;
    };
    if core.has_error_nodes()
        || !core.diagnostics().is_empty()
        || !algorithm.diagnostics.is_empty()
        || !algorithm.ghost_effects.is_empty()
        || parameter.role.as_str() != "parameter"
        || output.role.as_str() != "result"
        || parameter.var == output.var
        || input != (parameter.var, None)
        || result != input
        || parameter.ty_guard != Some(*assumption)
        || output
            .ty_guard
            .is_none_or(|id| core.formulas().get(id).is_none())
        || algorithm.statements.as_slice() != [statement_id]
        || core
            .terms()
            .get(witness)
            .is_none_or(|term| term.kind != CoreTermKind::Var(parameter.var))
    {
        return false;
    }
    let Some(CoreFormulaKind::TypePred { subject, ty }) = core
        .formulas()
        .get(*assumption)
        .map(|formula| &formula.kind)
    else {
        return false;
    };
    if ty.as_str() != "object"
        || core
            .terms()
            .get(*subject)
            .is_none_or(|term| term.kind != CoreTermKind::Var(parameter.var))
        || core
            .algorithm_statements()
            .get(statement_id)
            .is_none_or(|statement| {
                statement.owner != algorithm_id
                    || !statement.diagnostics.is_empty()
                    || statement.kind != CoreAlgorithmStmtKind::Return(Some(witness))
            })
    {
        return false;
    }
    // CFG rebuilding visits unrelated returns too. Refuse cyclic term graphs
    // before its recursive use collection, retaining the full CFG authentication.
    let mut parents = vec![Vec::new(); core.terms().len()];
    let mut remaining = vec![0; core.terms().len()];
    for (id, term) in core.terms().iter() {
        let children = match &term.kind {
            CoreTermKind::Apply { args, .. }
            | CoreTermKind::Tuple(args)
            | CoreTermKind::SetEnum(args)
            | CoreTermKind::Generated { args, .. } => args.as_slice(),
            CoreTermKind::Select { base, .. } => std::slice::from_ref(base),
            _ => &[],
        };
        remaining[id.index()] = children.len();
        for child in children {
            parents[child.index()].push(id.index());
        }
    }
    let mut ready = remaining
        .iter()
        .enumerate()
        .filter_map(|(id, count)| (*count == 0).then_some(id))
        .collect::<Vec<_>>();
    let mut visited = 0;
    while let Some(id) = ready.pop() {
        visited += 1;
        for parent in &parents[id] {
            remaining[*parent] -= 1;
            if remaining[*parent] == 0 {
                ready.push(*parent);
            }
        }
    }
    if visited != core.terms().len() {
        return false;
    }
    // CFG formula use collection also follows quantifier bodies and type guards.
    let mut parents = vec![Vec::new(); core.formulas().len()];
    let mut remaining = vec![0; core.formulas().len()];
    for (id, formula) in core.formulas().iter() {
        let children = match &formula.kind {
            CoreFormulaKind::Not(inner) => vec![*inner],
            CoreFormulaKind::And(items) | CoreFormulaKind::Or(items) => items.clone(),
            CoreFormulaKind::Implies {
                premise,
                conclusion,
            } => vec![*premise, *conclusion],
            CoreFormulaKind::Iff { left, right } => vec![*left, *right],
            CoreFormulaKind::Forall { binders, body }
            | CoreFormulaKind::Exists { binders, body } => binders
                .iter()
                .filter_map(|binder| binder.ty_guard)
                .chain(std::iter::once(*body))
                .collect(),
            _ => Vec::new(),
        };
        remaining[id.index()] = children.len();
        for child in children {
            parents[child.index()].push(id.index());
        }
    }
    let mut ready = remaining
        .iter()
        .enumerate()
        .filter_map(|(id, count)| (*count == 0).then_some(id))
        .collect::<Vec<_>>();
    let mut visited = 0;
    while let Some(id) = ready.pop() {
        visited += 1;
        for parent in &parents[id] {
            remaining[*parent] -= 1;
            if remaining[*parent] == 0 {
                ready.push(*parent);
            }
        }
    }
    if visited != core.formulas().len() {
        return false;
    }
    // Only structural bodies followed by CFG rebuilding are containment edges.
    // For* metadata is not traversed; CFG loop backedges are not Core containment.
    let mut parents = vec![Vec::new(); core.algorithm_statements().len()];
    let mut remaining = vec![0; core.algorithm_statements().len()];
    for (id, statement) in core.algorithm_statements().iter() {
        let children = match &statement.kind {
            CoreAlgorithmStmtKind::If {
                then_body,
                else_body,
                ..
            } => then_body.iter().chain(else_body).copied().collect(),
            CoreAlgorithmStmtKind::While { body, .. } => body.clone(),
            CoreAlgorithmStmtKind::Match { arms, .. } => arms
                .iter()
                .flat_map(|arm| arm.body.iter().copied())
                .collect(),
            _ => Vec::new(),
        };
        remaining[id.index()] = children.len();
        for child in children {
            parents[child.index()].push(id.index());
        }
    }
    let mut ready = remaining
        .iter()
        .enumerate()
        .filter_map(|(id, count)| (*count == 0).then_some(id))
        .collect::<Vec<_>>();
    let mut visited = 0;
    while let Some(id) = ready.pop() {
        visited += 1;
        for parent in &parents[id] {
            remaining[*parent] -= 1;
            if remaining[*parent] == 0 {
                ready.push(*parent);
            }
        }
    }
    if visited != core.algorithm_statements().len() {
        return false;
    }
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    cfg.flow_map.get(&algorithm_id) == Some(&flow_id)
        && cfg
            .flows
            .get(flow_id)
            .is_some_and(|flow| flow.algorithm == algorithm_id)
}

/// Checks `forall r. returns(a,r) implies object(r)` under the original `object(a)`.
/// The immutable parameter and sole `Return(Var(a))` fix every returned value.
/// This boolean grants no native evidence, Proof adoption or other E1 prerequisite.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "project the original relation and conclusion without a single-use representation"
)]
pub fn check_algorithm_return_typing(
    core: &CoreIr,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    conclusion: ((CoreVarId, Option<CoreAlgorithmStmtId>), &str),
    context: &[CoreFormulaId],
) -> bool {
    let (algorithm_id, flow, statement, input, result) = target;
    let Some(output) = core
        .algorithms()
        .get(algorithm_id)
        .and_then(|algorithm| algorithm.result.as_ref())
    else {
        return false;
    };
    let Some(CoreFormulaKind::TypePred { subject, ty }) = output
        .ty_guard
        .and_then(|guard| core.formulas().get(guard))
        .map(|formula| &formula.kind)
    else {
        return false;
    };
    let Some(CoreAlgorithmStmtKind::Return(Some(witness))) = core
        .algorithm_statements()
        .get(statement)
        .map(|statement| &statement.kind)
    else {
        return false;
    };
    result == (binder, None)
        && binder != input.0
        && conclusion == (result, "object")
        && ty.as_str() == "object"
        && core
            .terms()
            .get(*subject)
            .is_some_and(|term| term.kind == CoreTermKind::Var(output.var))
        // Reuse only the exact sole-return profile/guard/CFG validation. Typing
        // follows from that body's semantics, independently of E4 existence.
        && check_instantiated_algorithm_returns(
            core,
            (algorithm_id, flow, statement, input, input),
            *witness,
            context,
        )
}

/// Reports the Kernel-owned typing rule schema only after checking these inputs.
/// The scalar grants no Proof policy eligibility or adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original typing projections without a single-use representation"
)]
pub fn check_algorithm_return_typing_schema(
    core: &CoreIr,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    conclusion: ((CoreVarId, Option<CoreAlgorithmStmtId>), &str),
    context: &[CoreFormulaId],
) -> Option<u16> {
    check_algorithm_return_typing(core, target, binder, conclusion, context).then_some(1)
}

/// Checks original `forall r,s. (returns(a,r) & returns(a,s)) implies r=s`.
/// Immutable parameter/sole-Return semantics fix both results under `object(a)`.
/// This boolean supplies no native typing prerequisite, evidence or Proof adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "project original relations and equality without a single-use representation"
)]
pub fn check_algorithm_return_single_valuedness(
    core: &CoreIr,
    targets: [(
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ); 2],
    binders: [CoreVarId; 2],
    conclusion: [(CoreVarId, Option<CoreAlgorithmStmtId>); 2],
    context: &[CoreFormulaId],
) -> bool {
    let [
        (algorithm, flow, statement, input, left),
        (other, other_flow, other_statement, other_input, right),
    ] = targets;
    let Some(CoreAlgorithmStmtKind::Return(Some(witness))) = core
        .algorithm_statements()
        .get(statement)
        .map(|statement| &statement.kind)
    else {
        return false;
    };
    (algorithm, flow, statement, input) == (other, other_flow, other_statement, other_input)
        && binders[0] != binders[1]
        && !binders.contains(&input.0)
        && [left, right] == binders.map(|var| (var, None))
        && conclusion == [left, right]
        // Reuse structural validation only; each return is the immutable input,
        // independently of result typing, ensures or E4 existence.
        && check_instantiated_algorithm_returns(
            core,
            (algorithm, flow, statement, input, input),
            *witness,
            context,
        )
}

/// Reports the Kernel-owned single-valuedness rule schema only after checking these inputs.
/// The scalar grants no native typing prerequisite, Proof policy eligibility or adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original single-valuedness projections without a single-use representation"
)]
pub fn check_algorithm_return_single_valuedness_schema(
    core: &CoreIr,
    targets: [(
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ); 2],
    binders: [CoreVarId; 2],
    conclusion: [(CoreVarId, Option<CoreAlgorithmStmtId>); 2],
    context: &[CoreFormulaId],
) -> Option<u16> {
    check_algorithm_return_single_valuedness(core, targets, binders, conclusion, context)
        .then_some(1)
}

/// Checks `exists r.returns(a,r)` by deriving and checking its exact child.
/// The child rule fixes the witness to `Var(a)` and the context to `object(a)`;
/// requiring `r != a` therefore also excludes free occurrence in that context.
/// This boolean supplies no native evidence or Proof adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "project the existing relation tuple without a single-use representation"
)]
pub fn check_algorithm_returns_existential(
    core: &CoreIr,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    witness: CoreTermId,
    context: &[CoreFormulaId],
) -> bool {
    let (algorithm, flow, statement, input, result) = target;
    result == (binder, None)
        && binder != input.0
        && check_instantiated_algorithm_returns(
            core,
            (algorithm, flow, statement, input, input),
            witness,
            context,
        )
}

/// A checked `exists r.returns(a,r)` under the retained Core context.
/// Only checked existential rules can construct this immutable result.
#[expect(
    clippy::type_complexity,
    reason = "retain the original relation tuple without a single-use representation"
)]
pub struct AlgorithmReturnsExistentialCheck<'core> {
    core: &'core CoreIr,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    witness: CoreTermId,
    context: [CoreFormulaId; 1],
}

impl<'core> AlgorithmReturnsExistentialCheck<'core> {
    /// Schema of this Kernel-owned positive existential rule.
    #[must_use]
    pub const fn checker_schema_version(&self) -> u16 {
        1
    }

    #[must_use]
    pub const fn core(&self) -> &'core CoreIr {
        self.core
    }

    #[must_use]
    #[expect(
        clippy::type_complexity,
        reason = "project the checked original relation tuple without a parallel representation"
    )]
    pub const fn target(
        &self,
    ) -> (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ) {
        self.target
    }

    #[must_use]
    pub const fn witness(&self) -> CoreTermId {
        self.witness
    }

    #[must_use]
    pub const fn context(&self) -> &[CoreFormulaId] {
        &self.context
    }
}

/// Checks and retains the original AlgorithmReturns existential in the same call.
/// The target's result variable retains the checked existential binder.
#[expect(
    clippy::type_complexity,
    reason = "retain the existing existential rule inputs without a single-use representation"
)]
pub fn check_algorithm_returns_existential_result<'core>(
    core: &'core CoreIr,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    witness: CoreTermId,
    context: &[CoreFormulaId],
) -> Option<AlgorithmReturnsExistentialCheck<'core>> {
    if !check_algorithm_returns_existential(core, target, binder, witness, context) {
        return None;
    }
    let [assumption] = context else {
        return None;
    };
    Some(AlgorithmReturnsExistentialCheck {
        core,
        target,
        witness,
        context: [*assumption],
    })
}

/// Checks the original formal existential at an authenticated unary call join.
/// Atomic object guards permit only formal-to-actual variable transport.
#[expect(
    clippy::type_complexity,
    reason = "retain the existing request and relation without a parallel representation"
)]
pub fn check_unary_child_returns_existential_result<'core>(
    core: &'core CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    witness: CoreTermId,
    context: &[CoreFormulaId],
) -> Option<AlgorithmReturnsExistentialCheck<'core>> {
    let callee = core.algorithms().get(request.callee)?;
    let caller = core.algorithms().get(request.caller)?;
    let ([formal], [actual], [returned], [assumption]) = (
        callee.params.as_slice(),
        caller.params.as_slice(),
        callee.statements.as_slice(),
        context,
    ) else {
        return None;
    };
    let callee_result = callee.result.as_ref()?;
    let caller_result = caller.result.as_ref()?;
    let statement = core.algorithm_statements().get(request.statement)?;
    let CoreAlgorithmStmtKind::Return(Some(formal_witness)) =
        core.algorithm_statements().get(*returned)?.kind
    else {
        return None;
    };
    // This unchanged rule also validates the complete CFG and rejects cycles,
    // including unrelated algorithms, before any CFG rebuilding here.
    check_algorithm_returns_existential_result(
        core,
        (
            request.callee,
            target.1,
            *returned,
            (formal.var, None),
            (binder, None),
        ),
        binder,
        formal_witness,
        &[formal.ty_guard?],
    )?;
    if request.callee == request.caller
        || target
            != (
                request.callee,
                target.1,
                *returned,
                (actual.var, None),
                (binder, None),
            )
        || request.formal != formal.var
        || request.callee_result != callee_result.var
        || request.caller_result != caller_result.var
        || witness != request.actual
        || actual.ty_guard != Some(*assumption)
        || actual.role.as_str() != "parameter"
        || caller_result.role.as_str() != "result"
        || !caller.diagnostics.is_empty()
        || !caller.ghost_effects.is_empty()
        || caller.statements.as_slice() != [request.statement]
        || statement.owner != request.caller
        || !statement.diagnostics.is_empty()
        || statement.kind != CoreAlgorithmStmtKind::Return(Some(request.application))
        || core.terms().get(witness)?.kind != CoreTermKind::Var(actual.var)
        || !matches!(&core.terms().get(request.application)?.kind,
            CoreTermKind::Apply { functor, args } if *functor == callee.symbol && args.as_slice() == [witness])
    {
        return None;
    }
    let variables = [formal.var, actual.var, callee_result.var, caller_result.var];
    if variables.into_iter().collect::<BTreeSet<_>>().len() != 4
        || core
            .algorithms()
            .iter()
            .flat_map(|(_, algorithm)| algorithm.params.iter().chain(algorithm.result.iter()))
            .any(|slot| slot.var.index() >= binder.index())
        || core.terms().iter().any(|(_, term)| {
            matches!(term.kind, CoreTermKind::Var(var) if var.index() >= binder.index())
        })
    {
        return None;
    }
    for slot in [actual, callee_result, caller_result] {
        let CoreFormulaKind::TypePred { subject, ty } = &core.formulas().get(slot.ty_guard?)?.kind
        else {
            return None;
        };
        if ty.as_str() != "object"
            || core.terms().get(*subject)?.kind != CoreTermKind::Var(slot.var)
        {
            return None;
        }
    }
    Some(AlgorithmReturnsExistentialCheck {
        core,
        target,
        witness,
        context: [*assumption],
    })
}

/// Composes the bounded caller Return/Apply with exact same-Core child evidence.
/// This supplies no Proof caller association, policy eligibility or adoption.
#[expect(
    clippy::type_complexity,
    reason = "reuse the checked existential relation without a parallel representation"
)]
pub fn check_unary_caller_returns_existential_result<'core>(
    core: &'core CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    child: &AlgorithmReturnsExistentialCheck<'core>,
    context: &[CoreFormulaId],
) -> Option<AlgorithmReturnsExistentialCheck<'core>> {
    if !std::ptr::eq(core, child.core)
        || context != child.context
        || target.3 != child.target.3
        || target.4 != child.target.4
    {
        return None;
    }
    // Revalidate the whole child/request join and cycles before CFG rebuilding.
    check_unary_child_returns_existential_result(
        core,
        request,
        child.target,
        child.target.4.0,
        child.witness,
        &child.context,
    )?;
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    if target.0 != request.caller
        || cfg.flow_map.get(&request.caller) != Some(&target.1)
        || target.2 != request.statement
    {
        return None;
    }
    Some(AlgorithmReturnsExistentialCheck {
        core,
        target,
        witness: child.witness,
        context: child.context,
    })
}

/// Checks universal caller result typing under only the original object-input guard.
/// Every child return is its immutable formal, instantiated by the caller actual;
/// the caller returns exactly that child's result. Hence every returned result
/// has the actual's object type, independently of any existential witness.
/// This boolean supplies no source authentication, Proof authority or other E1 duty.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original typing projections without a single-use representation"
)]
pub fn check_unary_caller_return_typing(
    core: &CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    callee_flow: mizar_core::control_flow::ControlFlowId,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    conclusion: ((CoreVarId, Option<CoreAlgorithmStmtId>), &str),
    context: &[CoreFormulaId],
) -> bool {
    let Some(callee) = core.algorithms().get(request.callee) else {
        return false;
    };
    let [returned] = callee.statements.as_slice() else {
        return false;
    };
    if target.4 != (binder, None) || conclusion != (target.4, "object") {
        return false;
    }
    // Reuse exact body/guard/slot validation, not the existential proposition.
    // It also checks global cycles before the recursive CFG builder below.
    if check_unary_child_returns_existential_result(
        core,
        request,
        (request.callee, callee_flow, *returned, target.3, target.4),
        binder,
        request.actual,
        context,
    )
    .is_none()
    {
        return false;
    }
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    target.0 == request.caller
        && target.2 == request.statement
        && cfg.flow_map.get(&request.caller) == Some(&target.1)
        && cfg
            .flows
            .get(target.1)
            .is_some_and(|flow| flow.algorithm == request.caller)
}

/// Checks caller `forall r. returns(actual,r) implies r=actual`.
/// Exact child/caller bodies return the immutable actual in every execution.
/// No ensures, existential witness or function equation is assumed; this boolean
/// supplies no source authentication, schema reporting or Proof authority.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original relation and equality without a single-use representation"
)]
pub fn check_unary_caller_return_postcondition(
    core: &CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    callee_flow: mizar_core::control_flow::ControlFlowId,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    conclusion: [(CoreVarId, Option<CoreAlgorithmStmtId>); 2],
    context: &[CoreFormulaId],
) -> bool {
    // Reuse the whole structural check, not its typing proposition as a premise.
    conclusion == [target.4, target.3]
        && check_unary_caller_return_typing(
            core,
            request,
            callee_flow,
            target,
            binder,
            (target.4, "object"),
            context,
        )
}

/// Reports the Kernel-owned caller postcondition schema only after checking these inputs.
/// The scalar grants no Proof authority or adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original caller postcondition projections without a single-use representation"
)]
pub fn check_unary_caller_return_postcondition_schema(
    core: &CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    callee_flow: mizar_core::control_flow::ControlFlowId,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    conclusion: [(CoreVarId, Option<CoreAlgorithmStmtId>); 2],
    context: &[CoreFormulaId],
) -> Option<u16> {
    check_unary_caller_return_postcondition(
        core,
        request,
        callee_flow,
        target,
        binder,
        conclusion,
        context,
    )
    .then_some(1)
}

/// Checks caller `forall r,s. (returns(actual,r) & returns(actual,s)) implies r=s`.
/// Both executions return the immutable actual through the exact child Return/Apply.
/// This boolean supplies no source authentication, schema or Proof authority.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original relations and equality without a single-use representation"
)]
pub fn check_unary_caller_return_single_valuedness(
    core: &CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    callee_flow: mizar_core::control_flow::ControlFlowId,
    targets: [(
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ); 2],
    binders: [CoreVarId; 2],
    conclusion: [(CoreVarId, Option<CoreAlgorithmStmtId>); 2],
    context: &[CoreFormulaId],
) -> bool {
    let [left, right] = targets;
    if (left.0, left.1, left.2, left.3) != (right.0, right.1, right.2, right.3)
        || binders[0] == binders[1]
        || [left.4, right.4] != binders.map(|var| (var, None))
        || conclusion != [left.4, right.4]
    {
        return false;
    }
    let Some(callee) = core.algorithms().get(request.callee) else {
        return false;
    };
    let [returned] = callee.statements.as_slice() else {
        return false;
    };
    // Reuse body/guard/slot validation for each fresh binder, not the existential
    // proposition. Global cycles are rejected before recursive CFG rebuilding.
    for target in targets {
        if check_unary_child_returns_existential_result(
            core,
            request,
            (request.callee, callee_flow, *returned, target.3, target.4),
            target.4.0,
            request.actual,
            context,
        )
        .is_none()
        {
            return false;
        }
    }
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    left.0 == request.caller
        && left.2 == request.statement
        && cfg.flow_map.get(&request.caller) == Some(&left.1)
        && cfg
            .flows
            .get(left.1)
            .is_some_and(|flow| flow.algorithm == request.caller)
}

/// Reports the Kernel-owned caller single-valuedness schema after checking these inputs.
/// The scalar grants no Proof policy eligibility or adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original relations and equality without a single-use representation"
)]
pub fn check_unary_caller_return_single_valuedness_schema(
    core: &CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    callee_flow: mizar_core::control_flow::ControlFlowId,
    targets: [(
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ); 2],
    binders: [CoreVarId; 2],
    conclusion: [(CoreVarId, Option<CoreAlgorithmStmtId>); 2],
    context: &[CoreFormulaId],
) -> Option<u16> {
    check_unary_caller_return_single_valuedness(
        core,
        request,
        callee_flow,
        targets,
        binders,
        conclusion,
        context,
    )
    .then_some(1)
}

/// Reports the Kernel-owned caller typing schema only after checking these inputs.
/// The scalar grants no Proof policy eligibility or adoption.
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "reuse the original caller typing projections without a single-use representation"
)]
pub fn check_unary_caller_return_typing_schema(
    core: &CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    callee_flow: mizar_core::control_flow::ControlFlowId,
    target: (
        CoreAlgorithmId,
        mizar_core::control_flow::ControlFlowId,
        CoreAlgorithmStmtId,
        (CoreVarId, Option<CoreAlgorithmStmtId>),
        (CoreVarId, Option<CoreAlgorithmStmtId>),
    ),
    binder: CoreVarId,
    conclusion: ((CoreVarId, Option<CoreAlgorithmStmtId>), &str),
    context: &[CoreFormulaId],
) -> Option<u16> {
    check_unary_caller_return_typing(
        core,
        request,
        callee_flow,
        target,
        binder,
        conclusion,
        context,
    )
    .then_some(1)
}

/// A checked `exists r.object(r)` under the retained Core context.
/// Construction is private and performs bounded existential introduction.
pub struct ObjectInhabitationCheck<'core> {
    core: &'core CoreIr,
    binder: CoreVarId,
    context: [CoreFormulaId; 1],
}

impl<'core> ObjectInhabitationCheck<'core> {
    /// Schema of this Kernel-owned positive existential-introduction rule.
    #[must_use]
    pub const fn checker_schema_version(&self) -> u16 {
        1
    }

    #[must_use]
    pub const fn core(&self) -> &'core CoreIr {
        self.core
    }

    #[must_use]
    pub const fn binder(&self) -> CoreVarId {
        self.binder
    }

    #[must_use]
    pub const fn context(&self) -> &[CoreFormulaId] {
        &self.context
    }
}

/// Checks atomic object-witness introduction under one typed-input assumption.
/// The caller authenticates the target projection and original context association.
/// Success supplies no evidence, request acceptance or proof adoption.
pub fn check_object_inhabitation_witness(
    core: &CoreIr,
    target: (CoreVarId, CoreVarId, &str),
    witness: CoreTermId,
    child: CoreFormulaId,
    context: &[CoreFormulaId],
) -> bool {
    check_object_inhabitation_result(core, target, witness, child, context).is_some()
}

/// Checks and retains the fixed object existential and its exact Core context.
/// This native result has no SAT evidence or Proof acceptance/policy meaning.
pub fn check_object_inhabitation_result<'core>(
    core: &'core CoreIr,
    target: (CoreVarId, CoreVarId, &str),
    witness: CoreTermId,
    child: CoreFormulaId,
    context: &[CoreFormulaId],
) -> Option<ObjectInhabitationCheck<'core>> {
    let (binder, body_variable, ty) = target;
    let [assumption] = context else {
        return None;
    };
    let Some(CoreTermKind::Var(variable)) = core.terms().get(witness).map(|term| &term.kind) else {
        return None;
    };
    if body_variable != binder || ty != "object" || *variable == binder {
        return None;
    }
    [child, *assumption]
        .into_iter()
        .all(|formula| {
            let Some(CoreFormulaKind::TypePred { subject, ty }) =
                core.formulas().get(formula).map(|formula| &formula.kind)
            else {
                return false;
            };
            ty.as_str() == "object"
                && core
                    .terms()
                    .get(*subject)
                    .is_some_and(|term| term.kind == CoreTermKind::Var(*variable))
        })
        .then_some(ObjectInhabitationCheck {
            core,
            binder,
            context: [*assumption],
        })
}

pub fn check_kernel_batch(inputs: &[KernelCheckInput<'_>]) -> Vec<KernelCheckResult> {
    let mut results: Vec<(usize, KernelCheckResult)> = inputs
        .iter()
        .copied()
        .enumerate()
        .map(|(input_order, input)| (input_order, check_kernel_certificate(input)))
        .collect();
    results.sort_by(|(left_order, left), (right_order, right)| {
        left.target_vc_fingerprint
            .cmp(&right.target_vc_fingerprint)
            .then_with(|| left_order.cmp(right_order))
    });
    results.into_iter().map(|(_, result)| result).collect()
}

/// Kernel-checked finite-record obligations on this exact Core instance.
/// Source association and current-policy adoption remain owned by Proof.
pub struct FiniteStructureCheck<'core> {
    core: &'core CoreIr,
    goals: Vec<mizar_core::core_ir::ObligationSeedId>,
    foundation: mizar_session::Hash,
}

impl FiniteStructureCheck<'_> {
    /// Returns the exact checked Core, without granting source association.
    #[must_use]
    pub const fn core(&self) -> &CoreIr {
        self.core
    }
    /// Returns the actual native checking schema.
    #[must_use]
    pub const fn checker_schema_version(&self) -> u16 {
        1
    }
    /// Returns the checked original obligation identities.
    #[must_use]
    pub fn goals(&self) -> &[mizar_core::core_ir::ObligationSeedId] {
        &self.goals
    }
    /// Returns the authenticated processor TG basis used by the derived rule.
    #[must_use]
    pub const fn foundation(&self) -> &mizar_session::Hash {
        &self.foundation
    }
}

fn builtin_tg_digest() -> Option<Hash> {
    mizar_resolve::resolved_ast::builtin_tg_interface().map(|(_, digest)| digest)
}

/// Checks the bounded constructive finite-record argument, never an axiom flag.
///
/// Every literal finite set exists by pairing and finite union (including the
/// empty set derived from separation). Extensionality identifies identical finite
/// sets. Kuratowski-pair injectivity makes a graph with distinct ground finite
/// keys functional; projection recovers its uniquely associated value. The rule
/// also uses a guarded unique-edge assumption from an explicitly defined guard.
/// It never concludes inequality of opaque values or uniqueness from fields alone.
pub fn check_finite_structure(core: &CoreIr) -> Option<FiniteStructureCheck<'_>> {
    use mizar_core::core_ir::{ObligationSeedKind as K, ObligationSeedStatus};
    let foundation = builtin_tg_digest()?;
    if core.has_error_nodes()
        || !core.diagnostics().is_empty()
        || core.obligation_seeds().is_empty()
    {
        return None;
    }
    let mut goals = Vec::new();
    for (id, seed) in core.obligation_seeds().iter() {
        if seed.status != ObligationSeedStatus::Active
            || !seed.diagnostics.is_empty()
            || !matches!(
                seed.kind,
                K::TheoremProof | K::DefinitionCorrectness | K::CheckerInitial
            )
        {
            return None;
        }
        let mut check = FiniteRecordDerivation::new(core);
        for context in &seed.context {
            check.assume(*context, &BTreeMap::new(), 0)?;
        }
        check.prove(seed.goal?, &BTreeMap::new(), 0)?;
        goals.push(id);
    }
    Some(FiniteStructureCheck {
        core,
        goals,
        foundation,
    })
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum FiniteRecordValue {
    Variable(mizar_core::core_ir::CoreVarId),
    Set(Vec<usize>),
    Select(usize, usize),
}

struct FiniteRecordDerivation<'a> {
    core: &'a CoreIr,
    values: Vec<FiniteRecordValue>,
    ground_values: Vec<bool>,
    interned: BTreeMap<FiniteRecordValue, usize>,
    literals: BTreeMap<mizar_core::core_ir::CoreTermId, Option<usize>>,
    defined: BTreeSet<(usize, usize)>,
    guards: BTreeSet<(mizar_core::core_ir::CoreDefinitionId, usize)>,
    predicates: BTreeSet<(mizar_core::core_ir::CoreFormulaId, Vec<usize>)>,
    equalities: BTreeSet<(usize, usize)>,
}

// Kuratowski injectivity. Given the singleton member and the other
// member of {{x},{x,y}}, recover x and y. The diagonal has one member.
fn pair_coordinates<'a, T: Eq>(one: &'a [T], two: &'a [T]) -> Option<(&'a T, &'a T)> {
    let [x] = one else { return None };
    match two {
        [y] if x == y => Some((x, y)),
        [a, b] if x == a => Some((x, b)),
        [a, b] if x == b => Some((x, a)),
        _ => None,
    }
}

impl<'a> FiniteRecordDerivation<'a> {
    fn new(core: &'a CoreIr) -> Self {
        Self {
            core,
            values: Vec::new(),
            ground_values: Vec::new(),
            interned: BTreeMap::new(),
            literals: BTreeMap::new(),
            defined: BTreeSet::new(),
            guards: BTreeSet::new(),
            predicates: BTreeSet::new(),
            equalities: BTreeSet::new(),
        }
    }
    fn intern(&mut self, value: FiniteRecordValue) -> usize {
        if let Some(index) = self.interned.get(&value) {
            return *index;
        }
        let ground = match &value {
            FiniteRecordValue::Set(children) => {
                children.iter().all(|child| self.ground_values[*child])
            }
            _ => false,
        };
        let index = self.values.len();
        self.interned.insert(value.clone(), index);
        self.values.push(value);
        self.ground_values.push(ground);
        index
    }
    fn set(&mut self, mut values: Vec<usize>) -> usize {
        values.sort_unstable();
        values.dedup();
        self.intern(FiniteRecordValue::Set(values))
    }
    fn literal(&mut self, term: mizar_core::core_ir::CoreTermId) -> Option<usize> {
        if let Some(value) = self.literals.get(&term) {
            return *value;
        }
        self.literals.insert(term, None);
        let value = match &self.core.terms().get(term)?.kind {
            CoreTermKind::SetEnum(children) => {
                let mut values = Vec::new();
                for child in children {
                    values.push(self.literal(*child)?);
                }
                Some(self.set(values))
            }
            _ => None,
        };
        self.literals.insert(term, value);
        value
    }
    fn pair_parts(&self, value: usize) -> Option<(usize, usize)> {
        let FiniteRecordValue::Set(outer) = &self.values[value] else {
            return None;
        };
        if outer.len() == 1 {
            let FiniteRecordValue::Set(inner) = &self.values[outer[0]] else {
                return None;
            };
            return pair_coordinates(inner, inner).map(|(a, b)| (*a, *b));
        }
        if outer.len() != 2 {
            return None;
        }
        for (singleton, doubleton) in [(outer[0], outer[1]), (outer[1], outer[0])] {
            let (FiniteRecordValue::Set(singleton), FiniteRecordValue::Set(doubleton)) =
                (&self.values[singleton], &self.values[doubleton])
            else {
                continue;
            };
            if let Some((first, second)) = pair_coordinates(singleton, doubleton) {
                return Some((*first, *second));
            }
        }
        None
    }
    fn ground(&self, value: usize) -> bool {
        self.ground_values[value]
    }
    fn project(&mut self, base: usize, key: usize) -> Option<usize> {
        if !self.ground(key) {
            return None;
        }
        if let FiniteRecordValue::Set(elements) = &self.values[base] {
            let mut keys = BTreeSet::new();
            let mut selected = None;
            for element in elements {
                let (candidate, value) = self.pair_parts(*element)?;
                // Distinct syntax is insufficient for opaque keys. Only closed
                // finite sets have decidable inequality in this bounded rule.
                if !self.ground(candidate) || !keys.insert(candidate) {
                    return None;
                }
                if candidate == key {
                    selected = Some(value);
                }
            }
            return selected;
        }
        self.defined
            .contains(&(base, key))
            .then(|| self.intern(FiniteRecordValue::Select(base, key)))
    }
    fn definition(
        &self,
        node: mizar_core::core_ir::CoreNodeRef,
    ) -> Option<mizar_core::core_ir::CoreDefinitionId> {
        use mizar_core::core_ir::CoreNodeRef;
        let symbol = match node {
            CoreNodeRef::Term(id) => match &self.core.terms().get(id)?.kind {
                CoreTermKind::Select { selector, .. } => selector,
                _ => return None,
            },
            CoreNodeRef::Formula(id) => match &self.core.formulas().get(id)?.kind {
                CoreFormulaKind::Atom { predicate, .. } => predicate,
                _ => return None,
            },
            _ => return None,
        };
        let mut rows = self
            .core
            .definitions()
            .iter()
            .filter(|(_, row)| &row.symbol == symbol);
        let (id, _) = rows.next()?;
        rows.next().is_none().then_some(id)
    }
    fn raw_var(
        &self,
        term: mizar_core::core_ir::CoreTermId,
    ) -> Option<mizar_core::core_ir::CoreVarId> {
        match self.core.terms().get(term)?.kind {
            CoreTermKind::Var(var) => Some(var),
            _ => None,
        }
    }
    fn raw_pair(
        &self,
        term: mizar_core::core_ir::CoreTermId,
    ) -> Option<(
        mizar_core::core_ir::CoreTermId,
        mizar_core::core_ir::CoreTermId,
    )> {
        let CoreTermKind::SetEnum(outer) = &self.core.terms().get(term)?.kind else {
            return None;
        };
        let [singleton, doubleton] = outer.as_slice() else {
            return None;
        };
        let CoreTermKind::SetEnum(singleton) = &self.core.terms().get(*singleton)?.kind else {
            return None;
        };
        let CoreTermKind::SetEnum(doubleton) = &self.core.terms().get(*doubleton)?.kind else {
            return None;
        };
        let ([key], [same, value]) = (singleton.as_slice(), doubleton.as_slice()) else {
            return None;
        };
        (key == same).then_some((*key, *value))
    }
    fn field(&mut self, id: mizar_core::core_ir::CoreDefinitionId) -> Option<usize> {
        use mizar_core::core_ir::DefinitionBody;
        let row = self.core.definitions().get(id)?;
        let [x, y] = row.params.as_slice() else {
            return None;
        };
        if x.var == y.var || x.ty_guard.is_some() || y.ty_guard.is_some() {
            return None;
        }
        let DefinitionBody::Formula(body) = row.body else {
            return None;
        };
        let CoreFormulaKind::And(parts) = &self.core.formulas().get(body)?.kind else {
            return None;
        };
        let [edge, unique] = parts.as_slice() else {
            return None;
        };
        let CoreFormulaKind::Membership { element, set } = self.core.formulas().get(*edge)?.kind
        else {
            return None;
        };
        let (key, value) = self.raw_pair(element)?;
        if self.raw_var(set)? != x.var || self.raw_var(value)? != y.var {
            return None;
        }
        let CoreFormulaKind::Forall { binders, body } = &self.core.formulas().get(*unique)?.kind
        else {
            return None;
        };
        let [w] = binders.as_slice() else {
            return None;
        };
        if w.var == x.var || w.var == y.var || w.ty_guard.is_some() {
            return None;
        }
        let CoreFormulaKind::Implies {
            premise,
            conclusion,
        } = self.core.formulas().get(*body)?.kind
        else {
            return None;
        };
        let CoreFormulaKind::Membership { element, set } = self.core.formulas().get(premise)?.kind
        else {
            return None;
        };
        let (same, other) = self.raw_pair(element)?;
        let CoreFormulaKind::Equals { left, right } = self.core.formulas().get(conclusion)?.kind
        else {
            return None;
        };
        if self.raw_var(set)? != x.var
            || self.raw_var(other)? != w.var
            || self.raw_var(left)? != w.var
            || self.raw_var(right)? != y.var
        {
            return None;
        }
        let key = self.literal(key)?;
        (self.literal(same)? == key).then_some(key)
    }
    fn normalize(
        &mut self,
        term: mizar_core::core_ir::CoreTermId,
        env: &BTreeMap<mizar_core::core_ir::CoreVarId, usize>,
        depth: usize,
    ) -> Option<usize> {
        use mizar_core::core_ir::DefinitionBody;
        if depth > 64 {
            return None;
        }
        if let Some(value) = self.literal(term) {
            return Some(value);
        }
        match &self.core.terms().get(term)?.kind {
            CoreTermKind::Var(var) => Some(
                env.get(var)
                    .copied()
                    .unwrap_or_else(|| self.intern(FiniteRecordValue::Variable(*var))),
            ),
            CoreTermKind::SetEnum(children) => {
                let mut values = Vec::new();
                for child in children {
                    values.push(self.normalize(*child, env, depth + 1)?);
                }
                Some(self.set(values))
            }
            CoreTermKind::Select { base, .. } => {
                let base = self.normalize(*base, env, depth + 1)?;
                let id = self.definition(mizar_core::core_ir::CoreNodeRef::Term(term))?;
                if let Some(key) = self.field(id) {
                    return self.project(base, key);
                }
                // Bounded concrete equals-selector definitions only. An abstract
                // signature has no definition and supplies no selected value.
                let row = self.core.definitions().get(id)?;
                let [x, y] = row.params.as_slice() else {
                    return None;
                };
                let DefinitionBody::Formula(body) = row.body else {
                    return None;
                };
                let CoreFormulaKind::Equals { left, right } = self.core.formulas().get(body)?.kind
                else {
                    return None;
                };
                if x.var == y.var
                    || self.raw_var(left)? != y.var
                    || x.ty_guard.is_some()
                    || y.ty_guard.is_some()
                {
                    return None;
                }
                let CoreTermKind::Select { base: subject, .. } =
                    &self.core.terms().get(right)?.kind
                else {
                    return None;
                };
                if self.raw_var(*subject)? != x.var {
                    return None;
                }
                let field = self.definition(mizar_core::core_ir::CoreNodeRef::Term(right))?;
                let key = self.field(field)?;
                self.project(base, key)
            }
            _ => None,
        }
    }
    fn layout(
        &mut self,
        id: mizar_core::core_ir::CoreDefinitionId,
    ) -> Option<
        Vec<(
            usize,
            mizar_core::core_ir::CoreFormulaId,
            mizar_core::core_ir::CoreVarId,
        )>,
    > {
        use mizar_core::core_ir::DefinitionBody;
        let row = self.core.definitions().get(id)?;
        let [x] = row.params.as_slice() else {
            return None;
        };
        if x.ty_guard.is_some() {
            return None;
        }
        let DefinitionBody::Formula(body) = row.body else {
            return None;
        };
        let CoreFormulaKind::And(parts) = &self.core.formulas().get(body)?.kind else {
            return None;
        };
        if parts.len() % 2 != 0 {
            return None;
        }
        let mut fields = Vec::new();
        let mut keys = BTreeSet::new();
        for pair in parts.as_chunks::<2>().0 {
            let CoreFormulaKind::Atom { predicate, args } =
                &self.core.formulas().get(pair[0])?.kind
            else {
                return None;
            };
            let [subject, value] = args.as_slice() else {
                return None;
            };
            let CoreTermKind::Select { selector, base } = &self.core.terms().get(*value)?.kind
            else {
                return None;
            };
            if selector != predicate
                || self.raw_var(*subject)? != x.var
                || self.raw_var(*base)? != x.var
            {
                return None;
            }
            let field = self.definition(mizar_core::core_ir::CoreNodeRef::Term(*value))?;
            let key = self.field(field)?;
            if !keys.insert(key) {
                return None;
            }
            fields.push((key, pair[1], x.var));
        }
        Some(fields)
    }
    fn assume(
        &mut self,
        formula: mizar_core::core_ir::CoreFormulaId,
        env: &BTreeMap<mizar_core::core_ir::CoreVarId, usize>,
        depth: usize,
    ) -> Option<()> {
        if depth > 64 {
            return None;
        }
        match &self.core.formulas().get(formula)?.kind {
            CoreFormulaKind::Equals { left, right } => {
                let left = self.normalize(*left, env, 0)?;
                let right = self.normalize(*right, env, 0)?;
                self.equalities.insert((left.min(right), left.max(right)));
                Some(())
            }
            CoreFormulaKind::And(parts) => {
                for part in parts {
                    self.assume(*part, env, depth + 1)?;
                }
                Some(())
            }
            CoreFormulaKind::TypePred { subject, ty }
                if matches!(ty.as_str(), "set" | "object") =>
            {
                self.normalize(*subject, env, 0)?;
                Some(())
            }
            CoreFormulaKind::Atom { predicate, args } => {
                if let [subject, value] = args.as_slice() {
                    let id = self.definition(mizar_core::core_ir::CoreNodeRef::Formula(formula))?;
                    let key = self.field(id)?;
                    let CoreTermKind::Select { selector, base } =
                        &self.core.terms().get(*value)?.kind
                    else {
                        return None;
                    };
                    if selector != predicate {
                        return None;
                    }
                    let subject = self.normalize(*subject, env, 0)?;
                    if self.normalize(*base, env, 0)? != subject {
                        return None;
                    }
                    self.defined.insert((subject, key));
                    self.normalize(*value, env, 0)?;
                    return Some(());
                }
                if self
                    .definition(mizar_core::core_ir::CoreNodeRef::Formula(formula))
                    .is_none()
                {
                    let values = args
                        .iter()
                        .map(|term| self.normalize(*term, env, 0))
                        .collect::<Option<Vec<_>>>()?;
                    self.predicates.insert((formula, values));
                    return Some(());
                }
                let [subject] = args.as_slice() else {
                    return None;
                };
                let subject = self.normalize(*subject, env, 0)?;
                let id = self.definition(mizar_core::core_ir::CoreNodeRef::Formula(formula))?;
                if !self.guards.insert((id, subject)) {
                    return Some(());
                }
                let fields = self.layout(id)?;
                for (key, _, _) in &fields {
                    self.defined.insert((subject, *key));
                }
                for (_, guard, variable) in fields {
                    let mut env = env.clone();
                    env.insert(variable, subject);
                    self.assume(guard, &env, depth + 1)?;
                }
                Some(())
            }
            _ => None,
        }
    }
    fn prove(
        &mut self,
        formula: mizar_core::core_ir::CoreFormulaId,
        env: &BTreeMap<mizar_core::core_ir::CoreVarId, usize>,
        depth: usize,
    ) -> Option<()> {
        if depth > 64 {
            return None;
        }
        match &self.core.formulas().get(formula)?.kind {
            CoreFormulaKind::And(parts) => {
                for part in parts {
                    self.prove(*part, env, depth + 1)?;
                }
                Some(())
            }
            CoreFormulaKind::TypePred { subject, ty }
                if matches!(ty.as_str(), "set" | "object") =>
            {
                self.normalize(*subject, env, 0)?;
                Some(())
            }
            CoreFormulaKind::Equals { left, right } => {
                let left = self.normalize(*left, env, 0)?;
                let right = self.normalize(*right, env, 0)?;
                (left == right
                    || self
                        .equalities
                        .contains(&(left.min(right), left.max(right))))
                .then_some(())
            }
            CoreFormulaKind::Atom { predicate, args } => {
                if let [subject, value] = args.as_slice() {
                    let id = self.definition(mizar_core::core_ir::CoreNodeRef::Formula(formula))?;
                    let key = self.field(id)?;
                    let subject = self.normalize(*subject, env, 0)?;
                    let projected = self.project(subject, key)?;
                    return (self.normalize(*value, env, 0)? == projected).then_some(());
                }
                if self
                    .definition(mizar_core::core_ir::CoreNodeRef::Formula(formula))
                    .is_none()
                {
                    let values = args
                        .iter()
                        .map(|term| self.normalize(*term, env, 0))
                        .collect::<Option<Vec<_>>>()?;
                    return self
                        .predicates
                        .iter().any(|(assumed, observed)| observed == &values && matches!(
                            self.core.formulas().get(*assumed).map(|row| &row.kind),
                            Some(CoreFormulaKind::Atom { predicate: actual, .. }) if actual == predicate
                        ))
                        .then_some(());
                }
                let [subject] = args.as_slice() else {
                    return None;
                };
                let subject = self.normalize(*subject, env, 0)?;
                let id = self.definition(mizar_core::core_ir::CoreNodeRef::Formula(formula))?;
                if self.guards.contains(&(id, subject)) {
                    return Some(());
                }
                for (key, guard, variable) in self.layout(id)? {
                    self.project(subject, key)?;
                    let mut env = env.clone();
                    env.insert(variable, subject);
                    self.prove(guard, &env, depth + 1)?;
                }
                Some(())
            }
            _ => None,
        }
    }
}

pub fn check_kernel_evidence(input: KernelEvidenceCheckInput<'_>) -> KernelCheckResult {
    match check_kernel_evidence_inner(input) {
        Ok(result) => result,
        Err(rejection) => rejected_kernel_result(
            input.target_vc_fingerprint,
            Some(input.check_kind),
            *rejection,
        ),
    }
}

/// Returns the unchanged normal check result and its Kernel-owned rule schema.
/// Schema 1 is reported only on acceptance, independently of wire/profile versions.
/// The schema grants no source association, Proof policy eligibility or adoption.
#[must_use]
pub fn check_kernel_evidence_with_schema(
    input: KernelEvidenceCheckInput<'_>,
) -> (KernelCheckResult, Option<u16>) {
    let result = check_kernel_evidence(input);
    let schema = (result.status() == KernelCheckStatus::Accepted).then_some(1_u16);
    (result, schema)
}

pub fn check_kernel_evidence_batch(
    inputs: &[KernelEvidenceCheckInput<'_>],
) -> Vec<KernelCheckResult> {
    let mut results: Vec<(usize, KernelCheckResult)> = inputs
        .iter()
        .copied()
        .enumerate()
        .map(|(input_order, input)| (input_order, check_kernel_evidence(input)))
        .collect();
    results.sort_by(|(left_order, left), (right_order, right)| {
        left.target_vc_fingerprint
            .cmp(&right.target_vc_fingerprint)
            .then_with(|| left_order.cmp(right_order))
    });
    results.into_iter().map(|(_, result)| result).collect()
}

/// Prepare a generated-only proof obligation, without running either SAT route.
/// The caller must reconstruct the source handoff and match the complete candidate.
pub fn prepare_registration_sat(
    target: &TargetVcFingerprint,
    evidence: &ParsedKernelEvidence,
    context: &FormulaEvidenceContext,
) -> KernelCheckServiceResult<EncodedSatProblem> {
    let formulas = evidence.formulas();
    if evidence.schema_version() != 2
        || formulas.is_empty()
        || formulas
            .iter()
            .any(|row| !matches!(row.source, FormulaSource::GeneratedVcFact { .. }))
        || !context.imported_axioms().is_empty()
        || !context.imported_theorems().is_empty()
        || context.context_identity().is_none_or(|identity| {
            identity.entries().len() != formulas.len()
                || identity.entries().iter().any(|row| {
                    !matches!(
                        row.producer_formula_ref(),
                        KernelFormulaProducerRef::Generated(_)
                    )
                })
        })
    {
        return Err(rejection(
            target,
            RejectionDetail::MissingProvenance,
            RejectionLocation::new().with_field_path("registration.context"),
        ));
    }
    prepare_sat_problem(KernelEvidenceCheckInput {
        target_vc_fingerprint: target,
        evidence,
        formula_context: Some(context),
        check_kind: KernelEvidenceCheckKind::ProofObligation,
        policy: KernelCheckPolicy::default(),
        limits: KernelEvidenceCheckLimits::default(),
    })
    .map(|(problem, _)| problem)
}

fn prepare_sat_problem(
    input: KernelEvidenceCheckInput<'_>,
) -> KernelCheckServiceResult<(EncodedSatProblem, FormulaImportCheckReport)> {
    let mut budget = KernelPipelineBudget::new(input.limits.max_pipeline_steps);
    budget.step_target(input.target_vc_fingerprint, "target_vc")?;
    validate_evidence_target_binding(input)?;
    validate_evidence_goal_polarity(input)?;

    budget.step_target(input.target_vc_fingerprint, "formula_context")?;
    check_formula_context_identity(input)?;
    let formula_report = check_formula_imports(input)?;

    budget.step_target(input.target_vc_fingerprint, "sat_encoding")?;
    let encoded = encode_formula_evidence(
        input.evidence,
        &SatEncodingContext::v1().with_limits(input.limits.sat_encoding),
    )?;

    budget.step_target(input.target_vc_fingerprint, "sat_checker")?;
    Ok((encoded, formula_report))
}

fn check_kernel_evidence_inner(
    input: KernelEvidenceCheckInput<'_>,
) -> KernelCheckServiceResult<KernelCheckResult> {
    let (encoded, formula_report) = prepare_sat_problem(input)?;
    let sat_report = match check_sat_problem(
        &encoded,
        &SatCheckContext::v1().with_limits(input.limits.sat_checker),
    ) {
        SatCheckResult::Unsat(report) => report,
        SatCheckResult::Sat(_) => {
            return Err(rejection(
                input.target_vc_fingerprint,
                RejectionDetail::InvalidSatRefutation,
                RejectionLocation::new().with_field_path("sat_checker.satisfiable"),
            ));
        }
        SatCheckResult::Rejected(rejection) => return Err(Box::new(rejection)),
    };

    validate_report_record_total(
        input.target_vc_fingerprint,
        input.limits.max_report_records,
        ReportRecordCounts {
            imports: formula_report.checked_imports.len(),
            // Formula substitutions are validated during SAT encoding; they are
            // not materialized as legacy CheckedSubstitution report records.
            substitutions: 0,
            resolution_steps: 0,
            cluster_steps: 0,
            reduction_steps: 0,
            derived_facts: 0,
            used_axioms: formula_report.used_axioms.len(),
            final_goals: 1,
            rejections: 0,
        },
    )?;

    Ok(KernelCheckResult {
        target_vc_fingerprint: input.target_vc_fingerprint.clone(),
        status: KernelCheckStatus::Accepted,
        checked_imports: formula_report.checked_imports,
        checked_substitutions: Vec::new(),
        checked_resolution_steps: Vec::new(),
        checked_cluster_steps: Vec::new(),
        checked_reduction_steps: Vec::new(),
        checked_derived_facts: Vec::new(),
        sat_check_report: Some(sat_report),
        final_goal: None,
        evidence_check_kind: Some(input.check_kind),
        used_axioms: formula_report.used_axioms,
        policy_taint: formula_report.policy_taint,
        rejections: Vec::new(),
    })
}

fn validate_evidence_target_binding(
    input: KernelEvidenceCheckInput<'_>,
) -> KernelCheckServiceResult<()> {
    let evidence_target =
        TargetVcFingerprint::from_certificate_fingerprint(input.evidence.target_vc());
    if &evidence_target == input.target_vc_fingerprint {
        Ok(())
    } else {
        Err(rejection_with_category(
            input.target_vc_fingerprint,
            RejectionCategory::CertificateRejection,
            RejectionDetail::ContextMismatch,
            RejectionLocation::new().with_field_path("target_vc"),
        ))
    }
}

fn validate_evidence_goal_polarity(
    input: KernelEvidenceCheckInput<'_>,
) -> KernelCheckServiceResult<()> {
    let required = input.check_kind.required_goal_polarity();
    if input.evidence.final_goal().polarity == required {
        Ok(())
    } else {
        Err(rejection_with_category(
            input.target_vc_fingerprint,
            RejectionCategory::CertificateRejection,
            RejectionDetail::ContextMismatch,
            RejectionLocation::new()
                .with_final_goal()
                .with_field_path("final_goal.polarity"),
        ))
    }
}

fn check_formula_imports(
    input: KernelEvidenceCheckInput<'_>,
) -> KernelCheckServiceResult<FormulaImportCheckReport> {
    if let Some(context) = input.formula_context {
        let actual = context
            .imported_axioms()
            .len()
            .saturating_add(context.imported_theorems().len());
        if actual > input.limits.formula_context.max_imported_context_entries {
            return Err(rejection(
                input.target_vc_fingerprint,
                RejectionDetail::ResourceExhaustion,
                RejectionLocation::new().with_field_path("formula_context.imported_context_count"),
            ));
        }
        if let Some(identity) = context.context_identity() {
            let actual = identity.entries().len();
            if actual > input.limits.formula_context.max_context_identity_entries {
                return Err(rejection(
                    input.target_vc_fingerprint,
                    RejectionDetail::ResourceExhaustion,
                    RejectionLocation::new()
                        .with_field_path("formula_context.context_identity.entries"),
                ));
            }
        }
    }

    let mut checked = BTreeMap::new();
    for formula in input.evidence.formulas() {
        match &formula.source {
            FormulaSource::AcceptedImportedAxiom(source) => {
                let import = check_formula_import_source(
                    input,
                    ImportedFactNamespace::ImportedAxiom,
                    source,
                )?;
                checked
                    .entry((
                        ImportedFactNamespace::ImportedAxiom,
                        import.imported_fact_id,
                    ))
                    .or_insert(import);
            }
            FormulaSource::AcceptedImportedTheorem(source) => {
                let import = check_formula_import_source(
                    input,
                    ImportedFactNamespace::ImportedTheorem,
                    source,
                )?;
                checked
                    .entry((
                        ImportedFactNamespace::ImportedTheorem,
                        import.imported_fact_id,
                    ))
                    .or_insert(import);
            }
            FormulaSource::LocalHypothesis { .. }
            | FormulaSource::CitedPremise { .. }
            | FormulaSource::GeneratedVcFact { .. }
            | FormulaSource::PolicyBoundedBuiltin { .. } => {}
        }
    }

    let checked_imports = checked.into_values().collect::<Vec<_>>();
    let used_axioms = checked_imports
        .iter()
        .map(|import| UsedAxiom {
            namespace: import.namespace,
            imported_fact_id: import.imported_fact_id,
            statement_fingerprint: import.statement_fingerprint.clone(),
        })
        .collect::<Vec<_>>();
    let policy_taint = checked_imports.iter().any(|import| import.policy_taint);

    Ok(FormulaImportCheckReport {
        checked_imports,
        used_axioms,
        policy_taint,
    })
}

fn check_formula_context_identity(
    input: KernelEvidenceCheckInput<'_>,
) -> KernelCheckServiceResult<()> {
    let required = input
        .evidence
        .formulas()
        .iter()
        .filter(|formula| context_identity_source(&formula.source).is_some())
        .collect::<Vec<_>>();
    if required.is_empty() {
        return Ok(());
    }

    let context = checked_formula_context(input)?;
    let Some(identity) = context.context_identity() else {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::MissingProvenance,
            RejectionLocation::new().with_field_path("formula_context.context_identity"),
        ));
    };
    if identity.schema_version() != KERNEL_CONTEXT_IDENTITY_SCHEMA_VERSION {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::MissingProvenance,
            RejectionLocation::new().with_field_path("formula_context.context_identity.schema"),
        ));
    }
    if identity.target_vc() != input.target_vc_fingerprint {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::MissingProvenance,
            RejectionLocation::new().with_field_path("formula_context.context_identity.target_vc"),
        ));
    }
    validate_runtime_context_identity_limit(input, identity)?;
    if recompute_context_identity_hash(identity) != identity.context_identity_hash() {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::MissingProvenance,
            RejectionLocation::new().with_field_path("formula_context.context_identity.hash"),
        ));
    }

    for formula in required {
        match matching_context_identity_entries(identity, formula).as_slice() {
            [_] => {}
            [] => {
                return Err(rejection(
                    input.target_vc_fingerprint,
                    RejectionDetail::MissingProvenance,
                    RejectionLocation::new().with_field_path("formula.context_identity"),
                ));
            }
            [_, ..] => {
                return Err(rejection(
                    input.target_vc_fingerprint,
                    RejectionDetail::MissingProvenance,
                    RejectionLocation::new().with_field_path("formula.context_identity"),
                ));
            }
        }
    }
    Ok(())
}

fn validate_runtime_context_identity_limit(
    input: KernelEvidenceCheckInput<'_>,
    identity: &KernelContextIdentityPayload,
) -> KernelCheckServiceResult<()> {
    if identity.entries().len() > input.limits.formula_context.max_context_identity_entries {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::ResourceExhaustion,
            RejectionLocation::new().with_field_path("formula_context.context_identity.entries"),
        ));
    }
    Ok(())
}

fn matching_context_identity_entries<'a>(
    identity: &'a KernelContextIdentityPayload,
    formula: &crate::formula_evidence::FormulaEvidenceEntry,
) -> Vec<&'a KernelContextIdentityEntry> {
    let Some(source) = context_identity_source(&formula.source) else {
        return Vec::new();
    };
    identity
        .entries()
        .iter()
        .filter(|entry| {
            entry.source() == source
                && entry.formula_id() == formula.formula_id
                && entry.formula_fingerprint() == &formula.formula_fingerprint
        })
        .collect()
}

fn context_identity_source(source: &FormulaSource) -> Option<KernelContextIdentitySource> {
    match source {
        FormulaSource::LocalHypothesis { local_context_id } => {
            Some(KernelContextIdentitySource::LocalHypothesis {
                local_context_id: *local_context_id,
            })
        }
        FormulaSource::CitedPremise { local_context_id } => {
            Some(KernelContextIdentitySource::CitedPremise {
                local_context_id: *local_context_id,
            })
        }
        FormulaSource::GeneratedVcFact { vc_fact_id } => {
            Some(KernelContextIdentitySource::GeneratedVcFact {
                vc_fact_id: *vc_fact_id,
            })
        }
        FormulaSource::AcceptedImportedAxiom(_)
        | FormulaSource::AcceptedImportedTheorem(_)
        | FormulaSource::PolicyBoundedBuiltin { .. } => None,
    }
}

fn recompute_context_identity_hash(identity: &KernelContextIdentityPayload) -> Hash {
    stable_bridge_hash(
        KERNEL_CONTEXT_IDENTITY_HASH_DOMAIN,
        &context_identity_hash_input(identity),
    )
}

fn context_identity_hash_input(identity: &KernelContextIdentityPayload) -> Vec<u8> {
    let mut output = String::from("vc-kernel-context-identity-v1\n");
    writeln!(&mut output, "schema-version={}", identity.schema_version()).expect("write string");
    writeln!(
        &mut output,
        "target-vc={}",
        target_fingerprint_render(identity.target_vc())
    )
    .expect("write string");
    writeln!(
        &mut output,
        "canonical-evidence-hash={}",
        hex(identity.canonical_handoff_hash().as_bytes())
    )
    .expect("write string");
    writeln!(&mut output, "[entries]").expect("write string");
    for entry in identity.entries() {
        writeln!(
            &mut output,
            "source={}; formula-id={}; fingerprint={}; producer={}",
            context_identity_source_render(entry.source()),
            entry.formula_id(),
            fingerprint_render(entry.formula_fingerprint()),
            producer_ref_render(entry.producer_formula_ref())
        )
        .expect("write string");
    }
    output.into_bytes()
}

fn context_identity_source_render(source: KernelContextIdentitySource) -> String {
    match source {
        KernelContextIdentitySource::LocalHypothesis { local_context_id } => {
            format!("LocalHypothesis {{ local_context_id: {local_context_id} }}")
        }
        KernelContextIdentitySource::CitedPremise { local_context_id } => {
            format!("CitedPremise {{ local_context_id: {local_context_id} }}")
        }
        KernelContextIdentitySource::GeneratedVcFact { vc_fact_id } => {
            format!("GeneratedVcFact {{ vc_fact_id: {vc_fact_id} }}")
        }
    }
}

fn producer_ref_render(producer: KernelFormulaProducerRef) -> String {
    match producer {
        KernelFormulaProducerRef::Core(formula) => {
            format!("Core(CoreFormulaId({}))", formula.index())
        }
        KernelFormulaProducerRef::Generated(formula) => {
            format!("Generated(VcGeneratedFormulaId({}))", formula.index())
        }
    }
}

fn target_fingerprint_render(fingerprint: &TargetVcFingerprint) -> String {
    format!("{}:{}", fingerprint.algorithm_id, hex(&fingerprint.digest))
}

fn fingerprint_render(fingerprint: &Fingerprint) -> String {
    format!("{}:{}", fingerprint.algorithm_id, hex(&fingerprint.digest))
}

fn check_formula_import_source(
    input: KernelEvidenceCheckInput<'_>,
    namespace: ImportedFactNamespace,
    source: &ImportedFormulaSource,
) -> KernelCheckServiceResult<CheckedImportedFact> {
    let context = checked_formula_context(input)?;
    let evidence = lookup_formula_import(input.target_vc_fingerprint, context, namespace, source)?;
    let location = imported_location(evidence.imported_fact_id);
    validate_formula_import_projection(input, source, evidence, location.clone())?;
    validate_formula_import_status(input, source, evidence, location.clone())?;
    Ok(CheckedImportedFact {
        namespace,
        imported_fact_id: evidence.imported_fact_id,
        statement_fingerprint: evidence.statement_fingerprint.clone(),
        accepted_proof_status: evidence.accepted_proof_status,
        policy_taint: evidence.accepted_proof_status.policy_taint(),
    })
}

fn checked_formula_context<'a>(
    input: KernelEvidenceCheckInput<'a>,
) -> KernelCheckServiceResult<&'a FormulaEvidenceContext> {
    let location = RejectionLocation::new().with_field_path("formula_context");
    let Some(context) = input.formula_context else {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::MissingProvenance,
            location,
        ));
    };
    if context
        .provenance_fingerprint()
        .is_none_or(|fingerprint| fingerprint.is_empty())
    {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::MissingProvenance,
            location,
        ));
    }
    Ok(context)
}

fn lookup_formula_import<'a>(
    target: &TargetVcFingerprint,
    context: &'a FormulaEvidenceContext,
    namespace: ImportedFactNamespace,
    source: &ImportedFormulaSource,
) -> KernelCheckServiceResult<&'a FormulaImportedFactEvidence> {
    let entries = match namespace {
        ImportedFactNamespace::ImportedAxiom => context.imported_axioms(),
        ImportedFactNamespace::ImportedTheorem => context.imported_theorems(),
    };
    let mut matches = entries
        .iter()
        .filter(|entry| formula_import_identity_matches(entry, source));
    let Some(first) = matches.next() else {
        return Err(rejection(
            target,
            RejectionDetail::UnresolvedSymbol,
            RejectionLocation::new().with_field_path("formula.imported_source"),
        ));
    };
    if matches.next().is_some() {
        return Err(rejection(
            target,
            RejectionDetail::UnresolvedSymbol,
            RejectionLocation::new()
                .with_imported_fact_id(first.imported_fact_id)
                .with_field_path("formula.imported_source"),
        ));
    }
    Ok(first)
}

fn formula_import_identity_matches(
    evidence: &FormulaImportedFactEvidence,
    source: &ImportedFormulaSource,
) -> bool {
    evidence.package_id == source.package_id
        && evidence.module_path == source.module_path
        && evidence.exported_item_id == source.exported_item_id
        && evidence.statement_fingerprint == source.statement_fingerprint
}

fn validate_formula_import_projection(
    input: KernelEvidenceCheckInput<'_>,
    source: &ImportedFormulaSource,
    evidence: &FormulaImportedFactEvidence,
    location: RejectionLocation,
) -> KernelCheckServiceResult<()> {
    let projection = &evidence.statement_projection;
    let projection_valid = projection.statement_fingerprint.algorithm_id
        == IMPORTED_STATEMENT_FINGERPRINT_ALGORITHM_ID
        && !projection.statement_fingerprint.digest.is_empty()
        && projection.formula_fingerprint.algorithm_id
            == SUPPORTED_FORMULA_FINGERPRINT_ALGORITHM_ID
        && !projection.formula_fingerprint.digest.is_empty()
        && projection.statement_fingerprint == evidence.statement_fingerprint
        && projection == &source.statement_projection;
    if projection_valid {
        return Ok(());
    }
    Err(rejection(
        input.target_vc_fingerprint,
        RejectionDetail::UnresolvedSymbol,
        location.with_field_path("formula.imported_statement_projection"),
    ))
}

fn validate_formula_import_status(
    input: KernelEvidenceCheckInput<'_>,
    source: &ImportedFormulaSource,
    evidence: &FormulaImportedFactEvidence,
    location: RejectionLocation,
) -> KernelCheckServiceResult<()> {
    if evidence.accepted_proof_status == AcceptedProofStatus::ExternallyAttestedPolicyPermitted {
        if source.required_proof_status != RequiredProofStatus::ExternallyAttestedPolicyPermitted
            || !input.policy.imported_fact_policy.allow_externally_attested
        {
            return Err(rejection(
                input.target_vc_fingerprint,
                RejectionDetail::UnresolvedSymbol,
                location.with_field_path("formula.required_proof_status"),
            ));
        }
        return Ok(());
    }
    if evidence
        .accepted_proof_status
        .satisfies(source.required_proof_status)
    {
        return Ok(());
    }
    Err(rejection(
        input.target_vc_fingerprint,
        RejectionDetail::UnresolvedSymbol,
        location.with_field_path("formula.required_proof_status"),
    ))
}

fn check_kernel_certificate_inner(
    input: KernelCheckInput<'_>,
) -> KernelCheckServiceResult<KernelCheckResult> {
    if !input.policy.allow_legacy_certificate_audit {
        return Err(rejection_with_category(
            input.target_vc_fingerprint,
            RejectionCategory::CertificateRejection,
            RejectionDetail::UnsupportedCertificateFormat,
            RejectionLocation::new().with_field_path("policy.allow_legacy_certificate_audit"),
        ));
    }

    let mut budget = KernelPipelineBudget::new(input.limits.max_pipeline_steps);
    budget.step(input, "target_vc")?;
    validate_target_binding(input)?;

    budget.step(input, "imported_fact_context")?;
    let imported_report = check_imported_facts(ImportedFactCheckInput {
        target_vc_fingerprint: input.target_vc_fingerprint,
        certificate: input.certificate,
        imported_fact_context: input.imported_fact_context,
        policy: input.policy.imported_fact_policy,
        limits: input.limits.imported_facts,
    })?;

    budget.step(input, "substitution_context")?;
    let substitution_input = SubstitutionCheckInput {
        target_vc_fingerprint: input.target_vc_fingerprint,
        certificate: input.certificate,
        substitution_context: input.substitution_context,
        limits: input.limits.substitutions,
    };
    let substitution_report = replay_substitutions(substitution_input)?;
    let checked_substitutions =
        checked_substitutions_for_input(substitution_input, &substitution_report)?;

    budget.step(input, "resolution_trace")?;
    let resolution_input = ResolutionTraceInput {
        target_vc_fingerprint: input.target_vc_fingerprint,
        certificate: input.certificate,
        imported_clause_context: Some(imported_report.imported_clause_context()),
        limits: input.limits.resolution,
    };
    let resolution_report = replay_resolution_trace(resolution_input)?;

    budget.step(input, "cluster_trace_context")?;
    let checked_fact_context =
        checked_fact_context_for_cluster(input, &imported_report, &resolution_report)?;
    let cluster_report = replay_cluster_trace(ClusterTraceReplayInput {
        target_vc_fingerprint: input.target_vc_fingerprint,
        checked_fact_context: &checked_fact_context,
        cluster_trace_context: input.cluster_trace_context,
        requested_trace_steps: input.requested_cluster_trace_steps,
        limits: input.limits.cluster_trace,
    })?;

    budget.step(input, "derived_facts")?;
    validate_derived_facts(input)?;

    budget.step(input, "final_goal")?;
    let final_goal = checked_final_goal(input, resolution_input, &resolution_report)?;

    validate_report_record_count(
        input,
        ReportRecordCounts {
            imports: imported_report.checked_imports().len(),
            substitutions: checked_substitutions.len(),
            resolution_steps: resolution_report.checked_steps().len(),
            cluster_steps: cluster_report.checked_cluster_steps().len(),
            reduction_steps: cluster_report.checked_reduction_steps().len(),
            derived_facts: 0,
            used_axioms: 0,
            final_goals: 0,
            rejections: 1,
        },
    )?;
    let audit_rejection = *rejection_with_category(
        input.target_vc_fingerprint,
        RejectionCategory::CertificateRejection,
        RejectionDetail::UnsupportedCertificateFormat,
        final_goal.map_or_else(
            || RejectionLocation::new().with_field_path("certificate.final_goal"),
            legacy_final_goal_audit_location,
        ),
    );

    Ok(KernelCheckResult {
        target_vc_fingerprint: input.target_vc_fingerprint.clone(),
        status: KernelCheckStatus::Rejected,
        checked_imports: imported_report.checked_imports().to_vec(),
        checked_substitutions: checked_substitutions.to_vec(),
        checked_resolution_steps: resolution_report.checked_steps().to_vec(),
        checked_cluster_steps: cluster_report.checked_cluster_steps().to_vec(),
        checked_reduction_steps: cluster_report.checked_reduction_steps().to_vec(),
        checked_derived_facts: Vec::new(),
        sat_check_report: None,
        final_goal: None,
        evidence_check_kind: None,
        used_axioms: Vec::new(),
        policy_taint: imported_report.policy_taint(),
        rejections: vec![audit_rejection],
    })
}

fn legacy_final_goal_audit_location(final_goal: CheckedFinalGoal) -> RejectionLocation {
    let location = RejectionLocation::new().with_final_goal();
    match final_goal.namespace {
        FinalGoalNamespace::GeneratedClause => location.with_clause_ref(RejectionClauseRef::new(
            RejectionClauseRefNamespace::GeneratedClause,
            final_goal.id,
        )),
        FinalGoalNamespace::ResolutionStep => location.with_clause_ref(RejectionClauseRef::new(
            RejectionClauseRefNamespace::ResolutionStep,
            final_goal.id,
        )),
        FinalGoalNamespace::DerivedFact => location.with_derived_fact_id(final_goal.id),
    }
}

fn validate_target_binding(input: KernelCheckInput<'_>) -> KernelCheckServiceResult<()> {
    let certificate_target =
        TargetVcFingerprint::from_certificate_fingerprint(&input.certificate.target_vc);
    if &certificate_target == input.target_vc_fingerprint {
        Ok(())
    } else {
        Err(rejection_with_category(
            input.target_vc_fingerprint,
            RejectionCategory::CertificateRejection,
            RejectionDetail::ContextMismatch,
            RejectionLocation::new().with_field_path("target_vc"),
        ))
    }
}

fn checked_fact_context_for_cluster(
    input: KernelCheckInput<'_>,
    imported_report: &ImportedFactCheckReport,
    resolution_report: &ResolutionReplayReport<'_>,
) -> KernelCheckServiceResult<CheckedFactContext> {
    let imported_axioms = imported_report
        .checked_imports()
        .iter()
        .filter(|import| import.namespace == ImportedFactNamespace::ImportedAxiom)
        .map(|import| import.imported_fact_id)
        .collect();
    let imported_theorems = imported_report
        .checked_imports()
        .iter()
        .filter(|import| import.namespace == ImportedFactNamespace::ImportedTheorem)
        .map(|import| import.imported_fact_id)
        .collect();
    let generated_clauses = resolution_report
        .checked_steps()
        .iter()
        .map(|step| step.generated_clause_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    CheckedFactContext::new(imported_axioms, imported_theorems, generated_clauses).map_err(|_| {
        rejection(
            input.target_vc_fingerprint,
            RejectionDetail::InvalidSatProof,
            RejectionLocation::new().with_field_path("checked_fact_context"),
        )
    })
}

fn validate_derived_facts(input: KernelCheckInput<'_>) -> KernelCheckServiceResult<()> {
    if input.certificate.derived_facts.len() > input.limits.max_derived_facts {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::ResourceExhaustion,
            RejectionLocation::new().with_field_path("derived_facts"),
        ));
    }
    if let Some(derived) = input.certificate.derived_facts.first() {
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::InvalidSatProof,
            RejectionLocation::new()
                .with_derived_fact_id(derived.derived_fact_id)
                .with_field_path("payload"),
        ));
    }
    Ok(())
}

fn checked_final_goal(
    input: KernelCheckInput<'_>,
    resolution_input: ResolutionTraceInput<'_>,
    resolution_report: &ResolutionReplayReport<'_>,
) -> KernelCheckServiceResult<Option<CheckedFinalGoal>> {
    if input.certificate.final_goal.namespace == FinalGoalNamespace::DerivedFact {
        checked_resolution_final_goal(resolution_input, resolution_report)?;
        return Err(rejection(
            input.target_vc_fingerprint,
            RejectionDetail::InvalidSatProof,
            RejectionLocation::new()
                .with_final_goal()
                .with_derived_fact_id(input.certificate.final_goal.id),
        ));
    }
    checked_resolution_final_goal(resolution_input, resolution_report)?;
    Ok(Some(CheckedFinalGoal {
        namespace: input.certificate.final_goal.namespace,
        id: input.certificate.final_goal.id,
    }))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ReportRecordCounts {
    imports: usize,
    substitutions: usize,
    resolution_steps: usize,
    cluster_steps: usize,
    reduction_steps: usize,
    derived_facts: usize,
    used_axioms: usize,
    final_goals: usize,
    rejections: usize,
}

fn validate_report_record_count(
    input: KernelCheckInput<'_>,
    counts: ReportRecordCounts,
) -> KernelCheckServiceResult<()> {
    validate_report_record_total(
        input.target_vc_fingerprint,
        input.limits.max_report_records,
        counts,
    )
}

fn validate_report_record_total(
    target: &TargetVcFingerprint,
    max_report_records: usize,
    counts: ReportRecordCounts,
) -> KernelCheckServiceResult<()> {
    let total = counts
        .imports
        .checked_add(counts.substitutions)
        .and_then(|value| value.checked_add(counts.resolution_steps))
        .and_then(|value| value.checked_add(counts.cluster_steps))
        .and_then(|value| value.checked_add(counts.reduction_steps))
        .and_then(|value| value.checked_add(counts.derived_facts))
        .and_then(|value| value.checked_add(counts.used_axioms))
        .and_then(|value| value.checked_add(counts.final_goals))
        .and_then(|value| value.checked_add(counts.rejections))
        .unwrap_or(usize::MAX);
    if total > max_report_records {
        return Err(rejection(
            target,
            RejectionDetail::ResourceExhaustion,
            RejectionLocation::new().with_field_path("checker_limits.max_report_records"),
        ));
    }
    Ok(())
}

fn rejected_kernel_result(
    target_vc_fingerprint: &TargetVcFingerprint,
    evidence_check_kind: Option<KernelEvidenceCheckKind>,
    rejection: RejectionRecord,
) -> KernelCheckResult {
    KernelCheckResult {
        target_vc_fingerprint: target_vc_fingerprint.clone(),
        status: KernelCheckStatus::Rejected,
        checked_imports: Vec::new(),
        checked_substitutions: Vec::new(),
        checked_resolution_steps: Vec::new(),
        checked_cluster_steps: Vec::new(),
        checked_reduction_steps: Vec::new(),
        checked_derived_facts: Vec::new(),
        sat_check_report: None,
        final_goal: None,
        evidence_check_kind,
        used_axioms: Vec::new(),
        policy_taint: false,
        rejections: vec![rejection],
    }
}

struct KernelPipelineBudget {
    remaining: usize,
}

impl KernelPipelineBudget {
    const fn new(max_pipeline_steps: usize) -> Self {
        Self {
            remaining: max_pipeline_steps,
        }
    }

    fn step(
        &mut self,
        input: KernelCheckInput<'_>,
        field_path: &'static str,
    ) -> KernelCheckServiceResult<()> {
        self.step_target(input.target_vc_fingerprint, field_path)
    }

    fn step_target(
        &mut self,
        target: &TargetVcFingerprint,
        field_path: &'static str,
    ) -> KernelCheckServiceResult<()> {
        if self.remaining == 0 {
            return Err(rejection(
                target,
                RejectionDetail::Timeout,
                RejectionLocation::new().with_field_path(field_path),
            ));
        }
        self.remaining -= 1;
        Ok(())
    }
}

const CLUSTER_FACT_DOMAIN_SEPARATOR: &[u8] = b"MIZAR_KERNEL_CLUSTER_FACT\0";
const REDUCTION_RESULT_DOMAIN_SEPARATOR: &[u8] = b"MIZAR_KERNEL_REDUCTION_RESULT\0";
const REDUCTION_AUDIT_DOMAIN_SEPARATOR: &[u8] = b"MIZAR_KERNEL_REDUCTION_AUDIT\0";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClusterTraceReplayLimits {
    pub max_cluster_steps: usize,
    pub max_reduction_steps: usize,
    pub max_trace_steps: usize,
    pub max_guard_evidence: usize,
    pub max_reduction_bindings: usize,
    pub max_trace_field_bytes: usize,
    pub max_commitment_bytes: usize,
}

impl Default for ClusterTraceReplayLimits {
    fn default() -> Self {
        Self {
            max_cluster_steps: usize::MAX,
            max_reduction_steps: usize::MAX,
            max_trace_steps: usize::MAX,
            max_guard_evidence: usize::MAX,
            max_reduction_bindings: usize::MAX,
            max_trace_field_bytes: usize::MAX,
            max_commitment_bytes: usize::MAX,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ClusterTraceReplayInput<'a> {
    pub target_vc_fingerprint: &'a TargetVcFingerprint,
    pub checked_fact_context: &'a CheckedFactContext,
    pub cluster_trace_context: Option<&'a ClusterTraceContext>,
    pub requested_trace_steps: &'a [u32],
    pub limits: ClusterTraceReplayLimits,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedFactContext {
    imported_axioms: Vec<u32>,
    imported_theorems: Vec<u32>,
    generated_clauses: Vec<u32>,
}

impl CheckedFactContext {
    pub fn new(
        imported_axioms: Vec<u32>,
        imported_theorems: Vec<u32>,
        generated_clauses: Vec<u32>,
    ) -> Result<Self, ClusterTraceContextError> {
        Ok(Self {
            imported_axioms: canonical_ids(BaseFactNamespace::ImportedAxiom, imported_axioms)?,
            imported_theorems: canonical_ids(
                BaseFactNamespace::ImportedTheorem,
                imported_theorems,
            )?,
            generated_clauses: canonical_ids(
                BaseFactNamespace::GeneratedClause,
                generated_clauses,
            )?,
        })
    }

    #[must_use]
    pub fn imported_axioms(&self) -> &[u32] {
        &self.imported_axioms
    }

    #[must_use]
    pub fn imported_theorems(&self) -> &[u32] {
        &self.imported_theorems
    }

    #[must_use]
    pub fn generated_clauses(&self) -> &[u32] {
        &self.generated_clauses
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClusterTraceContext {
    provenance_fingerprint: Option<Vec<u8>>,
    cluster_steps: Vec<ClusterStepEvidence>,
    reduction_steps: Vec<ReductionStepEvidence>,
}

impl ClusterTraceContext {
    pub fn new(
        provenance_fingerprint: Option<Vec<u8>>,
        cluster_steps: Vec<ClusterStepEvidence>,
        reduction_steps: Vec<ReductionStepEvidence>,
        limits: ClusterTraceReplayLimits,
    ) -> Result<Self, ClusterTraceContextError> {
        validate_trace_context_counts(&cluster_steps, &reduction_steps, limits)?;
        let cluster_steps = canonical_cluster_steps(cluster_steps)?;
        let reduction_steps = canonical_reduction_steps(reduction_steps)?;
        reject_cross_namespace_trace_ids(&cluster_steps, &reduction_steps)?;
        Ok(Self {
            provenance_fingerprint,
            cluster_steps,
            reduction_steps,
        })
    }

    #[must_use]
    pub fn provenance_fingerprint(&self) -> Option<&[u8]> {
        self.provenance_fingerprint.as_deref()
    }

    #[must_use]
    pub fn cluster_steps(&self) -> &[ClusterStepEvidence] {
        &self.cluster_steps
    }

    #[must_use]
    pub fn reduction_steps(&self) -> &[ReductionStepEvidence] {
        &self.reduction_steps
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ClusterTraceContextError {
    TraceStepCountExceeded {
        max: usize,
        actual: usize,
    },
    DuplicateBaseFact {
        namespace: BaseFactNamespace,
        id: u32,
    },
    DuplicateClusterStep {
        step_id: u32,
    },
    DuplicateReductionStep {
        step_id: u32,
    },
    DuplicateTraceStep {
        step_id: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BaseFactNamespace {
    ImportedAxiom,
    ImportedTheorem,
    GeneratedClause,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClusterStepEvidence {
    pub cluster_trace_step_id: u32,
    pub source_type: Vec<u8>,
    pub applied_cluster: Vec<u8>,
    pub generated_attribute: Vec<u8>,
    pub generated_type: Vec<u8>,
    pub dependency: CheckedFactRef,
    pub generated_fact_fingerprint: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReductionStepEvidence {
    pub reduction_step_id: u32,
    pub applied_reduction: Vec<u8>,
    pub rule_fqn: Vec<u8>,
    pub enclosing_term_before: Vec<u8>,
    pub redex_path: Vec<u8>,
    pub source_redex: Vec<u8>,
    pub target_term: Vec<u8>,
    pub substitution: Vec<ReductionBindingEvidence>,
    pub required_guard_ids: Vec<u32>,
    pub discharged_guards: Vec<GuardEvidence>,
    pub rule_view: Vec<u8>,
    pub selection_key: Vec<u8>,
    pub strategy_audit_key: Vec<u8>,
    pub result_fingerprint: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReductionBindingEvidence {
    pub variable: Vec<u8>,
    pub replacement: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardEvidence {
    pub guard_id: u32,
    pub source_fact_ref: CheckedFactRef,
    pub checked_dependency_ref: CheckedFactRef,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[non_exhaustive]
pub enum CheckedFactRef {
    ImportedAxiom(u32),
    ImportedTheorem(u32),
    GeneratedClause(u32),
    TraceStep(u32),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClusterTraceReplayReport {
    checked_cluster_steps: Vec<CheckedClusterStep>,
    checked_reduction_steps: Vec<CheckedReductionStep>,
}

impl ClusterTraceReplayReport {
    #[must_use]
    pub fn checked_cluster_steps(&self) -> &[CheckedClusterStep] {
        &self.checked_cluster_steps
    }

    #[must_use]
    pub fn checked_reduction_steps(&self) -> &[CheckedReductionStep] {
        &self.checked_reduction_steps
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedClusterStep {
    pub cluster_trace_step_id: u32,
    pub generated_fact_fingerprint: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedReductionStep {
    pub reduction_step_id: u32,
    pub result_fingerprint: Vec<u8>,
}

pub type ClusterTraceReplayResult<T> = Result<T, Box<RejectionRecord>>;

pub fn replay_cluster_trace(
    input: ClusterTraceReplayInput<'_>,
) -> ClusterTraceReplayResult<ClusterTraceReplayReport> {
    if input.requested_trace_steps.is_empty() {
        return Ok(ClusterTraceReplayReport {
            checked_cluster_steps: Vec::new(),
            checked_reduction_steps: Vec::new(),
        });
    }
    let context = checked_cluster_trace_context(input)?;
    let required_steps = required_trace_steps(input, context)?;
    validate_runtime_trace_counts(input, context, &required_steps)?;

    let mut checked_trace_steps = BTreeSet::new();
    let mut checked_cluster_steps = Vec::new();
    let mut checked_reduction_steps = Vec::new();
    for step_id in required_steps {
        match lookup_trace_step(context, step_id) {
            Some(TraceStepEvidenceRef::Cluster(cluster)) => {
                replay_cluster_step(input, cluster, &checked_trace_steps)?;
                checked_trace_steps.insert(cluster.cluster_trace_step_id);
                checked_cluster_steps.push(CheckedClusterStep {
                    cluster_trace_step_id: cluster.cluster_trace_step_id,
                    generated_fact_fingerprint: cluster.generated_fact_fingerprint.clone(),
                });
            }
            Some(TraceStepEvidenceRef::Reduction(reduction)) => {
                replay_reduction_step(input, reduction, &checked_trace_steps)?;
                checked_trace_steps.insert(reduction.reduction_step_id);
                checked_reduction_steps.push(CheckedReductionStep {
                    reduction_step_id: reduction.reduction_step_id,
                    result_fingerprint: reduction.result_fingerprint.clone(),
                });
            }
            None => {
                return Err(invalid_cluster_trace(
                    input,
                    RejectionLocation::new().with_field_path("requested_trace_steps"),
                ));
            }
        }
    }

    Ok(ClusterTraceReplayReport {
        checked_cluster_steps,
        checked_reduction_steps,
    })
}

fn replay_cluster_step(
    input: ClusterTraceReplayInput<'_>,
    step: &ClusterStepEvidence,
    checked_trace_steps: &BTreeSet<u32>,
) -> ClusterTraceReplayResult<()> {
    let location = RejectionLocation::new().with_cluster_trace_step_id(step.cluster_trace_step_id);
    validate_trace_field(
        input,
        &step.source_type,
        location.clone().with_field_path("source_type"),
    )?;
    validate_trace_field(
        input,
        &step.applied_cluster,
        location.clone().with_field_path("applied_cluster"),
    )?;
    validate_trace_field(
        input,
        &step.generated_attribute,
        location.clone().with_field_path("generated_attribute"),
    )?;
    validate_trace_field(
        input,
        &step.generated_type,
        location.clone().with_field_path("generated_type"),
    )?;
    validate_trace_field(
        input,
        &step.generated_fact_fingerprint,
        location
            .clone()
            .with_field_path("generated_fact_fingerprint"),
    )?;
    require_checked_dependency(
        input,
        step.dependency,
        step.cluster_trace_step_id,
        checked_trace_steps,
        location.clone(),
    )?;
    validate_commitment_budget(
        input,
        expected_cluster_fact_commitment_len(step),
        location
            .clone()
            .with_field_path("generated_fact_fingerprint"),
    )?;
    let expected = expected_cluster_fact_fingerprint(step);
    if step.generated_fact_fingerprint != expected {
        return Err(invalid_cluster_trace(
            input,
            location.with_field_path("generated_fact_fingerprint"),
        ));
    }
    Ok(())
}

fn replay_reduction_step(
    input: ClusterTraceReplayInput<'_>,
    step: &ReductionStepEvidence,
    checked_trace_steps: &BTreeSet<u32>,
) -> ClusterTraceReplayResult<()> {
    let location = RejectionLocation::new().with_reduction_step_id(step.reduction_step_id);
    for (field, value) in [
        ("applied_reduction", &step.applied_reduction),
        ("rule_fqn", &step.rule_fqn),
        ("enclosing_term_before", &step.enclosing_term_before),
        ("redex_path", &step.redex_path),
        ("source_redex", &step.source_redex),
        ("target_term", &step.target_term),
        ("rule_view", &step.rule_view),
        ("selection_key", &step.selection_key),
    ] {
        validate_trace_field(input, value, location.clone().with_field_path(field))?;
    }
    validate_reduction_bindings(input, step)?;
    validate_required_guards(input, step, checked_trace_steps)?;

    validate_trace_field(
        input,
        &step.strategy_audit_key,
        location.clone().with_field_path("strategy_audit_key"),
    )?;
    validate_commitment_budget(
        input,
        expected_strategy_audit_commitment_len(step),
        location.clone().with_field_path("strategy_audit_key"),
    )?;
    let expected_audit = expected_strategy_audit_key(step);
    if step.strategy_audit_key != expected_audit {
        return Err(invalid_cluster_trace(
            input,
            location.clone().with_field_path("strategy_audit_key"),
        ));
    }

    validate_trace_field(
        input,
        &step.result_fingerprint,
        location.clone().with_field_path("result_fingerprint"),
    )?;
    validate_commitment_budget(
        input,
        expected_reduction_result_commitment_len(step),
        location.clone().with_field_path("result_fingerprint"),
    )?;
    let expected_result = expected_reduction_result_fingerprint(step);
    if step.result_fingerprint != expected_result {
        return Err(invalid_cluster_trace(
            input,
            location.with_field_path("result_fingerprint"),
        ));
    }
    Ok(())
}

fn validate_reduction_bindings(
    input: ClusterTraceReplayInput<'_>,
    step: &ReductionStepEvidence,
) -> ClusterTraceReplayResult<()> {
    let location = RejectionLocation::new().with_reduction_step_id(step.reduction_step_id);
    if step.substitution.len() > input.limits.max_reduction_bindings {
        return Err(cluster_resource_rejection(
            input,
            location.clone().with_field_path("substitution"),
        ));
    }
    for binding in &step.substitution {
        validate_trace_field(
            input,
            &binding.variable,
            location.clone().with_field_path("substitution.variable"),
        )?;
        validate_trace_field(
            input,
            &binding.replacement,
            location.clone().with_field_path("substitution.replacement"),
        )?;
    }
    Ok(())
}

fn validate_required_guards(
    input: ClusterTraceReplayInput<'_>,
    step: &ReductionStepEvidence,
    checked_trace_steps: &BTreeSet<u32>,
) -> ClusterTraceReplayResult<()> {
    let location = RejectionLocation::new().with_reduction_step_id(step.reduction_step_id);
    if step.discharged_guards.len() > input.limits.max_guard_evidence {
        return Err(cluster_resource_rejection(
            input,
            location.clone().with_field_path("discharged_guards"),
        ));
    }
    if step.required_guard_ids.len() > input.limits.max_guard_evidence {
        return Err(cluster_resource_rejection(
            input,
            location.clone().with_field_path("required_guard_ids"),
        ));
    }
    let mut required = step.required_guard_ids.clone();
    required.sort_unstable();
    let mut discharged: Vec<u32> = step
        .discharged_guards
        .iter()
        .map(|guard| guard.guard_id)
        .collect();
    discharged.sort_unstable();
    if required != discharged || has_duplicate_sorted_u32(&discharged) {
        return Err(invalid_cluster_trace(
            input,
            location.clone().with_field_path("discharged_guards"),
        ));
    }
    for guard in &step.discharged_guards {
        require_checked_dependency(
            input,
            guard.source_fact_ref,
            step.reduction_step_id,
            checked_trace_steps,
            location.clone().with_field_path("guard.source_fact_ref"),
        )?;
        require_checked_dependency(
            input,
            guard.checked_dependency_ref,
            step.reduction_step_id,
            checked_trace_steps,
            location
                .clone()
                .with_field_path("guard.checked_dependency_ref"),
        )?;
    }
    Ok(())
}

fn require_checked_dependency(
    input: ClusterTraceReplayInput<'_>,
    dependency: CheckedFactRef,
    current_step_id: u32,
    checked_trace_steps: &BTreeSet<u32>,
    location: RejectionLocation,
) -> ClusterTraceReplayResult<()> {
    let checked = match dependency {
        CheckedFactRef::ImportedAxiom(id) => input
            .checked_fact_context
            .imported_axioms()
            .binary_search(&id)
            .is_ok(),
        CheckedFactRef::ImportedTheorem(id) => input
            .checked_fact_context
            .imported_theorems()
            .binary_search(&id)
            .is_ok(),
        CheckedFactRef::GeneratedClause(id) => input
            .checked_fact_context
            .generated_clauses()
            .binary_search(&id)
            .is_ok(),
        CheckedFactRef::TraceStep(id) => id < current_step_id && checked_trace_steps.contains(&id),
    };
    if checked {
        Ok(())
    } else {
        Err(invalid_cluster_trace(input, location))
    }
}

fn checked_cluster_trace_context<'a>(
    input: ClusterTraceReplayInput<'a>,
) -> ClusterTraceReplayResult<&'a ClusterTraceContext> {
    let location = RejectionLocation::new().with_field_path("cluster_trace_context");
    let Some(context) = input.cluster_trace_context else {
        return Err(cluster_missing_provenance(input, location));
    };
    if context
        .provenance_fingerprint()
        .is_none_or(|fingerprint| fingerprint.is_empty())
    {
        return Err(cluster_missing_provenance(input, location));
    }
    Ok(context)
}

fn required_trace_steps(
    input: ClusterTraceReplayInput<'_>,
    context: &ClusterTraceContext,
) -> ClusterTraceReplayResult<BTreeSet<u32>> {
    if input.requested_trace_steps.len() > input.limits.max_trace_steps {
        return Err(cluster_resource_rejection(
            input,
            RejectionLocation::new().with_field_path("requested_trace_steps"),
        ));
    }
    let mut required = BTreeSet::new();
    let mut origins = BTreeMap::new();
    let mut stack = Vec::new();
    for step_id in input.requested_trace_steps {
        if !required.insert(*step_id) {
            return Err(invalid_cluster_trace(
                input,
                RejectionLocation::new().with_field_path("requested_trace_steps"),
            ));
        }
        origins.insert(
            *step_id,
            RejectionLocation::new().with_field_path("requested_trace_steps"),
        );
        stack.push(*step_id);
    }

    while let Some(step_id) = stack.pop() {
        let Some(step) = lookup_trace_step(context, step_id) else {
            return Err(invalid_cluster_trace(
                input,
                origins.get(&step_id).cloned().unwrap_or_else(|| {
                    RejectionLocation::new().with_field_path("requested_trace_steps")
                }),
            ));
        };
        match step {
            TraceStepEvidenceRef::Cluster(cluster) => push_required_trace_dependency(
                input,
                &mut required,
                &mut origins,
                &mut stack,
                cluster.cluster_trace_step_id,
                cluster.dependency,
                RejectionLocation::new()
                    .with_cluster_trace_step_id(cluster.cluster_trace_step_id)
                    .with_field_path("dependency"),
            )?,
            TraceStepEvidenceRef::Reduction(reduction) => {
                if reduction.discharged_guards.len() > input.limits.max_guard_evidence {
                    return Err(cluster_resource_rejection(
                        input,
                        RejectionLocation::new()
                            .with_reduction_step_id(reduction.reduction_step_id)
                            .with_field_path("discharged_guards"),
                    ));
                }
                for guard in &reduction.discharged_guards {
                    push_required_trace_dependency(
                        input,
                        &mut required,
                        &mut origins,
                        &mut stack,
                        reduction.reduction_step_id,
                        guard.source_fact_ref,
                        RejectionLocation::new()
                            .with_reduction_step_id(reduction.reduction_step_id)
                            .with_field_path("guard.source_fact_ref"),
                    )?;
                    push_required_trace_dependency(
                        input,
                        &mut required,
                        &mut origins,
                        &mut stack,
                        reduction.reduction_step_id,
                        guard.checked_dependency_ref,
                        RejectionLocation::new()
                            .with_reduction_step_id(reduction.reduction_step_id)
                            .with_field_path("guard.checked_dependency_ref"),
                    )?;
                }
            }
        }
    }

    if required.len() > input.limits.max_trace_steps {
        return Err(cluster_resource_rejection(
            input,
            RejectionLocation::new().with_field_path("requested_trace_steps"),
        ));
    }
    Ok(required)
}

fn push_required_trace_dependency(
    input: ClusterTraceReplayInput<'_>,
    required: &mut BTreeSet<u32>,
    origins: &mut BTreeMap<u32, RejectionLocation>,
    stack: &mut Vec<u32>,
    current_step_id: u32,
    dependency: CheckedFactRef,
    location: RejectionLocation,
) -> ClusterTraceReplayResult<()> {
    let CheckedFactRef::TraceStep(dependency_id) = dependency else {
        return Ok(());
    };
    if dependency_id >= current_step_id {
        return Err(invalid_cluster_trace(input, location));
    }
    if required.insert(dependency_id) {
        if required.len() > input.limits.max_trace_steps {
            return Err(cluster_resource_rejection(
                input,
                RejectionLocation::new().with_field_path("requested_trace_steps"),
            ));
        }
        origins.insert(dependency_id, location);
        stack.push(dependency_id);
    }
    Ok(())
}

enum TraceStepEvidenceRef<'a> {
    Cluster(&'a ClusterStepEvidence),
    Reduction(&'a ReductionStepEvidence),
}

fn lookup_trace_step(
    context: &ClusterTraceContext,
    step_id: u32,
) -> Option<TraceStepEvidenceRef<'_>> {
    if let Ok(index) = context
        .cluster_steps()
        .binary_search_by_key(&step_id, |step| step.cluster_trace_step_id)
    {
        return Some(TraceStepEvidenceRef::Cluster(
            &context.cluster_steps()[index],
        ));
    }
    context
        .reduction_steps()
        .binary_search_by_key(&step_id, |step| step.reduction_step_id)
        .ok()
        .map(|index| TraceStepEvidenceRef::Reduction(&context.reduction_steps()[index]))
}

fn validate_runtime_trace_counts(
    input: ClusterTraceReplayInput<'_>,
    context: &ClusterTraceContext,
    required_steps: &BTreeSet<u32>,
) -> ClusterTraceReplayResult<()> {
    let mut cluster_steps = 0usize;
    let mut reduction_steps = 0usize;
    for step_id in required_steps {
        match lookup_trace_step(context, *step_id) {
            Some(TraceStepEvidenceRef::Cluster(_)) => {
                cluster_steps = cluster_steps.saturating_add(1);
            }
            Some(TraceStepEvidenceRef::Reduction(_)) => {
                reduction_steps = reduction_steps.saturating_add(1);
            }
            None => {
                return Err(invalid_cluster_trace(
                    input,
                    RejectionLocation::new().with_field_path("requested_trace_steps"),
                ));
            }
        }
    }
    if cluster_steps > input.limits.max_cluster_steps {
        return Err(cluster_resource_rejection(
            input,
            RejectionLocation::new().with_field_path("cluster_trace_context.cluster_steps"),
        ));
    }
    if reduction_steps > input.limits.max_reduction_steps {
        return Err(cluster_resource_rejection(
            input,
            RejectionLocation::new().with_field_path("cluster_trace_context.reduction_steps"),
        ));
    }
    if required_steps.len() > input.limits.max_trace_steps {
        return Err(cluster_resource_rejection(
            input,
            RejectionLocation::new().with_field_path("cluster_trace_context.steps"),
        ));
    }
    Ok(())
}

fn validate_trace_field(
    input: ClusterTraceReplayInput<'_>,
    value: &[u8],
    location: RejectionLocation,
) -> ClusterTraceReplayResult<()> {
    if value.is_empty() {
        return Err(invalid_cluster_trace(input, location));
    }
    if value.len() > u32::MAX as usize {
        return Err(cluster_resource_rejection(input, location));
    }
    if value.len() > input.limits.max_trace_field_bytes {
        return Err(cluster_resource_rejection(input, location));
    }
    Ok(())
}

fn validate_commitment_budget(
    input: ClusterTraceReplayInput<'_>,
    byte_len: Option<usize>,
    location: RejectionLocation,
) -> ClusterTraceReplayResult<()> {
    let Some(byte_len) = byte_len else {
        return Err(cluster_resource_rejection(input, location));
    };
    if byte_len > input.limits.max_commitment_bytes {
        return Err(cluster_resource_rejection(input, location));
    }
    Ok(())
}

fn expected_cluster_fact_fingerprint(step: &ClusterStepEvidence) -> Vec<u8> {
    let mut bytes = Vec::from(CLUSTER_FACT_DOMAIN_SEPARATOR);
    push_bytes_field(&mut bytes, &step.source_type);
    push_bytes_field(&mut bytes, &step.applied_cluster);
    push_bytes_field(&mut bytes, &step.generated_attribute);
    push_bytes_field(&mut bytes, &step.generated_type);
    push_dependency_ref(&mut bytes, step.dependency);
    bytes
}

fn expected_cluster_fact_commitment_len(step: &ClusterStepEvidence) -> Option<usize> {
    let mut len = CLUSTER_FACT_DOMAIN_SEPARATOR.len();
    len = checked_add_field_len(len, &step.source_type)?;
    len = checked_add_field_len(len, &step.applied_cluster)?;
    len = checked_add_field_len(len, &step.generated_attribute)?;
    len = checked_add_field_len(len, &step.generated_type)?;
    len.checked_add(dependency_ref_len())
}

fn expected_reduction_result_fingerprint(step: &ReductionStepEvidence) -> Vec<u8> {
    let mut bytes = Vec::from(REDUCTION_RESULT_DOMAIN_SEPARATOR);
    push_bytes_field(&mut bytes, &step.applied_reduction);
    push_bytes_field(&mut bytes, &step.rule_fqn);
    push_bytes_field(&mut bytes, &step.source_redex);
    push_bytes_field(&mut bytes, &step.target_term);
    for binding in &step.substitution {
        push_bytes_field(&mut bytes, &binding.variable);
        push_bytes_field(&mut bytes, &binding.replacement);
    }
    let mut required_guard_ids = step.required_guard_ids.clone();
    required_guard_ids.sort_unstable();
    for guard_id in required_guard_ids {
        bytes.extend_from_slice(&guard_id.to_be_bytes());
    }
    for guard in &step.discharged_guards {
        bytes.extend_from_slice(&guard.guard_id.to_be_bytes());
        push_dependency_ref(&mut bytes, guard.source_fact_ref);
        push_dependency_ref(&mut bytes, guard.checked_dependency_ref);
    }
    bytes
}

fn expected_reduction_result_commitment_len(step: &ReductionStepEvidence) -> Option<usize> {
    let mut len = REDUCTION_RESULT_DOMAIN_SEPARATOR.len();
    len = checked_add_field_len(len, &step.applied_reduction)?;
    len = checked_add_field_len(len, &step.rule_fqn)?;
    len = checked_add_field_len(len, &step.source_redex)?;
    len = checked_add_field_len(len, &step.target_term)?;
    for binding in &step.substitution {
        len = checked_add_field_len(len, &binding.variable)?;
        len = checked_add_field_len(len, &binding.replacement)?;
    }
    len = len.checked_add(step.required_guard_ids.len().checked_mul(4)?)?;
    for _guard in &step.discharged_guards {
        len = len.checked_add(4)?;
        len = len.checked_add(dependency_ref_len())?;
        len = len.checked_add(dependency_ref_len())?;
    }
    Some(len)
}

fn expected_strategy_audit_key(step: &ReductionStepEvidence) -> Vec<u8> {
    let mut bytes = Vec::from(REDUCTION_AUDIT_DOMAIN_SEPARATOR);
    push_bytes_field(&mut bytes, &step.enclosing_term_before);
    push_bytes_field(&mut bytes, &step.redex_path);
    push_bytes_field(&mut bytes, &step.rule_view);
    push_bytes_field(&mut bytes, &step.selection_key);
    bytes
}

fn expected_strategy_audit_commitment_len(step: &ReductionStepEvidence) -> Option<usize> {
    let mut len = REDUCTION_AUDIT_DOMAIN_SEPARATOR.len();
    len = checked_add_field_len(len, &step.enclosing_term_before)?;
    len = checked_add_field_len(len, &step.redex_path)?;
    len = checked_add_field_len(len, &step.rule_view)?;
    checked_add_field_len(len, &step.selection_key)
}

fn checked_add_field_len(total: usize, value: &[u8]) -> Option<usize> {
    total.checked_add(4)?.checked_add(value.len())
}

const fn dependency_ref_len() -> usize {
    5
}

fn push_bytes_field(bytes: &mut Vec<u8>, value: &[u8]) {
    let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
    bytes.extend_from_slice(&len.to_be_bytes());
    bytes.extend_from_slice(value);
}

fn push_dependency_ref(bytes: &mut Vec<u8>, dependency: CheckedFactRef) {
    match dependency {
        CheckedFactRef::ImportedAxiom(id) => {
            bytes.push(1);
            bytes.extend_from_slice(&id.to_be_bytes());
        }
        CheckedFactRef::GeneratedClause(id) => {
            bytes.push(2);
            bytes.extend_from_slice(&id.to_be_bytes());
        }
        CheckedFactRef::TraceStep(id) => {
            bytes.push(3);
            bytes.extend_from_slice(&id.to_be_bytes());
        }
        CheckedFactRef::ImportedTheorem(id) => {
            bytes.push(4);
            bytes.extend_from_slice(&id.to_be_bytes());
        }
    }
}

fn validate_trace_context_counts(
    cluster_steps: &[ClusterStepEvidence],
    reduction_steps: &[ReductionStepEvidence],
    limits: ClusterTraceReplayLimits,
) -> Result<(), ClusterTraceContextError> {
    if cluster_steps.len() > limits.max_cluster_steps {
        return Err(ClusterTraceContextError::TraceStepCountExceeded {
            max: limits.max_cluster_steps,
            actual: cluster_steps.len(),
        });
    }
    if reduction_steps.len() > limits.max_reduction_steps {
        return Err(ClusterTraceContextError::TraceStepCountExceeded {
            max: limits.max_reduction_steps,
            actual: reduction_steps.len(),
        });
    }
    let total = cluster_steps.len().saturating_add(reduction_steps.len());
    if total > limits.max_trace_steps {
        return Err(ClusterTraceContextError::TraceStepCountExceeded {
            max: limits.max_trace_steps,
            actual: total,
        });
    }
    Ok(())
}

fn canonical_cluster_steps(
    mut steps: Vec<ClusterStepEvidence>,
) -> Result<Vec<ClusterStepEvidence>, ClusterTraceContextError> {
    steps.sort_by_key(|step| step.cluster_trace_step_id);
    for window in steps.windows(2) {
        if window[0].cluster_trace_step_id == window[1].cluster_trace_step_id {
            return Err(ClusterTraceContextError::DuplicateClusterStep {
                step_id: window[0].cluster_trace_step_id,
            });
        }
    }
    Ok(steps)
}

fn canonical_reduction_steps(
    mut steps: Vec<ReductionStepEvidence>,
) -> Result<Vec<ReductionStepEvidence>, ClusterTraceContextError> {
    steps.sort_by_key(|step| step.reduction_step_id);
    for window in steps.windows(2) {
        if window[0].reduction_step_id == window[1].reduction_step_id {
            return Err(ClusterTraceContextError::DuplicateReductionStep {
                step_id: window[0].reduction_step_id,
            });
        }
    }
    Ok(steps)
}

fn reject_cross_namespace_trace_ids(
    cluster_steps: &[ClusterStepEvidence],
    reduction_steps: &[ReductionStepEvidence],
) -> Result<(), ClusterTraceContextError> {
    let mut reduction_ids: Vec<u32> = reduction_steps
        .iter()
        .map(|step| step.reduction_step_id)
        .collect();
    reduction_ids.sort_unstable();
    for cluster in cluster_steps {
        if reduction_ids
            .binary_search(&cluster.cluster_trace_step_id)
            .is_ok()
        {
            return Err(ClusterTraceContextError::DuplicateTraceStep {
                step_id: cluster.cluster_trace_step_id,
            });
        }
    }
    Ok(())
}

fn canonical_ids(
    namespace: BaseFactNamespace,
    mut ids: Vec<u32>,
) -> Result<Vec<u32>, ClusterTraceContextError> {
    ids.sort_unstable();
    for window in ids.windows(2) {
        if window[0] == window[1] {
            return Err(ClusterTraceContextError::DuplicateBaseFact {
                namespace,
                id: window[0],
            });
        }
    }
    Ok(ids)
}

fn has_duplicate_sorted_u32(values: &[u32]) -> bool {
    values.windows(2).any(|window| window[0] == window[1])
}

fn invalid_cluster_trace(
    input: ClusterTraceReplayInput<'_>,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection(
        input.target_vc_fingerprint,
        RejectionDetail::InvalidClusterTrace,
        location,
    )
}

fn cluster_missing_provenance(
    input: ClusterTraceReplayInput<'_>,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection(
        input.target_vc_fingerprint,
        RejectionDetail::MissingProvenance,
        location,
    )
}

fn cluster_resource_rejection(
    input: ClusterTraceReplayInput<'_>,
    location: RejectionLocation,
) -> Box<RejectionRecord> {
    rejection(
        input.target_vc_fingerprint,
        RejectionDetail::ResourceExhaustion,
        location,
    )
}

/// The checked ordinary ordinal fragment, independent of Boolean definitions.
/// Only the fixed replacement/pairing derivation can construct this seal.
#[derive(Debug)]
pub struct TgFiniteOrdinals {
    interface: Hash,
    descriptions: [OrdinalFormula; 2],
}

impl TgFiniteOrdinals {
    /// Interprets only the two ordinary finite ordinals admitted by this rule.
    #[must_use]
    pub fn numeral(&self, text: &str) -> Option<u8> {
        match text {
            "0" => Some(0),
            "1" => Some(1),
            _ => None,
        }
    }

    /// Equality uses reflexivity and the checked distinctness derivation.
    #[must_use]
    pub fn equals(&self, left: u8, right: u8) -> Option<bool> {
        (left < 2 && right < 2).then_some(left == right)
    }

    /// Uses the checked descriptions, including 1 not in 1 by distinctness.
    #[must_use]
    pub fn member(&self, element: u8, set: u8) -> Option<bool> {
        if element >= 2 || set >= 2 {
            return None;
        }
        let OrdinalFormula::All(variable, description) = &self.descriptions[usize::from(set)]
        else {
            return None;
        };
        let OrdinalFormula::Iff(_, body) = description.as_ref() else {
            return None;
        };
        let instance = body.substitute(*variable, 6 + element)?;
        match instance.reduce() {
            OrdinalFormula::False => Some(false),
            OrdinalFormula::True => Some(true),
            OrdinalFormula::Eq(a, b) if [a, b].iter().all(|v| matches!(v, 6 | 7)) => {
                self.equals(a - 6, b - 6)
            }
            _ => None,
        }
    }

    #[must_use]
    pub const fn interface_digest(&self) -> Hash {
        self.interface
    }
}

// This private grammar describes only the reconstructed TG proof. It is not a
// new caller evidence format. Terms 6 and 7 are introduced only by unique naming;
// distinct term indices are deliberately NOT interpreted as unequal here.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum OrdinalFormula {
    False,
    True,
    Eq(u8, u8),
    Member(u8, u8),
    Not(Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    Iff(Box<Self>, Box<Self>),
    Implies(Box<Self>, Box<Self>),
    All(u8, Box<Self>),
    Exists(u8, Box<Self>),
}

impl OrdinalFormula {
    fn free(&self) -> BTreeSet<u8> {
        use OrdinalFormula::*;
        match self {
            False | True => BTreeSet::new(),
            Eq(a, b) | Member(a, b) => BTreeSet::from([*a, *b]),
            Not(p) => p.free(),
            And(p, q) | Or(p, q) | Iff(p, q) | Implies(p, q) => {
                p.free().union(&q.free()).copied().collect()
            }
            All(v, p) | Exists(v, p) => {
                let mut variables = p.free();
                variables.remove(v);
                variables
            }
        }
    }

    fn substitute(&self, from: u8, to: u8) -> Option<Self> {
        use OrdinalFormula::*;
        if from >= 16 || to >= 16 {
            return None;
        }
        let variable = |v| if v == from { to } else { v };
        Some(match self {
            False | True => self.clone(),
            Eq(a, b) => Eq(variable(*a), variable(*b)),
            Member(a, b) => Member(variable(*a), variable(*b)),
            Not(p) => Not(Box::new(p.substitute(from, to)?)),
            And(p, q) => And(
                Box::new(p.substitute(from, to)?),
                Box::new(q.substitute(from, to)?),
            ),
            Or(p, q) => Or(
                Box::new(p.substitute(from, to)?),
                Box::new(q.substitute(from, to)?),
            ),
            Iff(p, q) => Iff(
                Box::new(p.substitute(from, to)?),
                Box::new(q.substitute(from, to)?),
            ),
            Implies(p, q) => Implies(
                Box::new(p.substitute(from, to)?),
                Box::new(q.substitute(from, to)?),
            ),
            All(v, _) | Exists(v, _) if *v == from => self.clone(),
            All(v, p) | Exists(v, p) => {
                if *v == to && p.free().contains(&from) {
                    return None;
                }
                let body = Box::new(p.substitute(from, to)?);
                if matches!(self, All(..)) {
                    All(*v, body)
                } else {
                    Exists(*v, body)
                }
            }
        })
    }

    // These are equivalences of classical equality logic over the pinned nonempty U.
    fn reduce(&self) -> Self {
        use OrdinalFormula::*;
        match self {
            Eq(a, b) if a == b => True,
            Not(p) => match p.reduce() {
                True => False,
                False => True,
                p => Not(Box::new(p)),
            },
            And(p, q) | Or(p, q) | Iff(p, q) | Implies(p, q) => {
                let (p, q) = (p.reduce(), q.reduce());
                match self {
                    And(..) => match (&p, &q) {
                        (False, _) | (_, False) => False,
                        (True, _) => q,
                        (_, True) => p,
                        _ if p == q => p,
                        _ => And(Box::new(p), Box::new(q)),
                    },
                    Or(..) => match (&p, &q) {
                        (True, _) | (_, True) => True,
                        (False, _) => q,
                        (_, False) => p,
                        _ if p == q => p,
                        _ => Or(Box::new(p), Box::new(q)),
                    },
                    Iff(..) if p == q => True,
                    Iff(..) => Iff(Box::new(p), Box::new(q)),
                    _ => match (&p, &q) {
                        (False, _) | (_, True) => True,
                        (True, _) => q,
                        _ => Implies(Box::new(p), Box::new(q)),
                    },
                }
            }
            All(v, p) | Exists(v, p) => {
                let p = p.reduce();
                if !p.free().contains(v) {
                    p
                } else if matches!(self, All(..)) {
                    All(*v, Box::new(p))
                } else {
                    Exists(*v, Box::new(p))
                }
            }
            _ => self.clone(),
        }
    }
}

// Bounded exhaustive propositional checking, without interpreting distinct names
// as unequal. Quantifiers and arbitrary extra atoms cannot enter this rule.
fn ordinal_entails(premises: &[OrdinalFormula], conclusion: &OrdinalFormula) -> bool {
    use OrdinalFormula::*;
    fn atoms(p: &OrdinalFormula, out: &mut BTreeSet<OrdinalFormula>) -> Option<()> {
        match p {
            Eq(..) | Member(..) => {
                out.insert(p.clone());
            }
            Not(p) => atoms(p, out)?,
            And(p, q) | Or(p, q) | Iff(p, q) | Implies(p, q) => {
                atoms(p, out)?;
                atoms(q, out)?;
            }
            True | False => {}
            _ => return None,
        }
        Some(())
    }
    fn value(p: &OrdinalFormula, values: &BTreeMap<OrdinalFormula, bool>) -> bool {
        match p {
            True => true,
            False => false,
            Eq(..) | Member(..) => values[p],
            Not(p) => !value(p, values),
            And(p, q) => value(p, values) && value(q, values),
            Or(p, q) => value(p, values) || value(q, values),
            Iff(p, q) => value(p, values) == value(q, values),
            Implies(p, q) => !value(p, values) || value(q, values),
            _ => false,
        }
    }
    let mut variables = BTreeSet::new();
    if premises
        .iter()
        .chain([conclusion])
        .any(|p| atoms(p, &mut variables).is_none())
        || variables.len() > 6
    {
        return false;
    }
    (0..1_u64 << variables.len()).all(|bits| {
        let values = variables
            .iter()
            .enumerate()
            .map(|(i, p)| (p.clone(), bits & (1 << i) != 0))
            .collect();
        !premises.iter().all(|p| value(p, &values)) || value(conclusion, &values)
    })
}

// Existence is a mandatory input. Extensionality supplies ONLY uniqueness.
// This is the conservative-definition rule for a single nonrecursive description.
fn name_ordinal_witness(
    existence: OrdinalFormula,
    witness: u8,
    previous: &[u8],
) -> Option<OrdinalFormula> {
    use OrdinalFormula::*;
    let Exists(bound, description) = existence else {
        return None;
    };
    let All(element, equivalence) = description.as_ref() else {
        return None;
    };
    let Iff(member, body) = equivalence.as_ref() else {
        return None;
    };
    if member.as_ref() != &Member(*element, bound)
        || bound == *element
        || !(6..8).contains(&witness)
        || previous.contains(&witness)
        || description.free().contains(&witness)
        || body
            .free()
            .iter()
            .any(|v| *v != *element && !previous.contains(v))
    {
        return None;
    }
    // Arbitrary candidate sets 8 and 9 satisfy the same defining body at an
    // arbitrary element. Generalization and TG extensionality then yield 8=9.
    let a = Member(*element, 8);
    let b = Member(*element, 9);
    if !ordinal_entails(
        &[
            Iff(Box::new(a.clone()), body.clone()),
            Iff(Box::new(b.clone()), body.clone()),
        ],
        &Iff(Box::new(a), Box::new(b)),
    ) {
        return None;
    }
    description.substitute(bound, witness)
}

/// Checks the fixed partial-replacement/Pair/extensionality derivation of 0 and 1.
/// No caller formula, witness name, registration or additional axiom is accepted.
/// The private quantified templates are bounded, capture-checked TG instances.
#[must_use]
pub fn check_tg_finite_ordinals(interface: Hash) -> Option<TgFiniteOrdinals> {
    use OrdinalFormula::*;
    let digest = builtin_tg_digest()?;
    // Bind this rule to the reviewed basis, rather than a future same-spelling core.
    if digest
        != Hash::from_lower_hex("e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335")?
        || interface != digest
    {
        return None;
    }
    // x=0,y=1,z=2,A=3,B=4 are distinct schema variables. A is arbitrary;
    // nonempty U supplies a domain, and the final empty image has no free A.
    let phi = Not(Box::new(Eq(0, 0)));
    let functionality = All(
        0,
        Box::new(All(
            1,
            Box::new(All(
                2,
                Box::new(Implies(
                    Box::new(And(Box::new(phi.clone()), Box::new(phi.clone()))),
                    Box::new(Eq(1, 2)),
                )),
            )),
        )),
    );
    if functionality.reduce() != True || phi.substitute(1, 2)? != phi {
        return None;
    }
    // Modus ponens on the approved partial-replacement instance. The empty
    // relation is functional without any totality premise or selected source fact.
    let related = Exists(0, Box::new(And(Box::new(Member(0, 3)), Box::new(phi))));
    let image = Exists(
        4,
        Box::new(All(
            1,
            Box::new(Iff(Box::new(Member(1, 4)), Box::new(related))),
        )),
    );
    let empty = image.reduce();
    if !empty.free().is_empty() {
        return None;
    }
    let zero = name_ordinal_witness(empty, 6, &[])?;
    // Approved Pair(p,zero,zero); p and the arbitrary element are fresh.
    let singleton = Exists(
        4,
        Box::new(All(
            0,
            Box::new(Iff(
                Box::new(Member(0, 4)),
                Box::new(Or(Box::new(Eq(0, 6)), Box::new(Eq(0, 6)))),
            )),
        )),
    )
    .reduce();
    let one = name_ordinal_witness(singleton, 7, &[6])?;
    // Independently refute zero=one from the two witness laws and ordinary
    // predicate congruence in the second membership operand.
    let congruence = Implies(
        Box::new(Eq(6, 7)),
        Box::new(Iff(Box::new(Member(6, 6)), Box::new(Member(6, 7)))),
    );
    let All(zv, zd) = &zero else {
        return None;
    };
    let All(ov, od) = &one else {
        return None;
    };
    if !ordinal_entails(
        &[
            zd.substitute(*zv, 6)?.reduce(),
            od.substitute(*ov, 6)?.reduce(),
            congruence,
        ],
        &Not(Box::new(Eq(6, 7))),
    ) {
        return None;
    }
    Some(TgFiniteOrdinals {
        interface,
        descriptions: [zero, one],
    })
}

// Fixed TG Pair/Extensionality instances on the checked ordinal witnesses.
// FiniteRecordDerivation's canonical sets identify sets by exactly their members;
// pair_parts proves decomposition, and project proves the unique graph edge.
// No native tuple, caller axiom or opaque inequality enters this derivation.
pub(crate) fn check_boolean_pairing(core: &CoreIr, ordinals: &TgFiniteOrdinals) -> Option<()> {
    if builtin_tg_digest()? != ordinals.interface_digest() {
        return None;
    }
    let mut proof = FiniteRecordDerivation::new(core);
    let zero = proof.set(vec![]);
    let one = proof.set(vec![zero]);
    let bits = [zero, one];
    if ordinals.equals(0, 1)?
        || ordinals.member(0, 0)?
        || ordinals.member(1, 0)?
        || !ordinals.member(0, 1)?
        || ordinals.member(1, 1)?
        || !proof.ground(zero)
        || !proof.ground(one)
        || zero == one
    {
        return None;
    }
    let pair = |proof: &mut FiniteRecordDerivation<'_>, x, y| {
        let singleton = proof.set(vec![x]);
        let doubleton = proof.set(vec![x, y]);
        proof.set(vec![singleton, doubleton])
    };
    let mut encodings = BTreeSet::new();
    for x in bits {
        for y in bits {
            // Three approved Pair instances construct {{x},{x,y}} uniquely.
            let tuple = pair(&mut proof, x, y);
            if !encodings.insert(tuple) || proof.pair_parts(tuple)? != (x, y) {
                return None;
            }
            let edges = vec![pair(&mut proof, zero, x), pair(&mut proof, one, y)];
            let record = proof.set(edges);
            if proof.project(record, zero)? != x || proof.project(record, one)? != y {
                return None;
            }
            // The full four-case enumeration proves normalization is identity
            // on each complete Boolean guard. Replacing either coordinate
            // constructs another admitted encoding, preserving its sibling.
            for (lane, key) in bits.iter().enumerate() {
                for replacement in bits {
                    let mut updated = Vec::new();
                    for (field, old) in [(zero, x), (one, y)] {
                        let value = if field == *key { replacement } else { old };
                        updated.push(pair(&mut proof, field, value));
                    }
                    let updated = proof.set(updated);
                    if proof.project(updated, *key)? != replacement
                        || proof.project(updated, bits[1 - lane])? != [x, y][1 - lane]
                    {
                        return None;
                    }
                }
            }
        }
    }
    (encodings.len() == 4).then_some(())
}

/// Checks the bounded Boolean identity's E2 and all-execution E4 independently.
/// The mode interpretation is conditional on its conservative source definition;
/// VC must authenticate that definition and the original source/obligation joins.
/// Success retains no Proof policy status and introduces no function equation.
#[must_use]
pub fn check_boolean_algorithm(
    core: &CoreIr,
    cfg: &mizar_core::control_flow::ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
) -> Option<[u8; 2]> {
    boolean_profile(core, cfg, mode, ordinals)?;
    let paths = crate::computation::boolean_paths(core, cfg, mode, ordinals).ok()?;
    let results = [paths[0].0?, paths[1].0?];
    (results == [0, 1]).then_some(results)
}

pub(crate) fn boolean_guard(
    core: &CoreIr,
    guard: CoreFormulaId,
    variable: CoreVarId,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
) -> bool {
    use CoreFormulaKind as F;
    let variable_term = |id, variable| {
        core.terms()
            .get(id)
            .is_some_and(|term| term.kind == CoreTermKind::Var(variable))
    };
    let Some(F::And(parts)) = core.formulas().get(guard).map(|f| &f.kind) else {
        return false;
    };
    let [nominal, alternatives] = parts.as_slice() else {
        return false;
    };
    let Some(F::TypePred { subject, ty }) = core.formulas().get(*nominal).map(|f| &f.kind) else {
        return false;
    };
    if ty.as_str() != mode || !variable_term(*subject, variable) {
        return false;
    }
    let Some(F::Or(choices)) = core.formulas().get(*alternatives).map(|f| &f.kind) else {
        return false;
    };
    choices.len() == 2 && choices.iter().enumerate().all(|(value, choice)| {
            let Some(F::Equals { left, right }) = core.formulas().get(*choice).map(|f| &f.kind) else { return false; };
            variable_term(*left, variable) && matches!(core.terms().get(*right).map(|t| &t.kind), Some(CoreTermKind::Numeral(text)) if ordinals.numeral(text) == Some(value as u8))
        })
}

pub(crate) fn boolean_profile<'a>(
    core: &'a CoreIr,
    cfg: &'a mizar_core::control_flow::ControlFlowOutput,
    mode: &str,
    ordinals: &TgFiniteOrdinals,
) -> Option<(
    &'a mizar_core::core_ir::CoreAlgorithm,
    &'a mizar_core::control_flow::ControlFlowIr,
)> {
    use CoreAlgorithmStmtKind as S;
    use CoreFormulaKind as F;
    // E5 additionally requires the original direct identity contract and body.
    let (algorithm, flow) =
        crate::computation::state_profile(core, cfg, mode, ordinals, &[]).ok()?;
    let parameter = &algorithm.params[0];
    let result = algorithm.result.as_ref()?;
    if core.terms().len() > 32
        || core.formulas().len() > 64
        || flow.blocks.len() > 8
        || !algorithm.declared_terminating
        || !algorithm.contracts.requires.is_empty()
        || algorithm.contracts.ensures.len() != 1
    {
        return None;
    }
    let variable_term = |id, variable| {
        core.terms()
            .get(id)
            .is_some_and(|term| term.kind == CoreTermKind::Var(variable))
    };
    let postcondition = *algorithm.contracts.ensures.first()?;
    let F::Equals { left, right } = &core.formulas().get(postcondition)?.kind else {
        return None;
    };
    if !variable_term(*left, result.var) || !variable_term(*right, parameter.var) {
        return None;
    }
    let [root] = algorithm.statements.as_slice() else {
        return None;
    };
    let statement = |id| core.algorithm_statements().get(id).map(|s| &s.kind);
    match statement(*root)? {
        S::Return(Some(_)) if core.algorithm_statements().len() == 1 => {}
        S::If {
            condition,
            then_body,
            else_body,
        } if core.algorithm_statements().len() == 3 => {
            if !matches!(core.formulas().get(*condition)?.kind, F::Equals { .. }) {
                return None;
            }
            let ([yes], [no]) = (then_body.as_slice(), else_body.as_slice()) else {
                return None;
            };
            if yes == no
                || yes == root
                || no == root
                || !matches!(statement(*yes)?, S::Return(Some(_)))
                || !matches!(statement(*no)?, S::Return(Some(_)))
            {
                return None;
            }
        }
        _ => return None,
    }
    Some((algorithm, flow))
}

#[cfg(test)]
mod tests;

/// Checks the sealed sequence in the old signature at each declaration.
/// Returns the native schema and TG basis only for immediate local policy use.
pub fn check_definitions(
    sequence: &mizar_core::source_sequent::DefinitionSequence<'_>,
) -> Result<(u16, Hash), String> {
    let basis = builtin_tg_digest().ok_or("kernel.definition.foundation")?;
    for (i, item) in sequence.items().iter().enumerate() {
        if item.kind == mizar_core::source_sequent::DefinitionRole::Structure {
            let core = mizar_core::elaborator::SourceStructureCoreNormalizer::lower_declaration(
                sequence,
                &item.symbol,
            )?;
            let checked = check_finite_structure(&core)
                .ok_or("structures.proof.finite_derivation_refused")?;
            if checked.foundation() != &basis || checked.checker_schema_version() != 1 {
                return Err("kernel.definition.foundation".into());
            }
            continue;
        }
        definitions::check(sequence, i).map_err(|e| format!("kernel.{e}"))?;
    }
    if let Some((index, goal)) = sequence.assertion() {
        definitions::assertion(sequence, index, goal).map_err(|e| format!("kernel.{e}"))?;
    }
    Ok((1, basis))
}

mod definitions {
    use super::*;
    use E::*;
    use mizar_core::source_sequent::{
        DefinitionExpr as E, DefinitionItem, DefinitionRole as K, DefinitionSequence,
        DefinitionStep as Step,
    };

    fn substitute(e: &E, replacements: &[(E, E)]) -> E {
        let sub = |t: &E| Box::new(substitute(t, replacements));
        let terms = |ts: &[E]| {
            ts.iter()
                .map(|t| substitute(t, replacements))
                .collect::<Vec<_>>()
        };
        match e {
            Var(_) | It => replacements
                .iter()
                .find(|(from, _)| from == e)
                .map_or_else(|| e.clone(), |(_, to)| to.clone()),
            Enumeration(xs) => {
                Enumeration(xs.iter().map(|x| substitute(x, replacements)).collect())
            }
            Constructor(i, indices, fields) => Constructor(*i, terms(indices), terms(fields)),
            // Specialize only the checked declaration's own aggregate laws.
            App(i, args) => {
                let args = terms(args);
                if let [actuals @ .., Constructor(owner, indices, _)] = args.as_slice()
                    && owner == i
                    && actuals == indices
                {
                    True
                } else {
                    App(*i, args)
                }
            }
            Select(i, indices, field, base) => {
                let indices = terms(indices);
                let base = sub(base);
                if let Constructor(owner, actuals, fields) = &*base
                    && owner == i
                    && *actuals == indices
                    && let Some(value) = fields.get(*field)
                {
                    return value.clone();
                }
                Select(*i, indices, *field, base)
            }
            Eq(a, b) => Eq(sub(a), sub(b)),
            Member(a, b) => Member(sub(a), sub(b)),
            Not(a) => Not(sub(a)),
            And(a, b) => And(sub(a), sub(b)),
            Or(a, b) => Or(sub(a), sub(b)),
            Implies(a, b) => Implies(sub(a), sub(b)),
            Iff(a, b) => Iff(sub(a), sub(b)),
            All(v, p) | Exists(v, p) => {
                let mut active = replacements
                    .iter()
                    .filter(|(from, _)| from != &Var(*v))
                    .cloned()
                    .collect::<Vec<_>>();
                let mut id = *v;
                if active.iter().any(|(_, to)| occurs(to, &Var(*v))) {
                    id = usize::MAX;
                    while occurs(p, &Var(id))
                        || active
                            .iter()
                            .any(|(a, b)| occurs(a, &Var(id)) || occurs(b, &Var(id)))
                    {
                        id -= 1;
                    }
                    active.push((Var(*v), Var(id)));
                }
                let body = Box::new(substitute(p, &active));
                if matches!(e, All(..)) {
                    All(id, body)
                } else {
                    Exists(id, body)
                }
            }
            _ => e.clone(),
        }
    }

    fn replace_var(e: &E, v: usize, term: &E) -> E {
        substitute(e, &[(Var(v), term.clone())])
    }
    fn instantiate(e: &E, args: &[E], it: Option<&E>) -> E {
        let mut sub = args
            .iter()
            .enumerate()
            .map(|(i, x)| (Var(i), x.clone()))
            .collect::<Vec<_>>();
        if let Some(value) = it {
            sub.push((It, value.clone()));
        }
        substitute(e, &sub)
    }

    // Reuse the finite TG propositional checker. Only identity reflexivity
    // and symmetry are built in. Even a quantified subformula is an opaque atom.
    fn boolean_consequence(premises: &[E], goal: &E) -> bool {
        if *goal == True || premises.contains(goal) {
            return true;
        }
        use OrdinalFormula as O;
        fn lower(e: &E, atoms: &mut BTreeMap<E, u8>) -> Option<O> {
            let mut sub = |p: &E| lower(p, atoms).map(Box::new);
            Some(match e {
                True => O::True,
                Eq(a, b) if a == b => O::True,
                Not(p) => O::Not(sub(p)?),
                And(a, b) => O::And(sub(a)?, sub(b)?),
                Or(a, b) => O::Or(sub(a)?, sub(b)?),
                Implies(a, b) => O::Implies(sub(a)?, sub(b)?),
                Iff(a, b) => O::Iff(sub(a)?, sub(b)?),
                _ => {
                    // Compare premises and instantiated guards at the same projections.
                    let key = match substitute(e, &[]) {
                        True => return Some(O::True),
                        Eq(a, b) if a == b => return Some(O::True),
                        Eq(a, b) if a > b => Eq(b, a),
                        atom => atom,
                    };
                    let n = u8::try_from(atoms.len()).ok()?;
                    O::Member(*atoms.entry(key).or_insert(n), 0)
                }
            })
        }
        let mut atoms = BTreeMap::new();
        let Some(facts) = premises
            .iter()
            .map(|p| lower(p, &mut atoms))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        lower(goal, &mut atoms).is_some_and(|g| ordinal_entails(&facts, &g))
    }

    fn structure_subject<'a>(items: &[DefinitionItem], guard: &'a E) -> Option<&'a E> {
        let App(i, args) = guard else { return None };
        let owner = items.get(*i)?;
        let (subject, indices) = args.split_last()?;
        (owner.kind == K::Structure
            && indices.len() == owner.parameters.len()
            && !indices.iter().any(|arg| occurs(arg, subject)))
        .then_some(subject)
    }

    fn applications(
        sequence: &DefinitionSequence<'_>,
        end: usize,
        e: &E,
        facts: &[E],
    ) -> Result<(), &'static str> {
        let items = &sequence.items()[..end];
        let check = |e| applications(sequence, end, e, facts);
        // Called only after checking the complete subject. A selected value
        // inherits just the result guard proved for this receiver and field.
        let guarded = |i: usize, indices: &[E], subject: &E| match subject {
            Constructor(j, actuals, _) => *j == i && actuals == indices,
            Select(j, actuals, member, receiver) => sequence
                .structure(&items[*j].symbol)
                .and_then(|layout| {
                    layout
                        .local_field_instance(items, actuals, *member, receiver)
                        .ok()?
                })
                .is_some_and(|(target, args)| target == i && args == indices),
            _ => {
                let mut args = indices.to_vec();
                args.push(subject.clone());
                facts.contains(&App(i, args))
            }
        };
        match e {
            EmptySet => {
                // The checked empty image is the unique set with no members.
                builtin_tg_digest()
                    .and_then(check_tg_finite_ordinals)
                    .ok_or("definition.foundation")?;
            }
            Enumeration(xs) if !xs.is_empty() => {
                // Under the checked TG basis start with Pair(x,x), then
                // adjoin y by Union(Pair(acc,Pair(y,y))). Extensionality
                // makes order and repeated elements immaterial.
                xs.iter().try_for_each(check)?;
            }
            Constructor(i, indices, _) | Select(i, indices, ..) => {
                let owner = items.get(*i).ok_or("definition.circular")?;
                let layout = sequence
                    .structure(&owner.symbol)
                    .ok_or("definition.expression")?;
                let structure = layout.structures().last().ok_or("definition.expression")?;
                if indices.len() != owner.parameters.len() {
                    return Err("definition.expression");
                }
                indices.iter().try_for_each(check)?;
                if let Select(_, _, field, base) = e {
                    check(base)?;
                    if structure.members().get(*field).is_none() || !guarded(*i, indices, base) {
                        return Err("definition.application_guard");
                    }
                } else if let Constructor(_, _, fields) = e {
                    if fields.len() != structure.members().len() {
                        return Err("definition.expression");
                    }
                    // Even fields discarded by a projection must be admissible.
                    for (field, value) in fields.iter().enumerate() {
                        check(value)?;
                        if let Some((target, args)) = layout
                            .local_field_instance(items, indices, field, e)
                            .map_err(|_| "definition.expression")?
                            && !guarded(target, &args, value)
                        {
                            return Err("definition.application_guard");
                        }
                    }
                }
            }
            App(i, args) => {
                let row = items.get(*i).ok_or("definition.circular")?;
                for arg in args {
                    check(arg)?;
                }
                if args.len()
                    != row.parameters.len()
                        + usize::from(matches!(row.kind, K::Mode | K::Structure))
                    || !row.parameters.iter().chain([&row.assumption]).all(|g| {
                        let goal = instantiate(g, args, None);
                        if let App(j, terms) = &goal
                            && items[*j].kind == K::Structure
                            && let [indices @ .., subject @ Select(..)] = terms.as_slice()
                        {
                            return guarded(*j, indices, subject);
                        }
                        boolean_consequence(facts, &goal)
                    })
                {
                    return Err("definition.application_guard");
                }
            }
            Implies(a, b) => {
                check(a)?;
                let mut context = facts.to_vec();
                context.push(*a.clone());
                applications(sequence, end, b, &context)?;
            }
            Exists(v, p) => {
                // Only the binder's own structure guard scopes the body.
                if let And(guard, body) = p.as_ref()
                    && structure_subject(items, guard) == Some(&Var(*v))
                {
                    check(guard)?;
                    let mut context = facts.to_vec();
                    context.push(*guard.clone());
                    applications(sequence, end, body, &context)?;
                } else {
                    check(p)?;
                }
            }
            Eq(a, b) | Member(a, b) | And(a, b) | Or(a, b) | Iff(a, b) => {
                check(a)?;
                check(b)?;
            }
            Not(p) | All(_, p) => check(p)?,
            True | Var(_) | It => {}
            _ => return Err("definition.expression"),
        }
        Ok(())
    }

    fn inhabited(sequence: &DefinitionSequence<'_>, index: usize, guard: &E, params: &[E]) -> bool {
        let items = &sequence.items()[..index];
        let module = sequence.items()[index].symbol.module();
        if let Some(subject) = structure_subject(items, guard) {
            return *subject == It;
        }
        match guard {
            True => true,
            App(i, _) if items[*i].kind == K::Mode => true,
            _ => items.iter().any(|r| {
                r.kind == K::Registration
                    && (r.symbol.module() == module
                        || sequence.imports_registration(module, &r.symbol))
                    && r.parameters == params
                    && unique_body(r) == Some(guard)
            }),
        }
    }

    fn block(
        sequence: &DefinitionSequence<'_>,
        index: usize,
        mut goal: E,
        steps: &[Step],
        mut local: Vec<E>,
        domain: usize,
    ) -> Result<(), &'static str> {
        let unproved = "theorem.unproved";
        let Some((Step::Thus { citations, facts }, steps)) = steps.split_last() else {
            return Err(unproved);
        };
        // Replay before normalization, even if the original goal was automatic.
        for step in steps {
            match step {
                Step::Let => {
                    let All(_, body) = goal else {
                        return Err(unproved);
                    };
                    goal = *body;
                }
                Step::Assume => {
                    let Implies(p, body) = goal else {
                        return Err(unproved);
                    };
                    local.push(*p);
                    goal = *body;
                }
                Step::Take(t) => {
                    let Exists(v, body) = goal else {
                        return Err(unproved);
                    };
                    applications(sequence, index, t, &local)?;
                    goal = replace_var(&body, v, t);
                }
                Step::Claim(p, child) => {
                    applications(sequence, index, p, &local)?;
                    block(sequence, index, p.clone(), child, local.clone(), domain)?;
                    local.push(p.clone());
                }
                _ => return Err(unproved),
            }
        }
        // Declaration guards are ambient. Local proof labels start after them.
        let (guards, labels) = local.split_at(domain);
        let mut premises = guards.to_vec();
        for i in facts {
            premises.push(labels.get(*i).ok_or(unproved)?.clone());
        }
        theorem(&sequence.items()[..index], citations, premises, &goal)
            .then_some(())
            .ok_or(unproved)
    }

    // Check the full obligation after replaying its producer. A transferred
    // theorem needs both the original instance and the same post-write fact.
    pub(super) fn assertion(
        sequence: &DefinitionSequence<'_>,
        index: usize,
        goal: &E,
    ) -> Result<(), &'static str> {
        let items = sequence.items();
        applications(sequence, items.len(), goal, &[])?;
        if let Some(steps) = sequence.proof(items.len()) {
            let mut goal = goal;
            let mut facts = Vec::new();
            for step in steps {
                match step {
                    Step::Assume => {
                        let Implies(state, rest) = goal else {
                            return Err("theorem.unproved");
                        };
                        facts.push((**state).clone());
                        goal = rest;
                    }
                    Step::Claim(p, proof) => {
                        let [Step::Thus { citations, .. }] = proof.as_slice() else {
                            return Err("theorem.unproved");
                        };
                        let [i] = citations.as_slice() else {
                            return Err("theorem.unproved");
                        };
                        if applications(sequence, items.len(), p, &facts).is_ok()
                            && checkpoint(items, *i, &facts, p)
                        {
                            facts.push(p.clone());
                        }
                    }
                    _ => return Err("theorem.unproved"),
                }
            }
            let uses = sequence.assertion_citations();
            if uses.len() > 1 {
                if !matches!(goal, All(..) | Exists(..)) {
                    return Err("theorem.unproved");
                }
                // Eligibility precedes search, including for unused citations.
                let mut citations = Vec::new();
                let mut laws = BTreeMap::new();
                for (_, origin, i) in uses {
                    let row = items.get(*i).ok_or("theorem.unproved")?;
                    if origin.symbol() != &row.symbol {
                        return Err("theorem.unproved");
                    }
                    match row.kind {
                        K::Predicate => {}
                        K::Theorem if row.parameters.is_empty() => {
                            laws.insert(*i, unique_body(row).ok_or("theorem.unproved")?);
                        }
                        _ => return Err("theorem.unproved"),
                    }
                    citations.push(*i);
                }
                // Keep the ordinary proof budget available even with redundant
                // laws. For joint use supply the closed, checked propositions
                // once in declaration order, including all their guards.
                if !laws.is_empty() {
                    if theorem(items, &citations, facts.clone(), goal) {
                        return Ok(());
                    }
                    facts.extend(laws.into_values().cloned());
                }
                return theorem(items, &citations, facts, goal)
                    .then_some(())
                    .ok_or("theorem.unproved");
            }
            if checkpoint(items, index, &facts, goal) {
                return Ok(());
            }
            // Project only a complete universal conjunct of the cited original.
            // Keep every guard under its binder, without unfolding definitions.
            let row = &items[index];
            if matches!(goal, All(..))
                && let [(_, origin, slot)] = uses
                && *slot == index
                && origin.symbol() == &row.symbol
                && row.kind == K::Theorem
                && row.parameters.is_empty()
                && let Some(law @ And(..)) = unique_body(row)
            {
                let mut parts = Vec::new();
                conjuncts(law, &mut parts);
                if parts.iter().any(|part| alpha_equivalent(part, goal)) {
                    return Ok(());
                }
            }
            return Err("theorem.unproved");
        }
        let row = &items[index];
        let proved = match row.kind {
            K::Theorem if row.parameters.is_empty() => {
                unique_body(row).is_some_and(|law| match goal {
                    And(before, after) => universal_instance(law, before) && before == after,
                    _ => universal_instance(law, goal),
                })
            }
            K::Functor => {
                let expanded = normalize(items, &[index], goal, 64);
                boolean_consequence(&[], &expanded)
            }
            _ => false,
        };
        proved.then_some(()).ok_or("theorem.unproved")
    }

    fn checkpoint(items: &[DefinitionItem], index: usize, facts: &[E], goal: &E) -> bool {
        let row = &items[index];
        if row.kind == K::Predicate && matches!(goal, All(..) | Exists(..)) {
            return theorem(items, &[index], facts.to_vec(), goal);
        }
        if row.kind == K::Functor && matches!(goal, Eq(..)) {
            return facts.contains(goal);
        }
        if row.kind == K::Functor
            && matches!(goal, Member(_, set) if matches!(set.as_ref(), App(i, _) if *i == index))
        {
            return prove_from(items, &[index], facts, goal, 64);
        }
        if row.kind != K::Theorem || !row.parameters.is_empty() {
            return false;
        }
        let Some(mut law) = unique_body(row) else {
            return false;
        };
        if universal_instance(law, goal) || alpha_equivalent(law, goal) {
            return true;
        }
        // For a shorter universal prefix, prove the whole guarded matrix at
        // arbitrary values. Only these fresh variables can be generalized.
        let (mut remaining, mut matrix) = (law, goal);
        let mut opening = Vec::new();
        let mut fresh = usize::MAX;
        while let (All(_, rest), All(v, body)) = (remaining, matrix) {
            while occurs(law, &Var(fresh))
                || occurs(goal, &Var(fresh))
                || facts.iter().any(|p| occurs(p, &Var(fresh)))
            {
                fresh -= 1;
            }
            opening.push((Var(*v), Var(fresh)));
            fresh -= 1;
            remaining = rest;
            matrix = body;
        }
        if !opening.is_empty()
            && matches!(remaining, All(..))
            && universal_instance(law, &substitute(matrix, &opening))
        {
            return true;
        }
        // A witness such as a selected serial may occur only in a guard.
        // Infer it from an established conjunct, then recheck the complete
        // simultaneous instance. A matching conclusion alone is insufficient.
        let mut vars = BTreeSet::new();
        while let All(v, body) = law {
            vars.insert(*v);
            law = body;
        }
        let Implies(guard, result) = law else {
            return false;
        };
        let mut bindings = Vec::new();
        infer(result, goal, &mut vars, &mut bindings);
        let mut parts = Vec::new();
        conjuncts(guard, &mut parts);
        for &part in &parts {
            for fact in facts {
                let mut rest = vars.clone();
                let mut candidate = bindings.clone();
                infer(part, fact, &mut rest, &mut candidate);
                if rest.len() < vars.len() && substitute(part, &candidate) == *fact {
                    vars = rest;
                    bindings = candidate;
                    break;
                }
            }
        }
        vars.is_empty()
            && alpha_equivalent(&substitute(result, &bindings), goal)
            && parts.iter().all(|p| {
                let required = substitute(p, &bindings);
                facts
                    .iter()
                    .any(|f| boolean_consequence(std::slice::from_ref(f), &required))
            })
    }

    // A cited formula is specialized only at a use whose full domain was
    // checked in this sequent. Never move instances across quantified scopes.
    fn theorem(items: &[DefinitionItem], citations: &[usize], mut facts: Vec<E>, goal: &E) -> bool {
        // All applications have been checked, including unselected fields.
        let reduced = substitute(goal, &[]);
        let mut goal = &reduced;
        // Only explicitly cited, unconditional theorems from the checked prefix.
        let cited = citations.iter().filter_map(|&i| {
            let row = items.get(i)?;
            if row.kind == K::Theorem && row.parameters.is_empty() {
                unique_body(row)
            } else {
                None
            }
        });
        let mut pending = cited.clone();
        let mut seen = 0;
        let mut universals = Vec::new();
        // Alpha renaming preserves the number of leading universal binders.
        let depth = |mut p: &E| {
            let mut n = 0usize;
            while let All(_, body) = p {
                n += 1;
                p = body;
            }
            n
        };
        loop {
            if facts.iter().any(|law| universal_instance(law, goal))
                || cited
                    .clone()
                    .any(|law| alpha_equivalent(law, goal) || universal_instance(law, goal))
            {
                return true;
            }
            match goal {
                All(_, body) => {
                    // Keep both guards under their binders. Premises only grow
                    // along this prefix, so normalize each once for this check.
                    let mut remember = |fact: &E| {
                        let fact = normalize(items, citations, fact, 64);
                        let mut parts = Vec::new();
                        conjuncts(&fact, &mut parts);
                        for part in parts {
                            if matches!(part, All(..)) {
                                universals.push((depth(part), part.clone()));
                            }
                        }
                    };
                    pending.by_ref().for_each(&mut remember);
                    facts[seen..].iter().for_each(remember);
                    seen = facts.len();
                    if !universals.is_empty()
                        && let whole @ All(..) = normalize(items, citations, goal, 64)
                    {
                        let n = depth(&whole);
                        if universals
                            .iter()
                            .any(|(d, law)| *d == n && alpha_equivalent(law, &whole))
                        {
                            return true;
                        }
                    }
                    goal = body;
                }
                Implies(p, body) => {
                    facts.push(*p.clone());
                    goal = body;
                }
                _ => break,
            }
        }
        // A checked Structure parameter is still a logical guard. Specialize
        // the cited equivalence at this sequent only, never below a binder.
        let mut laws = Vec::new();
        let mut pending: Vec<_> = facts.iter().chain([goal]).collect();
        while let Some(e) = pending.pop() {
            match e {
                App(i, args) if citations.contains(i) => {
                    let row = &items[*i];
                    if row.kind == K::Predicate
                        && row
                            .parameters
                            .iter()
                            .any(|g| structure_subject(items, g).is_some())
                        && let Some(body) = unique_body(row)
                    {
                        let mut law = Iff(e.clone().into(), instantiate(body, args, None).into());
                        for guard in row.parameters.iter().rev().filter(|g| **g != True) {
                            law = Implies(instantiate(guard, args, None).into(), law.into());
                        }
                        laws.push(law);
                    }
                }
                Or(a, b) | And(a, b) | Implies(a, b) | Iff(a, b) => pending.extend([a.as_ref(), b]),
                Not(p) => pending.push(p),
                _ => {}
            }
        }
        facts.extend(laws);
        let mut work = vec![goal];
        while let Some(e) = work.pop() {
            match e {
                App(i, args) => {
                    let def = &items[*i];
                    if citations.contains(i) && def.kind == K::Functor {
                        for (guard, body) in &def.cases {
                            let instance = instantiate(body, args, Some(e));
                            let law = if def.equals {
                                Eq(e.clone().into(), instance.into())
                            } else {
                                instance
                            };
                            facts.push(Implies(instantiate(guard, args, None).into(), law.into()));
                        }
                    }
                    work.extend(args);
                }
                Constructor(_, indices, fields) => work.extend(indices.iter().chain(fields)),
                Select(_, indices, _, _) => work.extend(indices),
                Enumeration(xs) => work.extend(xs),
                Eq(a, b) | Member(a, b) | Or(a, b) | And(a, b) | Iff(a, b) => {
                    work.push(a);
                    work.push(b);
                }
                Not(p) => work.push(p),
                _ => {}
            }
        }
        prove_from(items, citations, &facts, goal, 64)
    }

    pub(super) fn check(
        sequence: &DefinitionSequence<'_>,
        index: usize,
    ) -> Result<(), &'static str> {
        let items = &sequence.items()[..index];
        let row = &sequence.items()[index];
        let check = |e: &E, facts: &[E]| applications(sequence, index, e, facts);
        let mut facts = vec![];
        for (i, g) in row.parameters.iter().enumerate() {
            check(g, &facts)?;
            if !inhabited(
                sequence,
                index,
                &replace_var(g, i, &It),
                &row.parameters[..i],
            ) {
                return Err("definition.inhabitation");
            }
            facts.push(g.clone());
        }
        check(&row.assumption, &facts)?;
        facts.push(row.assumption.clone());
        check(&row.result_guard, &facts)?;
        if !inhabited(sequence, index, &row.result_guard, &row.parameters) {
            return Err("definition.inhabitation");
        }
        if let Some(root) = &row.original {
            check(root, &facts)?;
        }
        if !row.properties.is_empty()
            && row.kind == K::Functor
            && (row.equals
                || row.cases.len() != 1
                || row.parameters != [True, True]
                || row.assumption != True)
        {
            return Err("definition.property");
        }
        let explicit = row.correctness.iter().any(Option::is_some);
        let mut automatic = true;
        for (i, (guard, body)) in row.cases.iter().enumerate() {
            check(guard, &facts)?;
            let mut context = facts.clone();
            context.push(guard.clone());
            check(body, &context)?;
            for (other, prior) in &row.cases[..i] {
                context.push(other.clone());
                let agree = if row.equals { Eq } else { Iff };
                if !boolean_consequence(&context, &agree(body.clone().into(), prior.clone().into()))
                {
                    return Err("definition.overlap");
                }
                context.pop();
            }
            match row.kind {
                K::Predicate | K::Attribute => {}
                K::Redefinition => {
                    let original = match row.original.as_ref().ok_or("refinement.target")? {
                        App(root, args) => {
                            let [(_, p)] = items[*root].cases.as_slice() else {
                                return Err("refinement.target");
                            };
                            instantiate(p, args, None)
                        }
                        other => other.clone(),
                    };
                    let goal = Iff(
                        Box::new(original),
                        Box::new(predicates(items, body, items.len() + 1)),
                    );
                    if !boolean_consequence(&context, &goal) {
                        return Err("refinement.coherence");
                    }
                }
                K::Registration => witness(items, row)?,
                K::Mode => {
                    if !inhabited(sequence, index, body, &row.parameters) {
                        return Err("mode.inhabitation");
                    }
                    if !row.properties.is_empty() {
                        let subject = usize::MAX;
                        let expanded = predicates(
                            items,
                            &instantiate(body, &[], Some(&Var(subject))),
                            items.len() + 1,
                        );
                        if !bounded(items, &expanded, subject) {
                            return Err("mode.set_bound");
                        }
                    }
                }
                K::Functor => {
                    let result = if row.equals {
                        Some(body)
                    } else if let Eq(x, t) = body
                        && **x == It
                        && !occurs(t, &It)
                    {
                        Some(t.as_ref())
                    } else {
                        None
                    };
                    if let Some(term) = result {
                        if !row.properties.is_empty() {
                            return Err("definition.property");
                        }
                        let guard = instantiate(&row.result_guard, &[], Some(term));
                        if !boolean_consequence(&context, &guard)
                            && !boolean_consequence(
                                &context,
                                &predicates(items, &guard, items.len() + 1),
                            )
                        {
                            if !explicit {
                                return Err("definition.result_guard");
                            }
                            automatic = false;
                        }
                    } else if row.result_guard != True {
                        if !explicit || !row.properties.is_empty() {
                            return Err("definition.result_guard");
                        }
                        automatic = false;
                    } else {
                        if let Or(a, b) = body
                            && let Eq(x, t) = a.as_ref()
                            && let Eq(y, u) = b.as_ref()
                            && **x == It
                            && **y == It
                            && !occurs(t, &It)
                            && !occurs(u, &It)
                        {
                            if !boolean_consequence(&context, &Eq(t.clone(), u.clone())) {
                                if !explicit {
                                    return Err("definition.uniqueness");
                                }
                                automatic = false;
                            }
                            if !row.properties.is_empty() {
                                return Err("definition.property");
                            }
                        } else if let Err(reason) = construction(items, row, body) {
                            if !explicit || !row.properties.is_empty() {
                                return Err(reason);
                            }
                            automatic = false;
                        }
                    }
                }
                K::Assertion => {
                    if !theorem(items, &row.citations, vec![], body) {
                        return Err("assertion.unproved");
                    }
                }
                K::Theorem => {
                    if let Some(steps) = sequence.proof(index) {
                        block(sequence, index, body.clone(), steps, vec![], 0)?;
                    } else if !theorem(items, &row.citations, vec![], body) {
                        return Err("theorem.unproved");
                    }
                }
                _ => return Err("definition.kind"),
            }
        }
        if explicit {
            // Rebuild both obligations from this declaration, never a supplied goal.
            // Candidate slots lie between the formals and source quantifiers.
            let x = row.parameters.len();
            let y = x + 1;
            let mut relation = row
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
                .ok_or("definition.existence")?;
            if row.result_guard != True {
                relation = And(row.result_guard.clone().into(), relation.into());
            }
            let one = instantiate(&relation, &[], Some(&Var(x)));
            let other = instantiate(&relation, &[], Some(&Var(y)));
            let exists = Exists(x, one.clone().into());
            let pair = And(one.into(), other.into());
            let equal = Eq(Var(x).into(), Var(y).into());
            let unique = All(x, All(y, Implies(pair.into(), equal.into()).into()).into());
            for (steps, (mut goal, reason)) in row.correctness.iter().zip([
                (exists, "definition.existence"),
                (unique, "definition.uniqueness"),
            ]) {
                let Some(steps) = steps else {
                    if !automatic {
                        return Err(reason);
                    }
                    continue;
                };
                // A direct justification can cite the entire closed theorem.
                // A block already has the declaration's inputs in scope.
                let mut domain = facts.clone();
                if matches!(steps.as_slice(), [Step::Thus { .. }]) {
                    if row.assumption != True {
                        goal = Implies(row.assumption.clone().into(), goal.into());
                    }
                    for (v, guard) in row.parameters.iter().enumerate().rev() {
                        if *guard != True {
                            goal = Implies(guard.clone().into(), goal.into());
                        }
                        goal = All(v, goal.into());
                    }
                    domain.clear();
                }
                let count = domain.len();
                block(sequence, index, goal, steps, domain, count)
                    .map_err(|e| if e == "theorem.unproved" { reason } else { e })?;
            }
        }
        Ok(())
    }
    // Constructive TG instances: extensional descriptions use an independently
    // bounded class, never extensionality alone as existence evidence.
    fn occurs(e: &E, needle: &E) -> bool {
        e == needle
            || match e {
                App(_, a) => a.iter().any(|e| occurs(e, needle)),
                Constructor(_, indices, fields) => {
                    indices.iter().chain(fields).any(|e| occurs(e, needle))
                }
                Select(_, indices, _, base) => {
                    indices.iter().any(|e| occurs(e, needle)) || occurs(base, needle)
                }
                Enumeration(xs) => xs.iter().any(|x| occurs(x, needle)),
                Eq(a, b) | Member(a, b) | And(a, b) | Or(a, b) | Implies(a, b) | Iff(a, b) => {
                    occurs(a, needle) || occurs(b, needle)
                }
                Not(a) | All(_, a) | Exists(_, a) => occurs(a, needle),
                _ => false,
            }
    }
    fn conjuncts<'a>(e: &'a E, out: &mut Vec<&'a E>) {
        if let And(a, b) = e {
            conjuncts(a, out);
            conjuncts(b, out);
        } else {
            out.push(e);
        }
    }
    fn description(body: &E) -> Option<(usize, &E)> {
        let All(x, body) = body else { return None };
        let Iff(lhs, rhs) = body.as_ref() else {
            return None;
        };
        (lhs.as_ref() == &Member(Box::new(Var(*x)), Box::new(It)) && !occurs(rhs, &It))
            .then_some((*x, rhs))
    }
    fn empty_description(body: &E) -> bool {
        let All(x, b) = body else { return false };
        **b == Not(Member(Var(*x).into(), It.into()).into())
    }
    fn unique_body(row: &DefinitionItem) -> Option<&E> {
        (row.cases.len() == 1 && row.cases[0].0 == True && row.assumption == True)
            .then(|| &row.cases[0].1)
    }
    fn pair_constructor(items: &[DefinitionItem], i: usize) -> bool {
        let Some(row) = items.get(i) else {
            return false;
        };
        if row.kind != K::Functor || row.equals || row.parameters != [True, True] {
            return false;
        }
        let Some((x, rhs)) = unique_body(row).and_then(description) else {
            return false;
        };
        rhs == &Or(
            Box::new(Eq(Box::new(Var(x)), Box::new(Var(0)))),
            Box::new(Eq(Box::new(Var(x)), Box::new(Var(1)))),
        )
    }
    // The same three Pair instances as M-VIEW: {{a,b},{a,a}}. Their
    // extensional equality is injective in both coordinates.
    fn ordered_constructor(items: &[DefinitionItem], i: usize) -> Option<usize> {
        let row = items.get(i)?;
        if row.kind != K::Functor || !row.equals || row.parameters != [True, True] {
            return None;
        }
        let App(p, args) = unique_body(row)? else {
            return None;
        };
        if !pair_constructor(items, *p) {
            return None;
        }
        let [App(q, two), App(r, one)] = args.as_slice() else {
            return None;
        };
        let [x, y] = one.as_slice() else { return None };
        if p != q || q != r || x != y {
            return None;
        }
        let (a, b) = pair_coordinates(std::slice::from_ref(x), two)?;
        (*a == Var(0) && *b == Var(1)).then_some(*p)
    }
    fn projection(items: &[DefinitionItem], p: &E, x: usize) -> bool {
        let Exists(y, body) = p else { return false };
        let Member(pair, set) = body.as_ref() else {
            return false;
        };
        let App(i, args) = pair.as_ref() else {
            return false;
        };
        ordered_constructor(items, *i).is_some()
            && args.len() == 2
            && ((args[0] == Var(x) && args[1] == Var(*y))
                || (args[1] == Var(x) && args[0] == Var(*y)))
            && !occurs(set, &Var(x))
            && !occurs(set, &Var(*y))
    }
    fn product(items: &[DefinitionItem], p: &E, x: usize) -> bool {
        let Exists(a, p) = p else { return false };
        let Exists(b, p) = p.as_ref() else {
            return false;
        };
        let mut atoms = Vec::new();
        conjuncts(p, &mut atoms);
        let mut bounds = 0;
        let mut image = false;
        for atom in atoms {
            match atom {
                Member(v, s)
                    if (v.as_ref() == &Var(*a) || v.as_ref() == &Var(*b))
                        && !occurs(s, &Var(x))
                        && !occurs(s, &Var(*a))
                        && !occurs(s, &Var(*b)) =>
                {
                    bounds |= if v.as_ref() == &Var(*a) { 1 } else { 2 }
                }
                Eq(v, t) if v.as_ref() == &Var(x) => {
                    if let App(i, args) = t.as_ref() {
                        image = ordered_constructor(items, *i).is_some()
                            && args == &vec![Var(*a), Var(*b)];
                    }
                }
                _ => return false,
            }
        }
        bounds == 3 && image
    }
    fn bounded(items: &[DefinitionItem], p: &E, x: usize) -> bool {
        match p {
            Member(v, s) => v.as_ref() == &Var(x) && !occurs(s, &Var(x)),
            Eq(v, t) => v.as_ref() == &Var(x) && !occurs(t, &Var(x)),
            And(a, b) => bounded(items, a, x) || bounded(items, b, x),
            Or(a, b) => bounded(items, a, x) && bounded(items, b, x),
            _ => projection(items, p, x) || product(items, p, x),
        }
    }
    fn predicates(items: &[DefinitionItem], e: &E, fuel: usize) -> E {
        if fuel == 0 {
            return e.clone();
        }
        match e {
            App(i, args)
                if items
                    .get(*i)
                    .is_some_and(|r| matches!(r.kind, K::Attribute | K::Mode | K::Predicate)) =>
            {
                unique_body(&items[*i]).map_or_else(
                    || e.clone(),
                    |b| predicates(items, &instantiate(b, args, args.last()), fuel - 1),
                )
            }
            And(a, b) => And(
                Box::new(predicates(items, a, fuel - 1)),
                Box::new(predicates(items, b, fuel - 1)),
            ),
            _ => e.clone(),
        }
    }
    fn functional(guard: &E, f: &E, pair: usize) -> bool {
        let mut parts = Vec::new();
        conjuncts(guard, &mut parts);
        parts.into_iter().any(|p| {
            let All(a, p) = p else { return false };
            let All(b, p) = p.as_ref() else { return false };
            let All(c, p) = p.as_ref() else { return false };
            let Implies(test, value) = p.as_ref() else {
                return false;
            };
            let edge = |x, y| {
                Member(
                    Box::new(App(pair, vec![Var(x), Var(y)])),
                    Box::new(f.clone()),
                )
            };
            test.as_ref() == &And(Box::new(edge(*a, *b)), Box::new(edge(*a, *c)))
                && value.as_ref() == &Eq(Box::new(Var(*b)), Box::new(Var(*c)))
        })
    }
    fn application(items: &[DefinitionItem], row: &DefinitionItem, body: &E) -> bool {
        let And(on, off) = body else { return false };
        let Implies(test, edge) = on.as_ref() else {
            return false;
        };
        let Implies(residual, fallback) = off.as_ref() else {
            return false;
        };
        if residual.as_ref() != &Not(test.clone()) || occurs(test, &It) {
            return false;
        }
        let Member(a, domain) = test.as_ref() else {
            return false;
        };
        let Member(pair, f) = edge.as_ref() else {
            return false;
        };
        let App(k, args) = pair.as_ref() else {
            return false;
        };
        if occurs(f, &It)
            || ordered_constructor(items, *k).is_none()
            || args != &vec![a.as_ref().clone(), It]
        {
            return false;
        }
        let Eq(result, default) = fallback.as_ref() else {
            return false;
        };
        if result.as_ref() != &It || occurs(default, &It) {
            return false;
        }
        let App(d, dargs) = domain.as_ref() else {
            return false;
        };
        let Some(dr) = items.get(*d) else {
            return false;
        };
        let Some((v, law)) = unique_body(dr).and_then(description) else {
            return false;
        };
        let law = replace_var(&instantiate(law, dargs, None), v, a);
        let Exists(b, law) = law else { return false };
        if law.as_ref()
            != &Member(
                Box::new(App(*k, vec![a.as_ref().clone(), Var(b)])),
                Box::new(f.as_ref().clone()),
            )
        {
            return false;
        }
        row.parameters
            .iter()
            .chain([&row.assumption])
            .any(|g| functional(&predicates(items, g, items.len() + 1), f, *k))
    }
    fn construction(
        items: &[DefinitionItem],
        row: &DefinitionItem,
        body: &E,
    ) -> Result<(), &'static str> {
        let law = description(body);
        if !empty_description(body)
            && !law.is_some_and(|(x, p)| bounded(items, p, x))
            && !application(items, row, body)
        {
            return Err(if body == &Eq(Box::new(It), Box::new(It)) {
                "definition.uniqueness"
            } else {
                "definition.existence"
            });
        }
        for property in &row.properties {
            let Some((x, p)) = law else {
                return Err("definition.property");
            };
            if row.parameters.len() != 2 {
                return Err("definition.property");
            }
            let swapped = instantiate(p, &[Var(1), Var(0)], None);
            let diagonal = instantiate(p, &[Var(0), Var(0)], None);
            let member = Member(Box::new(Var(x)), Box::new(Var(0)));
            let good = match property.as_str() {
                "commutativity" => {
                    boolean_consequence(&[], &Iff(Box::new(p.clone()), Box::new(swapped)))
                }
                "idempotence" => {
                    boolean_consequence(&[], &Iff(Box::new(diagonal), Box::new(member)))
                }
                _ => false,
            };
            if !good {
                return Err("definition.property");
            }
        }
        Ok(())
    }

    // Compare one cited unconditional equation per side at the actual operands.
    fn same_value(items: &[DefinitionItem], citations: &[usize], a: &E, b: &E) -> bool {
        let value = |term: &E| {
            if let App(i, args) = term
                && citations.contains(i)
                && let Some(r) = items.get(*i)
                && r.kind == K::Functor
                && r.equals
                && r.parameters.iter().all(|g| *g == True)
                && let Some(body) = unique_body(r)
            {
                return normalize(items, citations, &instantiate(body, args, None), 64);
            }
            normalize(items, citations, term, 64)
        };
        a == b || value(a) == value(b)
    }

    fn falsehood() -> E {
        Not(Box::new(True))
    }
    // Open matching binders together, keeping outer variables distinct even
    // inside guards. The shared variable never leaves this comparison.
    fn alpha_equivalent(left: &E, right: &E) -> bool {
        alpha_from(left, right, usize::MAX)
    }

    // Each sibling inherits the same starting point. After zero, restart at
    // MAX and check both bodies again, just as for any other candidate.
    fn alpha_from(left: &E, right: &E, mut fresh: usize) -> bool {
        match (left, right) {
            (Exists(v, p), Exists(w, q)) | (All(v, p), All(w, q)) => {
                while occurs(p, &Var(fresh)) || occurs(q, &Var(fresh)) {
                    fresh = fresh.wrapping_sub(1);
                }
                alpha_from(
                    &replace_var(p, *v, &Var(fresh)),
                    &replace_var(q, *w, &Var(fresh)),
                    fresh.wrapping_sub(1),
                )
            }
            (Not(p), Not(q)) => alpha_from(p, q, fresh),
            (And(a, b), And(c, d))
            | (Or(a, b), Or(c, d))
            | (Implies(a, b), Implies(c, d))
            | (Iff(a, b), Iff(c, d)) => alpha_from(a, c, fresh) && alpha_from(b, d, fresh),
            _ => left == right,
        }
    }

    // Infer a simultaneous substitution from corresponding term positions
    // outside nested binders. Inference alone never discharges a guard.
    fn universal_instance(mut law: &E, goal: &E) -> bool {
        let mut vars = BTreeSet::new();
        while let All(v, body) = law {
            vars.insert(*v);
            law = body;
        }
        if vars.is_empty() {
            return false;
        }
        let mut bindings = Vec::new();
        infer(law, goal, &mut vars, &mut bindings);
        vars.is_empty() && alpha_equivalent(&substitute(law, &bindings), goal)
    }

    fn infer(law: &E, goal: &E, vars: &mut BTreeSet<usize>, bindings: &mut Vec<(E, E)>) {
        let mut todo = vec![(law, goal)];
        while let Some((pattern, actual)) = todo.pop() {
            match (pattern, actual) {
                (Var(v), t) if vars.remove(v) => bindings.push((Var(*v), t.clone())),
                (Eq(a, b), Eq(c, d))
                | (Member(a, b), Member(c, d))
                | (And(a, b), And(c, d))
                | (Or(a, b), Or(c, d))
                | (Iff(a, b), Iff(c, d))
                | (Implies(a, b), Implies(c, d)) => {
                    todo.extend([(a.as_ref(), c.as_ref()), (b.as_ref(), d.as_ref())]);
                }
                (Not(a), Not(b)) => todo.push((a, b)),
                (App(i, xs), App(j, ys)) if i == j && xs.len() == ys.len() => {
                    todo.extend(xs.iter().zip(ys));
                }
                _ => {}
            }
        }
    }

    #[test]
    fn alpha_search_matches_restarting_at_each_binder() {
        // Frozen comparison from 53d49bb5, independent of the search cursor.
        fn restart(left: &E, right: &E) -> bool {
            match (left, right) {
                (Exists(v, p), Exists(w, q)) | (All(v, p), All(w, q)) => {
                    let mut fresh = usize::MAX;
                    while occurs(p, &Var(fresh)) || occurs(q, &Var(fresh)) {
                        fresh -= 1;
                    }
                    restart(
                        &replace_var(p, *v, &Var(fresh)),
                        &replace_var(q, *w, &Var(fresh)),
                    )
                }
                (Not(p), Not(q)) => restart(p, q),
                (And(a, b), And(c, d))
                | (Or(a, b), Or(c, d))
                | (Implies(a, b), Implies(c, d))
                | (Iff(a, b), Iff(c, d)) => restart(a, c) && restart(b, d),
                _ => left == right,
            }
        }

        let all = |v, p| All(v, Box::new(p));
        let ex = |v, p| Exists(v, Box::new(p));
        let member = |x, y| Member(Var(x).into(), Var(y).into());
        let max = usize::MAX;
        let check = |left: E, right: E, expected| {
            for (p, q) in [(&left, &right), (&right, &left)] {
                assert_eq!(restart(p, q), expected, "{p:?} vs {q:?}");
                assert_eq!(alpha_equivalent(p, q), expected, "{p:?} vs {q:?}");
                // Exercise zero both as an occupied ID and as a fresh one.
                assert_eq!(alpha_from(p, q, 0), expected, "{p:?} vs {q:?}");
            }
        };
        for x in [0, 1, max - 2, max - 1, max] {
            let nested = |u, v, a, b| all(u, ex(v, member(a, b)));
            let law = nested(3, 4, 3, 4);
            check(law.clone(), nested(x, 5, x, 5), true);
            check(law.clone(), nested(x, 5, 5, x), false);
            check(law.clone(), nested(6, 5, x, 5), false);
            check(law.clone(), all(x, all(5, member(x, 5))), false);
            check(nested(x, x, x, x), nested(3, 4, 4, 4), true);
            check(nested(x, x, x, x), law, false);
            // A vacuous binder may itself be named by the fresh candidate.
            check(nested(3, x, 3, 2), nested(4, 5, 4, 2), true);
            // The outer binder is unused. Its successor may be free on one side.
            check(nested(3, 4, 4, 2), nested(6, 5, x, 2), false);
            let siblings = |a, b| {
                all(
                    a,
                    And(ex(b, member(a, b)).into(), ex(a, member(a, x)).into()),
                )
            };
            check(siblings(3, 4), siblings(5, 6), true);
            let project = |owner, index| {
                all(
                    3,
                    Member(
                        Select(
                            owner,
                            vec![Var(index)],
                            0,
                            Constructor(7, vec![Var(3)], vec![Var(x)]).into(),
                        )
                        .into(),
                        Var(3).into(),
                    ),
                )
            };
            check(project(7, 3), all(4, member(x, 4)), true);
            check(project(7, x), all(4, member(x, 4)), false);
            check(project(8, 3), all(4, member(x, 4)), false);
            let aggregate = |index| {
                let base = Constructor(7, vec![Var(3)], vec![Var(x)]);
                all(3, App(7, vec![Var(index), base]))
            };
            check(aggregate(3), all(4, True), true);
            check(aggregate(x), all(4, True), false);
            // Free occurrences in either index, field or receiver must stay free.
            for term in [
                |v| Constructor(7, vec![Var(v)], vec![]),
                |v| Constructor(7, vec![], vec![Var(v)]),
                |v| Select(7, vec![Var(v)], 0, Var(0).into()),
                |v| Select(7, vec![], 0, Var(v).into()),
            ] {
                let formula = |v| all(3, Member(term(v).into(), Var(3).into()));
                check(formula(3), formula(x), false);
            }
        }
    }

    #[test]
    fn universal_instances_are_simultaneous_and_capture_free() {
        let member = |a, b| Member(Box::new(Var(a)), Box::new(Var(b)));
        let both = |a, b| And(Box::new(a), Box::new(b));
        let all = |x, body| All(x, Box::new(body));
        // Use the very same IDs on both sides. Fresh source binders would
        // otherwise hide a sequential substitution of 0 -> 1, 1 -> 0.
        let law = all(0, all(1, both(member(0, 1), member(1, 0))));
        assert!(universal_instance(&law, &both(member(1, 0), member(0, 1))));
        assert!(!universal_instance(&law, &both(member(1, 0), member(0, 0))));

        let nested = |free, bound| Exists(bound, Box::new(member(free, bound)));
        let law = all(0, both(member(0, 3), nested(0, 1)));
        assert!(universal_instance(&law, &both(member(1, 3), nested(1, 2))));
        assert!(!universal_instance(&law, &both(member(1, 3), nested(2, 2))));
    }

    // Expand only the cited, already checked laws. In particular an uncited
    // attribute, Mode or membership law remains an uninterpreted atom.
    fn normalize(items: &[DefinitionItem], citations: &[usize], e: &E, fuel: usize) -> E {
        if fuel == 0 {
            return e.clone();
        }
        let recur = |e: &E| normalize(items, citations, e, fuel - 1);
        match e {
            App(i, args) if citations.contains(i) => {
                let Some(r) = items.get(*i) else {
                    return e.clone();
                };
                // Extensionality identifies the cited two-element membership
                // description with the enumeration, including equal actuals.
                if pair_constructor(items, *i) {
                    return Enumeration(args.iter().map(recur).collect());
                }
                if matches!(r.kind, K::Attribute | K::Mode | K::Predicate)
                    && r.parameters.iter().all(|g| *g == True)
                    && let Some(b) = unique_body(r)
                {
                    return recur(&instantiate(b, args, args.last()));
                }
                e.clone()
            }
            Member(_, s) if **s == EmptySet => falsehood(),
            Enumeration(xs) => Enumeration(xs.iter().map(recur).collect()),
            Member(x, s) => {
                if let App(i, args) = s.as_ref()
                    && citations.contains(i)
                    && let Some(r) = items.get(*i)
                    && r.kind == K::Functor
                    && r.parameters.iter().all(|g| *g == True)
                    && let Some(b) = unique_body(r)
                {
                    if r.equals {
                        if *b == EmptySet {
                            return falsehood();
                        }
                    } else if empty_description(b) {
                        return falsehood();
                    } else if let Some((v, p)) = description(b) {
                        // A client argument can share the producer's binder ID.
                        // Never substitute into an already inserted actual.
                        let sub = args
                            .iter()
                            .enumerate()
                            .map(|(i, a)| (Var(i), a.clone()))
                            .chain([(Var(v), (**x).clone())])
                            .collect::<Vec<_>>();
                        return recur(&substitute(p, &sub));
                    }
                }
                e.clone()
            }
            Eq(a, b) => {
                if a == b {
                    return True;
                }
                if let (App(i, x), App(j, y)) = (a.as_ref(), b.as_ref())
                    && x.len() == 2
                    && y.len() == 2
                    // Use injectivity only after proving the other application
                    // equals this total constructor at its own ordered actuals.
                    && [(i, b, y), (j, a, x)].into_iter().any(|(k, other, args)| {
                        citations.contains(k)
                            && ordered_constructor(items, *k).is_some_and(|p| citations.contains(&p))
                            && (i == j || same_value(items, citations, other, &App(*k, args.clone())))
                    })
                {
                    return recur(&And(
                        Box::new(Eq(Box::new(x[0].clone()), Box::new(y[0].clone()))),
                        Box::new(Eq(Box::new(x[1].clone()), Box::new(y[1].clone()))),
                    ));
                }
                if a > b {
                    Eq(b.clone(), a.clone())
                } else {
                    e.clone()
                }
            }
            Not(a) => {
                let a = recur(a);
                if a == True {
                    falsehood()
                } else if a == falsehood() {
                    True
                } else if let Not(b) = a {
                    *b
                } else {
                    Not(Box::new(a))
                }
            }
            And(a, b) | Or(a, b) | Implies(a, b) | Iff(a, b) => {
                let a = recur(a);
                let b = recur(b);
                match e {
                    And(..) if a == falsehood() || b == falsehood() => falsehood(),
                    And(..) if a == True || a == b => b,
                    And(..) if b == True => a,
                    Or(..) if a == True || b == True => True,
                    Or(..) if a == falsehood() || a == b => b,
                    Or(..) if b == falsehood() => a,
                    Implies(..) if a == falsehood() || b == True || a == b => True,
                    Implies(..) if a == True => b,
                    Implies(..) if b == falsehood() => recur(&Not(Box::new(a))),
                    Iff(..) if alpha_equivalent(&a, &b) => True,
                    Iff(..) if a == True => b,
                    Iff(..) if b == True => a,
                    Iff(..) if a == falsehood() => recur(&Not(Box::new(b))),
                    Iff(..) if b == falsehood() => recur(&Not(Box::new(a))),
                    And(..) => And(Box::new(a), Box::new(b)),
                    Or(..) => Or(Box::new(a), Box::new(b)),
                    Implies(..) => Implies(Box::new(a), Box::new(b)),
                    _ => Iff(Box::new(a), Box::new(b)),
                }
            }
            Exists(v, p) => {
                let p = recur(p);
                // The prefix's checked aggregate witnesses the guard alone.
                if structure_subject(items, &p) == Some(&Var(*v)) {
                    return True;
                }
                let mut parts = Vec::new();
                conjuncts(&p, &mut parts);
                for part in parts {
                    if let Eq(a, b) = part {
                        let t = if a.as_ref() == &Var(*v) {
                            Some(b)
                        } else if b.as_ref() == &Var(*v) {
                            Some(a)
                        } else {
                            None
                        };
                        if let Some(t) = t.filter(|t| !occurs(t, &Var(*v))) {
                            return recur(&replace_var(&p, *v, t));
                        }
                    }
                }
                if !occurs(&p, &Var(*v)) {
                    p
                } else {
                    Exists(*v, Box::new(p))
                }
            }
            All(v, p) => {
                let p = recur(p);
                if !occurs(&p, &Var(*v)) {
                    p
                } else {
                    All(*v, Box::new(p))
                }
            }
            _ => e.clone(),
        }
    }
    fn prove_from(
        items: &[DefinitionItem],
        citations: &[usize],
        facts: &[E],
        goal: &E,
        fuel: usize,
    ) -> bool {
        if fuel == 0 {
            return false;
        }
        let norm = |e: &E| normalize(items, citations, e, 64);
        let mut assumptions = Vec::new();
        for fact in facts {
            let fact = norm(fact);
            let mut parts = Vec::new();
            conjuncts(&fact, &mut parts);
            assumptions.extend(parts.into_iter().cloned());
        }
        let mut goal = norm(goal);
        // Equality elimination is local to this implication branch. Quantifier
        // identifiers are globally fresh; replace_var respects their binders.
        for i in 0..assumptions.len() {
            if let Eq(a, b) = assumptions[i].clone() {
                let replacement = match (a.as_ref(), b.as_ref()) {
                    (Var(x), Var(y)) if x > y => Some((*x, b.as_ref())),
                    (Var(_), Var(y)) => Some((*y, a.as_ref())),
                    (Var(x), _) if !occurs(&b, &Var(*x)) => Some((*x, b.as_ref())),
                    (_, Var(y)) if !occurs(&a, &Var(*y)) => Some((*y, a.as_ref())),
                    _ => None,
                };
                if let Some((v, t)) = replacement {
                    goal = norm(&replace_var(&goal, v, t));
                    assumptions = assumptions
                        .iter()
                        .map(|p| norm(&replace_var(p, v, t)))
                        .collect();
                }
            }
        }
        let known = |q: &E| assumptions.iter().any(|p| alpha_equivalent(p, q));
        if boolean_consequence(&assumptions, &goal)
            || (matches!(goal, Exists(..) | All(..) | Or(..)) && known(&goal))
            || assumptions.iter().any(|p| universal_instance(p, &goal))
            || matches!(&goal, Or(a, b) if known(a) || known(b))
        {
            return true;
        }
        // Try terms already in scope before splitting an equivalence or
        // implication. A candidate must reproduce the entire guarded formula.
        let mut pending = vec![&goal];
        while let Some(part) = pending.pop() {
            match part {
                Member(t, _) => {
                    if assumptions.iter().any(|fact| {
                        matches!(fact, All(v, body)
                            if alpha_equivalent(&norm(&replace_var(body, *v, t)), &goal))
                    }) {
                        return true;
                    }
                }
                Not(p) => pending.push(p),
                And(a, b) | Or(a, b) | Implies(a, b) | Iff(a, b) => {
                    pending.extend([b.as_ref(), a.as_ref()]);
                }
                // Do not take a term from under an unopened binder.
                _ => {}
            }
        }
        let prove = |g: &E, fs: &[E]| prove_from(items, citations, fs, g, fuel - 1);
        // Keep quantified premises intact for both conjuncts.
        if let And(a, b) = &goal {
            return prove(a, &assumptions) && prove(b, &assumptions);
        }
        let mut fresh = usize::MAX;
        while occurs(&goal, &Var(fresh)) || assumptions.iter().any(|p| occurs(p, &Var(fresh))) {
            fresh -= 1;
        }
        // Existential elimination opens a fresh local witness, not a registration
        // fact. Its freshness is checked across the complete current sequent.
        if let Some((position, v, p)) = assumptions.iter().enumerate().find_map(|(i, p)| {
            if let Exists(v, p) = p {
                Some((i, *v, p.as_ref().clone()))
            } else {
                None
            }
        }) {
            assumptions.remove(position);
            assumptions.push(replace_var(&p, v, &Var(fresh)));
            return prove(&goal, &assumptions);
        }
        // Specialize at the actual operands, checking the entire implication.
        let guarded_equality = |a: &E, b: &E| {
            let equality = norm(&Eq(a.clone().into(), b.clone().into()));
            let proves_equality = |fact: &E| {
                let All(v, p) = fact else { return false };
                matches!(**p, All(..))
                    && [(a, b), (b, a)].into_iter().any(|(x, y)| {
                        let All(w, q) = replace_var(p, *v, x) else {
                            return false;
                        };
                        let Implies(guard, result) = replace_var(&q, w, y) else {
                            return false;
                        };
                        let mut parts = Vec::new();
                        conjuncts(&guard, &mut parts);
                        norm(&result) == equality && parts.iter().all(|g| assumptions.contains(g))
                    })
            };
            assumptions.iter().any(|fact| {
                if proves_equality(fact) {
                    return true;
                }
                // For a nonvariable key, test one guarded conclusion in place.
                // Feeding generated terms back into the join can grow them
                // exponentially even with a bounded number of facts.
                let All(v, body) = fact else { return false };
                let Implies(guard, result) = body.as_ref() else {
                    return false;
                };
                if !matches!(guard.as_ref(), Member(key, _) if **key == Var(*v)) {
                    return false;
                }
                let mut parts = Vec::new();
                conjuncts(result, &mut parts);
                parts.into_iter().any(|part| {
                    matches!(part, All(_, p) if matches!(**p, All(..)))
                        && assumptions.iter().any(|established| {
                            matches!(established, Member(t, _) if !matches!(**t, Var(_))
                            && replace_var(guard, *v, t) == *established
                            && proves_equality(&replace_var(part, *v, t)))
                        })
                })
            })
        };
        // Transport only an established row in this branch. Never rewrite
        // under a binder or infer equality from matching functor names.
        let transport = |fact: &E, target: &E| {
            let (Member(x, s), Member(y, t)) = (fact, target) else {
                return false;
            };
            let equal = |a: &E, b: &E| {
                same_value(items, citations, a, b)
                    || assumptions.iter().any(|p| {
                        matches!(p, Eq(l, r) if (l.as_ref() == a && r.as_ref() == b)
                            || (l.as_ref() == b && r.as_ref() == a))
                    })
            };
            if !equal(s, t) {
                return false;
            }
            if equal(x, y) {
                return true;
            }
            // Congruence at one coordinate, with a proved equality there.
            let (App(f, xs), App(g, ys)) = (x.as_ref(), y.as_ref()) else {
                return false;
            };
            let mut differences = xs.iter().zip(ys).filter(|(a, b)| a != b);
            f == g
                && xs.len() == ys.len()
                && matches!(differences.next(), Some((a, b)) if differences.next().is_none() && guarded_equality(a, b))
        };
        let proved = match &goal {
            // Keep listed rows intact in premises for existential witnesses.
            Member(x, s) => {
                matches!(&**s, Enumeration(xs) if xs.contains(&**x))
                    || assumptions.iter().any(|fact| transport(fact, &goal))
            }
            All(v, p) => return prove(&replace_var(p, *v, &Var(fresh)), &assumptions),
            // Anchor the witness at a known row and prove every remaining
            // conjunct with that same witness, including its guard.
            Exists(v, p) => assumptions.iter().any(|fact| {
                let Member(term, _) = fact else { return false };
                let App(_, args) = term.as_ref() else {
                    return false;
                };
                args.iter().any(|t| {
                    let instance = replace_var(p, *v, t);
                    let mut parts = Vec::new();
                    conjuncts(&instance, &mut parts);
                    parts.iter().any(|q| transport(fact, q))
                        && parts
                            .iter()
                            .all(|q| transport(fact, q) || prove(q, &assumptions))
                })
            }),
            Implies(a, b) => {
                assumptions.push(a.as_ref().clone());
                return prove(b, &assumptions);
            }
            Iff(a, b) => {
                return prove(&Implies(a.clone(), b.clone()), &assumptions)
                    && prove(&Implies(b.clone(), a.clone()), &assumptions);
            }
            Eq(a, b) => {
                if same_value(items, citations, a, b) || guarded_equality(a, b) {
                    return true;
                }
                // Extensionality only compares two already existing sets.
                let x = Var(fresh);
                let left = Member(Box::new(x.clone()), a.clone());
                let right = Member(Box::new(x), b.clone());
                // An explicit membership law needs no definition expansion.
                let law = |p: &E, q: &E| {
                    known(&All(
                        fresh,
                        Box::new(Iff(p.clone().into(), q.clone().into())),
                    ))
                };
                law(&left, &right)
                    || law(&right, &left)
                    || (norm(&left) != left || norm(&right) != right)
                        && prove(&Iff(left.into(), right.into()), &assumptions)
            }
            _ => false,
        };
        if proved {
            return true;
        }
        if let Some(i) = assumptions.iter().position(|p| matches!(p, Or(..))) {
            let Or(a, b) = assumptions.remove(i) else {
                return false;
            };
            // Divide the remaining search budget between independent cases.
            return [a, b].into_iter().all(|branch| {
                let mut local = assumptions.clone();
                local.push(*branch);
                prove_from(items, citations, &local, &goal, fuel / 2)
            });
        }

        // Join each guarded universal with each variable membership once,
        // including newly derived inclusions in either premise order.
        let start = assumptions.len();
        let mut used = BTreeSet::new();
        let mut next = 0;
        while next < assumptions.len() {
            for prev in 0..next {
                let (i, j) = if matches!(assumptions[prev], All(..)) {
                    (prev, next)
                } else {
                    (next, prev)
                };
                let (All(v, body), fact @ Member(t, _)) = (&assumptions[i], &assumptions[j]) else {
                    continue;
                };
                if let Implies(guard, result) = body.as_ref()
                    && matches!(guard.as_ref(), Member(key, _) if **key == Var(*v))
                    && matches!(**t, Var(_))
                    && replace_var(guard, *v, t) == *fact
                {
                    used.insert(i);
                    let instance = replace_var(result, *v, t);
                    let mut parts = Vec::new();
                    conjuncts(&instance, &mut parts);
                    for part in parts {
                        if !assumptions.contains(part) {
                            if assumptions.len() - start >= fuel {
                                return false;
                            }
                            assumptions.push(part.clone());
                        }
                    }
                }
            }
            next += 1;
        }
        if assumptions.len() > start {
            // Do not repeatedly open the same existential consequence.
            for i in used.into_iter().rev() {
                assumptions.remove(i);
            }
            return prove(&goal, &assumptions);
        }
        false
    }

    fn witness(items: &[DefinitionItem], row: &DefinitionItem) -> Result<(), &'static str> {
        let Some(body) = unique_body(row) else {
            return Err("registration.witness");
        };
        if row.citations.iter().any(|i| *i >= items.len()) {
            return Err("registration.dependencies");
        }
        let facts: Vec<_> = row
            .parameters
            .iter()
            .chain([&row.assumption])
            .cloned()
            .collect();
        let test = |w: &E, extra: &[E]| {
            let mut fs = facts.clone();
            fs.extend_from_slice(extra);
            prove_from(
                items,
                &row.citations,
                &fs,
                &instantiate(body, &[], Some(w)),
                64,
            )
        };

        // Fixed witness rules. A single parameter can itself witness its
        // refinement. A graph may cite the empty set or split on the second
        // parameter with a constant graph in the nonempty branch.
        let cited_rows = || row.citations.iter().copied();
        let empty = cited_rows().find(|i| {
            items[*i].kind == K::Functor
                && items[*i].parameters.is_empty()
                && unique_body(&items[*i]).is_some_and(empty_description)
        });
        let ok = if let Some(empty) = empty {
            let e = App(empty, vec![]);
            let product = cited_rows().find(|i| {
                let r = &items[*i];
                r.kind == K::Functor
                    && !r.equals
                    && r.parameters == [True, True]
                    && unique_body(r)
                        .and_then(description)
                        .is_some_and(|(x, p)| product(items, p, x))
            });
            if let Some(product) = product {
                if row.parameters != [True, True] {
                    return Err("registration.witness");
                }
                let pair = cited_rows()
                    .find(|i| pair_constructor(items, *i))
                    .ok_or("registration.dependencies")?;
                let split = Eq(Var(1).into(), e.clone().into());
                // B differs from the empty set, so extensionality supplies
                // c in B. The single-valued constant graph is A x {c}.
                let c = Var(usize::MAX - 2);
                let singleton = App(pair, vec![c.clone(), c.clone()]);
                test(&e, std::slice::from_ref(&split))
                    && test(
                        &App(product, vec![Var(0), singleton]),
                        &[Not(split.into()), Member(c.into(), Var(1).into())],
                    )
            } else {
                test(&e, &[])
            }
        } else {
            test(&Var(0), &[])
        };
        ok.then_some(()).ok_or("registration.witness")
    }
}
