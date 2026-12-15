//! Current, source-derived mathematical claim closure. Stored records are data;
//! only fresh owner reconstruction can establish their authority.

use std::collections::{BTreeMap, BTreeSet};

use mizar_artifact::{
    claim::{ClaimClosure, ClaimDecision, ClaimRecord},
    store::{
        CanonicalHashDomain, CanonicalJson as J, HashClass, SchemaVersion, artifact_hash_domain,
    },
};
use mizar_checker::{
    source_statement::{SourceStatementRecovery, SourceTheoremRole, SourceTheoremStatus},
    type_checker::{SourceTheoremCheck, SourceVariableSemanticsChecker},
};
use mizar_kernel::sat_encoding::EncodedSatProblem;
use mizar_resolve::{env::SymbolEnv, imports::ModuleResolver, resolved_ast::SurfaceResolvedArena};
use mizar_session::{BuildSnapshotId, Hash};
use mizar_vc::generator::BooleanAlgorithmValidation;

use crate::policy::{KernelEvidenceOrigin, KernelPolicyInput, VerifierPolicy};

/// An evaluated observation, without transferable source or policy currentness.
#[derive(Debug)]
pub struct EvaluatedClaimClosure(ClaimClosure);

impl EvaluatedClaimClosure {
    pub fn record(&self) -> &ClaimClosure {
        &self.0
    }

    /// Compare untrusted stored data with this freshly produced observation.
    pub fn validate_stored(&self, stored: &ClaimClosure) -> Result<(), String> {
        if stored != &self.0 {
            return Err("claim closure differs from current source, evidence or policy".into());
        }
        Ok(())
    }
}

/// Canonical declaration identity shared with effective target resolution.
pub fn source_claim_identity(symbol: &mizar_resolve::resolved_ast::SymbolId) -> String {
    mizar_artifact::store::canonical_json_string(&J::array([
        J::string(symbol.module().package().as_str()),
        J::string(symbol.module().path().as_str()),
        J::string(symbol.local().as_str()),
        J::string(symbol.fqn().as_str()),
    ]))
}

fn fingerprint(fields: impl IntoIterator<Item = J>) -> String {
    CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-claim-meaning",
        SchemaVersion::new(1, 0),
    )
    .hash(&J::array(fields), &[])
    .to_lower_hex()
}

fn declarations(
    source: &SurfaceResolvedArena,
    check: &SourceTheoremCheck<'_>,
    symbols: &SymbolEnv,
) -> Result<Vec<ClaimRecord>, String> {
    use mizar_resolve::names::SourceVariableTypeRadix;
    let fresh = SourceVariableSemanticsChecker::check_theorem_skeletons(
        source,
        check.typed_ast(),
        check.scope(),
        symbols,
        check.labels(),
        check.resolved_labels(),
        None,
    )?;
    let syntax =
        mizar_resolve::symbols::source_theorem_syntax_payloads_from_arena(source, symbols)?;
    if fresh.owners() != check.owners()
        || fresh.owners().is_empty()
        || syntax.len() != fresh.owners().len()
        || !check.typed_ast().diagnostics().is_empty()
        || !symbols.imports().is_empty()
        || !symbols.exports().is_empty()
        || !symbols.registrations().is_empty()
        || !symbols.overloads().is_empty()
        || check.scope().bindings().is_empty()
        || check.scope().bindings().iter().any(|binding| {
            binding.declared_type().is_none_or(|ty| {
                ty.radix() != SourceVariableTypeRadix::Set || !ty.attributes().is_empty()
            })
        })
    {
        return Err("claim closure requires complete closed builtin-set source".into());
    }
    // This is the actual checked binder type, not an assumed global proposition.
    let builtin = ClaimRecord {
        identity: "mizar-language/plain-set-binder-typing-v1".into(),
        fingerprint: fingerprint([J::string("plain-set-binder-typing-v1")]),
        kind: "builtin".into(),
        authority: "admitted_builtin".into(),
        evidence_target: None,
        evidence_hash: None,
        dependencies: vec![],
        declaration: None,
        complete: true,
    };
    let mut records = vec![builtin.clone()];
    for (owner, visibility) in fresh.owners() {
        if owner.role != SourceTheoremRole::Theorem
            || owner.recovery != SourceStatementRecovery::Normal
            || !matches!(*visibility, "public" | "private")
            || owner.symbol.module() != source.module()
            || owner.source_range.source_id != source.source_id()
        {
            return Err("claim closure has an unsupported declaration owner".into());
        }
        let identity = source_claim_identity(&owner.symbol);
        let meaning = syntax
            .get(&owner.symbol)
            .ok_or("missing checked claim syntax")?;
        let meaning = J::string(mizar_session::lower_hex(meaning));
        let (authority, kind) = match owner.status {
            SourceTheoremStatus::Unmodified => ("solver_trusted_batsat", "guarantee"),
            SourceTheoremStatus::Assumed => ("explicit_assumption", "assumption"),
            SourceTheoremStatus::Open => ("unfinished_open", "unfinished"),
            SourceTheoremStatus::Draft => ("unfinished_draft", "unfinished"),
            _ => return Err("unsupported claim declaration status".into()),
        };
        let mut dependency = builtin.identity.clone();
        let mut dependency_fingerprint = builtin.fingerprint.clone();
        if kind != "guarantee" {
            let internal = format!("{kind}:{identity}");
            dependency_fingerprint = fingerprint([
                J::string(&identity),
                meaning.clone(),
                J::string(authority),
                J::string(&builtin.fingerprint),
            ]);
            records.push(ClaimRecord {
                identity: internal.clone(),
                fingerprint: dependency_fingerprint.clone(),
                kind: kind.into(),
                authority: authority.into(),
                evidence_target: None,
                evidence_hash: None,
                dependencies: vec![builtin.identity.clone()],
                declaration: Some(identity.clone()),
                complete: true,
            });
            dependency = internal;
        }
        records.push(ClaimRecord {
            fingerprint: fingerprint([
                J::string(&identity),
                meaning,
                J::string(&dependency_fingerprint),
            ]),
            identity,
            kind: "guarantee".into(),
            authority: if kind == "guarantee" {
                authority
            } else {
                "dependency"
            }
            .into(),
            evidence_target: None,
            evidence_hash: None,
            dependencies: vec![dependency],
            declaration: None,
            complete: true,
        });
    }
    records.sort_by(|a, b| a.identity.cmp(&b.identity));
    if records
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err("conflicting canonical claim identities".into());
    }
    Ok(records)
}

/// Resolve consumer allowances against freshly authenticated assumed declarations.
pub fn validate_source_claim_allowances(
    source: &SurfaceResolvedArena,
    check: &SourceTheoremCheck<'_>,
    symbols: &SymbolEnv,
    allowances: &[(String, String)],
) -> Result<(), String> {
    validate_allowances(&declarations(source, check, symbols)?, allowances)
}

fn validate_allowances(
    records: &[ClaimRecord],
    allowances: &[(String, String)],
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (identity, fingerprint) in allowances {
        if !seen.insert(identity)
            || !records.iter().any(|record| {
                record.kind == "assumption" && record.declaration.as_ref() == Some(identity)
            })
            || !records.iter().any(|record| {
                record.kind == "guarantee"
                    && record.identity == *identity
                    && record.fingerprint == *fingerprint
            })
        {
            return Err("duplicate, unresolved or stale claim allowance".into());
        }
    }
    Ok(())
}

/// Evaluate source guarantees and their real assumption/unfinished dependencies.
/// The caller authenticates captured source bytes and current consumer configuration.
pub fn evaluate_source_claim_closure(
    source: &SurfaceResolvedArena,
    check: &SourceTheoremCheck<'_>,
    symbols: &SymbolEnv,
    (snapshot, source_hash): (BuildSnapshotId, Hash),
    policy: &VerifierPolicy,
    selected: &[String],
) -> Result<EvaluatedClaimClosure, String> {
    if policy.schema_version() != crate::policy::POLICY_SCHEMA_VERSION
        || policy.checker_schema_version() != crate::policy::DEFAULT_CHECKER_SCHEMA_VERSION
    {
        return Err("claim closure requires supported policy and checker schemas".into());
    }
    let mut records = declarations(source, check, symbols)?;
    let mut exports = check
        .owners()
        .iter()
        .filter(|(_, visibility)| *visibility == "public")
        .map(|(owner, _)| source_claim_identity(&owner.symbol))
        .collect::<Vec<_>>();
    exports.sort();
    let mut targets = if selected.is_empty() {
        exports.clone()
    } else {
        selected.to_vec()
    };
    targets.sort();
    if targets.is_empty()
        || targets.windows(2).any(|p| p[0] == p[1])
        || targets.iter().any(|target| !exports.contains(target))
        || policy
            .effective_targets()
            .is_some_and(|expected| expected != targets)
    {
        return Err("claim closure requires the exact exported policy targets".into());
    }
    validate_allowances(&records, policy.claim_allowances())?;
    if check
        .owners()
        .iter()
        .any(|(owner, _)| owner.status == SourceTheoremStatus::Unmodified)
    {
        // A mixed unsupported profile cannot silently supply a partial local proof.
        let core = mizar_core::elaborator::lower_source_theorem_skeletons(check, None)?;
        let vcs = mizar_vc::generator::generate_source_theorem_vcs(
            &core,
            snapshot,
            &mizar_vc::vc_ir::GenerationSchemaVersion::new("source-theorem-local-v1"),
            &mizar_vc::vc_ir::VcSchemaVersion::new("vc-v1"),
        )?;
        for vc in vcs.vcs() {
            // Observe trusted evidence separately from the consumer's minimum,
            // retaining its producer formats, schemas, limits and other settings.
            let local_policy = policy
                .clone()
                .with_build_mode(crate::policy::BuildMode::Development)
                .with_profile_id("development")
                .with_require_kernel_certificates(false);
            let (actual_core, actual_vcs, result, _, projection, _) =
                crate::status::check_source_theorem_reflexivity_with_status(
                    source,
                    check,
                    symbols,
                    snapshot,
                    vc.id,
                    &local_policy,
                )?;
            if actual_core != core || actual_vcs != vcs || result.sat_check_report().is_none() {
                return Err("claim closure lacks exact same-result evidence".into());
            }
            let mizar_vc::vc_ir::AnchorOwner::Theorem(item) = vc.anchor.owner else {
                return Err("claim closure lacks a theorem evidence owner".into());
            };
            let owner = core
                .items()
                .get(item)
                .ok_or("missing claim evidence owner")?;
            let identity = source_claim_identity(&owner.symbol);
            let record = records
                .iter_mut()
                .find(|r| r.identity == identity)
                .ok_or("missing claim evidence record")?;
            let accepted = KernelPolicyInput::from_kernel_result(
                &result,
                KernelEvidenceOrigin::BuiltinDischarge,
            )
            .accepted_evidence_hash()
            .ok_or("missing accepted claim evidence")?;
            if projection.vc() != vc.id {
                return Err("claim evidence occurrence mismatch".into());
            }
            record.evidence_hash = Some(accepted.to_lower_hex());
            record.evidence_target = Some(format!(
                "{}:{}:assert_false_for_refutation:{}",
                result.target_vc_fingerprint().algorithm_id,
                mizar_session::lower_hex(&result.target_vc_fingerprint().digest),
                local_policy.policy_fingerprint().hash().to_lower_hex()
            ));
        }
    }
    finish_claims(source, source_hash, policy, targets, records)
}

/// Rebuild the current local sequent and evaluate its development claim.
/// The caller supplies the current checked source, snapshot and effective policy.
/// Neither a stored result nor a caller-classified backend run is an input.
pub fn evaluate_source_sequent_claim(
    check: &mizar_checker::source_sequent::SourceSequentCheck<'_>,
    snapshot: BuildSnapshotId,
    policy: &VerifierPolicy,
) -> Result<EvaluatedClaimClosure, String> {
    evaluate_source_sequent_with_evidence(check, snapshot, policy).map(|(claim, _, _)| claim)
}

const CONTRACT: &str = "mizar-proof/predicate-contract/v1";

fn predicate_contract(
    summary: &mizar_artifact::module_summary::ModuleSummary,
    definition: &SurfaceResolvedArena,
) -> Result<J, String> {
    let source = definition
        .source_context()
        .ok_or("missing definition binding")?;
    if summary.module.package_id != definition.module().package().as_str()
        || summary.module.module_path != definition.module().path().as_str()
        || summary.source_hash != source.source_hash
    {
        return Err("source-sequent.export.foreign_definition".into());
    }
    let (_, tg) =
        mizar_resolve::resolved_ast::builtin_tg_interface().ok_or("missing language core")?;
    J::object([
        ("schema", J::string(CONTRACT)),
        (
            "summary",
            mizar_artifact::module_summary::module_summary_json(summary)
                .map_err(|e| e.to_string())?,
        ),
        ("definition", J::string(source.source_text.as_ref())),
        ("tg_digest", J::string(tg.to_lower_hex())),
    ])
    .map_err(|e| e.to_string())
}

/// Publish the checked public equivalence and its locked interface in one replacement.
pub fn publish_predicate_contract(
    producer: &ModuleResolver,
    root: &std::path::Path,
    path: &mizar_artifact::store::PublishedArtifactPath,
) -> Result<mizar_artifact::store::PublishedArtifactWrite, String> {
    use mizar_artifact::store::write_published_artifact;
    let (source, symbols) = producer
        .source(producer.entry())
        .ok_or("missing definition binding")?;
    mizar_checker::source_sequent::check_predicate_contract(source, symbols)?;
    let value = predicate_contract(producer.summary(), source)?;
    let domain = artifact_hash_domain(CONTRACT, SchemaVersion::new(1, 0));
    write_published_artifact(root, path, &value, &domain, &[]).map_err(|e| e.to_string())
}

/// Closure, checked candidate and Kernel input from the same evaluation.
pub type SequentEvidence = (EvaluatedClaimClosure, Vec<u8>, EncodedSatProblem);

/// Reconstruct the cited public contract for projection or proof, without search.
pub fn check_imported_contract<'a>(
    resolver: &'a ModuleResolver,
    export: &J,
) -> Result<mizar_checker::source_sequent::SourceSequentCheck<'a>, String> {
    let check = mizar_checker::source_sequent::check_imported_source_sequent(resolver)?;
    let [summary] = resolver.imports().summaries() else {
        return Err("source-sequent.export.import_inventory".into());
    };
    if &predicate_contract(summary, check.definition_source())? != export {
        return Err("source-sequent.export.contract_mismatch".into());
    }
    Ok(check)
}

/// Rebuild the complete import and proposal before requesting a witness.
/// Both freshly produced and saved LRAT must check against this exact problem.
pub fn evaluate_imported_source_sequent(
    resolver: &ModuleResolver,
    export: &J,
    snapshot: BuildSnapshotId,
    policy: &VerifierPolicy,
    lrat: impl FnOnce(&EncodedSatProblem) -> Result<Vec<u8>, String>,
) -> Result<SequentEvidence, String> {
    let check = check_imported_contract(resolver, export)?;
    let hash = artifact_hash_domain(CONTRACT, SchemaVersion::new(1, 0)).hash(export, &[]);
    let effective = policy.clone().with_effective_context(
        hash,
        vec![source_claim_identity(check.symbols().1)],
        true,
        policy.optional_checks(),
    );
    if policy.effective_context().is_some() && policy != &effective {
        return Err("source-sequent.import.policy_context".into());
    }
    evaluate_sequent(&check, snapshot, &effective, Some(hash), |problem| {
        lrat(problem).map(Some)
    })
}

/// Retain the actual proposal and checked SAT problem alongside the fresh observation.
pub fn evaluate_source_sequent_with_evidence(
    check: &mizar_checker::source_sequent::SourceSequentCheck<'_>,
    snapshot: BuildSnapshotId,
    policy: &VerifierPolicy,
) -> Result<SequentEvidence, String> {
    evaluate_sequent(check, snapshot, policy, None, |_| Ok(None))
}

fn evaluate_sequent(
    check: &mizar_checker::source_sequent::SourceSequentCheck<'_>,
    snapshot: BuildSnapshotId,
    policy: &VerifierPolicy,
    export: Option<Hash>,
    witness: impl FnOnce(&EncodedSatProblem) -> Result<Option<Vec<u8>>, String>,
) -> Result<SequentEvidence, String> {
    use mizar_atp::backend::{
        BackendCandidatePayload, BackendRunStatus, run_source_sequent_vampire,
    };
    use mizar_kernel::sat_checker::{SatCheckContext, check_sat_problem};
    let (predicate, theorem) = check.symbols();
    let target = source_claim_identity(theorem);
    let imported = predicate.module() != theorem.module();
    let valid_mode = if imported {
        export.is_some()
            && policy.profile_id() == "publish"
            && policy.build_mode() == crate::policy::BuildMode::Release
            && policy.require_kernel_certificates()
    } else {
        export.is_none()
            && policy.build_mode() == crate::policy::BuildMode::Development
            && !policy.requires_independent_evidence()
            && !policy
                .effective_consumer_settings()
                .is_some_and(|(strict, _)| strict)
    };
    if !valid_mode
        || policy.schema_version() != crate::policy::POLICY_SCHEMA_VERSION
        || policy.checker_schema_version() != crate::policy::DEFAULT_CHECKER_SCHEMA_VERSION
        || !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::FormulaSubstitution)
        || policy
            .effective_targets()
            .is_some_and(|ids| ids != std::slice::from_ref(&target))
        || !policy.claim_allowances().is_empty()
    {
        return Err(if imported {
            "source sequent requires an exact publish policy"
        } else {
            "source sequent requires an exact development policy"
        }
        .into());
    }
    let (core, vcs) = mizar_vc::generator::generate_source_sequent(check, snapshot)?;
    let run = run_source_sequent_vampire(check, &core, &vcs, policy.instance_search_limits())?;
    if run.status() != BackendRunStatus::Proved {
        return Err("no guarded Vampire candidate for source sequent".into());
    }
    let candidate = run
        .candidate_evidence()
        .ok_or("missing source sequent evidence")?;
    let BackendCandidatePayload::FormulaSubstitutionBytes(wire) = candidate.payload() else {
        return Err("unsupported source sequent evidence".into());
    };
    let problem = EncodedSatProblem::from_source_sequent(check, &vcs.debug_text(), wire)?;
    let lrat = witness(&problem)?;
    let (authority, method) = if imported {
        mizar_kernel::sat_checker::check_lrat(
            &problem,
            lrat.as_deref().ok_or("missing LRAT proof")?,
        )?;
        ("dependency", "source-sequent-v1 text-lrat/ordered-rup/v1")
    } else {
        if !check_sat_problem(&problem, &SatCheckContext::v1()).is_unsat() {
            return Err("source sequent refutation failed".into());
        }
        ("solver_trusted_batsat", "source-sequent-v1")
    };
    let source = check
        .source()
        .source_context()
        .ok_or("missing source binding")?;
    let mut roots = BTreeSet::from([check.membership().as_str()]);
    let definition = source_claim_identity(predicate);
    let (def_range, theorem_range) = check.ranges();
    let mut dependencies = vec![definition.clone()];
    let (_, _, _, _, binders) = check
        .formulas()
        .nth(check.roots().1)
        .ok_or("missing theorem scope")?;
    for (id, _, ty, _) in check.bindings() {
        roots.insert(ty.as_str());
        if binders.contains(&id) {
            dependencies.push(ty.as_str().to_owned());
        }
    }
    dependencies.sort();
    dependencies.dedup();
    let mut records = roots
        .iter()
        .map(|id| ClaimRecord {
            identity: (*id).into(),
            fingerprint: fingerprint([J::string(*id)]),
            kind: "builtin".into(),
            authority: "admitted_builtin".into(),
            evidence_target: None,
            evidence_hash: None,
            dependencies: vec![],
            declaration: None,
            complete: true,
        })
        .collect::<Vec<_>>();
    let def_fingerprint = fingerprint([
        J::string(&definition),
        export.map_or_else(
            || J::string(&source.source_text[def_range.start..def_range.end]),
            |hash| J::string(hash.to_lower_hex()),
        ),
        J::array(roots.iter().map(|id| J::string(*id))),
    ]);
    records.push(ClaimRecord {
        identity: definition,
        fingerprint: def_fingerprint.clone(),
        kind: "guarantee".into(),
        authority: "dependency".into(),
        evidence_target: None,
        evidence_hash: None,
        dependencies: roots.into_iter().map(str::to_owned).collect(),
        declaration: None,
        complete: true,
    });
    let version = run
        .version_record()
        .and_then(|v| v.parsed_version())
        .ok_or("missing Vampire version")?;
    let statement = &source.source_text[theorem_range.start..theorem_range.end];
    let evidence = format!(
        "{}:{}:assert_false_for_refutation kernel_verified formula_substitution {method} producer={version} command={} input={} provenance={} candidate={} statement={statement}",
        problem.target_vc().algorithm_id,
        mizar_session::lower_hex(&problem.target_vc().digest),
        run.command_fingerprint().to_lower_hex(),
        candidate.encoded_problem_hash().to_lower_hex(),
        candidate.provenance_hash().to_lower_hex(),
        candidate.candidate_id()
    );
    records.push(ClaimRecord {
        identity: target.clone(),
        fingerprint: fingerprint([
            J::string(&target),
            J::string(statement),
            J::string(def_fingerprint),
        ]),
        kind: "guarantee".into(),
        authority: authority.into(),
        evidence_hash: Some(fingerprint(
            [
                J::string(&evidence),
                J::string(mizar_session::lower_hex(wire)),
                J::string(mizar_session::lower_hex(problem.canonical_bytes())),
            ]
            .into_iter()
            .chain(
                lrat.as_deref()
                    .map(|bytes| J::string(mizar_session::lower_hex(bytes))),
            ),
        )),
        evidence_target: Some(evidence),
        dependencies,
        declaration: None,
        complete: true,
    });
    records.sort_by(|a, b| a.identity.cmp(&b.identity));
    let claim = finish_claims(
        check.source(),
        source.source_hash,
        policy,
        vec![target],
        records,
    )?;
    Ok((claim, wire.clone(), problem))
}

fn finish_claims(
    source: &SurfaceResolvedArena,
    source_hash: Hash,
    policy: &VerifierPolicy,
    targets: Vec<String>,
    records: Vec<ClaimRecord>,
) -> Result<EvaluatedClaimClosure, String> {
    let proof_evidence = policy.requires_independent_evidence();
    let mut approvals = policy.claim_allowances().to_vec();
    approvals.sort();
    let by_id = index_records(&records)?;
    let decisions = targets
        .iter()
        .map(|target| decide(target, &by_id, &approvals, proof_evidence))
        .collect::<Result<Vec<_>, _>>()?;
    let closure = ClaimClosure {
        package_id: source.module().package().as_str().into(),
        module_path: source.module().path().as_str().into(),
        source_hash,
        policy_fingerprint: policy.policy_fingerprint().hash(),
        profile: policy.profile_id().into(),
        proof_evidence,
        targets,
        approvals,
        records,
        decisions,
    };
    mizar_artifact::claim::claim_closure_json(&closure)?;
    Ok(EvaluatedClaimClosure(closure))
}

/// Bind execution and mathematical publication to the same effective settings.
pub fn boolean_policy(
    checked: &BooleanAlgorithmValidation<'_>,
    consumer: &VerifierPolicy,
) -> Result<VerifierPolicy, String> {
    let (package, identity) = checked.runtime_context().ok_or("e5.stale_source")?;
    let (core, _, _) = checked.program();
    let (_, algorithm) = core.algorithms().iter().next().ok_or("e5.stale_source")?;
    let mut targets = checked
        .boolean_theorems()
        .iter()
        .map(|t| source_claim_identity(&t.symbol))
        .collect::<Vec<_>>();
    targets.sort();
    let profile = match consumer.profile_id() {
        "dev" | "development" => "dev",
        "publish" if !targets.is_empty() => "publish",
        _ => return Err("computation.profile".into()),
    };
    if targets.is_empty() {
        targets.push(source_claim_identity(&algorithm.symbol));
    }
    if !consumer.claim_allowances().is_empty() || consumer.effective_context().is_some() {
        return Err("computation.policy_context".into());
    }
    let mut minimum = consumer.requires_independent_evidence();
    let mut optional = false;
    for scope in [&package.workspace_policy, &package.policy] {
        for settings in std::iter::once(&scope.base).chain(scope.profiles.get(profile)) {
            if !settings.allow.is_empty() {
                return Err("computation.policy_context".into());
            }
            minimum |= settings.proof_evidence;
            optional = settings.optional_checks.unwrap_or(optional);
        }
    }
    let policy = consumer
        .clone()
        .with_profile_id(profile)
        .with_require_kernel_certificates(minimum)
        .with_optional_checks(Some(consumer.optional_checks().unwrap_or(optional)))
        .with_effective_context(
            identity,
            targets,
            consumer.require_kernel_certificates(),
            consumer.optional_checks(),
        );
    Ok(policy)
}

/// The execution producer is untrusted. Reconstruct the complete return
/// judgment for every reference, even after finding a sufficient premise.
pub fn evaluate_boolean_claims(
    checked: &BooleanAlgorithmValidation<'_>,
    consumer: &VerifierPolicy,
    mut execute: impl FnMut(
        &mizar_checker::type_checker::BooleanApplication,
    ) -> Result<mizar_kernel::computation::BooleanDerivation, String>,
) -> Result<EvaluatedClaimClosure, String> {
    use crate::policy::KernelEvidenceFormat;
    use mizar_artifact::store::canonical_json_string;
    let source = checked.source();
    let policy = boolean_policy(checked, consumer)?;
    if !policy
        .kernel_evidence_formats()
        .contains(&KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.schema_version() != crate::policy::POLICY_SCHEMA_VERSION
        || policy.checker_schema_version() != crate::policy::DEFAULT_CHECKER_SCHEMA_VERSION
    {
        return Err("computation.evidence_policy".into());
    }
    let context = policy
        .effective_context()
        .ok_or("e5.context")?
        .to_lower_hex();
    let targets = policy
        .effective_targets()
        .ok_or("computation.targets")?
        .to_vec();
    let (core, _, _) = checked.program();
    let algorithm = &core
        .algorithms()
        .iter()
        .next()
        .ok_or("e5.profile")?
        .1
        .symbol;
    let owner = source_claim_identity(algorithm);
    let theorems = checked.boolean_theorems();
    if theorems.is_empty() {
        return Err("computation.targets".into());
    }
    // Each edge below is made from a checked premise, never from an input
    // record or a solver status. Context includes the locked Base definition.
    let mut records = Vec::new();
    let mut add = |identity: String, target: J, evidence: J, premises: &[&ClaimRecord]| {
        let meaning = fingerprint([
            J::string(&identity),
            target.clone(),
            J::array(premises.iter().map(|p| J::string(&p.fingerprint))),
        ]);
        let record = ClaimRecord {
            identity,
            evidence_hash: Some(fingerprint([
                J::string(&meaning),
                J::string(&context),
                evidence,
            ])),
            evidence_target: Some(canonical_json_string(&target)),
            fingerprint: meaning,
            kind: "guarantee".into(),
            authority: "dependency".into(),
            dependencies: premises.iter().map(|p| p.identity.clone()).collect(),
            declaration: None,
            complete: true,
        };
        records.push(record.clone());
        record
    };
    let (mode, tg) = checked.boolean_basis();
    let base = add(
        source_claim_identity(mode),
        J::array([J::string("boolean-mode/v1"), J::string(tg.to_lower_hex())]),
        J::string("checked-ordinal-correspondence/v1"),
        &[],
    );
    // Follow only contracts used to establish mandatory guarantees. Executable
    // operands and optional validation are not mathematical premises.
    let mut contracts = BTreeMap::new();
    if theorems.iter().any(|t| !t.calls.is_empty()) {
        use mizar_core::core_ir::{CheckRun, CoreTermKind};
        let mut needed = BTreeSet::from([owner.clone()]);
        let mut edges = Vec::new();
        for program in std::iter::once(checked).chain(checked.dependencies().iter().rev().copied())
        {
            let core = program.program().0;
            let (_, row) = core.algorithms().iter().next().ok_or("e5.profile")?;
            let id = source_claim_identity(&row.symbol);
            if !needed.remove(&id) {
                continue;
            }
            let mut premises = BTreeSet::new();
            for recipe in row
                .contracts
                .recipes
                .iter()
                .filter(|r| r.run == CheckRun::Mandatory)
            {
                for root in &recipe.roots {
                    let CoreTermKind::Apply { functor, .. } =
                        &core.terms().get(*root).ok_or("e5.profile")?.kind
                    else {
                        return Err("e5.profile".into());
                    };
                    premises.insert(source_claim_identity(functor));
                }
            }
            needed.extend(premises.iter().cloned());
            edges.push((id, premises));
        }
        for (id, dependencies) in edges.into_iter().rev() {
            let mut premises = vec![&base];
            for child in dependencies {
                premises.push(contracts.get(&child).ok_or("e5.child")?);
            }
            let claim = add(
                format!("e2:{id}"),
                J::array([
                    J::string("boolean-e2/v1"),
                    J::string(&id),
                    J::string(&context),
                ]),
                J::string("checked-boolean-cfg/v1"),
                &premises,
            );
            contracts.insert(id, claim);
        }
    }
    let mut proved = Vec::new();
    for (i, theorem) in theorems.iter().enumerate() {
        let mut used = None;
        for (j, call) in theorem.calls.iter().enumerate() {
            let record = execute(call)?;
            let clause = checked.import_boolean_clause(i, j, &record)?;
            let equality = clause.equalities().iter().find(|p| **p == theorem.goal);
            let site = format!("{}..{}", call.site.start, call.site.end);
            let instance = J::array([
                J::string("boolean-clause/v1"),
                J::string(&owner),
                J::string(&context),
                J::string(&site),
                J::array(
                    clause
                        .formulas()
                        .iter()
                        .map(|f| J::string(f.index().to_string())),
                ),
                J::array(
                    clause
                        .bindings()
                        .map(|(v, b)| J::array([J::string(v.index().to_string()), J::bool(b)])),
                ),
                J::array(equality.into_iter().flatten().copied().map(J::bool)),
            ]);
            let evidence = J::array([
                J::integer(record.rule.into()),
                J::bool(call.evidence),
                J::array(record.path.iter().map(|b| J::string(b.index().to_string()))),
                J::array(record.calls.iter().map(|(site, input, output)| {
                    J::array([
                        J::string(site.index().to_string()),
                        J::integer((*input).into()),
                        J::integer((*output).into()),
                    ])
                })),
            ]);
            let returned = add(
                format!("e5:{owner}:{site}"),
                J::array([
                    J::string("boolean-e5/v1"),
                    J::string(&context),
                    J::string(&owner),
                    J::string(&site),
                    J::bool(record.input),
                    J::bool(record.result),
                ]),
                evidence,
                &[&base],
            );
            let imported = add(
                format!("clause:{owner}:{site}"),
                instance,
                J::string("guarded-contract-application/v1"),
                &[
                    contracts.get(&owner).ok_or("computation.targets")?,
                    &returned,
                ],
            );
            if equality.is_some() && used.is_none() {
                used = Some(imported);
            }
        }
        for primitive in &theorem.primitives {
            checked.check_boolean_primitive(i)?;
            let site = primitive.site;
            let claim = add(
                format!("primitive:{owner}:{}..{}", site.start, site.end),
                J::array([
                    J::string("boolean-equality/v1"),
                    J::array(theorem.goal.map(J::bool)),
                ]),
                J::array([
                    J::string("checked-ordinal-equality/v1"),
                    J::bool(primitive.evidence),
                ]),
                &[&base],
            );
            used.get_or_insert(claim);
        }
        for &index in &theorem.citations {
            let prior: &ClaimRecord = proved.get(index).ok_or("computation.citation")?;
            if theorems[index].goal == theorem.goal && used.is_none() {
                used = Some(prior.clone());
            }
        }
        let premise = used.ok_or("computation.unproved_goal")?;
        proved.push(add(
            source_claim_identity(&theorem.symbol),
            J::array([
                J::string("boolean-equality/v1"),
                J::array(theorem.goal.map(J::bool)),
            ]),
            J::string(&premise.identity),
            &[&premise],
        ));
    }
    records.sort_by(|a, b| a.identity.cmp(&b.identity));
    finish_claims(
        source,
        source.source_context().ok_or("e5.context")?.source_hash,
        &policy,
        targets,
        records,
    )
}

fn index_records(records: &[ClaimRecord]) -> Result<BTreeMap<&str, &ClaimRecord>, String> {
    #[cfg(test)]
    tests::INDEX_BUILDS.with(|count| count.set(count.get() + 1));
    let by_id = records
        .iter()
        .map(|r| (r.identity.as_str(), r))
        .collect::<BTreeMap<_, _>>();
    if by_id.len() != records.len() {
        return Err("conflicting claim records".into());
    }
    Ok(by_id)
}

fn decide(
    target: &str,
    by_id: &BTreeMap<&str, &ClaimRecord>,
    approvals: &[(String, String)],
    strict: bool,
) -> Result<ClaimDecision, String> {
    let mut stack = vec![(target, Vec::<String>::new())];
    let mut paths = BTreeSet::new();
    let mut assumptions = BTreeSet::new();
    let mut unfinished = BTreeSet::new();
    let mut trusted = false;
    let mut incomplete = false;
    while let Some((id, mut path)) = stack.pop() {
        if path.iter().any(|node| node == id) {
            return Err("unsupported claim cycle".into());
        }
        let record = by_id.get(id).ok_or("missing claim dependency")?;
        path.push(id.to_owned());
        paths.insert(path.clone());
        incomplete |= !record.complete;
        match record.authority.as_str() {
            "solver_trusted_batsat" => {
                incomplete |= record.evidence_target.is_none() || record.evidence_hash.is_none();
                trusted = true;
            }
            "explicit_assumption" => {
                let declaration = record
                    .declaration
                    .as_deref()
                    .ok_or("missing assumption declaration")?;
                let guarantee = by_id.get(declaration).ok_or("missing assumed guarantee")?;
                assumptions.insert((declaration.to_owned(), guarantee.fingerprint.clone()));
            }
            "unfinished_open" | "unfinished_draft" => {
                unfinished.insert(
                    record
                        .declaration
                        .clone()
                        .ok_or("missing unfinished declaration")?,
                );
            }
            "dependency" | "admitted_builtin" => {}
            _ => return Err("unsupported claim authority".into()),
        }
        stack.extend(
            record
                .dependencies
                .iter()
                .map(|child| (child.as_str(), path.clone())),
        );
    }
    let disallowed = strict && assumptions.iter().any(|pair| !approvals.contains(pair));
    let disposition = if incomplete || !unfinished.is_empty() || disallowed || (strict && trusted) {
        "no_claim"
    } else if !assumptions.is_empty() {
        "conditional"
    } else if trusted {
        "development"
    } else {
        "independent"
    };
    Ok(ClaimDecision {
        target: target.into(),
        disposition: disposition.into(),
        paths: paths.into_iter().collect(),
        assumptions: assumptions.into_iter().collect(),
        unfinished: unfinished.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        pub(super) static INDEX_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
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
        DiskSourceLoader, Edition, InMemorySessionIdAllocator, ModulePath, PackageId, SourceInput,
        SourceOriginInput, normalize_path,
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

    fn evaluate(
        text: &str,
        policy: &VerifierPolicy,
        selected: &[String],
    ) -> Result<EvaluatedClaimClosure, String> {
        let snapshot = BuildSnapshotId::from_published_schema_str(&format!(
            "mizar-session-build-snapshot-v1:{}",
            "01".repeat(Hash::BYTE_LEN)
        ))
        .unwrap();
        static FIXTURE_ORDINAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "mizar-claim-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            FIXTURE_ORDINAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(root.join("src")).unwrap();
        let path = root.join("src/main.miz");
        std::fs::write(&path, text).unwrap();
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(&root)),
            NoImports,
            MizarParserSeam,
        )
        .run(
            SourceUnitRequest {
                snapshot,
                input: SourceInput {
                    package_id: PackageId::new("pkg"),
                    module_path: ModulePath::new("main"),
                    normalized_path: normalize_path(&root, &path).unwrap(),
                    edition: Edition::new("2025"),
                    origin: SourceOriginInput::Disk { path: path.clone() },
                },
            },
            &InMemorySessionIdAllocator::new(),
        )
        .unwrap();
        assert_eq!(output.source.source_text.as_ref(), text);
        std::fs::remove_dir_all(root).unwrap();
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let module = mizar_resolve::resolved_ast::ModuleId::new(
            PackageId::new("pkg"),
            ModulePath::new("main"),
        );
        let (source, symbols) = mizar_resolve::symbols::source_theorem_module_original_inputs(
            &output.ast.unwrap(),
            &module,
        )?
        .ok_or("missing source fixture")?;
        let (scope, labels, resolved) =
            mizar_resolve::symbols::source_proof_inputs(&source, &symbols)?;
        let (_, _, typed, _) =
            mizar_checker::type_checker::check_source_theorem_metadata(&source, &symbols, &scope)?;
        let check = SourceVariableSemanticsChecker::check_theorem_skeletons(
            &source, &typed, &scope, &symbols, &labels, &resolved, None,
        )?;
        evaluate_source_claim_closure(
            &source,
            &check,
            &symbols,
            (snapshot, mizar_session::hash_text(text)),
            policy,
            selected,
        )
    }

    const REFLEXIVITY: &str =
        "theorem T: for X being set holds X = X proof let X be set; thus X = X; end;";

    #[test]
    fn genuine_reflexivity_claim_roundtrips_without_independent_upgrade() {
        use mizar_artifact::{
            claim::{claim_closure_json, read_claim_closure},
            store::{canonical_binary_bytes, parse_artifact_bytes},
        };
        let dev = evaluate(REFLEXIVITY, &VerifierPolicy::development(), &[]).unwrap();
        assert_eq!(dev.record().decisions[0].disposition, "development");
        assert!(dev.record().decisions[0].assumptions.is_empty());
        let record = dev
            .record()
            .records
            .iter()
            .find(|record| record.kind == "guarantee")
            .unwrap();
        assert_eq!(record.authority, "solver_trusted_batsat");
        assert!(
            record
                .evidence_target
                .as_ref()
                .unwrap()
                .contains("assert_false_for_refutation")
        );
        assert!(record.evidence_hash.is_some());
        assert_eq!(dev.record().decisions[0].paths.len(), 2);
        let json = claim_closure_json(dev.record()).unwrap();
        let binary = canonical_binary_bytes(&json).unwrap();
        let read =
            read_claim_closure(&parse_artifact_bytes(&binary, "claim.json").unwrap()).unwrap();
        dev.validate_stored(&read).unwrap();
        let strict = evaluate(REFLEXIVITY, &VerifierPolicy::release(), &[]).unwrap();
        assert_eq!(strict.record().decisions[0].disposition, "no_claim");
        assert!(strict.record().proof_evidence);
        assert_eq!(
            record.evidence_hash,
            strict
                .record()
                .records
                .iter()
                .find(|record| record.kind == "guarantee")
                .unwrap()
                .evidence_hash
        );
        for policy in [
            VerifierPolicy::development().with_kernel_evidence_formats([]),
            VerifierPolicy::release().with_kernel_evidence_formats([]),
            VerifierPolicy::development()
                .with_checker_schema_version(crate::policy::DEFAULT_CHECKER_SCHEMA_VERSION + 1),
            VerifierPolicy::development()
                .with_schema_version(crate::policy::POLICY_SCHEMA_VERSION + 1),
        ] {
            assert!(evaluate(REFLEXIVITY, &policy, &[]).is_err());
        }
    }

    #[test]
    fn source_assumption_paths_require_exact_current_consumer_approval() {
        let source = "assumed theorem A: for X being set holds X = X;";
        let dev = evaluate(source, &VerifierPolicy::development(), &[]).unwrap();
        let decision = &dev.record().decisions[0];
        assert_eq!(decision.disposition, "conditional");
        assert_eq!(decision.assumptions.len(), 1);
        assert_eq!(decision.paths.len(), 3);
        assert_eq!(decision.paths.last().unwrap().len(), 3);
        let approval = decision.assumptions[0].clone();
        assert_eq!(approval.0, dev.record().targets[0]);
        let publish = VerifierPolicy::development().with_profile_id("publish");
        let refused = evaluate(source, &publish, &[]).unwrap();
        assert_eq!(refused.record().decisions[0].disposition, "no_claim");
        assert_eq!(
            refused.record().decisions[0].assumptions,
            decision.assumptions
        );
        let allowed = publish
            .clone()
            .with_claim_allowances(vec![approval.clone()]);
        let admitted = evaluate(source, &allowed, &[]).unwrap();
        assert_eq!(admitted.record().decisions[0].disposition, "conditional");
        assert!(
            admitted
                .record()
                .records
                .iter()
                .all(|r| r.evidence_hash.is_none())
        );
        assert_ne!(allowed.policy_fingerprint(), publish.policy_fingerprint());
        assert!(evaluate(&source.replace('X', "Y"), &allowed, &[]).is_err());
        for approvals in [
            vec![(approval.0.clone(), "00".repeat(Hash::BYTE_LEN))],
            vec![("unresolved theorem".into(), approval.1.clone())],
            vec![approval.clone(), approval.clone()],
        ] {
            assert!(
                evaluate(
                    source,
                    &publish.clone().with_claim_allowances(approvals),
                    &[]
                )
                .is_err()
            );
        }
        let mut stored = admitted.record().clone();
        let authority = stored
            .records
            .iter_mut()
            .find(|r| r.kind == "assumption")
            .unwrap();
        authority.declaration = Some("foreign declaration".into());
        assert!(admitted.validate_stored(&stored).is_err());
        assert!(mizar_artifact::claim::claim_closure_json(&stored).is_err());
    }

    #[test]
    fn source_unfinished_obligations_never_acquire_a_claim_from_approvals() {
        for origin in ["open", "draft"] {
            let source = format!("{origin} theorem O: for X being set holds X = X;");
            for policy in [VerifierPolicy::development(), VerifierPolicy::release()] {
                let current = evaluate(&source, &policy, &[]).unwrap();
                let decision = &current.record().decisions[0];
                assert_eq!(decision.disposition, "no_claim");
                assert_eq!(decision.unfinished, current.record().targets);
                assert!(decision.assumptions.is_empty());
                assert_eq!(decision.paths.last().unwrap().len(), 3);
                let target = current
                    .record()
                    .records
                    .iter()
                    .find(|r| r.kind == "guarantee")
                    .unwrap();
                let allowance = vec![(target.identity.clone(), target.fingerprint.clone())];
                assert!(evaluate(&source, &policy.with_claim_allowances(allowance), &[]).is_err());
                assert_eq!(
                    current
                        .record()
                        .records
                        .iter()
                        .find(|r| r.kind == "unfinished")
                        .unwrap()
                        .authority,
                    format!("unfinished_{origin}")
                );
                let json = mizar_artifact::claim::claim_closure_json(current.record()).unwrap();
                let read = mizar_artifact::claim::read_claim_closure(&json).unwrap();
                current.validate_stored(&read).unwrap();
            }
        }
    }

    #[test]
    fn current_claim_targets_and_meanings_are_deterministic_and_complete() {
        let source = format!(
            "{REFLEXIVITY}\n{}",
            REFLEXIVITY.replace("theorem T:", "theorem U:")
        );
        let policy = VerifierPolicy::development();
        INDEX_BUILDS.with(|count| count.set(0));
        let current = evaluate(&source, &policy, &[]).unwrap();
        INDEX_BUILDS.with(|count| assert_eq!(count.get(), 1));
        assert_eq!(current.record().targets.len(), 2);
        assert_eq!(current.record().decisions.len(), 2);
        assert!(
            current
                .record()
                .decisions
                .iter()
                .all(|d| d.disposition == "development")
        );
        for decision in &current.record().decisions {
            let selected =
                evaluate(&source, &policy, std::slice::from_ref(&decision.target)).unwrap();
            assert_eq!(selected.record().decisions, vec![decision.clone()]);
        }
        let target = current.record().targets[0].clone();
        let selected = evaluate(&source, &policy, std::slice::from_ref(&target)).unwrap();
        assert_eq!(selected.record().targets, vec![target.clone()]);
        assert_eq!(
            selected.record().decisions,
            vec![current.record().decisions[0].clone()]
        );
        assert!(evaluate(&source, &policy, &[target.clone(), target]).is_err());
        assert!(evaluate(&source, &policy, &["unknown".into()]).is_err());
        let fingerprints = |value: &EvaluatedClaimClosure| {
            value
                .record()
                .records
                .iter()
                .map(|r| (r.identity.clone(), r.fingerprint.clone()))
                .collect::<Vec<_>>()
        };
        let clean = evaluate(&source, &policy, &[]).unwrap();
        assert_eq!(fingerprints(&current), fingerprints(&clean));
        let trivia = evaluate(&format!("\n{source}\n"), &policy, &[]).unwrap();
        assert_eq!(fingerprints(&current), fingerprints(&trivia));
        assert_ne!(current.record().source_hash, trivia.record().source_hash);
        assert!(current.validate_stored(trivia.record()).is_err());
        let renamed = evaluate(
            &REFLEXIVITY.replace("theorem T:", "theorem Renamed:"),
            &policy,
            &[],
        )
        .unwrap();
        assert_eq!(renamed.record().decisions[0].disposition, "development");
        assert_ne!(renamed.record().targets[0], current.record().targets[0]);
        let bound_policy = policy.clone().with_effective_context(
            Hash::from_bytes([7; Hash::BYTE_LEN]),
            vec!["foreign".into()],
            false,
            None,
        );
        assert!(evaluate(REFLEXIVITY, &bound_policy, &[]).is_err());
        assert!(
            evaluate(
                &REFLEXIVITY.replacen("theorem", "private theorem", 1),
                &policy,
                &[]
            )
            .is_err()
        );
    }

    #[test]
    fn source_references_do_not_invent_reliance_or_missing_implicit_authority() {
        let earlier = format!(
            "{REFLEXIVITY}\n{}",
            REFLEXIVITY
                .replace("theorem T:", "theorem U:")
                .replace("thus X = X;", "thus X = X by T;")
        );
        let current = evaluate(&earlier, &VerifierPolicy::development(), &[]).unwrap();
        assert!(
            current
                .record()
                .records
                .iter()
                .filter(|r| r.kind == "guarantee")
                .all(|r| r.dependencies == vec!["mizar-language/plain-set-binder-typing-v1"])
        );
        for source in [
            REFLEXIVITY.replace("thus X = X;", "thus X = X by T;"),
            format!(
                "{}\n{REFLEXIVITY}",
                REFLEXIVITY
                    .replace("theorem T:", "theorem U:")
                    .replace("thus X = X;", "thus X = X by T;")
            ),
            REFLEXIVITY.replace("thus X = X;", "thus X = X by Missing;"),
            REFLEXIVITY
                .replace("being set", "being object")
                .replace("be set", "be object"),
        ] {
            assert!(evaluate(&source, &VerifierPolicy::development(), &[]).is_err());
        }
    }

    #[test]
    fn current_source_records_refuse_graph_evidence_and_policy_corruption() {
        use mizar_artifact::claim::{claim_closure_json, read_claim_closure};
        let current = evaluate(
            "assumed theorem A: for X being set holds X = X;",
            &VerifierPolicy::development(),
            &[],
        )
        .unwrap();
        let mut stored = current.record().clone();
        stored.records.retain(|r| r.kind != "assumption");
        assert!(claim_closure_json(&stored).is_err());
        assert!(current.validate_stored(&stored).is_err());
        let mut records = current.record().records.clone();
        let target = current.record().targets[0].clone();
        records
            .iter_mut()
            .find(|r| r.identity == target)
            .unwrap()
            .dependencies = vec!["missing".into()];
        assert_eq!(
            decide(&target, &index_records(&records).unwrap(), &[], false).unwrap_err(),
            "missing claim dependency"
        );
        records
            .iter_mut()
            .find(|r| r.identity == target)
            .unwrap()
            .dependencies = vec![target.clone()];
        assert!(decide(&target, &index_records(&records).unwrap(), &[], false).is_err());
        let mut records = current.record().records.clone();
        records.push(records[0].clone());
        assert!(index_records(&records).is_err());
        let mut stored = current.record().clone();
        stored
            .records
            .iter_mut()
            .find(|r| r.kind == "assumption")
            .unwrap()
            .complete = false;
        assert_eq!(
            decide(
                &target,
                &index_records(&stored.records).unwrap(),
                &[],
                false
            )
            .unwrap()
            .disposition,
            "no_claim"
        );
        assert!(current.validate_stored(&stored).is_err());
        let genuine = evaluate(REFLEXIVITY, &VerifierPolicy::development(), &[]).unwrap();
        for field in 0..4 {
            let mut stored = genuine.record().clone();
            match field {
                0 => stored.source_hash = Hash::from_bytes([3; Hash::BYTE_LEN]),
                1 => stored.policy_fingerprint = Hash::from_bytes([3; Hash::BYTE_LEN]),
                2 => {
                    stored
                        .records
                        .iter_mut()
                        .find(|r| r.kind == "guarantee")
                        .unwrap()
                        .evidence_hash = Some("00".repeat(Hash::BYTE_LEN))
                }
                _ => stored.decisions[0].disposition = "independent".into(),
            }
            assert!(genuine.validate_stored(&stored).is_err());
        }
        for (field, value) in [
            ("schema_version", J::string("99.0")),
            ("unknown", J::bool(false)),
            ("source_hash", J::string("ABCDEF")),
            ("proof_evidence", J::string("false")),
            ("targets", J::bool(false)),
        ] {
            let mut json = claim_closure_json(genuine.record()).unwrap();
            let J::Object(fields) = &mut json else {
                unreachable!()
            };
            fields.insert(field.into(), value);
            assert!(read_claim_closure(&json).is_err(), "{field}");
        }
        let mut json = claim_closure_json(genuine.record()).unwrap();
        let J::Object(fields) = &mut json else {
            unreachable!()
        };
        fields.remove("decisions");
        assert!(read_claim_closure(&json).is_err());
        let mut stored = genuine.record().clone();
        stored.records.reverse();
        assert!(claim_closure_json(&stored).is_err());
        let json = claim_closure_json(genuine.record()).unwrap();
        let binary = mizar_artifact::store::canonical_binary_bytes(&json).unwrap();
        assert!(
            mizar_artifact::store::parse_artifact_bytes(&binary[..binary.len() - 1], "claim.json")
                .is_err()
        );
    }
}
