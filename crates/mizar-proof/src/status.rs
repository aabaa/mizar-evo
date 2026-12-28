//! Artifact- and diagnostics-facing proof status projection.
//!
//! This module projects proof outcomes. Its bounded source-registration facades
//! own fresh normal kernel checks for classification or a local registration database.
//! It does not run ATP backends, query caches, or write artifact manifests.

use std::{error::Error, fmt};

use mizar_artifact::store::SchemaVersion;
use mizar_checker::source_sequent::{DefinitionExpr, DefinitionSequence};
use mizar_kernel::checker::{KernelCheckResult, KernelCheckStatus, UsedAxiom};
use mizar_session::{Hash, lower_hex as source_discharge_hex};
use mizar_vc::vc_ir::VcId;

use crate::{
    policy::{
        AcceptedGoalPolarity, ExternalEvidencePublicationStatus, KernelEvidenceOrigin,
        KernelPolicyInput, OpenObligationMode, PolicyFingerprint, VerifierPolicy,
    },
    selection::{
        ArtifactProofSelection, CandidateSourceId, DiagnosticRef, ProofWinnerClass,
        ProofWitnessPublication,
    },
};

/// Checks this source's entire finite-record slice under the current policy.
/// All declarations, mappings, guards, contexts and goals are replayed from source;
/// no candidate flag or old normalization receipt supplies evidence. The result is
/// local to this call and grants no artifact, cache, imported-fact or image status.
pub fn check_source_structure_views(
    source: &mizar_syntax::SurfaceAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    policy: &VerifierPolicy,
) -> Result<Vec<mizar_core::core_ir::ObligationSeedId>, String> {
    let checked =
        mizar_checker::source_structure_semantics::SourceStructureSemanticsChecker::check_source(
            source, symbols,
        )?;
    let original = mizar_core::elaborator::SourceStructureCoreNormalizer::lower_views(&checked)?;
    if &original != core {
        return Err("structures.proof.source_dependency_mismatch".into());
    }
    let result = mizar_kernel::checker::check_finite_structure(core)
        .ok_or("structures.proof.finite_derivation_refused")?;
    crate::policy::ProofPolicyEvaluator::new(policy.clone())
        .consume_guarded_tg(result.checker_schema_version(), result.foundation())?;
    Ok(result.goals().to_vec())
}

/// Compare one source equality under §§5.8.4–5. A remaining obligation names
/// the original term and missing evidence. An empty remainder is local to this
/// comparison and confers no theorem, citation or reusable proof status.
pub fn compare_exact_structure_equality<'a>(
    sequence: &'a DefinitionSequence<'_>,
    theorem: &mizar_resolve::resolved_ast::SymbolId,
    policy: &VerifierPolicy,
) -> Result<Option<(&'a DefinitionExpr, &'static str)>, String> {
    use DefinitionExpr as E;
    use mizar_checker::source_sequent::DefinitionRole;
    use std::collections::BTreeMap;

    type Instance = Option<(usize, Vec<E>)>;
    type Open<'a> = (&'a E, &'static str);

    // The sealed sequence supplies static types. Replay the tuple guard even
    // for values that a later projection will discard. None is builtin set.
    fn guard<'a>(
        sequence: &DefinitionSequence<'_>,
        scope: &BTreeMap<usize, Instance>,
        term: &'a E,
    ) -> Result<Instance, Open<'a>> {
        let check = |e| guard(sequence, scope, e);
        let (slot, indices) = match term {
            E::Var(v) => return scope.get(v).cloned().ok_or((term, "binding")),
            E::Constructor(i, args, _) | E::Select(i, args, ..) => (*i, args),
            _ => return Err((term, "unsupported term")),
        };
        let items = sequence.items();
        let owner = items.get(slot).ok_or((term, "declaration"))?;
        let layout = sequence.structure(&owner.symbol).ok_or((term, "layout"))?;
        let declaration = layout.structures().last().ok_or((term, "layout"))?;
        if indices.len() != declaration.normalized_formals().len() {
            return Err((term, "actuals"));
        }
        for index in indices {
            if check(index)?.is_some() {
                return Err((index, "index guard"));
            }
        }
        let instance = Some((slot, indices.clone()));
        let field_type = |field, receiver| {
            layout
                .local_field_instance(items, indices, field, receiver)
                .map_err(|_| (term, "field type"))
        };
        if let E::Select(_, _, field, base) = term {
            if check(base)? != instance {
                return Err((base, "receiver guard"));
            }
            return field_type(*field, base);
        }
        let E::Constructor(_, _, fields) = term else {
            return Err((term, "constructor"));
        };
        if fields.len() != declaration.members().len() {
            return Err((term, "tuple"));
        }
        for (field, value) in fields.iter().enumerate() {
            if check(value)? != field_type(field, term)? {
                return Err((value, "field guard"));
            }
        }
        Ok(instance)
    }

    // Only after guard replay. A constructor projection transports the
    // supplied value itself, never the image status of its enclosing record.
    fn project(mut term: &E) -> Result<&E, Open<'_>> {
        while let E::Select(i, args, field, base) = term {
            let E::Constructor(owner, indices, fields) = base.as_ref() else {
                return Err((base, "projection equation"));
            };
            if i != owner || args != indices {
                return Err((term, "projection instance"));
            }
            term = fields.get(*field).ok_or((term, "projection field"))?;
        }
        Ok(term)
    }

    fn compare<'a>(
        sequence: &DefinitionSequence<'_>,
        mut goal: &'a E,
        verified: Option<(E, E)>,
    ) -> Result<(), Open<'a>> {
        let mut scope = BTreeMap::new();
        while let E::All(v, body) = goal {
            goal = body;
            let mut instance = None;
            if let E::Implies(guard_term, tail) = goal
                && let E::App(slot, args) = guard_term.as_ref()
                && let [indices @ .., E::Var(subject)] = args.as_slice()
                && subject == v
            {
                for index in indices {
                    if guard(sequence, &scope, index)?.is_some() {
                        return Err((index, "index guard"));
                    }
                }
                instance = Some((*slot, indices.to_vec()));
                goal = tail;
            }
            scope.insert(*v, instance);
        }
        let E::Eq(left, right) = goal else {
            return Err((goal, "unsupported goal"));
        };
        let lhs = guard(sequence, &scope, left)?;
        let rhs = guard(sequence, &scope, right)?;
        if lhs.is_none() || lhs != rhs {
            return Err((goal, "same structure instance"));
        }
        let mut pending = vec![(left.as_ref(), right.as_ref())];
        while let Some((mut x, mut y)) = pending.pop() {
            // Bind the checked equality to this pair only. Transport the
            // constructor, then check its nested fields as usual.
            if let Some((receiver, constructor)) = &verified
                && ((x == receiver && y == constructor) || (y == receiver && x == constructor))
            {
                if guard(sequence, &scope, x)? != guard(sequence, &scope, y)? {
                    return Err((x, "transport instance"));
                }
                let image = if x == constructor { x } else { y };
                (x, y) = (image, image);
            }
            let canonical = project(x)?;
            let E::Constructor(i, args, xs) = canonical else {
                return Err((x, "constructor image"));
            };
            let E::Constructor(j, actuals, ys) = project(y)? else {
                return Err((y, "constructor image"));
            };
            if i != j || args != actuals {
                return Err((y, "same structure instance"));
            }
            let layout = sequence
                .structure(&sequence.items()[*i].symbol)
                .ok_or((x, "layout"))?;
            for (field, (a, b)) in xs.iter().zip(ys).enumerate() {
                if layout
                    .local_field_instance(sequence.items(), args, field, canonical)
                    .map_err(|_| (a, "field type"))?
                    .is_some()
                {
                    pending.push((a, b));
                } else if project(a)? != project(b)? {
                    return Err((b, "field equality"));
                }
            }
        }
        Ok(())
    }

    let (item, prefix) = sequence.items().split_last().ok_or("missing theorem")?;
    if item.kind != DefinitionRole::Theorem
        || &item.symbol != theorem
        || theorem.module() != sequence.source().module()
    {
        return Err("comparison theorem owner".into());
    }
    let [(E::True, goal)] = item.cases.as_slice() else {
        return Err("comparison theorem shape".into());
    };
    let evaluator = crate::policy::ProofPolicyEvaluator::new(policy.clone());
    let (structures, law) = match prefix.split_last() {
        Some((law, rows)) if law.kind == DefinitionRole::Theorem => (rows, Some(law)),
        _ => (prefix, None),
    };
    if structures
        .iter()
        .any(|row| row.kind != DefinitionRole::Structure || row.symbol.module() != theorem.module())
    {
        return Ok(Some((goal, "unsupported declaration")));
    }
    if let Some(law) = law {
        let [(E::True, original)] = law.cases.as_slice() else {
            return Ok(Some((goal, "equality shape")));
        };
        if law.symbol.module() != theorem.module()
            || !law.citations.is_empty()
            || !item.citations.is_empty()
            || sequence.proof(structures.len()).is_some()
            || sequence.proof(prefix.len()).is_some()
        {
            return Ok(Some((original, "equality source")));
        }
        // Kernel checks the earlier equation against its own prefix, without
        // the target. Its public result additionally requires the target.
        let Ok((schema, basis)) = mizar_kernel::checker::check_definitions(sequence) else {
            return Ok(Some((original, "unverified equality")));
        };
        if evaluator.consume_guarded_tg(schema, &basis).is_err() {
            return Ok(Some((original, "equality policy")));
        }
        let (mut equation, mut target) = (original, goal);
        let mut binders = BTreeMap::new();
        while let (E::All(from, p), E::All(to, q)) = (equation, target) {
            binders.insert(*from, *to);
            (equation, target) = (p, q);
        }
        let (E::Eq(a, b), E::Eq(..)) = (equation, target) else {
            return Ok(Some((original, "unconditional equality")));
        };
        let (mut receiver, mut constructor) = match (a.as_ref(), b.as_ref()) {
            (r @ E::Select(..), c @ E::Constructor(..))
            | (c @ E::Constructor(..), r @ E::Select(..)) => (r.clone(), c.clone()),
            _ => return Ok(Some((equation, "constructor equality"))),
        };
        // Rename only free occurrences of the corresponding outer binders.
        let mut terms = vec![&mut receiver, &mut constructor];
        while let Some(term) = terms.pop() {
            match term {
                E::Var(v) if binders.contains_key(v) => *v = binders[v],
                E::Constructor(_, args, fields) => terms.extend(args.iter_mut().chain(fields)),
                E::Select(_, args, _, base) => {
                    terms.extend(args);
                    terms.push(base);
                }
                _ => return Ok(Some((equation, "equality operand"))),
            }
        }
        return Ok(compare(sequence, goal, Some((receiver, constructor))).err());
    }
    for row in structures {
        // This lowering refuses non-fields, including unproved properties.
        let Ok(core) = mizar_core::elaborator::SourceStructureCoreNormalizer::lower_declaration(
            sequence,
            &row.symbol,
        ) else {
            return Ok(Some((goal, "declaration laws")));
        };
        let Some(checked) = mizar_kernel::checker::check_finite_structure(&core) else {
            return Ok(Some((goal, "finite record laws")));
        };
        if evaluator
            .consume_guarded_tg(checked.checker_schema_version(), checked.foundation())
            .is_err()
        {
            return Ok(Some((goal, "declaration policy")));
        }
    }
    Ok(compare(sequence, goal, None).err())
}

/// Rebuilds and checks every local definition and theorem in source order.
/// Returned identities denote local success only. No registry or artifact is written.
pub fn check_source_definitions(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    policy: &VerifierPolicy,
) -> Result<Vec<mizar_resolve::resolved_ast::SymbolId>, String> {
    let sequence = mizar_checker::source_sequent::check_source_definitions(source, symbols)?;
    admit_definitions(&sequence, [symbols], policy)?;
    Ok(sequence
        .items()
        .iter()
        .map(|row| row.symbol.clone())
        .collect())
}

/// Check same-value views from a locked graph. Return only the visible
/// registration identities, never a client proof or reusable evidence.
pub fn check_imported_registration_views(
    resolver: &mizar_resolve::imports::ModuleResolver,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
) -> Result<Vec<mizar_resolve::resolved_ast::SymbolId>, String> {
    check_staged_definitions(resolver, snapshot, policy, &[])
}

/// Replay mathematical obligations only. The caller must separately validate
/// every listed Algorithm and must not use this result as executable evidence.
pub fn check_staged_definitions(
    resolver: &mizar_resolve::imports::ModuleResolver,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
    algorithms: &[mizar_resolve::resolved_ast::SymbolId],
) -> Result<Vec<mizar_resolve::resolved_ast::SymbolId>, String> {
    check_locked_definitions(resolver, snapshot, policy, || {
        mizar_checker::source_sequent::check_staged_definitions(resolver, algorithms)
    })
}

/// Prove one assertion under the checked local transitions, if any.
/// No enclosing path, execution or contract is certified.
pub fn check_assertion_instance(
    resolver: &mizar_resolve::imports::ModuleResolver,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
    site: mizar_resolve::resolved_ast::ResolvedNodeId,
) -> Result<(), String> {
    check_locked_definitions(resolver, snapshot, policy, || {
        mizar_checker::source_sequent::check_assertion_instance(resolver, site)
    })
    .map(|_| ())
}

fn check_locked_definitions<'a>(
    resolver: &'a mizar_resolve::imports::ModuleResolver,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
    collect: impl FnOnce() -> Result<mizar_checker::source_sequent::DefinitionSequence<'a>, String>,
) -> Result<Vec<mizar_resolve::resolved_ast::SymbolId>, String> {
    let current = || {
        resolver
            .current_interface(snapshot)
            .ok_or("proof.registration.stale")
    };
    current()?;
    let sequence = collect()?;
    let mut origins = std::collections::BTreeMap::new();
    for item in sequence.items() {
        let module = item.symbol.module();
        let (_, symbols) = resolver
            .source(module)
            .ok_or("proof.definition.registration")?;
        origins.insert(module, symbols);
    }
    current()?;
    let visible = admit_definitions(&sequence, origins.into_values(), policy)?;
    current()?;
    Ok(visible)
}

fn admit_definitions<'a>(
    sequence: &mizar_checker::source_sequent::DefinitionSequence<'_>,
    origins: impl IntoIterator<Item = &'a mizar_resolve::env::SymbolEnv>,
    policy: &VerifierPolicy,
) -> Result<Vec<mizar_resolve::resolved_ast::SymbolId>, String> {
    let (schema, basis) = mizar_kernel::checker::check_definitions(sequence)?;
    crate::policy::ProofPolicyEvaluator::new(policy.clone())
        .consume_guarded_tg(schema, &basis)
        .map_err(|_| "proof.definition.policy")?;
    // Only registrations in this authenticated sequence can participate in static typing.
    use mizar_checker::registration_resolution::{ActivationInput, RegistrationDatabase};
    let mut databases = Vec::new();
    let mut visible = Vec::new();
    for symbols in origins {
        let mut activations = Vec::new();
        for entry in symbols.registrations().iter() {
            let row = sequence
                .items()
                .iter()
                .find(|row| Some(&row.symbol) == entry.symbol())
                .ok_or("proof.definition.registration")?;
            if sequence.imports_registration(sequence.source().module(), &row.symbol)
                && entry.visibility() == mizar_resolve::env::Visibility::Public
            {
                visible.push(row.symbol.clone());
            }
            activations.push(ActivationInput::accepted(
                entry.id(),
                entry.kind(),
                "set",
                format!("{row:?}"),
                format!("{:?}", row.symbol),
                format!(
                    "{:?}:{schema}:{basis:?}:{:?}",
                    entry.origin().source_id(),
                    policy.policy_fingerprint()
                ),
            ));
        }
        let database = RegistrationDatabase::from_symbol_env(symbols, activations);
        if !database.pending().is_empty() || !database.rejected().is_empty() {
            return Err("proof.definition.registration".into());
        }
        databases.push(database);
    }
    sequence.check_module_views(databases)?;
    Ok(visible)
}

const USED_AXIOMS_HASH_DOMAIN: &str = "mizar-proof-trusted-used-axioms-v1";
const PROOF_REUSE_VALIDATION_HASH_DOMAIN: &str = "mizar-proof-reuse-validation-v1";

/// Tries an unpublished state witness file from one genuine bounded draft.
#[expect(clippy::type_complexity, reason = "retain the acquisition tuple")]
pub fn try_source_algorithm_state_transitivity_witness_file_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    policy: &VerifierPolicy,
    witness_path: &str,
) -> Result<
    Option<(
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
            crate::witness_store::ProofWitnessDraft,
        ),
        mizar_artifact::store::CanonicalJson,
        mizar_artifact::proof_witness::ProofWitnessRef,
    )>,
    String,
> {
    use mizar_artifact::{
        proof_witness::{
            EvidenceKind, ProofStatus, ProofWitnessRef, builtin_proof_witness_ref_json,
        },
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalJson, artifact_hash_domain},
    };

    let Some(original) = try_source_algorithm_state_transitivity_witness_draft(
        source,
        check,
        symbols,
        snapshot,
        policy,
        witness_path,
    )?
    else {
        return Ok(None);
    };
    let file_family = crate::witness_store::SOURCE_ALGORITHM_STATE_WITNESS_FILE_SCHEMA_FAMILY;
    let draft = &original.2;
    let metadata = draft.kernel_acceptance();
    let mut acceptance = std::collections::BTreeMap::new();
    for (key, hash) in [
        (
            "kernel_profile_fingerprint",
            &metadata.kernel_profile_fingerprint,
        ),
        (
            "verifier_policy_fingerprint",
            &metadata.verifier_policy_fingerprint,
        ),
        ("target_binding_hash", &metadata.target_binding_hash),
        ("formula_evidence_hash", &metadata.formula_evidence_hash),
        (
            "substitution_evidence_hash",
            &metadata.substitution_evidence_hash,
        ),
        ("provenance_hash", &metadata.provenance_hash),
        ("accepted_result_hash", &metadata.accepted_result_hash),
    ] {
        acceptance.insert(
            key.to_owned(),
            CanonicalJson::string(hash.to_artifact_hash_string()),
        );
    }
    for (key, version) in [
        ("checker_schema_version", metadata.checker_schema_version),
        ("evidence_schema_version", metadata.evidence_schema_version),
    ] {
        acceptance.insert(key.to_owned(), CanonicalJson::string(version.to_string()));
    }
    acceptance.insert(
        "formula_context_hash".to_owned(),
        metadata
            .formula_context_hash
            .as_ref()
            .map_or(CanonicalJson::Null, |hash| {
                CanonicalJson::string(hash.to_artifact_hash_string())
            }),
    );
    let file = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        ("schema_family", CanonicalJson::string(file_family)),
        (
            "obligation_id",
            CanonicalJson::string(draft.obligation_id()),
        ),
        (
            "obligation_fingerprint",
            CanonicalJson::string(draft.obligation_fingerprint().to_artifact_hash_string()),
        ),
        (
            "payload_schema_family",
            CanonicalJson::string(draft.payload_schema().family()),
        ),
        (
            "payload_schema_version",
            CanonicalJson::string(draft.payload_schema().version().to_string()),
        ),
        (
            "payload_bytes_hex",
            CanonicalJson::string(source_discharge_hex(draft.payload_bytes())),
        ),
        ("kernel_acceptance", CanonicalJson::Object(acceptance)),
    ])
    .map_err(|error| error.to_string())?;
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(3, 0),
        obligation_id: draft.obligation_id().to_owned(),
        obligation_fingerprint: draft.obligation_fingerprint().clone(),
        proof_status: ProofStatus::DischargedBuiltin,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: draft.witness_path().to_owned(),
        witness_artifact_hash: ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            file_family,
            SchemaVersion::new(1, 0),
            artifact_hash_domain(file_family, SchemaVersion::new(1, 0)).hash(&file, &[]),
        ),
        kernel_acceptance: metadata.clone(),
    };
    builtin_proof_witness_ref_json(&reference).map_err(|error| error.to_string())?;
    Ok(Some((original, file, reference)))
}

/// Tries bounded same-check state witness drafting without publication.
pub fn try_source_algorithm_state_transitivity_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    policy: &VerifierPolicy,
    witness_path: &str,
) -> Result<
    Option<(
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    )>,
    String,
> {
    use crate::{
        policy::{CandidatePolicyClass, PolicyCandidate, ProofPolicyEvaluator},
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        checker::KernelEvidenceCheckKind,
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_algorithm_state_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    let invalid = || "algorithm.proof.invalid_source_state_witness_draft".to_owned();
    if fresh.algorithm() != check.algorithm() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-state-v1");
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot.id,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-state-v1"),
    )?;
    let [vc] = vcs.vcs() else {
        return Err(invalid());
    };
    let (identity, slice) =
        source_algorithm_state_obligation_identity(source, check, symbols, snapshot.id, vc.id)?;
    let handoff = build_source_algorithm_state_kernel_handoff(&core, &vcs, vc.id, &generation)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("algorithm.proof.invalid_source_evidence".to_owned()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let Some(names) = mizar_atp::backend::select_local_variable_transitivity_names(
        &parsed,
        policy.instance_search_limits().map(|limits| limits[2]),
    ) else {
        return Ok(None);
    };
    let wire = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&wire, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("algorithm.proof.kernel_policy_rejected".to_owned());
    }
    let (result, _) =
        check_source_kernel_handoff(&handoff, &parsed, "algorithm.proof.invalid_source_evidence")?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input.clone()));
    if decision.class != CandidatePolicyClass::DischargedBuiltin
        || result.status() != KernelCheckStatus::Accepted
        || result.policy_taint()
        || result.evidence_check_kind() != Some(KernelEvidenceCheckKind::ProofObligation)
        || input.accepted_goal_polarity() != Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        return Err(invalid());
    }
    let accepted = input.accepted_evidence_hash().ok_or_else(invalid)?;
    let components = handoff
        .local_evidence_component_hashes()
        .map_err(|_| invalid())?;
    let [
        kernel_profile_fingerprint,
        formula_evidence_hash,
        substitution_evidence_hash,
        provenance_hash,
    ] = [
        ("profile", components[0]),
        ("formula", components[1]),
        ("substitutions", components[2]),
        ("provenance", components[3]),
    ]
    .map(|(kind, digest)| ArtifactHashRef {
        class: ArtifactHashClass::Interface,
        schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
        schema_version: SchemaVersion::new(1, 0),
        digest,
    });
    let metadata = KernelAcceptanceMetadata {
        kernel_profile_fingerprint,
        verifier_policy_fingerprint: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: "mizar-proof/verifier-policy".into(),
            schema_version: SchemaVersion::new(policy.schema_version(), 0),
            digest: policy.policy_fingerprint().hash(),
        },
        checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
        evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
        target_binding_hash: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: handoff.canonical_hash(),
        },
        formula_evidence_hash,
        substitution_evidence_hash,
        provenance_hash,
        formula_context_hash: None,
        accepted_result_hash: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: "mizar-proof/kernel-accepted-evidence".into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: accepted,
        },
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let candidate_id = CandidateSourceId::new(format!(
        "source-algorithm-state-transitivity-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id, &input)
        .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc.id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-algorithm-state-transitivity-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-algorithm-state-transitivity-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(&input, metadata)
        .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-algorithm-state-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok(Some((projection, slice, draft)))
}

/// Creates an unpublished witness draft from one genuine algorithm state check.
pub fn source_algorithm_state_transitivity_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    middle: mizar_kernel::clause::VariableId,
    policy: &VerifierPolicy,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use crate::{
        policy::{CandidatePolicyClass, PolicyCandidate, ProofPolicyEvaluator},
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        checker::KernelEvidenceCheckKind,
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_algorithm_state_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    let invalid = || "algorithm.proof.invalid_source_state_witness_draft".to_owned();
    if fresh.algorithm() != check.algorithm() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-state-v1");
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot.id,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-state-v1"),
    )?;
    let [vc] = vcs.vcs() else {
        return Err(invalid());
    };
    let (identity, slice) =
        source_algorithm_state_obligation_identity(source, check, symbols, snapshot.id, vc.id)?;
    let handoff = build_source_algorithm_state_kernel_handoff(&core, &vcs, vc.id, &generation)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("algorithm.proof.invalid_source_evidence".to_owned()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let names = mizar_atp::backend::encode_local_variable_transitivity_names(&parsed, middle)?;
    let wire = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&wire, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("algorithm.proof.kernel_policy_rejected".to_owned());
    }
    let (result, _) =
        check_source_kernel_handoff(&handoff, &parsed, "algorithm.proof.invalid_source_evidence")?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input.clone()));
    if decision.class != CandidatePolicyClass::DischargedBuiltin
        || result.status() != KernelCheckStatus::Accepted
        || result.policy_taint()
        || result.evidence_check_kind() != Some(KernelEvidenceCheckKind::ProofObligation)
        || input.accepted_goal_polarity() != Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        return Err(invalid());
    }
    let accepted = input.accepted_evidence_hash().ok_or_else(invalid)?;
    let components = handoff
        .local_evidence_component_hashes()
        .map_err(|_| invalid())?;
    let [
        kernel_profile_fingerprint,
        formula_evidence_hash,
        substitution_evidence_hash,
        provenance_hash,
    ] = [
        ("profile", components[0]),
        ("formula", components[1]),
        ("substitutions", components[2]),
        ("provenance", components[3]),
    ]
    .map(|(kind, digest)| ArtifactHashRef {
        class: ArtifactHashClass::Interface,
        schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
        schema_version: SchemaVersion::new(1, 0),
        digest,
    });
    let metadata = KernelAcceptanceMetadata {
        kernel_profile_fingerprint,
        verifier_policy_fingerprint: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: "mizar-proof/verifier-policy".into(),
            schema_version: SchemaVersion::new(policy.schema_version(), 0),
            digest: policy.policy_fingerprint().hash(),
        },
        checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
        evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
        target_binding_hash: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: handoff.canonical_hash(),
        },
        formula_evidence_hash,
        substitution_evidence_hash,
        provenance_hash,
        formula_context_hash: None,
        accepted_result_hash: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: "mizar-proof/kernel-accepted-evidence".into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: accepted,
        },
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let candidate_id = CandidateSourceId::new(format!(
        "source-algorithm-state-transitivity-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(candidate_id, &input)
        .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc.id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-algorithm-state-transitivity-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-algorithm-state-transitivity-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(&input, metadata)
        .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-algorithm-state-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Optionally projects bounded state checking with the full original dependency slice.
pub fn try_project_source_algorithm_state_transitivity_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    Option<(
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    )>,
    String,
> {
    use crate::{
        policy::CandidatePolicyClass,
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
    };

    let (identity, slice) =
        source_algorithm_state_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    let Some((result, decision)) = try_check_source_algorithm_state_transitivity(
        source,
        check.typed(),
        symbols,
        snapshot,
        vc_id,
        policy,
    )?
    else {
        return Ok(None);
    };
    let invalid = || "algorithm.proof.invalid_source_state_status".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let candidate_id = CandidateSourceId::new(format!(
        "source-algorithm-state-transitivity-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            candidate_id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(candidate_id, decision)
    };
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc_id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok(Some((projection, slice)))
}

/// Projects one genuine algorithm state check with its full original dependency slice.
pub fn project_source_algorithm_state_transitivity_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    middle: mizar_kernel::clause::VariableId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::{
        policy::CandidatePolicyClass,
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
    };

    let (identity, slice) =
        source_algorithm_state_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    let (result, decision) = check_source_algorithm_state_transitivity(
        source,
        check.typed(),
        symbols,
        snapshot,
        vc_id,
        middle,
        policy,
    )?;
    let invalid = || "algorithm.proof.invalid_source_state_status".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let candidate_id = CandidateSourceId::new(format!(
        "source-algorithm-state-transitivity-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            candidate_id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(candidate_id, decision)
    };
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc_id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects one genuine algorithm return check with its full original dependency slice.
pub fn project_source_algorithm_return_reflexivity_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::{
        policy::CandidatePolicyClass,
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
    };

    let (identity, slice) =
        source_algorithm_return_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    let (result, decision) = check_source_algorithm_return_reflexivity(
        source,
        check.typed(),
        symbols,
        snapshot,
        vc_id,
        policy,
    )?;
    let invalid = || "algorithm.proof.invalid_source_status".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let candidate_id = CandidateSourceId::new(format!(
        "source-algorithm-return-reflexivity-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            candidate_id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(candidate_id, decision)
    };
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc_id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Binds genuine original algorithm state content to its full raw dependency slice.
/// Source and snapshot freshness remain caller-owned; this grants no acceptance or reuse.
pub fn source_algorithm_state_obligation_identity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_artifact::store::{
        CanonicalHashDomain, CanonicalJson, HashClass, canonical_json_bytes,
    };
    use mizar_resolve::env::{SymbolKind, Visibility};
    use mizar_vc::{
        dependency_slice::{DependencySliceInput, try_compute_dependency_slices},
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    let invalid = || "algorithm.proof.invalid_source_state_identity".to_owned();
    if fresh.algorithm() != check.algorithm() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-state-v1");
    let vcs = mizar_vc::generator::generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-state-v1"),
    )?;
    let roots = core
        .algorithms()
        .iter()
        .flat_map(|(_, algorithm)| {
            algorithm
                .params
                .iter()
                .filter_map(|parameter| parameter.ty_guard)
        })
        .collect::<Vec<_>>();
    let formulas =
        mizar_core::elaborator::source_algorithm_formula_payloads(&fresh, &core, &roots)?;
    let (vc, goal, context) =
        vcs.source_algorithm_state_canonical_components(vc_id, &core, &generation, &formulas)?;
    let slices = try_compute_dependency_slices(DependencySliceInput {
        vc_set: &vcs,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let slice = slices.slice_for(vc_id).cloned().ok_or_else(invalid)?;
    let syntax =
        mizar_resolve::symbols::source_algorithm_state_syntax_payloads_from_arena(source, symbols)?;
    if syntax.len() != 1 {
        return Err(invalid());
    }
    let syntax = syntax.get(&fresh.algorithm().1).ok_or_else(invalid)?;
    let semantic = mizar_core::elaborator::source_algorithm_core_semantic_payload(&fresh, &core)?;
    let mut entries = symbols.symbols().iter().filter(|entry| {
        entry.symbol() == &fresh.algorithm().1 && entry.kind() == SymbolKind::Algorithm
    });
    let entry = entries.next().ok_or_else(invalid)?;
    if entries.next().is_some() || entry.visibility() != Visibility::Public {
        return Err(invalid());
    }
    let module = entry.symbol().module();
    let owner = CanonicalJson::object([
        (
            "package_id",
            CanonicalJson::string(module.package().as_str()),
        ),
        ("module_path", CanonicalJson::string(module.path().as_str())),
        (
            "namespace",
            CanonicalJson::string(entry.namespace().as_str()),
        ),
        ("spelling", CanonicalJson::string(entry.primary_spelling())),
        ("kind", CanonicalJson::string("algorithm")),
        ("visibility", CanonicalJson::string("public")),
    ])
    .map_err(|error| error.to_string())?;
    let candidate = mizar_vc::vc_ir::source_algorithm_state_candidate_anchor_hash(
        &canonical_json_bytes(&owner),
        syntax,
        &semantic,
        vc,
        goal,
        context,
    )?;
    let candidate = ObligationAnchor::new(format!(
        "source-algorithm-state-candidate-anchor-v1:{}",
        source_discharge_hex(candidate.as_bytes()),
    ))
    .map_err(|error| error.to_string())?;
    let obligation = CanonicalJson::object([
        (
            "obligation_anchor",
            CanonicalJson::string(candidate.as_str()),
        ),
        (
            "vc_fingerprint",
            CanonicalJson::string(source_discharge_hex(vc.hash().as_bytes())),
        ),
        (
            "canonical_goal_hash",
            CanonicalJson::string(source_discharge_hex(goal.as_bytes())),
        ),
        (
            "local_context_fingerprint",
            CanonicalJson::string(source_discharge_hex(context.hash().as_bytes())),
        ),
        (
            "vc_local_dependency_slice_fingerprint",
            CanonicalJson::string(source_discharge_hex(slice.fingerprint().hash().as_bytes())),
        ),
    ])
    .map_err(|error| error.to_string())?;
    let fingerprint = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-state-original-obligation",
        SchemaVersion::new(1, 0),
    )
    .hash(&obligation, &[]);
    let identity = ProofObligationIdentity::new(
        candidate.as_str().to_owned(),
        candidate,
        fingerprint,
        vc.hash(),
        context.hash(),
        slice.fingerprint().hash(),
    )
    .map_err(|error| error.to_string())?;
    Ok((identity, slice))
}
/// Returns untrusted direct-return request hashes and the entire raw dependency slice.
/// Source/snapshot freshness remains caller-owned; these inputs grant no acceptance or reuse.
pub fn source_algorithm_direct_return_canonical_inputs(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        Hash,
        Hash,
        Hash,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};
    use mizar_vc::{
        dependency_slice::try_compute_source_algorithm_direct_return_dependency_slices,
        vc_ir::{GenerationSchemaVersion, VcKind, VcSchemaVersion, VcStatus},
    };

    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    let invalid = || "algorithm.proof.invalid_direct_return_request".to_owned();
    if fresh.algorithm() != check.algorithm() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-vc53-direct-return-v1");
    let schema = VcSchemaVersion::new("mizar-vc-vcset-vc53-direct-return-v1");
    let vcs = mizar_vc::generator::generate_source_algorithm_direct_return_requests(
        source,
        &fresh,
        symbols,
        &core,
        snapshot,
        &generation,
        &schema,
    )?;
    let selected = vcs
        .vcs()
        .iter()
        .find(|vc| vc.id == vc_id)
        .ok_or_else(invalid)?;
    if selected.status != VcStatus::Open {
        return Err(invalid());
    }
    let role = match selected.kind {
        VcKind::AlgorithmE1Typing => "e1-typing",
        VcKind::AlgorithmE1SingleValuedness => "e1-single-valuedness",
        VcKind::AlgorithmE1ResultInhabitation => "e1-inhabitation",
        VcKind::AlgorithmE4NormalReturn => "e4-normal-return",
        _ => return Err(invalid()),
    };
    let semantic = mizar_core::elaborator::source_algorithm_core_semantic_payload(&fresh, &core)?;
    let (_, algorithm) = core.algorithms().iter().next().ok_or_else(invalid)?;
    let [parameter] = algorithm.params.as_slice() else {
        return Err(invalid());
    };
    let guard = parameter.ty_guard.ok_or_else(invalid)?;
    let formulas =
        mizar_core::elaborator::source_algorithm_formula_payloads(&fresh, &core, &[guard])?;
    let guard = formulas.get(&guard).ok_or_else(invalid)?;
    let goal = CanonicalJson::object([
        (
            "generation_schema",
            CanonicalJson::string(generation.as_str()),
        ),
        ("vc_schema", CanonicalJson::string(schema.as_str())),
        ("role", CanonicalJson::string(role)),
        (
            "core_semantics",
            CanonicalJson::string(source_discharge_hex(&semantic)),
        ),
        ("terminating", CanonicalJson::string("true")),
    ])
    .map_err(|error| error.to_string())?;
    let goal = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-direct-return/goal",
        SchemaVersion::new(1, 0),
    )
    .hash(&goal, &[]);
    let policy_inputs = selected
        .local_context
        .policy_inputs()
        .iter()
        .map(|input| {
            CanonicalJson::object([
                ("sort_key", CanonicalJson::string(input.sort_key.as_str())),
                ("key", CanonicalJson::string(input.key.as_str())),
                ("value", CanonicalJson::string(input.value.as_str())),
            ])
            .map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let context = CanonicalJson::object([
        (
            "generation_schema",
            CanonicalJson::string(generation.as_str()),
        ),
        ("vc_schema", CanonicalJson::string(schema.as_str())),
        ("guard", CanonicalJson::string(source_discharge_hex(guard))),
        (
            "binders",
            CanonicalJson::string(if role == "e1-single-valuedness" {
                "r,s"
            } else {
                "r"
            }),
        ),
        ("policy_inputs", CanonicalJson::array(policy_inputs)),
    ])
    .map_err(|error| error.to_string())?;
    let context = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-direct-return/context",
        SchemaVersion::new(1, 0),
    )
    .hash(&context, &[]);
    let vc = CanonicalJson::object(
        [
            ("role", role.to_owned()),
            ("goal", source_discharge_hex(goal.as_bytes())),
            ("context", source_discharge_hex(context.as_bytes())),
        ]
        .map(|(key, value)| (key, CanonicalJson::string(value))),
    )
    .map_err(|error| error.to_string())?;
    let vc = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-direct-return/vc",
        SchemaVersion::new(1, 0),
    )
    .hash(&vc, &[]);
    let slices = try_compute_source_algorithm_direct_return_dependency_slices(
        source,
        &fresh,
        symbols,
        &core,
        &vcs,
        &generation,
    )?;
    let slice = slices.slice_for(vc_id).cloned().ok_or_else(invalid)?;
    Ok((vc, goal, context, slice))
}

/// Binds a genuine direct-return request to its source owner and whole raw slice.
/// This identity carries no proof, acceptance, publication or cache authority.
pub fn source_algorithm_direct_return_obligation_identity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};
    use mizar_resolve::env::{SymbolKind, Visibility};

    let (vc, goal, context, slice) =
        source_algorithm_direct_return_canonical_inputs(source, check, symbols, snapshot, vc_id)?;
    let invalid = || "algorithm.proof.invalid_direct_return_request".to_owned();
    let syntax =
        mizar_resolve::symbols::source_algorithm_syntax_payloads_from_arena(source, symbols)?;
    if syntax.len() != 1 {
        return Err(invalid());
    }
    let syntax = syntax.get(&check.algorithm().1).ok_or_else(invalid)?;
    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let semantic = mizar_core::elaborator::source_algorithm_core_semantic_payload(&fresh, &core)?;
    let mut entries = symbols.symbols().iter().filter(|entry| {
        entry.symbol() == &fresh.algorithm().1 && entry.kind() == SymbolKind::Algorithm
    });
    let entry = entries.next().ok_or_else(invalid)?;
    if entries.next().is_some() || entry.visibility() != Visibility::Public {
        return Err(invalid());
    }
    let module = entry.symbol().module();
    let owner = CanonicalJson::object(
        [
            ("package_id", module.package().as_str()),
            ("module_path", module.path().as_str()),
            ("namespace", entry.namespace().as_str()),
            ("spelling", entry.primary_spelling()),
            ("kind", "algorithm"),
            ("visibility", "public"),
        ]
        .map(|(key, value)| (key, CanonicalJson::string(value))),
    )
    .map_err(|error| error.to_string())?;
    let candidate = CanonicalJson::object(
        [("owner", owner)].into_iter().chain(
            [
                ("syntax", source_discharge_hex(syntax)),
                ("core_semantics", source_discharge_hex(&semantic)),
                ("vc", source_discharge_hex(vc.as_bytes())),
                ("goal", source_discharge_hex(goal.as_bytes())),
                ("context", source_discharge_hex(context.as_bytes())),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        ),
    )
    .map_err(|error| error.to_string())?;
    let candidate = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-direct-return/candidate",
        SchemaVersion::new(1, 0),
    )
    .hash(&candidate, &[]);
    let anchor = ObligationAnchor::new(format!(
        "source-algorithm-direct-return-candidate-anchor-v1:{}",
        source_discharge_hex(candidate.as_bytes()),
    ))
    .map_err(|error| error.to_string())?;
    let obligation = CanonicalJson::object(
        [
            ("obligation_anchor", anchor.as_str().to_owned()),
            ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
            ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
            (
                "local_context_fingerprint",
                source_discharge_hex(context.as_bytes()),
            ),
            (
                "vc_local_dependency_slice_fingerprint",
                source_discharge_hex(slice.fingerprint().hash().as_bytes()),
            ),
        ]
        .map(|(key, value)| (key, CanonicalJson::string(value))),
    )
    .map_err(|error| error.to_string())?;
    let fingerprint = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-direct-return/obligation",
        SchemaVersion::new(1, 0),
    )
    .hash(&obligation, &[]);
    let identity = ProofObligationIdentity::new(
        anchor.as_str().to_owned(),
        anchor,
        fingerprint,
        vc,
        context,
        slice.fingerprint().hash(),
    )
    .map_err(|error| error.to_string())?;
    Ok((identity, slice))
}

/// Associates the original E1 typing identity and whole raw slice after same-call checking.
/// Currentness remains caller-owned; this grants no policy, adoption or reuse authority.
pub fn check_source_algorithm_e1_typing(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    check_source_algorithm_e1_typing_with_schema(source, check, symbols, core, snapshot, vc_id)
        .map(|(identity, slice, _)| (identity, slice))
}

/// Associates the original E1 typing identity and whole raw slice with its same-call Kernel schema.
/// Currentness remains caller-owned; this grants no policy, adoption or reuse authority.
pub fn check_source_algorithm_e1_typing_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        u16,
    ),
    String,
> {
    let (descriptor, checker_schema) =
        mizar_vc::generator::check_source_algorithm_e1_typing_request_with_schema(
            source,
            check,
            symbols,
            core,
            snapshot,
            &mizar_vc::vc_ir::GenerationSchemaVersion::new(
                "mizar-vc-generation-vc53-direct-return-v1",
            ),
            &mizar_vc::vc_ir::VcSchemaVersion::new("mizar-vc-vcset-vc53-direct-return-v1"),
            vc_id,
        )?;
    let (identity, slice) = source_algorithm_direct_return_obligation_identity(
        source, check, symbols, snapshot, vc_id,
    )?;
    if descriptor.5 != slice {
        return Err("algorithm.proof.invalid_direct_return_request".to_owned());
    }
    Ok((identity, slice, checker_schema))
}

/// Consumes the same-call E1 typing association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_algorithm_e1_typing(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        u16,
        PolicyFingerprint,
    ),
    String,
> {
    let (identity, slice, checker_schema) = check_source_algorithm_e1_typing_with_schema(
        source, check, symbols, core, snapshot, vc_id,
    )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != checker_schema
    {
        return Err("algorithm.proof.e1_typing_policy_rejected".to_owned());
    }
    Ok((identity, slice, checker_schema, policy.policy_fingerprint()))
}

/// Native positive evidence for only the original E1 typing obligation.
/// It grants no generic evidence, aggregate acceptance, status or reuse authority.
pub struct NativeE1Typing<'core> {
    identity: ProofObligationIdentity,
    slice: mizar_vc::dependency_slice::DependencySlice,
    snapshot: mizar_session::BuildSnapshotId,
    checker_schema: u16,
    core: &'core mizar_core::core_ir::CoreIr,
}

impl<'core> NativeE1Typing<'core> {
    /// Checks and retains the original typing request under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (identity, slice, checker_schema, _) = consume_source_algorithm_e1_typing(
            source, check, symbols, core, snapshot, vc_id, policy,
        )?;
        Ok(Self {
            identity,
            slice,
            snapshot,
            checker_schema,
            core,
        })
    }

    /// Adopts only the retained original typing request under current policy.
    /// Currentness remains caller-owned; earlier policy success grants no authority.
    #[expect(
        clippy::too_many_arguments,
        reason = "authenticates the complete original request"
    )]
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        let (identity, slice) = source_algorithm_direct_return_obligation_identity(
            source, check, symbols, snapshot, vc_id,
        )?;
        if identity != self.identity
            || slice != self.slice
            || snapshot != self.snapshot
            || !std::ptr::eq(core, self.core)
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.checker_schema
        {
            return Err("algorithm.proof.e1_typing_policy_rejected".to_owned());
        }
        Ok(true)
    }
}

/// Associates the original E1 single-valuedness identity and whole raw slice after same-call checking.
/// Currentness remains caller-owned; this grants no policy, adoption or reuse authority.
pub fn check_source_algorithm_e1_single_valuedness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    check_source_algorithm_e1_single_valuedness_with_schema(
        source, check, symbols, core, snapshot, vc_id,
    )
    .map(|(identity, slice, _)| (identity, slice))
}

/// Associates the original E1 single-valuedness identity and raw slice with its same-call Kernel schema.
/// Currentness remains caller-owned; this grants no policy, adoption or reuse authority.
pub fn check_source_algorithm_e1_single_valuedness_with_schema(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        u16,
    ),
    String,
> {
    let (descriptor, checker_schema) =
        mizar_vc::generator::check_source_algorithm_e1_single_valuedness_request_with_schema(
            source,
            check,
            symbols,
            core,
            snapshot,
            &mizar_vc::vc_ir::GenerationSchemaVersion::new(
                "mizar-vc-generation-vc53-direct-return-v1",
            ),
            &mizar_vc::vc_ir::VcSchemaVersion::new("mizar-vc-vcset-vc53-direct-return-v1"),
            vc_id,
        )?;
    let (identity, slice) = source_algorithm_direct_return_obligation_identity(
        source, check, symbols, snapshot, vc_id,
    )?;
    if descriptor.5 != slice {
        return Err("algorithm.proof.invalid_direct_return_request".to_owned());
    }
    Ok((identity, slice, checker_schema))
}

/// Consumes the same-call E1 single-valuedness association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_algorithm_e1_single_valuedness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        u16,
        PolicyFingerprint,
    ),
    String,
> {
    let (identity, slice, checker_schema) =
        check_source_algorithm_e1_single_valuedness_with_schema(
            source, check, symbols, core, snapshot, vc_id,
        )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != checker_schema
    {
        return Err("algorithm.proof.e1_single_valuedness_policy_rejected".to_owned());
    }
    Ok((identity, slice, checker_schema, policy.policy_fingerprint()))
}

/// Native positive evidence for only the original E1 single-valuedness obligation.
/// It grants no generic evidence, aggregate acceptance, status or reuse authority.
pub struct NativeE1SingleValuedness<'core> {
    identity: ProofObligationIdentity,
    slice: mizar_vc::dependency_slice::DependencySlice,
    snapshot: mizar_session::BuildSnapshotId,
    checker_schema: u16,
    core: &'core mizar_core::core_ir::CoreIr,
}

impl<'core> NativeE1SingleValuedness<'core> {
    /// Checks and retains the original single-valuedness request under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (identity, slice, checker_schema, _) = consume_source_algorithm_e1_single_valuedness(
            source, check, symbols, core, snapshot, vc_id, policy,
        )?;
        Ok(Self {
            identity,
            slice,
            snapshot,
            checker_schema,
            core,
        })
    }

    /// Adopts only the retained original single-valuedness request under current policy.
    /// Currentness remains caller-owned; earlier policy success grants no authority.
    #[expect(
        clippy::too_many_arguments,
        reason = "authenticates the complete original request"
    )]
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        let (identity, slice) = source_algorithm_direct_return_obligation_identity(
            source, check, symbols, snapshot, vc_id,
        )?;
        if identity != self.identity
            || slice != self.slice
            || snapshot != self.snapshot
            || !std::ptr::eq(core, self.core)
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.checker_schema
        {
            return Err("algorithm.proof.e1_single_valuedness_policy_rejected".to_owned());
        }
        Ok(true)
    }
}

/// Arena-local association of a complete authenticated child request and same-call result.
/// It grants no currentness, policy, adoption, identity or caller-return authority.
pub struct SourceUnaryChildCallAssociation<'core> {
    request: mizar_core::elaborator::SourceUnaryChildCallRequest,
    descriptor: (
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 2],
        mizar_core::core_ir::CoreTermId,
    ),
    result: mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
}

impl<'core> SourceUnaryChildCallAssociation<'core> {
    /// Authenticates the whole request and retains the producer's same-call products.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        let (descriptor, result) =
            mizar_vc::generator::check_source_unary_child_call_existential_result(
                source, typed, symbols, core, request,
            )?;
        Ok(Self {
            request: request.clone(),
            descriptor,
            result,
        })
    }

    /// Reauthenticates before comparing the whole retained request and descriptor.
    /// Equal contents in a different Core arena do not match this association.
    pub fn matches_source(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor = mizar_vc::generator::generate_source_unary_child_call_existential_request(
            source, typed, symbols, core, request,
        )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.result.core()))
    }

    /// Complete original caller/callee request, including Apply and result-slot joins.
    #[must_use]
    pub const fn request(&self) -> &mizar_core::elaborator::SourceUnaryChildCallRequest {
        &self.request
    }

    /// Complete original existential context, formula rows and witness.
    #[must_use]
    pub const fn descriptor(
        &self,
    ) -> &(
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 2],
        mizar_core::core_ir::CoreTermId,
    ) {
        &self.descriptor
    }

    /// Opaque Kernel result checked on the same immutable Core as the retained request.
    #[must_use]
    pub const fn result(&self) -> &mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core> {
        &self.result
    }
}

/// Arena-local association of a complete freshly checked caller uniqueness request.
/// It grants no currentness, policy, adoption or whole-E1 authority.
pub struct SourceUnaryCallerE1SingleValuednessAssociation<'core> {
    request: mizar_core::elaborator::SourceUnaryChildCallRequest,
    descriptor: (
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 6],
    ),
    core: &'core mizar_core::core_ir::CoreIr,
}

impl<'core> SourceUnaryCallerE1SingleValuednessAssociation<'core> {
    /// Retains the freshly authenticated clause-bearing caller uniqueness tuple.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        Self::from_source_with_ensures_and_schema(source, typed, symbols, core, request)
            .map(|(association, _)| association)
    }

    /// Retains the clause-bearing tuple and reports its actual same-call Kernel schema.
    pub fn from_source_with_ensures_and_schema(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<(Self, u16), String> {
        let (descriptor, schema) =
            mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema(
                source, typed, symbols, core, request,
            )?;
        Ok((
            Self {
                request: request.clone(),
                descriptor,
                core,
            },
            schema,
        ))
    }

    /// Reauthenticates caller ensures before whole equality and exact arena matching.
    pub fn matches_source_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor =
            mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request(
                source, typed, symbols, core, request,
            )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.core))
    }

    /// Authenticates and checks once, retaining the producer's entire unchanged tuple.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        Self::from_source_with_schema(source, typed, symbols, core, request)
            .map(|(association, _)| association)
    }

    /// Retains the checked tuple and reports its actual same-call Kernel schema.
    pub fn from_source_with_schema(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<(Self, u16), String> {
        let (descriptor, schema) =
            mizar_vc::generator::check_source_unary_child_call_caller_e1_single_valuedness_request_with_schema(
                source, typed, symbols, core, request,
            )?;
        Ok((
            Self {
                request: request.clone(),
                descriptor,
                core,
            },
            schema,
        ))
    }

    /// Reauthenticates before whole request/tuple equality and Core pointer identity.
    pub fn matches_source(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor = mizar_vc::generator::generate_source_unary_child_call_caller_e1_single_valuedness_request(
            source, typed, symbols, core, request,
        )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.core))
    }

    /// Associates canonical identity only after whole same-arena source matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_e1_single_valuedness_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-e1-single-valuedness-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-e1-single-valuedness/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    /// Associates canonical identity only after whole same-arena caller ensures matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source_with_ensures(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_ensures_e1_single_valuedness_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-ensures-e1-single-valuedness-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e1-single-valuedness/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    #[must_use]
    pub const fn request(&self) -> &mizar_core::elaborator::SourceUnaryChildCallRequest {
        &self.request
    }

    #[must_use]
    pub const fn descriptor(
        &self,
    ) -> &(
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 6],
    ) {
        &self.descriptor
    }
}

/// Consumes a freshly checked clause-bearing caller single-valuedness association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_ensures_e1_single_valuedness<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        SourceUnaryCallerE1SingleValuednessAssociation<'core>,
        PolicyFingerprint,
    ),
    String,
> {
    let (association, schema) =
        SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures_and_schema(
            source, typed, symbols, core, request,
        )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != schema
    {
        return Err("algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Freshly checks normal Kernel evidence for the clause-bearing caller uniqueness request.
/// The processed implication grants no whole-E1, currentness, status or reuse authority.
pub fn check_source_unary_caller_ensures_e1_single_valuedness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, _) =
        produce_source_unary_caller_ensures_e1_single_valuedness_checked_wire(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision))
}

fn caller_ensures_prerequisite_metadata(
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    evidence_schema_version: u16,
    result: &KernelCheckResult,
    decision: &crate::policy::PolicyDecision,
    policy: &VerifierPolicy,
) -> Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata> {
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };

    let input =
        KernelPolicyInput::from_kernel_result(result, KernelEvidenceOrigin::BuiltinDischarge);
    let accepted = input.accepted_evidence_hash();
    let polarity = input.accepted_goal_polarity();
    if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin
        && result.status() == KernelCheckStatus::Accepted
        && !result.policy_taint()
        && result.evidence_check_kind()
            == Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
        && polarity == Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        accepted
            .zip(handoff.local_evidence_component_hashes().ok())
            .map(|(accepted, components)| {
                let [
                    kernel_profile_fingerprint,
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                ] = [
                    ("profile", components[0]),
                    ("formula", components[1]),
                    ("substitutions", components[2]),
                    ("provenance", components[3]),
                ]
                .map(|(kind, digest)| ArtifactHashRef {
                    class: ArtifactHashClass::Interface,
                    schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
                    schema_version: SchemaVersion::new(1, 0),
                    digest,
                });
                KernelAcceptanceMetadata {
                    kernel_profile_fingerprint,
                    verifier_policy_fingerprint: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/verifier-policy".into(),
                        schema_version: SchemaVersion::new(policy.schema_version(), 0),
                        digest: policy.policy_fingerprint().hash(),
                    },
                    checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
                    evidence_schema_version: SchemaVersion::new(evidence_schema_version, 0),
                    target_binding_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: handoff.canonical_hash(),
                    },
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                    formula_context_hash: None,
                    accepted_result_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/kernel-accepted-evidence".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: accepted,
                    },
                }
            })
    } else {
        None
    }
}

/// Associates untrusted wire with freshly checked caller ensures E1 single-valuedness evidence.
/// Exact bytes grant no retained currentness or later authority.
pub fn consume_source_unary_caller_ensures_e1_single_valuedness_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    wire: &[u8],
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, checked_wire, _, _) =
        produce_source_unary_caller_ensures_e1_single_valuedness_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    if wire != checked_wire.as_slice() {
        return Err("algorithm.proof.caller_ensures_e1_single_valuedness_wire_mismatch".to_owned());
    }
    Ok((result, decision))
}

/// Returns the actual result, decision and entire wire parsed and Kernel-checked in this call.
/// Exact bytes grant no additional authority.
pub fn produce_source_unary_caller_ensures_e1_single_valuedness_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision, Vec<u8>), String> {
    let (result, decision, bytes, _) =
        produce_source_unary_caller_ensures_e1_single_valuedness_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes))
}

/// Produces opaque caller ensures E1 single-valuedness metadata and the exact same-call checked wire.
/// This grants no replay, currentness or publication authority.
pub fn produce_source_unary_caller_ensures_e1_single_valuedness_trusted_metadata_with_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) =
        produce_source_unary_caller_ensures_e1_single_valuedness_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => {
            return Err(
                "algorithm.proof.invalid_caller_ensures_e1_single_valuedness_trusted_metadata"
                    .to_owned(),
            );
        }
    };
    let trusted = crate::witness_store::TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    Ok((trusted, wire))
}

/// Returns fresh caller ensures evidence and optional same-call acceptance metadata.
/// Plain metadata and checked bytes grant no currentness or later authority.
pub fn produce_source_unary_caller_ensures_e1_single_valuedness_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    let (result, decision, bytes, metadata, _) =
        produce_source_unary_caller_ensures_e1_single_valuedness_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes, metadata))
}

/// Produces caller ensures evidence, exact checked wire and its owned handoff.
/// The retained local context grants no replay, currentness or later authority.
#[expect(
    clippy::type_complexity,
    reason = "Retain the same-call metadata tuple and owned handoff without a holder"
)]
pub fn produce_source_unary_caller_ensures_e1_single_valuedness_checked_handoff(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_core::{
        control_flow::ObligationHandoffId,
        core_ir::{
            CoreNodeRef, CoreSourceRef, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus,
        },
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_session::SessionIdAllocator;
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, KernelEvidenceFingerprint, KernelEvidenceHandoffInput,
            KernelEvidenceProfile, KernelFormulaPayload, KernelFormulaProjection,
            KernelGoalPolarity, KernelManifestEntry, build_kernel_evidence_handoff,
        },
        vc_ir::{
            AnchorCompleteness, AnchorIngredient, AnchorOwner, AnchorUnavailableReason,
            ContextEntryKind, GenerationSchemaVersion, HashMarker, ObligationAnchor,
            SeedAccounting, SeedOriginRef, SeedVcMapping, SeedVcRef, VcFormulaRef,
            VcGeneratedFormulaShape as Shape, VcIr, VcKind, VcModuleRef, VcProvenance,
            VcProvenancePhase, VcSchemaVersion, VcSet, VcSetParts, VcSourceRef, VcStatus,
        },
    };

    let (association, _) = consume_source_unary_caller_ensures_e1_single_valuedness(
        source, typed, symbols, core, request, policy,
    )?;
    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_single_valuedness_evidence".to_owned();
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let (context, rows) = association.descriptor();
    let Some(VcFormulaRef::Core(guard)) = context.entries()[0].formula else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    // Validate both operational reductions independently of ensures and each other.
    for (index, row) in rows[..2].iter().enumerate() {
        let ContextEntryKind::BinderDeclaration { var: binder, .. } =
            context.entries()[index + 1].kind
        else {
            return Err(invalid());
        };
        let Shape::AlgorithmReturns {
            algorithm,
            flow,
            statement,
            input,
            result,
        } = row.shape
        else {
            return Err(invalid());
        };
        let schema = mizar_kernel::checker::check_unary_caller_return_postcondition_schema(
            core,
            request,
            callee_flow,
            (
                algorithm,
                flow,
                statement,
                (input.var, input.definition),
                (result.var, result.definition),
            ),
            binder,
            [
                (result.var, result.definition),
                (input.var, input.definition),
            ],
            &[guard],
        )
        .ok_or_else(invalid)?;
        if schema != policy.checker_schema_version() {
            return Err("algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected".into());
        }
    }
    let Shape::AlgorithmReturns {
        algorithm, flow, ..
    } = rows[0].shape
    else {
        return Err(invalid());
    };

    let provenance = format!(
        "source-unary-caller-ensures-e1-single-valuedness-evidence-v1;original={identity:?};slice={:?}",
        slice.fingerprint(),
    );
    let provenance_row = VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: provenance.clone().into(),
        core: None,
    };
    let mut generated_formulas = rows[..5].to_vec();
    for row in &mut generated_formulas[..2] {
        let Shape::AlgorithmReturns { input, result, .. } = row.shape else {
            return Err(invalid());
        };
        row.shape = Shape::ProgramEquals {
            left: result,
            right: input,
        };
    }
    let goal = VcFormulaRef::Generated(generated_formulas[4].id);
    let vc = VcId::new(0);
    let handoff_id = ObligationHandoffId::new(0);
    // These private processing identifiers claim no registry membership or currentness.
    let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        source_discharge_hex(identity.obligation_fingerprint().as_bytes()),
    ))
    .map_err(|_| invalid())?;
    let processed = VcSet::try_new(VcSetParts {
        schema_version: VcSchemaVersion::new("vc-v1"),
        snapshot,
        source: mizar_session::InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .map_err(|_| invalid())?,
        module: VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            core.module_id().package().as_str().len(),
            core.module_id().package().as_str(),
            core.module_id().path().as_str().len(),
            core.module_id().path().as_str()
        )),
        generated_formulas,
        vcs: vec![VcIr {
            id: vc,
            kind: VcKind::AlgorithmE1SingleValuedness,
            source: VcSourceRef {
                // Bind this private derivation to canonical identity, independent of trivia.
                primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(algorithm),
                    kind: GeneratedOriginKind::TypePredicate,
                    key: identity.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-return-single-valuedness".into(),
                }),
                related: Vec::new(),
            },
            seed: SeedVcRef {
                handoff: handoff_id,
            },
            anchor: ObligationAnchor {
                owner: AnchorOwner::Algorithm(algorithm),
                kind: VcKind::AlgorithmE1SingleValuedness,
                local_path: LocalProofOrProgramPath::new(identity.obligation_anchor().as_str()),
                label: None,
                semantic_origin: NormalizedSemanticOrigin::new(
                    "checked-unary-caller-return-single-valuedness",
                ),
                source_range: None,
                provenance: vec![provenance_row.clone()],
                source_shape_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed source shape"),
                },
                canonical_goal_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed goal"),
                },
                canonical_context_hash: HashMarker::Available(identity.local_context_fingerprint()),
                generation_schema_version: GenerationSchemaVersion::new(
                    "unary-caller-ensures-e1-single-valuedness-evidence-v1",
                ),
                completeness: AnchorCompleteness::Incomplete {
                    missing: vec![
                        AnchorIngredient::SourceShapeHash,
                        AnchorIngredient::CanonicalGoalHash,
                    ],
                },
            },
            local_context: context.clone(),
            premises: Vec::new(),
            goal,
            proof_hint: None,
            status: VcStatus::Open,
            provenance: vec![provenance_row],
        }],
        seed_accounting: vec![SeedAccounting {
            handoff: handoff_id,
            origin: SeedOriginRef::FlowDerived { flow, algorithm },
            seed_status: ObligationSeedStatus::Active,
            mapping: SeedVcMapping::One { vc },
        }],
    })
    .map_err(|error| error.to_string())?;

    // Project input (0), distinct results (1, 2), equality and the retained object guard.
    let frame = |tag: u8, subtype: u8, payload: Vec<u8>| -> Result<Vec<u8>, String> {
        let mut bytes = vec![tag, subtype];
        bytes.extend(
            u32::try_from(payload.len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        );
        bytes.extend(payload);
        Ok(bytes)
    };
    let atom = |kind: u8, symbol: u32, variables: &[u32]| -> Result<(Vec<u8>, Vec<u8>), String> {
        let arity = u32::try_from(variables.len()).map_err(|_| invalid())?;
        let mut payload = vec![kind];
        payload.extend(symbol.to_be_bytes());
        payload.extend(arity.to_be_bytes());
        payload.extend(arity.to_be_bytes());
        let mut canonical = payload.clone();
        for variable in variables {
            payload.push(1);
            payload.extend(variable.to_be_bytes());
            canonical.extend(frame(1, 1, variable.to_be_bytes().to_vec())?);
        }
        let mut wire = vec![1];
        wire.extend(payload);
        Ok((wire, frame(11, 1, frame(2, kind, canonical)?)?))
    };
    let guard_payload = atom(4, 1, &[0])?;
    let (first_wire, first_canonical) = atom(3, 0, &[1, 0])?;
    let (second_wire, second_canonical) = atom(3, 0, &[2, 0])?;
    let (conclusion_wire, conclusion_canonical) = atom(3, 0, &[1, 2])?;
    let mut goal_wire = vec![4];
    goal_wire.extend(2u32.to_be_bytes());
    goal_wire.extend([2, 3]);
    goal_wire.extend(2u32.to_be_bytes());
    goal_wire.extend(first_wire);
    goal_wire.extend(second_wire);
    goal_wire.extend(conclusion_wire);
    let mut premise_canonical = 2u32.to_be_bytes().to_vec();
    premise_canonical.extend(first_canonical);
    premise_canonical.extend(second_canonical);
    let mut goal_canonical = 2u32.to_be_bytes().to_vec();
    goal_canonical.extend(frame(11, 2, frame(11, 3, premise_canonical)?)?);
    goal_canonical.extend(conclusion_canonical);
    let goal_payload = (goal_wire, frame(11, 4, goal_canonical)?);
    let formula_payloads = [
        (VcFormulaRef::Core(guard), guard_payload),
        (goal, goal_payload),
    ]
    .into_iter()
    .map(|(formula_ref, (formula_bytes, canonical))| {
        let mut digest = b"MIZAR_KERNEL_FORMULA\0".to_vec();
        digest.extend(canonical);
        KernelFormulaPayload {
            formula_ref,
            projection: KernelFormulaProjection {
                formula_fingerprint: KernelEvidenceFingerprint {
                    algorithm_id: 2,
                    digest,
                },
                formula_bytes,
                provenance_payload: provenance.as_bytes().to_vec(),
            },
        }
    })
    .collect::<Vec<_>>();
    let symbol_manifest = [
        KernelManifestEntry {
            entry_id: 0,
            payload: vec![3, 0, 0, 0, 0],
        },
        KernelManifestEntry {
            entry_id: 1,
            payload: vec![4, 0, 0, 0, 1],
        },
    ];
    let variable_manifest = [0u32, 1, 2].map(|id| KernelManifestEntry {
        entry_id: id,
        payload: id.to_be_bytes().to_vec(),
    });
    let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
        vc_set: &processed,
        vc,
        goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
        kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
        symbol_manifest: &symbol_manifest,
        variable_manifest: &variable_manifest,
        formula_payloads: &formula_payloads,
        imported_formula_payloads: &[],
        substitutions: &[],
        formula_context: None,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    // Kernel schema 2 supplies r2=a => a=r2; schema 3 composes r1=a and a=r2.
    let mut equality_instances = Vec::new();
    for (id, schema, coordinates) in [(1u32, 2u8, &[2u32, 0][..]), (2, 3, &[1, 0, 2][..])] {
        let mut instance = id.to_be_bytes().to_vec();
        instance.push(schema);
        instance.extend(0u32.to_be_bytes());
        for coordinate in coordinates {
            instance.push(1);
            instance.extend(coordinate.to_be_bytes());
        }
        equality_instances.push(instance);
    }
    let bytes = handoff
        .encode_local_evidence(Some(&equality_instances))
        .map_err(|_| invalid())?;
    let target = handoff.canonical_evidence().target_vc();
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject),
    );
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.single_valuedness_evidence_parse:{error:?}"))?;
    let (result, actual_schema) = check_source_kernel_handoff(&handoff, &parsed, &invalid())?;
    if actual_schema.is_some_and(|schema| schema != policy.checker_schema_version()) {
        return Err("algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected".into());
    }
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let decision = ProofPolicyEvaluator::new(policy.clone())
        .evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = caller_ensures_prerequisite_metadata(
        &handoff,
        parsed.schema_version(),
        &result,
        &decision,
        policy,
    );
    Ok((result, decision, bytes, metadata, handoff))
}

/// Consumes a freshly checked caller E1 single-valuedness association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_e1_single_valuedness<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        SourceUnaryCallerE1SingleValuednessAssociation<'core>,
        PolicyFingerprint,
    ),
    String,
> {
    let (association, schema) =
        SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_schema(
            source, typed, symbols, core, request,
        )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != schema
    {
        return Err("algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Native positive evidence for only the original caller E1 single-valuedness sub-obligation.
/// Currentness remains caller-owned; this grants no whole-E1 or reuse authority.
pub struct NativeUnaryCallerE1SingleValuedness<'core> {
    association: SourceUnaryCallerE1SingleValuednessAssociation<'core>,
}

impl<'core> NativeUnaryCallerE1SingleValuedness<'core> {
    /// Checks and retains the whole clause-bearing single-valuedness association under supplied policy.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) = consume_source_unary_caller_ensures_e1_single_valuedness(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(Self { association })
    }

    /// Adopts only the original clause-bearing single-valuedness request under current policy.
    pub fn adopt_original_request_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source_with_ensures(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        consume_source_unary_caller_ensures_e1_single_valuedness(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(true)
    }

    /// Associates the unchanged caller ensures single-valuedness identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self
            .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?
        {
            return Ok(None);
        }
        self.association
            .obligation_identity_with_ensures(source, typed, symbols, core, request)
    }

    /// Checks and retains the whole single-valuedness association under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) = consume_source_unary_caller_e1_single_valuedness(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(Self { association })
    }

    /// Adopts only the original single-valuedness request after a fresh current-policy check.
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        consume_source_unary_caller_e1_single_valuedness(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(true)
    }

    /// Associates unchanged single-valuedness identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self.adopt_original_request(source, typed, symbols, core, request, policy)? {
            return Ok(None);
        }
        self.association
            .obligation_identity(source, typed, symbols, core, request)
    }
}

/// Arena-local association of a complete freshly checked caller E2 request.
/// It grants no currentness, policy, adoption or whole-acceptance authority.
pub struct SourceUnaryCallerE2Association<'core> {
    request: mizar_core::elaborator::SourceUnaryChildCallRequest,
    descriptor: (
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 4],
    ),
    core: &'core mizar_core::core_ir::CoreIr,
}

impl<'core> SourceUnaryCallerE2Association<'core> {
    /// Authenticates and checks once, retaining the producer's entire unchanged tuple.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        Self::from_source_with_schema(source, typed, symbols, core, request)
            .map(|(association, _)| association)
    }

    /// Retains the checked tuple and reports its actual same-call Kernel schema.
    pub fn from_source_with_schema(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<(Self, u16), String> {
        let (descriptor, schema) =
            mizar_vc::generator::check_source_unary_child_call_caller_e2_request_with_schema(
                source, typed, symbols, core, request,
            )?;
        Ok((
            Self {
                request: request.clone(),
                descriptor,
                core,
            },
            schema,
        ))
    }

    /// Reauthenticates before whole request/tuple equality and Core pointer identity.
    pub fn matches_source(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor = mizar_vc::generator::generate_source_unary_child_call_caller_e2_request(
            source, typed, symbols, core, request,
        )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.core))
    }

    /// Associates canonical identity only after whole same-arena source matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_e2_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-e2-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-e2/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    #[must_use]
    pub const fn request(&self) -> &mizar_core::elaborator::SourceUnaryChildCallRequest {
        &self.request
    }

    #[must_use]
    pub const fn descriptor(
        &self,
    ) -> &(
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 4],
    ) {
        &self.descriptor
    }
}

/// Consumes a freshly checked caller E2 association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_e2<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(SourceUnaryCallerE2Association<'core>, PolicyFingerprint), String> {
    let (association, schema) = SourceUnaryCallerE2Association::from_source_with_schema(
        source, typed, symbols, core, request,
    )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != schema
    {
        return Err("algorithm.proof.unary_caller_e2_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Native positive evidence for only the original caller E2 postcondition sub-obligation.
/// Currentness remains caller-owned; this grants no whole-caller or reuse authority.
pub struct NativeUnaryCallerE2<'core> {
    association: SourceUnaryCallerE2Association<'core>,
}

impl<'core> NativeUnaryCallerE2<'core> {
    /// Checks and retains the whole E2 postcondition association under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) =
            consume_source_unary_caller_e2(source, typed, symbols, core, request, policy)?;
        Ok(Self { association })
    }

    /// Adopts only the original E2 postcondition request after a fresh current-policy check.
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        consume_source_unary_caller_e2(source, typed, symbols, core, request, policy)?;
        Ok(true)
    }

    /// Associates unchanged E2 identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self.adopt_original_request(source, typed, symbols, core, request, policy)? {
            return Ok(None);
        }
        self.association
            .obligation_identity(source, typed, symbols, core, request)
    }
}

/// Checks bounded caller E2 evidence after authenticating the original request and policy.
/// The private processed implication grants no status, reuse or whole-caller authority.
pub fn check_source_unary_caller_ensures_e2(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, _) = produce_source_unary_caller_ensures_e2_checked_wire(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision))
}

/// Associates untrusted wire with freshly checked caller ensures E2 evidence.
/// Exact bytes grant no retained currentness or later authority.
pub fn consume_source_unary_caller_ensures_e2_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    wire: &[u8],
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, checked_wire, _, _) =
        produce_source_unary_caller_ensures_e2_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    if wire != checked_wire.as_slice() {
        return Err("algorithm.proof.caller_ensures_e2_wire_mismatch".to_owned());
    }
    Ok((result, decision))
}

/// Returns the actual result, decision and entire wire parsed and Kernel-checked in this call.
/// Exact bytes grant no additional authority.
pub fn produce_source_unary_caller_ensures_e2_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision, Vec<u8>), String> {
    let (result, decision, bytes, _) = produce_source_unary_caller_ensures_e2_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision, bytes))
}

/// Produces opaque caller ensures E2 metadata and the exact same-call checked wire.
/// This grants no replay, currentness or publication authority.
pub fn produce_source_unary_caller_ensures_e2_trusted_metadata_with_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) = produce_source_unary_caller_ensures_e2_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err("algorithm.proof.invalid_caller_ensures_e2_trusted_metadata".to_owned()),
    };
    let trusted = crate::witness_store::TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    Ok((trusted, wire))
}

/// Returns fresh caller ensures evidence and optional same-call acceptance metadata.
/// Plain metadata and checked bytes grant no currentness or later authority.
pub fn produce_source_unary_caller_ensures_e2_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    let (result, decision, bytes, metadata, _) =
        produce_source_unary_caller_ensures_e2_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes, metadata))
}

/// Produces caller ensures evidence, exact checked wire and its owned handoff.
/// The retained local context grants no replay, currentness or later authority.
#[expect(
    clippy::type_complexity,
    reason = "Retain the same-call metadata tuple and owned handoff without a holder"
)]
pub fn produce_source_unary_caller_ensures_e2_checked_handoff(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_core::{
        control_flow::ObligationHandoffId,
        core_ir::{
            CoreNodeRef, CoreSourceRef, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus,
        },
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_session::SessionIdAllocator;
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, KernelEvidenceFingerprint, KernelEvidenceHandoffInput,
            KernelEvidenceProfile, KernelFormulaPayload, KernelFormulaProjection,
            KernelGoalPolarity, KernelManifestEntry, build_kernel_evidence_handoff,
        },
        vc_ir::{
            AnchorCompleteness, AnchorIngredient, AnchorOwner, AnchorUnavailableReason,
            ContextEntryKind, GenerationSchemaVersion, HashMarker, ObligationAnchor,
            SeedAccounting, SeedOriginRef, SeedVcMapping, SeedVcRef, VcFormulaRef,
            VcGeneratedFormulaShape as Shape, VcIr, VcKind, VcModuleRef, VcProvenance,
            VcProvenancePhase, VcSchemaVersion, VcSet, VcSetParts, VcSourceRef, VcStatus,
        },
    };

    let native = NativeUnaryCallerE2::from_source(source, typed, symbols, core, request, policy)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e2_evidence".to_owned();
    let (identity, slice) = native
        .obligation_identity(source, typed, symbols, core, request, policy)?
        .ok_or_else(invalid)?;
    let (context, rows) = native.association.descriptor();
    let Some(VcFormulaRef::Core(guard)) = context.entries()[0].formula else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = context.entries()[1].kind else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = rows[0].shape
    else {
        return Err(invalid());
    };
    let Shape::ProgramEquals { left, right } = rows[1].shape else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    // Validate the operational reduction independently of the ensures proposition.
    let schema = mizar_kernel::checker::check_unary_caller_return_postcondition_schema(
        core,
        request,
        callee_flow,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        binder,
        [(left.var, left.definition), (right.var, right.definition)],
        &[guard],
    )
    .ok_or_else(invalid)?;
    if schema != policy.checker_schema_version() {
        return Err("algorithm.proof.unary_caller_e2_policy_rejected".into());
    }

    let provenance = format!(
        "source-unary-caller-ensures-e2-evidence-v1;original={identity:?};slice={:?}",
        slice.fingerprint(),
    );
    let provenance_row = VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: provenance.clone().into(),
        core: None,
    };
    let mut generated_formulas = rows[..3].to_vec();
    generated_formulas[0].shape = rows[1].shape.clone();
    let goal = VcFormulaRef::Generated(generated_formulas[2].id);
    let vc = VcId::new(0);
    let handoff_id = ObligationHandoffId::new(0);
    // These private processing identifiers claim no registry membership or currentness.
    let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        source_discharge_hex(identity.obligation_fingerprint().as_bytes()),
    ))
    .map_err(|_| invalid())?;
    let processed = VcSet::try_new(VcSetParts {
        schema_version: VcSchemaVersion::new("vc-v1"),
        snapshot,
        source: mizar_session::InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .map_err(|_| invalid())?,
        module: VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            core.module_id().package().as_str().len(),
            core.module_id().package().as_str(),
            core.module_id().path().as_str().len(),
            core.module_id().path().as_str()
        )),
        generated_formulas,
        vcs: vec![VcIr {
            id: vc,
            kind: VcKind::AlgorithmPostcondition,
            source: VcSourceRef {
                // Bind this private derivation to canonical identity, independent of trivia.
                primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(algorithm),
                    kind: GeneratedOriginKind::TypePredicate,
                    key: identity.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-return-postcondition".into(),
                }),
                related: Vec::new(),
            },
            seed: SeedVcRef {
                handoff: handoff_id,
            },
            anchor: ObligationAnchor {
                owner: AnchorOwner::Algorithm(algorithm),
                kind: VcKind::AlgorithmPostcondition,
                local_path: LocalProofOrProgramPath::new(identity.obligation_anchor().as_str()),
                label: None,
                semantic_origin: NormalizedSemanticOrigin::new(
                    "checked-unary-caller-return-postcondition",
                ),
                source_range: None,
                provenance: vec![provenance_row.clone()],
                source_shape_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed source shape"),
                },
                canonical_goal_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed goal"),
                },
                canonical_context_hash: HashMarker::Available(identity.local_context_fingerprint()),
                generation_schema_version: GenerationSchemaVersion::new(
                    "unary-caller-ensures-e2-evidence-v1",
                ),
                completeness: AnchorCompleteness::Incomplete {
                    missing: vec![
                        AnchorIngredient::SourceShapeHash,
                        AnchorIngredient::CanonicalGoalHash,
                    ],
                },
            },
            local_context: context.clone(),
            premises: Vec::new(),
            goal,
            proof_hint: None,
            status: VcStatus::Open,
            provenance: vec![provenance_row],
        }],
        seed_accounting: vec![SeedAccounting {
            handoff: handoff_id,
            origin: SeedOriginRef::FlowDerived { flow, algorithm },
            seed_status: ObligationSeedStatus::Active,
            mapping: SeedVcMapping::One { vc },
        }],
    })
    .map_err(|error| error.to_string())?;

    // Project the authenticated input (0), distinct result (1), equality and input guard.
    let frame = |tag: u8, subtype: u8, payload: Vec<u8>| -> Result<Vec<u8>, String> {
        let mut bytes = vec![tag, subtype];
        bytes.extend(
            u32::try_from(payload.len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        );
        bytes.extend(payload);
        Ok(bytes)
    };
    let atom = |kind: u8, symbol: u32, variables: &[u32]| -> Result<(Vec<u8>, Vec<u8>), String> {
        let arity = u32::try_from(variables.len()).map_err(|_| invalid())?;
        let mut payload = vec![kind];
        payload.extend(symbol.to_be_bytes());
        payload.extend(arity.to_be_bytes());
        payload.extend(arity.to_be_bytes());
        let mut canonical = payload.clone();
        for variable in variables {
            payload.push(1);
            payload.extend(variable.to_be_bytes());
            canonical.extend(frame(1, 1, variable.to_be_bytes().to_vec())?);
        }
        let mut wire = vec![1];
        wire.extend(payload);
        Ok((wire, frame(11, 1, frame(2, kind, canonical)?)?))
    };
    let guard_payload = atom(4, 1, &[0])?;
    let (equality_wire, equality_canonical) = atom(3, 0, &[1, 0])?;
    let mut goal_wire = vec![4];
    goal_wire.extend(2u32.to_be_bytes());
    goal_wire.push(2);
    goal_wire.extend(&equality_wire);
    goal_wire.extend(equality_wire);
    let mut goal_canonical = 2u32.to_be_bytes().to_vec();
    goal_canonical.extend(frame(11, 2, equality_canonical.clone())?);
    goal_canonical.extend(equality_canonical);
    let goal_payload = (goal_wire, frame(11, 4, goal_canonical)?);
    let formula_payloads = [
        (VcFormulaRef::Core(guard), guard_payload),
        (goal, goal_payload),
    ]
    .into_iter()
    .map(|(formula_ref, (formula_bytes, canonical))| {
        let mut digest = b"MIZAR_KERNEL_FORMULA\0".to_vec();
        digest.extend(canonical);
        KernelFormulaPayload {
            formula_ref,
            projection: KernelFormulaProjection {
                formula_fingerprint: KernelEvidenceFingerprint {
                    algorithm_id: 2,
                    digest,
                },
                formula_bytes,
                provenance_payload: provenance.as_bytes().to_vec(),
            },
        }
    })
    .collect::<Vec<_>>();
    let symbol_manifest = [
        KernelManifestEntry {
            entry_id: 0,
            payload: vec![3, 0, 0, 0, 0],
        },
        KernelManifestEntry {
            entry_id: 1,
            payload: vec![4, 0, 0, 0, 1],
        },
    ];
    let variable_manifest = [0u32, 1].map(|id| KernelManifestEntry {
        entry_id: id,
        payload: id.to_be_bytes().to_vec(),
    });
    let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
        vc_set: &processed,
        vc,
        goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
        kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
        symbol_manifest: &symbol_manifest,
        variable_manifest: &variable_manifest,
        formula_payloads: &formula_payloads,
        imported_formula_payloads: &[],
        substitutions: &[],
        formula_context: None,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let bytes = handoff.encode_local_evidence(None).map_err(|_| invalid())?;
    let target = handoff.canonical_evidence().target_vc();
    let parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.e2_evidence_parse:{error:?}"))?;
    let (result, actual_schema) = check_source_kernel_handoff(&handoff, &parsed, &invalid())?;
    if actual_schema.is_some_and(|schema| schema != policy.checker_schema_version()) {
        return Err("algorithm.proof.unary_caller_e2_policy_rejected".into());
    }
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let decision = ProofPolicyEvaluator::new(policy.clone())
        .evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = caller_ensures_prerequisite_metadata(
        &handoff,
        parsed.schema_version(),
        &result,
        &decision,
        policy,
    );
    Ok((result, decision, bytes, metadata, handoff))
}

/// Arena-local association of a complete freshly checked caller E1 typing request.
/// It grants no currentness, policy, adoption or whole-E1 authority.
pub struct SourceUnaryCallerE1TypingAssociation<'core> {
    request: mizar_core::elaborator::SourceUnaryChildCallRequest,
    descriptor: (
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 4],
    ),
    core: &'core mizar_core::core_ir::CoreIr,
}

impl<'core> SourceUnaryCallerE1TypingAssociation<'core> {
    /// Retains the freshly checked clause-bearing caller typing request and tuple.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        Self::from_source_with_ensures_and_schema(source, typed, symbols, core, request)
            .map(|(association, _)| association)
    }

    /// Retains the clause-bearing tuple and reports its actual same-call Kernel schema.
    pub fn from_source_with_ensures_and_schema(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<(Self, u16), String> {
        let (descriptor, schema) =
            mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema(
                source, typed, symbols, core, request,
            )?;
        Ok((
            Self {
                request: request.clone(),
                descriptor,
                core,
            },
            schema,
        ))
    }

    /// Reauthenticates clauses before whole equality and same-arena matching.
    pub fn matches_source_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor =
            mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e1_typing_request(
                source, typed, symbols, core, request,
            )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.core))
    }

    /// Authenticates and checks once, retaining the producer's entire unchanged tuple.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        Self::from_source_with_schema(source, typed, symbols, core, request)
            .map(|(association, _)| association)
    }

    /// Retains the checked tuple and reports its actual same-call Kernel schema.
    pub fn from_source_with_schema(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<(Self, u16), String> {
        let (descriptor, schema) =
            mizar_vc::generator::check_source_unary_child_call_caller_e1_typing_request_with_schema(
                source, typed, symbols, core, request,
            )?;
        Ok((
            Self {
                request: request.clone(),
                descriptor,
                core,
            },
            schema,
        ))
    }

    /// Reauthenticates before whole request/tuple equality and Core pointer identity.
    pub fn matches_source(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor =
            mizar_vc::generator::generate_source_unary_child_call_caller_e1_typing_request(
                source, typed, symbols, core, request,
            )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.core))
    }

    /// Associates canonical identity only after whole same-arena source matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_e1_typing_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-e1-typing-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-e1-typing/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    /// Associates canonical identity only after whole same-arena caller ensures matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source_with_ensures(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_ensures_e1_typing_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-ensures-e1-typing-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e1-typing/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    #[must_use]
    pub const fn request(&self) -> &mizar_core::elaborator::SourceUnaryChildCallRequest {
        &self.request
    }

    #[must_use]
    pub const fn descriptor(
        &self,
    ) -> &(
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 4],
    ) {
        &self.descriptor
    }
}

/// Consumes a freshly checked clause-bearing caller typing association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_ensures_e1_typing<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        SourceUnaryCallerE1TypingAssociation<'core>,
        PolicyFingerprint,
    ),
    String,
> {
    let (association, schema) =
        SourceUnaryCallerE1TypingAssociation::from_source_with_ensures_and_schema(
            source, typed, symbols, core, request,
        )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != schema
    {
        return Err("algorithm.proof.unary_caller_e1_typing_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Freshly checks normal Kernel evidence for the clause-bearing caller typing request.
/// The processed implication grants no whole-E1, currentness, status or reuse authority.
pub fn check_source_unary_caller_ensures_e1_typing(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, _) = produce_source_unary_caller_ensures_e1_typing_checked_wire(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision))
}

/// Associates untrusted wire with freshly checked caller ensures E1 typing evidence.
/// Exact bytes grant no retained currentness or later authority.
pub fn consume_source_unary_caller_ensures_e1_typing_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    wire: &[u8],
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, checked_wire, _, _) =
        produce_source_unary_caller_ensures_e1_typing_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    if wire != checked_wire.as_slice() {
        return Err("algorithm.proof.caller_ensures_e1_typing_wire_mismatch".to_owned());
    }
    Ok((result, decision))
}

/// Returns the actual result, decision and entire wire parsed and Kernel-checked in this call.
/// Exact bytes grant no additional authority.
pub fn produce_source_unary_caller_ensures_e1_typing_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision, Vec<u8>), String> {
    let (result, decision, bytes, _) = produce_source_unary_caller_ensures_e1_typing_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision, bytes))
}

/// Produces an unpublished caller ensures E2 draft with its original projection/slice.
/// Snapshot provenance is metadata and grants no currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E2 inputs plus snapshot and path"
)]
pub fn produce_source_unary_caller_ensures_e2_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};

    use crate::{
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };

    let invalid = || "algorithm.proof.invalid_caller_ensures_e2_witness_draft".to_owned();
    let association =
        SourceUnaryCallerE2Association::from_source(source, typed, symbols, core, request)?;
    let (identity, slice) = association
        .obligation_identity(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) = produce_source_unary_caller_ensures_e2_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err(invalid()),
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e2-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(
        id,
        &KernelPolicyInput::from_kernel_result(&result, origin),
    )
    .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-unary-caller-ensures-e2-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-unary-caller-ensures-e2-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e2-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Produces an unpublished caller ensures E1 inhabitation draft with its original projection/slice.
/// Snapshot provenance is metadata and grants no currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 inhabitation inputs plus snapshot and path"
)]
pub fn produce_source_unary_caller_ensures_e1_inhabitation_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};

    use crate::{
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };

    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_inhabitation_witness_draft".to_owned();
    let association = SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) =
        produce_source_unary_caller_ensures_e1_inhabitation_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err(invalid()),
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e1-inhabitation-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(
        id,
        &KernelPolicyInput::from_kernel_result(&result, origin),
    )
    .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-unary-caller-ensures-e1-inhabitation-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-unary-caller-ensures-e1-inhabitation-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e1-inhabitation-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Produces an unpublished caller ensures E1 single-valuedness draft with its original projection/slice.
/// Snapshot provenance is metadata and grants no currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 single-valuedness inputs plus snapshot and path"
)]
pub fn produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};

    use crate::{
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };

    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_single_valuedness_witness_draft".to_owned();
    let association = SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) =
        produce_source_unary_caller_ensures_e1_single_valuedness_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err(invalid()),
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e1-single-valuedness-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(
        id,
        &KernelPolicyInput::from_kernel_result(&result, origin),
    )
    .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Produces an unpublished caller ensures E1 typing draft with its original projection/slice.
/// Snapshot provenance is metadata and grants no currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 typing inputs plus snapshot and path"
)]
pub fn produce_source_unary_caller_ensures_e1_typing_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};

    use crate::{
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };

    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_typing_witness_draft".to_owned();
    let association = SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) =
        produce_source_unary_caller_ensures_e1_typing_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err(invalid()),
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e1-typing-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(
        id,
        &KernelPolicyInput::from_kernel_result(&result, origin),
    )
    .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-unary-caller-ensures-e1-typing-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-unary-caller-ensures-e1-typing-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e1-typing-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Associates a caller ensures E2 file with a freshly produced source draft.
/// Snapshot provenance grants no retained currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E2 inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e2_witness_file(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<crate::witness_store::ProofWitnessStagedRef, String> {
    let (_, _, draft) = produce_source_unary_caller_ensures_e2_witness_draft(
        source,
        typed,
        symbols,
        core,
        request,
        policy,
        snapshot,
        read.path.as_str(),
    )?;
    draft.stage_source_unary_caller_ensures_e2_file(read, expected)
}

/// Retains fresh caller E2 status and its staged FILE, granting publication eligibility only.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E2 inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e2_witness_file_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessStagedRef,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus},
        registration_summary::ArtifactHashClass,
    };

    let (mut projection, slice, draft) = produce_source_unary_caller_ensures_e2_witness_draft(
        source,
        typed,
        symbols,
        core,
        request,
        policy,
        snapshot,
        read.path.as_str(),
    )?;
    let staged = draft.stage_source_unary_caller_ensures_e2_file(read, expected)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e2_file_status".to_owned();
    let reference = staged.artifact_reference_candidate().ok_or_else(invalid)?;
    let provenance = staged.provenance();
    let reuse = projection.reuse_metadata();
    if projection.selected_class != ProofWinnerClass::DischargedBuiltin
        || projection.projected_status != ProjectedProofStatus::Accepted
        || staged.selected_class() != projection.selected_class
        || staged.payload_schema().family()
            != "mizar-proof/source-unary-caller-ensures-e2-witness-file"
        || staged.payload_schema().version() != SchemaVersion::new(1, 0)
        || !staged.payload_schema().canonical_bytes_required()
        || reference.schema_version != SchemaVersion::new(3, 0)
        || reference.proof_status != ProofStatus::DischargedBuiltin
        || reference.evidence_kind != EvidenceKind::FormulaSubstitutionKernelEvidence
        || staged.obligation_fingerprint().class != ArtifactHashClass::Interface
        || staged.obligation_fingerprint().schema_family
            != "mizar-proof/source-unary-caller-ensures-e2-original-obligation"
        || staged.obligation_fingerprint().schema_version != SchemaVersion::new(1, 0)
        || projection.obligation_id != staged.obligation_id()
        || reuse.obligation_fingerprint() != staged.obligation_fingerprint().digest
        || reuse.obligation_anchor() != staged.obligation_anchor()
        || reuse.selected_evidence_hash() != Some(staged.selected_evidence_hash())
        || reuse.selected_proof_witness_hash().is_some()
        || reuse.selected_candidate_id() != Some(provenance.selected_candidate_id())
        || provenance.kernel_evidence_origin() != KernelEvidenceOrigin::BuiltinDischarge
        || reuse.vc_fingerprint() != provenance.target_vc_fingerprint()
        || reuse.dependency_slice_fingerprint() != provenance.dependency_slice_fingerprint()
        || reuse.policy_fingerprint().hash() != provenance.verifier_policy_fingerprint()
        || provenance.accepted_result_hash() != Some(staged.selected_evidence_hash())
        || projection.trusted_used_axioms.as_ref() != provenance.trusted_used_axioms_ref()
        || reuse.trusted_used_axioms_hash() != provenance.trusted_used_axiom_ref_hash()
    {
        return Err(invalid());
    }
    projection.artifact_publication =
        ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted);
    projection.accepted_witness_obligation_id = Some(projection.obligation_id.clone());
    Ok((projection, slice, staged))
}

/// Associates a caller ensures E1 inhabitation file with a freshly produced source draft.
/// Snapshot provenance grants no retained currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 inhabitation inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e1_inhabitation_witness_file(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<crate::witness_store::ProofWitnessStagedRef, String> {
    let (_, _, draft) = produce_source_unary_caller_ensures_e1_inhabitation_witness_draft(
        source,
        typed,
        symbols,
        core,
        request,
        policy,
        snapshot,
        read.path.as_str(),
    )?;
    draft.stage_source_unary_caller_ensures_e1_inhabitation_file(read, expected)
}

/// Associates a caller ensures E1 typing file with a freshly produced source draft.
/// Snapshot provenance grants no retained currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 typing inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e1_typing_witness_file(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<crate::witness_store::ProofWitnessStagedRef, String> {
    let (_, _, draft) = produce_source_unary_caller_ensures_e1_typing_witness_draft(
        source,
        typed,
        symbols,
        core,
        request,
        policy,
        snapshot,
        read.path.as_str(),
    )?;
    draft.stage_source_unary_caller_ensures_e1_typing_file(read, expected)
}

/// Retains fresh caller E1 inhabitation status and its staged FILE, granting publication eligibility only.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 inhabitation inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e1_inhabitation_witness_file_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessStagedRef,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus},
        registration_summary::ArtifactHashClass,
    };

    let (mut projection, slice, draft) =
        produce_source_unary_caller_ensures_e1_inhabitation_witness_draft(
            source,
            typed,
            symbols,
            core,
            request,
            policy,
            snapshot,
            read.path.as_str(),
        )?;
    let staged = draft.stage_source_unary_caller_ensures_e1_inhabitation_file(read, expected)?;
    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_inhabitation_file_status".to_owned();
    let reference = staged.artifact_reference_candidate().ok_or_else(invalid)?;
    let provenance = staged.provenance();
    let reuse = projection.reuse_metadata();
    if projection.selected_class != ProofWinnerClass::DischargedBuiltin
        || projection.projected_status != ProjectedProofStatus::Accepted
        || staged.selected_class() != projection.selected_class
        || staged.payload_schema().family()
            != "mizar-proof/source-unary-caller-ensures-e1-inhabitation-witness-file"
        || staged.payload_schema().version() != SchemaVersion::new(1, 0)
        || !staged.payload_schema().canonical_bytes_required()
        || reference.schema_version != SchemaVersion::new(3, 0)
        || reference.proof_status != ProofStatus::DischargedBuiltin
        || reference.evidence_kind != EvidenceKind::FormulaSubstitutionKernelEvidence
        || staged.obligation_fingerprint().class != ArtifactHashClass::Interface
        || staged.obligation_fingerprint().schema_family
            != "mizar-proof/source-unary-caller-ensures-e1-inhabitation-original-obligation"
        || staged.obligation_fingerprint().schema_version != SchemaVersion::new(1, 0)
        || projection.obligation_id != staged.obligation_id()
        || reuse.obligation_fingerprint() != staged.obligation_fingerprint().digest
        || reuse.obligation_anchor() != staged.obligation_anchor()
        || reuse.selected_evidence_hash() != Some(staged.selected_evidence_hash())
        || reuse.selected_proof_witness_hash().is_some()
        || reuse.selected_candidate_id() != Some(provenance.selected_candidate_id())
        || provenance.kernel_evidence_origin() != KernelEvidenceOrigin::BuiltinDischarge
        || reuse.vc_fingerprint() != provenance.target_vc_fingerprint()
        || reuse.dependency_slice_fingerprint() != provenance.dependency_slice_fingerprint()
        || reuse.policy_fingerprint().hash() != provenance.verifier_policy_fingerprint()
        || provenance.accepted_result_hash() != Some(staged.selected_evidence_hash())
        || projection.trusted_used_axioms.as_ref() != provenance.trusted_used_axioms_ref()
        || reuse.trusted_used_axioms_hash() != provenance.trusted_used_axiom_ref_hash()
    {
        return Err(invalid());
    }
    projection.artifact_publication =
        ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted);
    projection.accepted_witness_obligation_id = Some(projection.obligation_id.clone());
    Ok((projection, slice, staged))
}

/// Retains fresh caller E1 single-valuedness status and its staged FILE, granting publication eligibility only.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 single-valuedness inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e1_single_valuedness_witness_file_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessStagedRef,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus},
        registration_summary::ArtifactHashClass,
    };

    let (mut projection, slice, draft) =
        produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft(
            source,
            typed,
            symbols,
            core,
            request,
            policy,
            snapshot,
            read.path.as_str(),
        )?;
    let staged =
        draft.stage_source_unary_caller_ensures_e1_single_valuedness_file(read, expected)?;
    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_single_valuedness_file_status".to_owned();
    let reference = staged.artifact_reference_candidate().ok_or_else(invalid)?;
    let provenance = staged.provenance();
    let reuse = projection.reuse_metadata();
    if projection.selected_class != ProofWinnerClass::DischargedBuiltin
        || projection.projected_status != ProjectedProofStatus::Accepted
        || staged.selected_class() != projection.selected_class
        || staged.payload_schema().family()
            != "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-witness-file"
        || staged.payload_schema().version() != SchemaVersion::new(1, 0)
        || !staged.payload_schema().canonical_bytes_required()
        || reference.schema_version != SchemaVersion::new(3, 0)
        || reference.proof_status != ProofStatus::DischargedBuiltin
        || reference.evidence_kind != EvidenceKind::FormulaSubstitutionKernelEvidence
        || staged.obligation_fingerprint().class != ArtifactHashClass::Interface
        || staged.obligation_fingerprint().schema_family
            != "mizar-proof/source-unary-caller-ensures-e1-single-valuedness-original-obligation"
        || staged.obligation_fingerprint().schema_version != SchemaVersion::new(1, 0)
        || projection.obligation_id != staged.obligation_id()
        || reuse.obligation_fingerprint() != staged.obligation_fingerprint().digest
        || reuse.obligation_anchor() != staged.obligation_anchor()
        || reuse.selected_evidence_hash() != Some(staged.selected_evidence_hash())
        || reuse.selected_proof_witness_hash().is_some()
        || reuse.selected_candidate_id() != Some(provenance.selected_candidate_id())
        || provenance.kernel_evidence_origin() != KernelEvidenceOrigin::BuiltinDischarge
        || reuse.vc_fingerprint() != provenance.target_vc_fingerprint()
        || reuse.dependency_slice_fingerprint() != provenance.dependency_slice_fingerprint()
        || reuse.policy_fingerprint().hash() != provenance.verifier_policy_fingerprint()
        || provenance.accepted_result_hash() != Some(staged.selected_evidence_hash())
        || projection.trusted_used_axioms.as_ref() != provenance.trusted_used_axioms_ref()
        || reuse.trusted_used_axioms_hash() != provenance.trusted_used_axiom_ref_hash()
    {
        return Err(invalid());
    }
    projection.artifact_publication =
        ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted);
    projection.accepted_witness_obligation_id = Some(projection.obligation_id.clone());
    Ok((projection, slice, staged))
}

/// Retains fresh caller E1 typing status and its staged FILE, granting publication eligibility only.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E1 typing inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e1_typing_witness_file_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessStagedRef,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus},
        registration_summary::ArtifactHashClass,
    };

    let (mut projection, slice, draft) =
        produce_source_unary_caller_ensures_e1_typing_witness_draft(
            source,
            typed,
            symbols,
            core,
            request,
            policy,
            snapshot,
            read.path.as_str(),
        )?;
    let staged = draft.stage_source_unary_caller_ensures_e1_typing_file(read, expected)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_typing_file_status".to_owned();
    let reference = staged.artifact_reference_candidate().ok_or_else(invalid)?;
    let provenance = staged.provenance();
    let reuse = projection.reuse_metadata();
    if projection.selected_class != ProofWinnerClass::DischargedBuiltin
        || projection.projected_status != ProjectedProofStatus::Accepted
        || staged.selected_class() != projection.selected_class
        || staged.payload_schema().family()
            != "mizar-proof/source-unary-caller-ensures-e1-typing-witness-file"
        || staged.payload_schema().version() != SchemaVersion::new(1, 0)
        || !staged.payload_schema().canonical_bytes_required()
        || reference.schema_version != SchemaVersion::new(3, 0)
        || reference.proof_status != ProofStatus::DischargedBuiltin
        || reference.evidence_kind != EvidenceKind::FormulaSubstitutionKernelEvidence
        || staged.obligation_fingerprint().class != ArtifactHashClass::Interface
        || staged.obligation_fingerprint().schema_family
            != "mizar-proof/source-unary-caller-ensures-e1-typing-original-obligation"
        || staged.obligation_fingerprint().schema_version != SchemaVersion::new(1, 0)
        || projection.obligation_id != staged.obligation_id()
        || reuse.obligation_fingerprint() != staged.obligation_fingerprint().digest
        || reuse.obligation_anchor() != staged.obligation_anchor()
        || reuse.selected_evidence_hash() != Some(staged.selected_evidence_hash())
        || reuse.selected_proof_witness_hash().is_some()
        || reuse.selected_candidate_id() != Some(provenance.selected_candidate_id())
        || provenance.kernel_evidence_origin() != KernelEvidenceOrigin::BuiltinDischarge
        || reuse.vc_fingerprint() != provenance.target_vc_fingerprint()
        || reuse.dependency_slice_fingerprint() != provenance.dependency_slice_fingerprint()
        || reuse.policy_fingerprint().hash() != provenance.verifier_policy_fingerprint()
        || provenance.accepted_result_hash() != Some(staged.selected_evidence_hash())
        || projection.trusted_used_axioms.as_ref() != provenance.trusted_used_axioms_ref()
        || reuse.trusted_used_axioms_hash() != provenance.trusted_used_axiom_ref_hash()
    {
        return Err(invalid());
    }
    projection.artifact_publication =
        ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted);
    projection.accepted_witness_obligation_id = Some(projection.obligation_id.clone());
    Ok((projection, slice, staged))
}

/// Produces opaque caller ensures E1 typing metadata and the exact same-call checked wire.
/// This grants no replay, currentness or publication authority.
pub fn produce_source_unary_caller_ensures_e1_typing_trusted_metadata_with_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) =
        produce_source_unary_caller_ensures_e1_typing_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => {
            return Err(
                "algorithm.proof.invalid_caller_ensures_e1_typing_trusted_metadata".to_owned(),
            );
        }
    };
    let trusted = crate::witness_store::TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    Ok((trusted, wire))
}

/// Returns fresh caller ensures evidence and optional same-call acceptance metadata.
/// Plain metadata and checked bytes grant no currentness or later authority.
pub fn produce_source_unary_caller_ensures_e1_typing_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    let (result, decision, bytes, metadata, _) =
        produce_source_unary_caller_ensures_e1_typing_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes, metadata))
}

/// Produces caller ensures evidence, exact checked wire and its owned handoff.
/// The retained local context grants no replay, currentness or later authority.
#[expect(
    clippy::type_complexity,
    reason = "Retain the same-call metadata tuple and owned handoff without a holder"
)]
pub fn produce_source_unary_caller_ensures_e1_typing_checked_handoff(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_core::{
        control_flow::ObligationHandoffId,
        core_ir::{
            CoreNodeRef, CoreSourceRef, GeneratedFrom, GeneratedOriginKind,
            LocalProofOrProgramPath, NormalizedSemanticOrigin, ObligationSeedStatus,
        },
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_session::SessionIdAllocator;
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, KernelEvidenceFingerprint, KernelEvidenceHandoffInput,
            KernelEvidenceProfile, KernelFormulaPayload, KernelFormulaProjection,
            KernelGoalPolarity, KernelManifestEntry, build_kernel_evidence_handoff,
        },
        vc_ir::{
            AnchorCompleteness, AnchorIngredient, AnchorOwner, AnchorUnavailableReason,
            ContextEntryKind, GenerationSchemaVersion, HashMarker, ObligationAnchor,
            SeedAccounting, SeedOriginRef, SeedVcMapping, SeedVcRef, VcFormulaRef,
            VcGeneratedFormulaShape as Shape, VcIr, VcKind, VcModuleRef, VcProvenance,
            VcProvenancePhase, VcSchemaVersion, VcSet, VcSetParts, VcSourceRef, VcStatus,
        },
    };

    let (association, _) = consume_source_unary_caller_ensures_e1_typing(
        source, typed, symbols, core, request, policy,
    )?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_typing_evidence".to_owned();
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let (context, rows) = association.descriptor();
    let Some(VcFormulaRef::Core(guard)) = context.entries()[0].formula else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = context.entries()[1].kind else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = rows[0].shape
    else {
        return Err(invalid());
    };
    let cfg = mizar_core::control_flow::build_control_flow_ir(core);
    let callee_flow = *cfg.flow_map.get(&request.callee).ok_or_else(invalid)?;
    // Validate the operational reduction independently of the ensures proposition.
    let schema = mizar_kernel::checker::check_unary_caller_return_postcondition_schema(
        core,
        request,
        callee_flow,
        (
            algorithm,
            flow,
            statement,
            (input.var, input.definition),
            (result.var, result.definition),
        ),
        binder,
        [
            (result.var, result.definition),
            (input.var, input.definition),
        ],
        &[guard],
    )
    .ok_or_else(invalid)?;
    if schema != policy.checker_schema_version() {
        return Err("algorithm.proof.unary_caller_e1_typing_policy_rejected".into());
    }

    let provenance = format!(
        "source-unary-caller-ensures-e1-typing-evidence-v1;original={identity:?};slice={:?}",
        slice.fingerprint(),
    );
    let provenance_row = VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: provenance.clone().into(),
        core: None,
    };
    let mut generated_formulas = rows[..3].to_vec();
    generated_formulas[0].shape = Shape::ProgramEquals {
        left: result,
        right: input,
    };
    let goal = VcFormulaRef::Generated(generated_formulas[2].id);
    let vc = VcId::new(0);
    let handoff_id = ObligationHandoffId::new(0);
    // These private processing identifiers claim no registry membership or currentness.
    let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        source_discharge_hex(identity.obligation_fingerprint().as_bytes()),
    ))
    .map_err(|_| invalid())?;
    let processed = VcSet::try_new(VcSetParts {
        schema_version: VcSchemaVersion::new("vc-v1"),
        snapshot,
        source: mizar_session::InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .map_err(|_| invalid())?,
        module: VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            core.module_id().package().as_str().len(),
            core.module_id().package().as_str(),
            core.module_id().path().as_str().len(),
            core.module_id().path().as_str()
        )),
        generated_formulas,
        vcs: vec![VcIr {
            id: vc,
            kind: VcKind::AlgorithmE1Typing,
            source: VcSourceRef {
                // Bind this private derivation to canonical identity, independent of trivia.
                primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(algorithm),
                    kind: GeneratedOriginKind::TypePredicate,
                    key: identity.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-return-typing".into(),
                }),
                related: Vec::new(),
            },
            seed: SeedVcRef {
                handoff: handoff_id,
            },
            anchor: ObligationAnchor {
                owner: AnchorOwner::Algorithm(algorithm),
                kind: VcKind::AlgorithmE1Typing,
                local_path: LocalProofOrProgramPath::new(identity.obligation_anchor().as_str()),
                label: None,
                semantic_origin: NormalizedSemanticOrigin::new(
                    "checked-unary-caller-return-typing",
                ),
                source_range: None,
                provenance: vec![provenance_row.clone()],
                source_shape_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed source shape"),
                },
                canonical_goal_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed goal"),
                },
                canonical_context_hash: HashMarker::Available(identity.local_context_fingerprint()),
                generation_schema_version: GenerationSchemaVersion::new(
                    "unary-caller-ensures-e1-typing-evidence-v1",
                ),
                completeness: AnchorCompleteness::Incomplete {
                    missing: vec![
                        AnchorIngredient::SourceShapeHash,
                        AnchorIngredient::CanonicalGoalHash,
                    ],
                },
            },
            local_context: context.clone(),
            premises: Vec::new(),
            goal,
            proof_hint: None,
            status: VcStatus::Open,
            provenance: vec![provenance_row],
        }],
        seed_accounting: vec![SeedAccounting {
            handoff: handoff_id,
            origin: SeedOriginRef::FlowDerived { flow, algorithm },
            seed_status: ObligationSeedStatus::Active,
            mapping: SeedVcMapping::One { vc },
        }],
    })
    .map_err(|error| error.to_string())?;

    // Project only the authenticated input (0), distinct result (1), equality and object.
    let frame = |tag: u8, subtype: u8, payload: Vec<u8>| -> Result<Vec<u8>, String> {
        let mut bytes = vec![tag, subtype];
        bytes.extend(
            u32::try_from(payload.len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        );
        bytes.extend(payload);
        Ok(bytes)
    };
    let atom = |kind: u8, symbol: u32, variables: &[u32]| -> Result<(Vec<u8>, Vec<u8>), String> {
        let arity = u32::try_from(variables.len()).map_err(|_| invalid())?;
        let mut payload = vec![kind];
        payload.extend(symbol.to_be_bytes());
        payload.extend(arity.to_be_bytes());
        payload.extend(arity.to_be_bytes());
        let mut canonical = payload.clone();
        for variable in variables {
            payload.push(1);
            payload.extend(variable.to_be_bytes());
            canonical.extend(frame(1, 1, variable.to_be_bytes().to_vec())?);
        }
        let mut wire = vec![1];
        wire.extend(payload);
        Ok((wire, frame(11, 1, frame(2, kind, canonical)?)?))
    };
    let guard_payload = atom(4, 1, &[0])?;
    let (equality_wire, equality_canonical) = atom(3, 0, &[1, 0])?;
    let (object_wire, object_canonical) = atom(4, 1, &[1])?;
    let mut goal_wire = vec![4];
    goal_wire.extend(2u32.to_be_bytes());
    goal_wire.push(2);
    goal_wire.extend(equality_wire);
    goal_wire.extend(object_wire);
    let mut goal_canonical = 2u32.to_be_bytes().to_vec();
    goal_canonical.extend(frame(11, 2, equality_canonical)?);
    goal_canonical.extend(object_canonical);
    let goal_payload = (goal_wire, frame(11, 4, goal_canonical)?);
    let formula_payloads = [
        (VcFormulaRef::Core(guard), guard_payload),
        (goal, goal_payload),
    ]
    .into_iter()
    .map(|(formula_ref, (formula_bytes, canonical))| {
        let mut digest = b"MIZAR_KERNEL_FORMULA\0".to_vec();
        digest.extend(canonical);
        KernelFormulaPayload {
            formula_ref,
            projection: KernelFormulaProjection {
                formula_fingerprint: KernelEvidenceFingerprint {
                    algorithm_id: 2,
                    digest,
                },
                formula_bytes,
                provenance_payload: provenance.as_bytes().to_vec(),
            },
        }
    })
    .collect::<Vec<_>>();
    let symbol_manifest = [
        KernelManifestEntry {
            entry_id: 0,
            payload: vec![3, 0, 0, 0, 0],
        },
        KernelManifestEntry {
            entry_id: 1,
            payload: vec![4, 0, 0, 0, 1],
        },
    ];
    let variable_manifest = [0u32, 1].map(|id| KernelManifestEntry {
        entry_id: id,
        payload: id.to_be_bytes().to_vec(),
    });
    let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
        vc_set: &processed,
        vc,
        goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
        kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
        symbol_manifest: &symbol_manifest,
        variable_manifest: &variable_manifest,
        formula_payloads: &formula_payloads,
        imported_formula_payloads: &[],
        substitutions: &[],
        formula_context: None,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    // Schema 5 names the Kernel's predicate congruence instance for object(r)/object(a).
    let mut congruence = 1u32.to_be_bytes().to_vec();
    congruence.push(5);
    congruence.extend(0u32.to_be_bytes());
    congruence.push(4);
    congruence.extend(1u32.to_be_bytes());
    congruence.extend(1u32.to_be_bytes());
    for coordinate in [1u32, 0] {
        congruence.extend(1u32.to_be_bytes());
        congruence.push(1);
        congruence.extend(coordinate.to_be_bytes());
    }
    let bytes = handoff
        .encode_local_evidence(Some(&[congruence]))
        .map_err(|_| invalid())?;
    let target = handoff.canonical_evidence().target_vc();
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject),
    );
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.typing_evidence_parse:{error:?}"))?;
    let (result, actual_schema) = check_source_kernel_handoff(&handoff, &parsed, &invalid())?;
    if actual_schema.is_some_and(|schema| schema != policy.checker_schema_version()) {
        return Err("algorithm.proof.unary_caller_e1_typing_policy_rejected".into());
    }
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let decision = ProofPolicyEvaluator::new(policy.clone())
        .evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = caller_ensures_prerequisite_metadata(
        &handoff,
        parsed.schema_version(),
        &result,
        &decision,
        policy,
    );
    Ok((result, decision, bytes, metadata, handoff))
}

/// Consumes a freshly checked caller E1 typing association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_e1_typing<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        SourceUnaryCallerE1TypingAssociation<'core>,
        PolicyFingerprint,
    ),
    String,
> {
    let (association, schema) = SourceUnaryCallerE1TypingAssociation::from_source_with_schema(
        source, typed, symbols, core, request,
    )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != schema
    {
        return Err("algorithm.proof.unary_caller_e1_typing_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Native positive evidence for only the original caller E1 typing sub-obligation.
/// Currentness remains caller-owned; this grants no whole-E1 or reuse authority.
pub struct NativeUnaryCallerE1Typing<'core> {
    association: SourceUnaryCallerE1TypingAssociation<'core>,
}

impl<'core> NativeUnaryCallerE1Typing<'core> {
    /// Checks and retains the whole clause-bearing typing association under supplied policy.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) = consume_source_unary_caller_ensures_e1_typing(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(Self { association })
    }

    /// Adopts only the original clause-bearing typing request under current policy.
    pub fn adopt_original_request_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source_with_ensures(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        consume_source_unary_caller_ensures_e1_typing(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(true)
    }

    /// Associates the unchanged caller ensures typing identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self
            .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?
        {
            return Ok(None);
        }
        self.association
            .obligation_identity_with_ensures(source, typed, symbols, core, request)
    }

    /// Checks and retains the whole typing association under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) =
            consume_source_unary_caller_e1_typing(source, typed, symbols, core, request, policy)?;
        Ok(Self { association })
    }

    /// Adopts only the original typing request after a fresh current-policy check.
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        consume_source_unary_caller_e1_typing(source, typed, symbols, core, request, policy)?;
        Ok(true)
    }

    /// Associates unchanged typing identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self.adopt_original_request(source, typed, symbols, core, request, policy)? {
            return Ok(None);
        }
        self.association
            .obligation_identity(source, typed, symbols, core, request)
    }
}

/// Arena-local association of a complete authenticated caller E1 inhabitation request and result.
/// It grants no currentness, policy, adoption or whole-E1 authority.
pub struct SourceUnaryCallerE1InhabitationAssociation<'core> {
    request: mizar_core::elaborator::SourceUnaryChildCallRequest,
    descriptor: (
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 2],
        mizar_core::core_ir::CoreTermId,
    ),
    result: mizar_kernel::checker::ObjectInhabitationCheck<'core>,
}

impl<'core> SourceUnaryCallerE1InhabitationAssociation<'core> {
    /// Retains the freshly authenticated clause-bearing caller inhabitation tuple and checked result.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        let (descriptor, result) =
            mizar_vc::generator::check_source_unary_child_call_caller_ensures_e1_inhabitation_result(
                source, typed, symbols, core, request,
            )?;
        Ok(Self {
            request: request.clone(),
            descriptor,
            result,
        })
    }

    /// Reauthenticates caller ensures before whole equality and exact arena matching.
    pub fn matches_source_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor =
            mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e1_inhabitation_request(
                source, typed, symbols, core, request,
            )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.result.core()))
    }

    /// Authenticates the whole request and retains the producer's same-call products.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        let (descriptor, result) =
            mizar_vc::generator::check_source_unary_child_call_caller_e1_inhabitation_result(
                source, typed, symbols, core, request,
            )?;
        Ok(Self {
            request: request.clone(),
            descriptor,
            result,
        })
    }

    /// Reauthenticates before comparing the whole retained request and descriptor.
    /// Equal contents in a different Core arena do not match this association.
    pub fn matches_source(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor =
            mizar_vc::generator::generate_source_unary_child_call_caller_e1_inhabitation_request(
                source, typed, symbols, core, request,
            )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.result.core()))
    }

    /// Associates canonical identity only after whole same-arena source matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_e1_inhabitation_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-e1-inhabitation-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-e1-inhabitation/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    /// Associates canonical identity only after whole same-arena caller ensures matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source_with_ensures(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_ensures_e1_inhabitation_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-ensures-e1-inhabitation-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e1-inhabitation/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    /// Complete original caller/callee request, including Apply and result-slot joins.
    #[must_use]
    pub const fn request(&self) -> &mizar_core::elaborator::SourceUnaryChildCallRequest {
        &self.request
    }

    /// Complete original caller inhabitation context, formula rows and actual witness.
    #[must_use]
    pub const fn descriptor(
        &self,
    ) -> &(
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 2],
        mizar_core::core_ir::CoreTermId,
    ) {
        &self.descriptor
    }

    /// Opaque Kernel result checked on the same immutable Core as the retained request.
    #[must_use]
    pub const fn result(&self) -> &mizar_kernel::checker::ObjectInhabitationCheck<'core> {
        &self.result
    }
}

/// Native adoption of only the original caller E1 object-inhabitation obligation.
/// It grants no whole-E1, status, currentness or reuse authority.
pub struct NativeUnaryCallerE1Inhabitation<'core> {
    association: SourceUnaryCallerE1InhabitationAssociation<'core>,
}

impl<'core> NativeUnaryCallerE1Inhabitation<'core> {
    /// Authenticates clause-bearing caller inhabitation before consuming current policy.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let association = SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(
            source, typed, symbols, core, request,
        )?;
        crate::policy::ProofPolicyEvaluator::new(policy.clone())
            .consume_object_inhabitation(association.result())?;
        Ok(Self { association })
    }

    /// Reauthenticates caller ensures before mismatch refusal and current policy.
    pub fn adopt_original_request_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source_with_ensures(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        crate::policy::ProofPolicyEvaluator::new(policy.clone())
            .consume_object_inhabitation(self.association.result())?;
        Ok(true)
    }

    /// Associates the unchanged caller ensures inhabitation identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self
            .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?
        {
            return Ok(None);
        }
        self.association
            .obligation_identity_with_ensures(source, typed, symbols, core, request)
    }

    /// Authenticates and checks the whole request before consuming current policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let association = SourceUnaryCallerE1InhabitationAssociation::from_source(
            source, typed, symbols, core, request,
        )?;
        crate::policy::ProofPolicyEvaluator::new(policy.clone())
            .consume_object_inhabitation(association.result())?;
        Ok(Self { association })
    }

    /// Reauthenticates before mismatch refusal and reevaluates supplied current policy.
    /// Source/environment currentness remains caller-owned.
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        crate::policy::ProofPolicyEvaluator::new(policy.clone())
            .consume_object_inhabitation(self.association.result())?;
        Ok(true)
    }

    /// Associates the unchanged caller identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self.adopt_original_request(source, typed, symbols, core, request, policy)? {
            return Ok(None);
        }
        self.association
            .obligation_identity(source, typed, symbols, core, request)
    }
}

/// Freshly checks normal Kernel evidence for the clause-bearing caller inhabitation request.
/// The processed witness instance grants no whole-E1, currentness, status or reuse authority.
pub fn check_source_unary_caller_ensures_e1_inhabitation(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, _) = produce_source_unary_caller_ensures_e1_inhabitation_checked_wire(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision))
}

/// Associates untrusted wire with freshly checked caller ensures E1 inhabitation evidence.
/// Exact bytes grant no retained currentness or later authority.
pub fn consume_source_unary_caller_ensures_e1_inhabitation_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    wire: &[u8],
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, checked_wire, _, _) =
        produce_source_unary_caller_ensures_e1_inhabitation_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    if wire != checked_wire.as_slice() {
        return Err("algorithm.proof.caller_ensures_e1_inhabitation_wire_mismatch".to_owned());
    }
    Ok((result, decision))
}

/// Returns the actual result, decision and entire wire parsed and Kernel-checked in this call.
/// Exact bytes grant no additional authority.
pub fn produce_source_unary_caller_ensures_e1_inhabitation_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision, Vec<u8>), String> {
    let (result, decision, bytes, _) =
        produce_source_unary_caller_ensures_e1_inhabitation_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes))
}

/// Produces opaque caller ensures E1 inhabitation metadata and the exact same-call checked wire.
/// This grants no replay, currentness or publication authority.
pub fn produce_source_unary_caller_ensures_e1_inhabitation_trusted_metadata_with_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) =
        produce_source_unary_caller_ensures_e1_inhabitation_metadata(
            source, typed, symbols, core, request, policy,
        )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => {
            return Err(
                "algorithm.proof.invalid_caller_ensures_e1_inhabitation_trusted_metadata"
                    .to_owned(),
            );
        }
    };
    let trusted = crate::witness_store::TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    Ok((trusted, wire))
}

/// Returns fresh caller ensures evidence and optional same-call acceptance metadata.
/// Plain metadata and checked bytes grant no currentness or later authority.
pub fn produce_source_unary_caller_ensures_e1_inhabitation_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    let (result, decision, bytes, metadata, _) =
        produce_source_unary_caller_ensures_e1_inhabitation_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes, metadata))
}

/// Produces caller ensures evidence, exact checked wire and its owned handoff.
/// The retained local context grants no replay, currentness or later authority.
#[expect(
    clippy::type_complexity,
    reason = "Retain the same-call metadata tuple and owned handoff without a holder"
)]
pub fn produce_source_unary_caller_ensures_e1_inhabitation_checked_handoff(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_core::{
        control_flow::ObligationHandoffId,
        core_ir::{
            CoreFormulaKind, CoreNodeRef, CoreSourceRef, CoreTermKind, GeneratedFrom,
            GeneratedOriginKind, LocalProofOrProgramPath, NormalizedSemanticOrigin,
            ObligationSeedStatus,
        },
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_session::SessionIdAllocator;
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, KernelEvidenceFingerprint, KernelEvidenceHandoffInput,
            KernelEvidenceProfile, KernelFormulaPayload, KernelFormulaProjection,
            KernelGoalPolarity, KernelManifestEntry, build_kernel_evidence_handoff,
        },
        vc_ir::{
            AnchorCompleteness, AnchorIngredient, AnchorOwner, AnchorUnavailableReason,
            ContextEntryKind, GenerationSchemaVersion, HashMarker, ObligationAnchor,
            QuantifierKind, SeedAccounting, SeedOriginRef, SeedVcMapping, SeedVcRef, VcFormulaRef,
            VcGeneratedFormulaShape as Shape, VcIr, VcKind, VcModuleRef, VcProgramValue,
            VcProvenance, VcProvenancePhase, VcSchemaVersion, VcSet, VcSetParts, VcSourceRef,
            VcStatus,
        },
    };

    let native = NativeUnaryCallerE1Inhabitation::from_source_with_ensures(
        source, typed, symbols, core, request, policy,
    )?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_inhabitation_evidence".to_owned();
    let (identity, slice) = native
        .obligation_identity_with_ensures(source, typed, symbols, core, request, policy)?
        .ok_or_else(invalid)?;
    let (context, rows, witness) = native.association.descriptor();
    let [assumption, declaration] = context.entries() else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = assumption.formula else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = declaration.kind else {
        return Err(invalid());
    };
    let Shape::ProgramTypePredicate { subject, ty } = &rows[0].shape else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind,
        binders,
        body,
    } = &rows[1].shape
    else {
        return Err(invalid());
    };
    let CoreTermKind::Var(actual) = core.terms().get(*witness).ok_or_else(invalid)?.kind else {
        return Err(invalid());
    };
    let CoreFormulaKind::TypePred {
        subject: guarded,
        ty: guard_ty,
    } = &core.formulas().get(guard).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    // Validate the retained existential's exact witness substitution, independently of
    // ensures or normal return. The private goal is its object(a) instance, not E1.
    if *kind != QuantifierKind::Exists
        || binders.as_slice() != [declaration.id]
        || *body != VcFormulaRef::Generated(rows[0].id)
        || subject.var != binder
        || subject.definition.is_some()
        || ty.as_str() != "object"
        || *witness != request.actual
        || actual == binder
        || guard_ty.as_str() != "object"
        || core
            .terms()
            .get(*guarded)
            .is_none_or(|term| term.kind != CoreTermKind::Var(actual))
        || native.association.result().binder() != binder
        || native.association.result().context() != [guard]
    {
        return Err(invalid());
    }
    let algorithm = request.caller;
    let flow = *mizar_core::control_flow::build_control_flow_ir(core)
        .flow_map
        .get(&algorithm)
        .ok_or_else(invalid)?;

    let provenance = format!(
        "source-unary-caller-ensures-e1-inhabitation-evidence-v1;original={identity:?};slice={:?};substitution=result[0]->input[0]",
        slice.fingerprint(),
    );
    let provenance_row = VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: provenance.clone().into(),
        core: None,
    };
    let mut instance = rows[0].clone();
    instance.shape = Shape::ProgramTypePredicate {
        subject: VcProgramValue {
            var: actual,
            definition: None,
        },
        ty: ty.clone(),
    };
    let goal = VcFormulaRef::Generated(instance.id);
    let vc = VcId::new(0);
    let handoff_id = ObligationHandoffId::new(0);
    // These private processing identifiers claim no registry membership or currentness.
    let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        source_discharge_hex(identity.obligation_fingerprint().as_bytes()),
    ))
    .map_err(|_| invalid())?;
    let processed = VcSet::try_new(VcSetParts {
        schema_version: VcSchemaVersion::new("vc-v1"),
        snapshot,
        source: mizar_session::InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .map_err(|_| invalid())?,
        module: VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            core.module_id().package().as_str().len(),
            core.module_id().package().as_str(),
            core.module_id().path().as_str().len(),
            core.module_id().path().as_str()
        )),
        generated_formulas: vec![instance],
        vcs: vec![VcIr {
            id: vc,
            kind: VcKind::AlgorithmE1ResultInhabitation,
            source: VcSourceRef {
                // Bind this private derivation to canonical identity, independent of trivia.
                primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(algorithm),
                    kind: GeneratedOriginKind::TypePredicate,
                    key: identity.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-object-inhabitation".into(),
                }),
                related: Vec::new(),
            },
            seed: SeedVcRef {
                handoff: handoff_id,
            },
            anchor: ObligationAnchor {
                owner: AnchorOwner::Algorithm(algorithm),
                kind: VcKind::AlgorithmE1ResultInhabitation,
                local_path: LocalProofOrProgramPath::new(identity.obligation_anchor().as_str()),
                label: None,
                semantic_origin: NormalizedSemanticOrigin::new(
                    "checked-unary-caller-object-inhabitation",
                ),
                source_range: None,
                provenance: vec![provenance_row.clone()],
                source_shape_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed source shape"),
                },
                canonical_goal_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed goal"),
                },
                canonical_context_hash: HashMarker::Available(identity.local_context_fingerprint()),
                generation_schema_version: GenerationSchemaVersion::new(
                    "unary-caller-ensures-e1-inhabitation-evidence-v1",
                ),
                completeness: AnchorCompleteness::Incomplete {
                    missing: vec![
                        AnchorIngredient::SourceShapeHash,
                        AnchorIngredient::CanonicalGoalHash,
                    ],
                },
            },
            local_context: context.clone(),
            premises: Vec::new(),
            goal,
            proof_hint: None,
            status: VcStatus::Open,
            provenance: vec![provenance_row],
        }],
        seed_accounting: vec![SeedAccounting {
            handoff: handoff_id,
            origin: SeedOriginRef::FlowDerived { flow, algorithm },
            seed_status: ObligationSeedStatus::Active,
            mapping: SeedVcMapping::One { vc },
        }],
    })
    .map_err(|error| error.to_string())?;

    // Both projections are the authenticated object(a), with a canonical input
    // coordinate independent of Core IDs; the original existential remains raw.
    let frame = |tag: u8, subtype: u8, payload: Vec<u8>| -> Result<Vec<u8>, String> {
        let mut bytes = vec![tag, subtype];
        bytes.extend(
            u32::try_from(payload.len())
                .map_err(|_| invalid())?
                .to_be_bytes(),
        );
        bytes.extend(payload);
        Ok(bytes)
    };
    let mut atom = vec![4];
    atom.extend(1u32.to_be_bytes()); // object symbol
    atom.extend(1u32.to_be_bytes()); // arity
    atom.extend(1u32.to_be_bytes()); // argument count
    let mut canonical = atom.clone();
    atom.push(1);
    atom.extend(0u32.to_be_bytes()); // input variable
    canonical.extend(frame(1, 1, 0u32.to_be_bytes().to_vec())?);
    let mut formula_bytes = vec![1];
    formula_bytes.extend(atom);
    let mut digest = b"MIZAR_KERNEL_FORMULA\0".to_vec();
    digest.extend(frame(11, 1, frame(2, 4, canonical)?)?);
    let formula_payloads =
        [VcFormulaRef::Core(guard), goal].map(|formula_ref| KernelFormulaPayload {
            formula_ref,
            projection: KernelFormulaProjection {
                formula_fingerprint: KernelEvidenceFingerprint {
                    algorithm_id: 2,
                    digest: digest.clone(),
                },
                formula_bytes: formula_bytes.clone(),
                provenance_payload: provenance.as_bytes().to_vec(),
            },
        });
    let symbol_manifest = [KernelManifestEntry {
        entry_id: 1,
        payload: vec![4, 0, 0, 0, 1],
    }];
    let variable_manifest = [KernelManifestEntry {
        entry_id: 0,
        payload: 0u32.to_be_bytes().to_vec(),
    }];
    let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
        vc_set: &processed,
        vc,
        goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
        kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
        symbol_manifest: &symbol_manifest,
        variable_manifest: &variable_manifest,
        formula_payloads: &formula_payloads,
        imported_formula_payloads: &[],
        substitutions: &[],
        formula_context: None,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let bytes = handoff.encode_local_evidence(None).map_err(|_| invalid())?;
    let target = handoff.canonical_evidence().target_vc();
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject),
    );
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.inhabitation_evidence_parse:{error:?}"))?;
    let (result, actual_schema) = check_source_kernel_handoff(&handoff, &parsed, &invalid())?;
    if actual_schema.is_some_and(|schema| schema != policy.checker_schema_version()) {
        return Err("algorithm.proof.native_e1_policy_rejected".into());
    }
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let decision = ProofPolicyEvaluator::new(policy.clone())
        .evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = caller_ensures_prerequisite_metadata(
        &handoff,
        parsed.schema_version(),
        &result,
        &decision,
        policy,
    );
    Ok((result, decision, bytes, metadata, handoff))
}

/// Conjoins the three original caller ensures E1 prerequisites under current policy.
/// Currentness remains caller-owned; this introduces no symbol or later authority.
pub fn accept_source_unary_caller_ensures_e1(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<bool, String> {
    let typing = NativeUnaryCallerE1Typing::from_source_with_ensures(
        source, typed, symbols, core, request, policy,
    )?
    .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?;
    let single = NativeUnaryCallerE1SingleValuedness::from_source_with_ensures(
        source, typed, symbols, core, request, policy,
    )?
    .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?;
    let inhabitation = NativeUnaryCallerE1Inhabitation::from_source_with_ensures(
        source, typed, symbols, core, request, policy,
    )?
    .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?;
    Ok(typing && single && inhabitation)
}

/// Conjoins bounded caller ensures E1, E2 and E4 results under current policy.
/// Currentness remains caller-owned; this grants no symbol, status or later authority.
pub fn accept_source_unary_caller_ensures(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<bool, String> {
    let e1 = accept_source_unary_caller_ensures_e1(source, typed, symbols, core, request, policy)?;
    let e2 = NativeUnaryCallerE2::from_source(source, typed, symbols, core, request, policy)?
        .adopt_original_request(source, typed, symbols, core, request, policy)?;
    let e4 = NativeUnaryCallerE4Existential::from_source_with_ensures(
        source, typed, symbols, core, request, policy,
    )?
    .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?;
    Ok(e1 && e2 && e4)
}

/// Arena-local association of a complete authenticated caller E4 request and result.
/// Canonical identity grants no currentness, policy, adoption or status authority.
pub struct SourceUnaryCallerE4Association<'core> {
    request: mizar_core::elaborator::SourceUnaryChildCallRequest,
    descriptor: (
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 2],
    ),
    result: mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
}

impl<'core> SourceUnaryCallerE4Association<'core> {
    /// Retains the freshly authenticated clause-bearing caller descriptor and checked result.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        let (descriptor, result) =
            mizar_vc::generator::check_source_unary_child_call_caller_ensures_e4_result(
                source, typed, symbols, core, request,
            )?;
        Ok(Self {
            request: request.clone(),
            descriptor,
            result,
        })
    }

    /// Reauthenticates caller ensures before whole equality and exact arena matching.
    pub fn matches_source_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor =
            mizar_vc::generator::generate_source_unary_child_call_caller_ensures_e4_request(
                source, typed, symbols, core, request,
            )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.result.core()))
    }

    /// Obtains temporary genuine child evidence and retains the checked caller products.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<Self, String> {
        let (_, child) = mizar_vc::generator::check_source_unary_child_call_existential_result(
            source, typed, symbols, core, request,
        )?;
        let (descriptor, result) =
            mizar_vc::generator::check_source_unary_child_call_caller_e4_result(
                source, typed, symbols, core, request, &child,
            )?;
        Ok(Self {
            request: request.clone(),
            descriptor,
            result,
        })
    }

    /// Reauthenticates before whole request/descriptor equality and exact arena matching.
    pub fn matches_source(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<bool, String> {
        let descriptor = mizar_vc::generator::generate_source_unary_child_call_caller_e4_request(
            source, typed, symbols, core, request,
        )?;
        Ok(request == &self.request
            && descriptor == self.descriptor
            && std::ptr::eq(core, self.result.core()))
    }

    /// Associates canonical identity only after whole same-arena source matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_e4_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-e4-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-e4/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    /// Associates canonical identity only after whole same-arena caller ensures matching.
    /// The returned raw slice grants no currentness, policy, adoption or cache authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.matches_source_with_ensures(source, typed, symbols, core, request)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_caller_ensures_e4_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-caller-ensures-e4-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e4/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }

    /// Complete original caller/callee request, including Apply and result-slot joins.
    #[must_use]
    pub const fn request(&self) -> &mizar_core::elaborator::SourceUnaryChildCallRequest {
        &self.request
    }

    /// Complete original caller context and formula rows.
    #[must_use]
    pub const fn descriptor(
        &self,
    ) -> &(
        mizar_vc::vc_ir::LocalContext,
        [mizar_vc::vc_ir::VcGeneratedFormula; 2],
    ) {
        &self.descriptor
    }

    /// Opaque caller result checked on the same immutable Core as the retained request.
    #[must_use]
    pub const fn result(&self) -> &mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core> {
        &self.result
    }
}

/// Consumes a freshly authenticated clause-bearing caller under the supplied current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_ensures_e4_existential<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(SourceUnaryCallerE4Association<'core>, PolicyFingerprint), String> {
    let association = SourceUnaryCallerE4Association::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != association.result().checker_schema_version()
    {
        return Err("algorithm.proof.unary_caller_e4_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Consumes a freshly authenticated caller E4 association under the supplied current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_caller_e4_existential<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(SourceUnaryCallerE4Association<'core>, PolicyFingerprint), String> {
    let association =
        SourceUnaryCallerE4Association::from_source(source, typed, symbols, core, request)?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != association.result().checker_schema_version()
    {
        return Err("algorithm.proof.unary_caller_e4_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Consumes a freshly authenticated child association under the supplied current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_unary_child_call_existential<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(SourceUnaryChildCallAssociation<'core>, PolicyFingerprint), String> {
    let association =
        SourceUnaryChildCallAssociation::from_source(source, typed, symbols, core, request)?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != association.result().checker_schema_version()
    {
        return Err("algorithm.proof.unary_child_policy_rejected".to_owned());
    }
    Ok((association, policy.policy_fingerprint()))
}

/// Checks only the authenticated caller ensures E4 through normal Kernel evidence.
/// The original existential and raw identity/slice remain unchanged.
pub fn check_source_unary_caller_ensures_e4(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, _) = produce_source_unary_caller_ensures_e4_checked_wire(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision))
}

/// Associates untrusted wire with freshly checked caller ensures E4 evidence.
/// Exact bytes grant no retained currentness or later authority.
pub fn consume_source_unary_caller_ensures_e4_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    wire: &[u8],
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, checked_wire, _, _) =
        produce_source_unary_caller_ensures_e4_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    if wire != checked_wire.as_slice() {
        return Err("algorithm.proof.caller_ensures_e4_wire_mismatch".to_owned());
    }
    Ok((result, decision))
}

/// Produces the actual caller ensures E4 result, decision and exact checked wire.
/// These same-call bytes grant no replay, currentness or publication authority.
pub fn produce_source_unary_caller_ensures_e4_checked_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision, Vec<u8>), String> {
    let (result, decision, bytes, _) = produce_source_unary_caller_ensures_e4_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((result, decision, bytes))
}

/// Associates a caller ensures E4 file with a freshly produced source draft.
/// Snapshot provenance grants no retained currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E4 inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e4_witness_file(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<crate::witness_store::ProofWitnessStagedRef, String> {
    let (_, _, draft) = produce_source_unary_caller_ensures_e4_witness_draft(
        source,
        typed,
        symbols,
        core,
        request,
        policy,
        snapshot,
        read.path.as_str(),
    )?;
    draft.stage_source_unary_caller_ensures_e4_file(read, expected)
}

/// Retains fresh caller E4 status and its staged FILE, granting publication eligibility only.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E4 inputs plus snapshot, file read and reference"
)]
pub fn consume_source_unary_caller_ensures_e4_witness_file_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    read: &mizar_artifact::store::PublishedArtifactRead,
    expected: &mizar_artifact::proof_witness::ProofWitnessRef,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessStagedRef,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus},
        registration_summary::ArtifactHashClass,
    };

    let (mut projection, slice, draft) = produce_source_unary_caller_ensures_e4_witness_draft(
        source,
        typed,
        symbols,
        core,
        request,
        policy,
        snapshot,
        read.path.as_str(),
    )?;
    let staged = draft.stage_source_unary_caller_ensures_e4_file(read, expected)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e4_file_status".to_owned();
    let reference = staged.artifact_reference_candidate().ok_or_else(invalid)?;
    let provenance = staged.provenance();
    let reuse = projection.reuse_metadata();
    if projection.selected_class != ProofWinnerClass::DischargedBuiltin
        || projection.projected_status != ProjectedProofStatus::Accepted
        || staged.selected_class() != projection.selected_class
        || staged.payload_schema().family()
            != "mizar-proof/source-unary-caller-ensures-e4-witness-file"
        || staged.payload_schema().version() != SchemaVersion::new(1, 0)
        || !staged.payload_schema().canonical_bytes_required()
        || reference.schema_version != SchemaVersion::new(3, 0)
        || reference.proof_status != ProofStatus::DischargedBuiltin
        || reference.evidence_kind != EvidenceKind::FormulaSubstitutionKernelEvidence
        || staged.obligation_fingerprint().class != ArtifactHashClass::Interface
        || staged.obligation_fingerprint().schema_family
            != "mizar-proof/source-unary-caller-ensures-e4-original-obligation"
        || staged.obligation_fingerprint().schema_version != SchemaVersion::new(1, 0)
        || projection.obligation_id != staged.obligation_id()
        || reuse.obligation_fingerprint() != staged.obligation_fingerprint().digest
        || reuse.obligation_anchor() != staged.obligation_anchor()
        || reuse.selected_evidence_hash() != Some(staged.selected_evidence_hash())
        || reuse.selected_proof_witness_hash().is_some()
        || reuse.selected_candidate_id() != Some(provenance.selected_candidate_id())
        || provenance.kernel_evidence_origin() != KernelEvidenceOrigin::BuiltinDischarge
        || reuse.vc_fingerprint() != provenance.target_vc_fingerprint()
        || reuse.dependency_slice_fingerprint() != provenance.dependency_slice_fingerprint()
        || reuse.policy_fingerprint().hash() != provenance.verifier_policy_fingerprint()
        || provenance.accepted_result_hash() != Some(staged.selected_evidence_hash())
        || projection.trusted_used_axioms.as_ref() != provenance.trusted_used_axioms_ref()
        || reuse.trusted_used_axioms_hash() != provenance.trusted_used_axiom_ref_hash()
    {
        return Err(invalid());
    }
    projection.artifact_publication =
        ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted);
    projection.accepted_witness_obligation_id = Some(projection.obligation_id.clone());
    Ok((projection, slice, staged))
}

/// Produces an unpublished caller ensures E4 draft with its original projection/slice.
/// Snapshot provenance is metadata and grants no currentness or later authority.
#[expect(
    clippy::too_many_arguments,
    reason = "Existing E4 inputs plus snapshot and path"
)]
pub fn produce_source_unary_caller_ensures_e4_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
    snapshot: &mizar_session::BuildSnapshot,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};

    use crate::{
        selection::{
            ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
            merge_artifact_proof_selections, select_winner,
        },
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };

    let invalid = || "algorithm.proof.invalid_caller_ensures_e4_witness_draft".to_owned();
    let association = SourceUnaryCallerE4Association::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) = produce_source_unary_caller_ensures_e4_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err(invalid()),
    };
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e4-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(
        id,
        &KernelPolicyInput::from_kernel_result(&result, origin),
    )
    .ok_or_else(invalid)?;
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-unary-caller-ensures-e4-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-unary-caller-ensures-e4-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-unary-caller-ensures-e4-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Produces opaque caller ensures E4 metadata and the exact same-call checked wire.
/// This grants no replay, currentness or publication authority.
pub fn produce_source_unary_caller_ensures_e4_trusted_metadata_with_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, wire, metadata) = produce_source_unary_caller_ensures_e4_metadata(
        source, typed, symbols, core, request, policy,
    )?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err("algorithm.proof.invalid_caller_ensures_e4_trusted_metadata".to_owned()),
    };
    let trusted = crate::witness_store::TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    Ok((trusted, wire))
}

/// Produces caller ensures E4 evidence and optional same-call acceptance metadata.
/// Plain metadata and checked bytes grant no currentness or later authority.
pub fn produce_source_unary_caller_ensures_e4_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    let (result, decision, bytes, metadata, _) =
        produce_source_unary_caller_ensures_e4_checked_handoff(
            source, typed, symbols, core, request, policy,
        )?;
    Ok((result, decision, bytes, metadata))
}

/// Produces caller ensures E4 metadata, exact checked wire and its owned handoff.
/// The retained local context grants no replay, currentness or later authority.
#[expect(
    clippy::type_complexity,
    reason = "Retain the same-call metadata tuple and owned handoff without a holder"
)]
pub fn produce_source_unary_caller_ensures_e4_checked_handoff(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };
    use mizar_core::{
        control_flow::ObligationHandoffId,
        core_ir::{
            CoreFormulaKind, CoreNodeRef, CoreSourceRef, CoreTermKind, GeneratedFrom,
            GeneratedOriginKind, LocalProofOrProgramPath, NormalizedSemanticOrigin,
            ObligationSeedStatus,
        },
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_session::SessionIdAllocator;
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, KernelEvidenceFingerprint, KernelEvidenceHandoffInput,
            KernelEvidenceProfile, KernelFormulaPayload, KernelFormulaProjection,
            KernelGoalPolarity, KernelManifestEntry, build_kernel_evidence_handoff,
        },
        vc_ir::{
            AnchorCompleteness, AnchorIngredient, AnchorOwner, AnchorUnavailableReason,
            ContextEntryKind, GenerationSchemaVersion, HashMarker, ObligationAnchor,
            QuantifierKind, SeedAccounting, SeedOriginRef, SeedVcMapping, SeedVcRef, VcFormulaRef,
            VcGeneratedFormulaShape as Shape, VcIr, VcKind, VcModuleRef, VcProgramValue,
            VcProvenance, VcProvenancePhase, VcSchemaVersion, VcSet, VcSetParts, VcSourceRef,
            VcStatus,
        },
    };
    let native = NativeUnaryCallerE4Existential::from_source_with_ensures(
        source, typed, symbols, core, request, policy,
    )?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e4_evidence".to_owned();
    let (identity, slice) = native
        .obligation_identity_with_ensures(source, typed, symbols, core, request, policy)?
        .ok_or_else(invalid)?;
    let (context, rows) = native.association.descriptor();
    let [assumption, declaration] = context.entries() else {
        return Err(invalid());
    };
    let Some(VcFormulaRef::Core(guard)) = assumption.formula else {
        return Err(invalid());
    };
    let ContextEntryKind::BinderDeclaration { var: binder, .. } = declaration.kind else {
        return Err(invalid());
    };
    let Shape::AlgorithmReturns {
        algorithm,
        flow,
        statement,
        input,
        result,
    } = rows[0].shape
    else {
        return Err(invalid());
    };
    let Shape::Quantified {
        kind,
        binders,
        body,
    } = &rows[1].shape
    else {
        return Err(invalid());
    };
    let checked = native.association.result();
    let actual = input.var;
    let CoreFormulaKind::TypePred {
        subject: guarded,
        ty,
    } = &core.formulas().get(guard).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    // Native construction already authenticates the ordered ensures equality.
    // Only its exact positive existential witness authorizes this private instance.
    if *kind != QuantifierKind::Exists
        || binders.as_slice() != [declaration.id]
        || *body != VcFormulaRef::Generated(rows[0].id)
        || algorithm != request.caller
        || statement != request.statement
        || input.definition.is_some()
        || result.var != binder
        || result.definition.is_some()
        || actual == binder
        || checked.target()
            != (
                algorithm,
                flow,
                statement,
                (input.var, input.definition),
                (result.var, result.definition),
            )
        || checked.witness() != request.actual
        || checked.context() != [guard]
        || !std::ptr::eq(core, checked.core())
        || ty.as_str() != "object"
        || [(checked.witness(), actual), (*guarded, actual)]
            .into_iter()
            .any(|(term, var)| {
                core.terms()
                    .get(term)
                    .is_none_or(|term| term.kind != CoreTermKind::Var(var))
            })
    {
        return Err(invalid());
    }
    let provenance = format!(
        "source-unary-caller-ensures-e4-evidence-v1;original={identity:?};slice={:?};substitution=result[0]->input[0]",
        slice.fingerprint(),
    );
    let provenance_row = VcProvenance {
        phase: VcProvenancePhase::Generator,
        key: provenance.clone().into(),
        core: None,
    };
    let mut instance = rows[0].clone();
    let witness = VcProgramValue {
        var: actual,
        definition: None,
    };
    instance.shape = Shape::ProgramEquals {
        left: witness,
        right: witness,
    };
    let goal = VcFormulaRef::Generated(instance.id);
    let vc = VcId::new(0);
    let handoff_id = ObligationHandoffId::new(0);
    // These private processing identifiers claim no registry membership or currentness.
    let snapshot = mizar_session::BuildSnapshotId::from_published_schema_str(&format!(
        "mizar-session-build-snapshot-v1:{}",
        source_discharge_hex(identity.obligation_fingerprint().as_bytes()),
    ))
    .map_err(|_| invalid())?;
    let processed = VcSet::try_new(VcSetParts {
        schema_version: VcSchemaVersion::new("vc-v1"),
        snapshot,
        source: mizar_session::InMemorySessionIdAllocator::new()
            .next_source_id(snapshot)
            .map_err(|_| invalid())?,
        module: VcModuleRef::new(format!(
            "package={}:{};module={}:{}",
            core.module_id().package().as_str().len(),
            core.module_id().package().as_str(),
            core.module_id().path().as_str().len(),
            core.module_id().path().as_str()
        )),
        generated_formulas: vec![instance],
        vcs: vec![VcIr {
            id: vc,
            kind: VcKind::AlgorithmE4NormalReturn,
            source: VcSourceRef {
                // Bind this private derivation to canonical identity, independent of trivia.
                primary: CoreSourceRef::generated(GeneratedFrom {
                    owner: CoreNodeRef::Algorithm(algorithm),
                    kind: GeneratedOriginKind::TypePredicate,
                    key: identity.obligation_anchor().as_str().into(),
                    reason: "checked-unary-caller-existential".into(),
                }),
                related: Vec::new(),
            },
            seed: SeedVcRef {
                handoff: handoff_id,
            },
            anchor: ObligationAnchor {
                owner: AnchorOwner::Algorithm(algorithm),
                kind: VcKind::AlgorithmE4NormalReturn,
                local_path: LocalProofOrProgramPath::new(identity.obligation_anchor().as_str()),
                label: None,
                semantic_origin: NormalizedSemanticOrigin::new("checked-unary-caller-existential"),
                source_range: None,
                provenance: vec![provenance_row.clone()],
                source_shape_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed source shape"),
                },
                canonical_goal_hash: HashMarker::Unavailable {
                    reason: AnchorUnavailableReason::new("private processed goal"),
                },
                canonical_context_hash: HashMarker::Available(identity.local_context_fingerprint()),
                generation_schema_version: GenerationSchemaVersion::new(
                    "unary-caller-ensures-e4-evidence-v1",
                ),
                completeness: AnchorCompleteness::Incomplete {
                    missing: vec![
                        AnchorIngredient::SourceShapeHash,
                        AnchorIngredient::CanonicalGoalHash,
                    ],
                },
            },
            local_context: context.clone(),
            premises: Vec::new(),
            goal,
            proof_hint: None,
            status: VcStatus::Open,
            provenance: vec![provenance_row],
        }],
        seed_accounting: vec![SeedAccounting {
            handoff: handoff_id,
            origin: SeedOriginRef::FlowDerived { flow, algorithm },
            seed_status: ObligationSeedStatus::Active,
            mapping: SeedVcMapping::One { vc },
        }],
    })
    .map_err(|error| error.to_string())?;
    // Encode the retained object(a) context and exact private a=a instance using
    // canonical input coordinate zero; the original existential stays raw.
    let frame = |tag: u8, subtype: u8, payload: Vec<u8>| -> Result<Vec<u8>, String> {
        let length = u32::try_from(payload.len()).map_err(|_| invalid())?;
        let mut bytes = vec![tag, subtype];
        bytes.extend(length.to_be_bytes());
        bytes.extend(payload);
        Ok(bytes)
    };
    let mut formula_payloads = Vec::new();
    for (formula_ref, kind, symbol, variables) in [
        (VcFormulaRef::Core(guard), 4, 1u32, vec![0u32]),
        (goal, 3, 0, vec![0, 0]),
    ] {
        let arity = u32::try_from(variables.len()).map_err(|_| invalid())?;
        let mut atom = vec![kind];
        atom.extend(symbol.to_be_bytes());
        atom.extend(arity.to_be_bytes());
        atom.extend(arity.to_be_bytes());
        let mut canonical = atom.clone();
        for variable in variables {
            atom.push(1);
            atom.extend(variable.to_be_bytes());
            canonical.extend(frame(1, 1, variable.to_be_bytes().to_vec())?);
        }
        let mut formula_bytes = vec![1];
        formula_bytes.extend(atom);
        let mut digest = b"MIZAR_KERNEL_FORMULA\0".to_vec();
        digest.extend(frame(11, 1, frame(2, kind, canonical)?)?);
        formula_payloads.push(KernelFormulaPayload {
            formula_ref,
            projection: KernelFormulaProjection {
                formula_fingerprint: KernelEvidenceFingerprint {
                    algorithm_id: 2,
                    digest,
                },
                formula_bytes,
                provenance_payload: provenance.as_bytes().to_vec(),
            },
        });
    }
    let symbol_manifest = [0, 1].map(|id| KernelManifestEntry {
        entry_id: id,
        payload: vec![3 + id as u8, 0, 0, 0, id as u8],
    });
    let variable_manifest = [KernelManifestEntry {
        entry_id: 0,
        payload: 0u32.to_be_bytes().to_vec(),
    }];
    let handoff = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
        vc_set: &processed,
        vc,
        goal_polarity: KernelGoalPolarity::AssertFalseForRefutation,
        kernel_profile: KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject),
        symbol_manifest: &symbol_manifest,
        variable_manifest: &variable_manifest,
        formula_payloads: &formula_payloads,
        imported_formula_payloads: &[],
        substitutions: &[],
        formula_context: None,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    // Equality schema 1: instance 1, equality symbol 0, input variable 0.
    let reflexivity = [vec![0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0]];
    let bytes = handoff
        .encode_local_evidence(Some(&reflexivity))
        .map_err(|_| invalid())?;
    let target = handoff.canonical_evidence().target_vc();
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject),
    );
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.e4_evidence_parse:{error:?}"))?;
    let (result, actual_schema) = check_source_kernel_handoff(&handoff, &parsed, &invalid())?;
    if actual_schema.is_some_and(|schema| schema != policy.checker_schema_version()) {
        return Err("algorithm.proof.unary_caller_e4_policy_rejected".into());
    }
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let accepted = input.accepted_evidence_hash();
    let polarity = input.accepted_goal_polarity();
    let decision = ProofPolicyEvaluator::new(policy.clone())
        .evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin
        && result.status() == KernelCheckStatus::Accepted
        && !result.policy_taint()
        && result.evidence_check_kind()
            == Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
        && polarity == Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        accepted
            .zip(handoff.local_evidence_component_hashes().ok())
            .map(|(accepted, components)| {
                let [
                    kernel_profile_fingerprint,
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                ] = [
                    ("profile", components[0]),
                    ("formula", components[1]),
                    ("substitutions", components[2]),
                    ("provenance", components[3]),
                ]
                .map(|(kind, digest)| ArtifactHashRef {
                    class: ArtifactHashClass::Interface,
                    schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
                    schema_version: SchemaVersion::new(1, 0),
                    digest,
                });
                KernelAcceptanceMetadata {
                    kernel_profile_fingerprint,
                    verifier_policy_fingerprint: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/verifier-policy".into(),
                        schema_version: SchemaVersion::new(policy.schema_version(), 0),
                        digest: policy.policy_fingerprint().hash(),
                    },
                    checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
                    evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
                    target_binding_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: handoff.canonical_hash(),
                    },
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                    formula_context_hash: None,
                    accepted_result_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/kernel-accepted-evidence".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: accepted,
                    },
                }
            })
    } else {
        None
    };
    Ok((result, decision, bytes, metadata, handoff))
}

/// Selects freshly checked caller ensures E1 typing evidence under the current policy.
/// Selection data leaves the original prerequisite and later authority unchanged.
pub fn select_source_unary_caller_ensures_e1_typing(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let (result, decision) =
        check_source_unary_caller_ensures_e1_typing(source, typed, symbols, core, request, policy)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_typing_selection".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e1-typing-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Selects freshly checked caller ensures E1 single-valuedness evidence under the current policy.
/// Selection data leaves the original prerequisite and later authority unchanged.
pub fn select_source_unary_caller_ensures_e1_single_valuedness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let (result, decision) = check_source_unary_caller_ensures_e1_single_valuedness(
        source, typed, symbols, core, request, policy,
    )?;
    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_single_valuedness_selection".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e1-single-valuedness-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Selects freshly checked caller ensures E1 inhabitation evidence under the current policy.
/// Selection data leaves the original prerequisite and later authority unchanged.
pub fn select_source_unary_caller_ensures_e1_inhabitation(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let (result, decision) = check_source_unary_caller_ensures_e1_inhabitation(
        source, typed, symbols, core, request, policy,
    )?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_inhabitation_selection".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e1-inhabitation-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Selects freshly checked caller ensures E2 evidence under the current policy.
/// Selection data leaves the original prerequisite and later authority unchanged.
pub fn select_source_unary_caller_ensures_e2(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let (result, decision) =
        check_source_unary_caller_ensures_e2(source, typed, symbols, core, request, policy)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e2_selection".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e2-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Selects freshly checked caller ensures E4 evidence under the current policy.
/// Selection data leaves the original existential and later authority unchanged.
pub fn select_source_unary_caller_ensures_e4(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let (result, decision) =
        check_source_unary_caller_ensures_e4(source, typed, symbols, core, request, policy)?;
    let invalid = || "algorithm.proof.invalid_caller_ensures_e4_selection".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-unary-caller-ensures-e4-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Projects freshly selected caller ensures E1 typing with its full original raw slice.
pub fn project_source_unary_caller_ensures_e1_typing_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_typing_status".to_owned();
    let association = SourceUnaryCallerE1TypingAssociation::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let selection = select_source_unary_caller_ensures_e1_typing(
        source, typed, symbols, core, request, policy,
    )?;
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects freshly selected caller ensures E1 single-valuedness with its full original raw slice.
pub fn project_source_unary_caller_ensures_e1_single_valuedness_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let invalid =
        || "algorithm.proof.invalid_caller_ensures_e1_single_valuedness_status".to_owned();
    let association = SourceUnaryCallerE1SingleValuednessAssociation::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let selection = select_source_unary_caller_ensures_e1_single_valuedness(
        source, typed, symbols, core, request, policy,
    )?;
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects freshly selected caller ensures E1 inhabitation with its full original raw slice.
pub fn project_source_unary_caller_ensures_e1_inhabitation_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let invalid = || "algorithm.proof.invalid_caller_ensures_e1_inhabitation_status".to_owned();
    let association = SourceUnaryCallerE1InhabitationAssociation::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let selection = select_source_unary_caller_ensures_e1_inhabitation(
        source, typed, symbols, core, request, policy,
    )?;
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects freshly selected caller ensures E2 with its full original raw slice.
pub fn project_source_unary_caller_ensures_e2_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let invalid = || "algorithm.proof.invalid_caller_ensures_e2_status".to_owned();
    let association =
        SourceUnaryCallerE2Association::from_source(source, typed, symbols, core, request)?;
    let (identity, slice) = association
        .obligation_identity(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let selection =
        select_source_unary_caller_ensures_e2(source, typed, symbols, core, request, policy)?;
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects freshly selected caller ensures E4 with its full original raw slice.
pub fn project_source_unary_caller_ensures_e4_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let invalid = || "algorithm.proof.invalid_caller_ensures_e4_status".to_owned();
    let association = SourceUnaryCallerE4Association::from_source_with_ensures(
        source, typed, symbols, core, request,
    )?;
    let (identity, slice) = association
        .obligation_identity_with_ensures(source, typed, symbols, core, request)?
        .ok_or_else(invalid)?;
    let selection =
        select_source_unary_caller_ensures_e4(source, typed, symbols, core, request, policy)?;
    let merged =
        merge_artifact_proof_selections([], [VcProofSelection::new(slice.vc(), selection)])
            .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects typing, single-valuedness, inhabitation, E2 and E4 in fixed tuple positions.
/// Returns whole original projection/slice pairs atomically, preserving the first error.
#[expect(
    clippy::type_complexity,
    reason = "Retain five whole role pairs without a holder or identity remapping"
)]
pub fn project_source_unary_caller_ensures_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    typed: &mizar_checker::typed_ast::TypedAst,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
    policy: &VerifierPolicy,
) -> Result<
    (
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
        ),
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
        ),
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
        ),
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
        ),
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
        ),
    ),
    String,
> {
    let typing = project_source_unary_caller_ensures_e1_typing_status(
        source, typed, symbols, core, request, policy,
    )?;
    let single = project_source_unary_caller_ensures_e1_single_valuedness_status(
        source, typed, symbols, core, request, policy,
    )?;
    let inhabitation = project_source_unary_caller_ensures_e1_inhabitation_status(
        source, typed, symbols, core, request, policy,
    )?;
    let e2 = project_source_unary_caller_ensures_e2_status(
        source, typed, symbols, core, request, policy,
    )?;
    let e4 = project_source_unary_caller_ensures_e4_status(
        source, typed, symbols, core, request, policy,
    )?;
    Ok((typing, single, inhabitation, e2, e4))
}

/// Native positive evidence for only the complete original caller E4 existential.
/// It grants no generic evidence, status or reuse authority.
pub struct NativeUnaryCallerE4Existential<'core> {
    association: SourceUnaryCallerE4Association<'core>,
}

impl<'core> NativeUnaryCallerE4Existential<'core> {
    /// Retains the whole authenticated clause-bearing caller under supplied policy.
    pub fn from_source_with_ensures(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) = consume_source_unary_caller_ensures_e4_existential(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(Self { association })
    }

    /// Authenticates caller ensures before arena matching and current-policy adoption.
    /// Source/environment/filesystem currentness remains caller-owned.
    pub fn adopt_original_request_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source_with_ensures(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.association.result().checker_schema_version()
        {
            return Err("algorithm.proof.unary_caller_e4_policy_rejected".to_owned());
        }
        Ok(true)
    }

    /// Authenticates and retains the whole caller association under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) = consume_source_unary_caller_e4_existential(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(Self { association })
    }

    /// True adopts only this original caller existential under the current policy.
    /// Source/environment/filesystem currentness remains caller-owned.
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.association.result().checker_schema_version()
        {
            return Err("algorithm.proof.unary_caller_e4_policy_rejected".to_owned());
        }
        Ok(true)
    }

    /// Associates the unchanged caller ensures identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity_with_ensures(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self
            .adopt_original_request_with_ensures(source, typed, symbols, core, request, policy)?
        {
            return Ok(None);
        }
        self.association
            .obligation_identity_with_ensures(source, typed, symbols, core, request)
    }

    /// Associates the unchanged caller identity only after adoption under current policy.
    /// The whole raw slice grants no currentness, status or cache reuse authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        if !self.adopt_original_request(source, typed, symbols, core, request, policy)? {
            return Ok(None);
        }
        self.association
            .obligation_identity(source, typed, symbols, core, request)
    }
}

/// Native positive evidence for only the complete original unary child existential.
/// It grants no caller E4, generic evidence, status or reuse authority.
pub struct NativeUnaryChildCallExistential<'core> {
    association: SourceUnaryChildCallAssociation<'core>,
}

impl<'core> NativeUnaryChildCallExistential<'core> {
    /// Authenticates and retains the whole child association under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (association, _) = consume_source_unary_child_call_existential(
            source, typed, symbols, core, request, policy,
        )?;
        Ok(Self { association })
    }

    /// True adopts only this original child existential under the current policy.
    /// Source/environment/filesystem currentness remains caller-owned.
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        if !self
            .association
            .matches_source(source, typed, symbols, core, request)?
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.association.result().checker_schema_version()
        {
            return Err("algorithm.proof.unary_child_policy_rejected".to_owned());
        }
        Ok(true)
    }

    /// Associates canonical identity only after original-request adoption under current policy.
    /// The returned raw slice grants no caller-return, status or cache reuse authority.
    pub fn obligation_identity(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        typed: &mizar_checker::typed_ast::TypedAst,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        request: &mizar_core::elaborator::SourceUnaryChildCallRequest,
        policy: &VerifierPolicy,
    ) -> Result<
        Option<(
            ProofObligationIdentity,
            mizar_vc::dependency_slice::DependencySlice,
        )>,
        String,
    > {
        use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

        if !self.adopt_original_request(source, typed, symbols, core, request, policy)? {
            return Ok(None);
        }
        let (vc, goal, context, slice) =
            mizar_vc::dependency_slice::source_unary_child_call_canonical_inputs(
                source, typed, symbols, core, request,
            )?;
        let anchor = ObligationAnchor::new(format!(
            "source-unary-child-candidate-anchor-v1:{}",
            source_discharge_hex(vc.as_bytes()),
        ))
        .map_err(|error| error.to_string())?;
        let obligation = CanonicalJson::object(
            [
                ("obligation_anchor", anchor.as_str().to_owned()),
                ("vc_fingerprint", source_discharge_hex(vc.as_bytes())),
                ("canonical_goal_hash", source_discharge_hex(goal.as_bytes())),
                (
                    "local_context_fingerprint",
                    source_discharge_hex(context.as_bytes()),
                ),
                (
                    "vc_local_dependency_slice_fingerprint",
                    source_discharge_hex(slice.fingerprint().hash().as_bytes()),
                ),
            ]
            .map(|(key, value)| (key, CanonicalJson::string(value))),
        )
        .map_err(|error| error.to_string())?;
        let fingerprint = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/source-unary-child/obligation",
            SchemaVersion::new(1, 0),
        )
        .hash(&obligation, &[]);
        let identity = ProofObligationIdentity::new(
            anchor.as_str().to_owned(),
            anchor,
            fingerprint,
            vc,
            context,
            slice.fingerprint().hash(),
        )
        .map_err(|error| error.to_string())?;
        Ok(Some((identity, slice)))
    }
}

/// Associates the original E4 request identity and raw slice with its same-call Kernel result.
/// Currentness remains caller-owned; this grants no policy, adoption or reuse authority.
pub fn check_source_algorithm_e4_existential<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
    ),
    String,
> {
    let (descriptor, result) = mizar_vc::generator::check_source_algorithm_e4_existential_result(
        source,
        check,
        symbols,
        core,
        snapshot,
        &mizar_vc::vc_ir::GenerationSchemaVersion::new("mizar-vc-generation-vc53-direct-return-v1"),
        &mizar_vc::vc_ir::VcSchemaVersion::new("mizar-vc-vcset-vc53-direct-return-v1"),
        vc_id,
    )?;
    let (identity, slice) = source_algorithm_direct_return_obligation_identity(
        source, check, symbols, snapshot, vc_id,
    )?;
    if descriptor.5 != slice {
        return Err("algorithm.proof.invalid_direct_return_request".to_owned());
    }
    Ok((identity, slice, result))
}

/// Consumes the same-call E4 association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_algorithm_e4_existential<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
        PolicyFingerprint,
    ),
    String,
> {
    let (identity, slice, result) =
        check_source_algorithm_e4_existential(source, check, symbols, core, snapshot, vc_id)?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != result.checker_schema_version()
    {
        return Err("algorithm.proof.native_e4_policy_rejected".to_owned());
    }
    Ok((identity, slice, result, policy.policy_fingerprint()))
}

/// Native positive evidence for only the original E4 normal-return existential.
/// It cannot be used as generic proof evidence or a status/reuse authorization.
pub struct NativeE4NormalReturn<'core> {
    identity: ProofObligationIdentity,
    slice: mizar_vc::dependency_slice::DependencySlice,
    result: mizar_kernel::checker::AlgorithmReturnsExistentialCheck<'core>,
    snapshot: mizar_session::BuildSnapshotId,
}

impl<'core> NativeE4NormalReturn<'core> {
    /// Authenticates and checks the selected original request under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (identity, slice, result, _) = consume_source_algorithm_e4_existential(
            source, check, symbols, core, snapshot, vc_id, policy,
        )?;
        Ok(Self {
            identity,
            slice,
            result,
            snapshot,
        })
    }

    /// True adopts only this genuine original request's normal-return existential.
    /// Re-evaluates supplied current policy; currentness remains caller-owned.
    #[expect(
        clippy::too_many_arguments,
        reason = "authenticates the complete original request"
    )]
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        let (identity, slice) = source_algorithm_direct_return_obligation_identity(
            source, check, symbols, snapshot, vc_id,
        )?;
        if identity != self.identity
            || slice != self.slice
            || snapshot != self.snapshot
            || !std::ptr::eq(core, self.result.core())
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.result.checker_schema_version()
        {
            return Err("algorithm.proof.native_e4_policy_rejected".to_owned());
        }
        Ok(true)
    }
}

/// Consumes a genuine positive E1 result with its original identity and current policy.
/// This grants no selection, adoption, status, evidence or reuse authority.
pub fn check_source_algorithm_e1_inhabitation<'core>(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &'core mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        mizar_kernel::checker::ObjectInhabitationCheck<'core>,
        PolicyFingerprint,
    ),
    String,
> {
    let (descriptor, result) = mizar_vc::generator::check_source_algorithm_e1_inhabitation_result(
        source,
        check,
        symbols,
        core,
        snapshot,
        &mizar_vc::vc_ir::GenerationSchemaVersion::new("mizar-vc-generation-vc53-direct-return-v1"),
        &mizar_vc::vc_ir::VcSchemaVersion::new("mizar-vc-vcset-vc53-direct-return-v1"),
        vc_id,
    )?;
    let (identity, slice) = source_algorithm_direct_return_obligation_identity(
        source, check, symbols, snapshot, vc_id,
    )?;
    if descriptor.4 != slice {
        return Err("algorithm.proof.invalid_direct_return_request".to_owned());
    }
    let fingerprint = crate::policy::ProofPolicyEvaluator::new(policy.clone())
        .consume_object_inhabitation(&result)?;
    Ok((identity, slice, result, fingerprint))
}

/// Native positive evidence for only the original E1 inhabitation obligation.
/// It cannot be used as generic proof evidence or a status/reuse authorization.
pub struct NativeE1Inhabitation<'core> {
    identity: ProofObligationIdentity,
    slice: mizar_vc::dependency_slice::DependencySlice,
    result: mizar_kernel::checker::ObjectInhabitationCheck<'core>,
    snapshot: mizar_session::BuildSnapshotId,
}

impl<'core> NativeE1Inhabitation<'core> {
    /// Authenticates and checks the selected original request under supplied policy.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (identity, slice, result, _) = check_source_algorithm_e1_inhabitation(
            source, check, symbols, core, snapshot, vc_id, policy,
        )?;
        Ok(Self {
            identity,
            slice,
            result,
            snapshot,
        })
    }

    /// True adopts only this genuine original request's inhabitation obligation.
    /// Re-evaluates supplied current policy; currentness remains caller-owned.
    #[expect(
        clippy::too_many_arguments,
        reason = "authenticates the complete original request"
    )]
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        let (identity, slice) = source_algorithm_direct_return_obligation_identity(
            source, check, symbols, snapshot, vc_id,
        )?;
        if identity != self.identity
            || slice != self.slice
            || snapshot != self.snapshot
            || !std::ptr::eq(core, self.result.core())
        {
            return Ok(false);
        }
        crate::policy::ProofPolicyEvaluator::new(policy.clone())
            .consume_object_inhabitation(&self.result)?;
        Ok(true)
    }
}

/// Binds genuine original algorithm return content to its full raw dependency slice.
/// Source and snapshot freshness remain caller-owned; this grants no acceptance or reuse.
pub fn source_algorithm_return_obligation_identity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_artifact::store::{
        CanonicalHashDomain, CanonicalJson, HashClass, canonical_json_bytes,
    };
    use mizar_resolve::env::{SymbolKind, Visibility};

    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    let invalid = || "algorithm.proof.invalid_source_identity".to_owned();
    if fresh.algorithm() != check.algorithm() {
        return Err(invalid());
    }
    let (vc, goal, context, slice) =
        source_algorithm_return_canonical_inputs(&fresh, snapshot, vc_id)?;
    let syntax =
        mizar_resolve::symbols::source_algorithm_syntax_payloads_from_arena(source, symbols)?;
    if syntax.len() != 1 {
        return Err(invalid());
    }
    let syntax = syntax.get(&fresh.algorithm().1).ok_or_else(invalid)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let core = mizar_core::elaborator::source_algorithm_core_semantic_payload(&fresh, &core)?;
    let mut entries = symbols.symbols().iter().filter(|entry| {
        entry.symbol() == &fresh.algorithm().1 && entry.kind() == SymbolKind::Algorithm
    });
    let entry = entries.next().ok_or_else(invalid)?;
    if entries.next().is_some() || entry.visibility() != Visibility::Public {
        return Err(invalid());
    }
    let module = entry.symbol().module();
    let owner = CanonicalJson::object([
        (
            "package_id",
            CanonicalJson::string(module.package().as_str()),
        ),
        ("module_path", CanonicalJson::string(module.path().as_str())),
        (
            "namespace",
            CanonicalJson::string(entry.namespace().as_str()),
        ),
        ("spelling", CanonicalJson::string(entry.primary_spelling())),
        ("kind", CanonicalJson::string("algorithm")),
        ("visibility", CanonicalJson::string("public")),
    ])
    .map_err(|error| error.to_string())?;
    let candidate = mizar_vc::vc_ir::source_algorithm_return_candidate_anchor_hash(
        &canonical_json_bytes(&owner),
        syntax,
        &core,
        vc,
        goal,
        context,
    )?;
    let candidate = ObligationAnchor::new(format!(
        "source-algorithm-return-candidate-anchor-v1:{}",
        source_discharge_hex(candidate.as_bytes()),
    ))
    .map_err(|error| error.to_string())?;
    let obligation = CanonicalJson::object([
        (
            "obligation_anchor",
            CanonicalJson::string(candidate.as_str()),
        ),
        (
            "vc_fingerprint",
            CanonicalJson::string(source_discharge_hex(vc.hash().as_bytes())),
        ),
        (
            "canonical_goal_hash",
            CanonicalJson::string(source_discharge_hex(goal.as_bytes())),
        ),
        (
            "local_context_fingerprint",
            CanonicalJson::string(source_discharge_hex(context.hash().as_bytes())),
        ),
        (
            "vc_local_dependency_slice_fingerprint",
            CanonicalJson::string(source_discharge_hex(slice.fingerprint().hash().as_bytes())),
        ),
    ])
    .map_err(|error| error.to_string())?;
    let fingerprint = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-algorithm-return-original-obligation",
        SchemaVersion::new(1, 0),
    )
    .hash(&obligation, &[]);
    let identity = ProofObligationIdentity::new(
        candidate.as_str().to_owned(),
        candidate,
        fingerprint,
        vc.hash(),
        context.hash(),
        slice.fingerprint().hash(),
    )
    .map_err(|error| error.to_string())?;
    Ok((identity, slice))
}

/// Returns genuine source algorithm return components and the full raw dependency slice.
/// Source/snapshot freshness remains caller-owned; these inputs do not authorize acceptance or reuse.
pub fn source_algorithm_return_canonical_inputs(
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        mizar_vc::vc_ir::CanonicalVcFingerprint,
        Hash,
        mizar_vc::vc_ir::LocalContextFingerprint,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_vc::{
        dependency_slice::{DependencySliceInput, try_compute_dependency_slices},
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let core = mizar_core::elaborator::lower_source_algorithms(check)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1");
    let vcs = mizar_vc::generator::generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1"),
    )?;
    let roots = core
        .algorithms()
        .iter()
        .flat_map(|(_, algorithm)| {
            algorithm
                .params
                .iter()
                .filter_map(|parameter| parameter.ty_guard)
        })
        .collect::<Vec<_>>();
    let formulas = mizar_core::elaborator::source_algorithm_formula_payloads(check, &core, &roots)?;
    let (vc, goal, context) =
        vcs.source_algorithm_return_canonical_components(vc_id, &core, &generation, &formulas)?;
    let slices = try_compute_dependency_slices(DependencySliceInput {
        vc_set: &vcs,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let slice = slices
        .slice_for(vc_id)
        .cloned()
        .ok_or_else(|| "algorithm.proof.invalid_source_canonical_inputs".to_owned())?;
    Ok((vc, goal, context, slice))
}

/// Returns raw canonical theorem content and its full conservative dependency slice.
/// Source/snapshot freshness remains caller-owned; these inputs do not authorize acceptance or reuse.
pub fn source_theorem_canonical_inputs(
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        mizar_vc::vc_ir::CanonicalVcFingerprint,
        Hash,
        mizar_vc::vc_ir::LocalContextFingerprint,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_vc::{
        dependency_slice::{DependencySliceInput, try_compute_dependency_slices},
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let core = mizar_core::elaborator::lower_source_theorem_skeletons(check, None)?;
    let roots = core
        .obligation_seeds()
        .iter()
        .flat_map(|(_, seed)| seed.context.iter().copied().chain(seed.goal))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let formulas = mizar_core::elaborator::source_theorem_formula_payloads(check, &core, &roots)?;
    let vcs = mizar_vc::generator::generate_source_theorem_vcs(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-theorem-local-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let (vc, goal, context) = vcs.source_theorem_canonical_components(vc_id, &core, &formulas)?;
    let slices = try_compute_dependency_slices(DependencySliceInput {
        vc_set: &vcs,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let slice = slices
        .slice_for(vc_id)
        .cloned()
        .ok_or_else(|| "theorem.proof.invalid_source_canonical_inputs".to_owned())?;
    Ok((vc, goal, context, slice))
}

/// Checks one genuine source algorithm state chain with normal Kernel and policy.
pub fn check_source_algorithm_state_transitivity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    middle: mizar_kernel::clause::VariableId,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_algorithm_state_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh = mizar_checker::type_checker::check_source_algorithm_types(source, nodes, symbols)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-state-v1");
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-state-v1"),
    )?;
    let handoff = build_source_algorithm_state_kernel_handoff(&core, &vcs, vc_id, &generation)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("algorithm.proof.invalid_source_evidence".to_owned()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let names = mizar_atp::backend::encode_local_variable_transitivity_names(&parsed, middle)?;
    let bytes = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("algorithm.proof.kernel_policy_rejected".to_owned());
    }
    let (result, _) =
        check_source_kernel_handoff(&handoff, &parsed, "algorithm.proof.invalid_source_evidence")?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    Ok((result, decision))
}

/// Tries bounded state-chain selection with fresh source and normal Kernel checking.
pub fn try_check_source_algorithm_state_transitivity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<Option<(KernelCheckResult, crate::policy::PolicyDecision)>, String> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_algorithm_state_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh = mizar_checker::type_checker::check_source_algorithm_types(source, nodes, symbols)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-state-v1");
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-state-v1"),
    )?;
    let handoff = build_source_algorithm_state_kernel_handoff(&core, &vcs, vc_id, &generation)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("algorithm.proof.invalid_source_evidence".to_owned()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let Some(names) = mizar_atp::backend::select_local_variable_transitivity_names(
        &parsed,
        policy.instance_search_limits().map(|limits| limits[2]),
    ) else {
        return Ok(None);
    };
    let bytes = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("algorithm.proof.kernel_policy_rejected".to_owned());
    }
    let (result, _) =
        check_source_kernel_handoff(&handoff, &parsed, "algorithm.proof.invalid_source_evidence")?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    Ok(Some((result, decision)))
}

/// Associates a genuine whole-body E2 check with its original request and raw slice.
/// Source/snapshot currentness remains caller-owned; no policy or adoption follows.
pub fn check_source_algorithm_e2_result(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        KernelCheckResult,
        u16,
    ),
    String,
> {
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        dependency_slice::{DependencySliceInput, try_compute_dependency_slices},
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_algorithm_return_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let invalid = || "algorithm.proof.invalid_e2_request".to_owned();
    let fresh =
        mizar_checker::type_checker::check_source_algorithm_types(source, check.typed(), symbols)?;
    if fresh.algorithm() != check.algorithm() {
        return Err(invalid());
    }
    let roots = core
        .algorithms()
        .iter()
        .flat_map(|(_, algorithm)| {
            algorithm
                .params
                .iter()
                .filter_map(|parameter| parameter.ty_guard)
        })
        .collect::<Vec<_>>();
    mizar_core::elaborator::source_algorithm_formula_payloads(&fresh, core, &roots)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1");
    let vcs = generate_source_algorithm_postconditions(
        core,
        snapshot,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1"),
    )?;
    let slices = try_compute_dependency_slices(DependencySliceInput {
        vc_set: &vcs,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let handoff = build_source_algorithm_return_kernel_handoff(core, &vcs, vc_id, &generation)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("algorithm.proof.invalid_source_evidence".to_owned()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let names = mizar_atp::backend::encode_local_variable_reflexivity_names(&parsed)?;
    let bytes = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let (result, schema) =
        check_source_kernel_handoff(&handoff, &parsed, "algorithm.proof.invalid_source_evidence")?;
    let (identity, slice) =
        source_algorithm_return_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    if slices.slice_for(vc_id) != Some(&slice)
        || result.status() != mizar_kernel::checker::KernelCheckStatus::Accepted
        || result.policy_taint()
        || result.evidence_check_kind()
            != Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
    {
        return Err(invalid());
    }
    let schema = schema.ok_or_else(invalid)?;
    Ok((identity, slice, result, schema))
}

/// Consumes the same-call E2 association under the current policy.
/// Currentness remains caller-owned; this grants no adoption, status or reuse authority.
pub fn consume_source_algorithm_e2_result(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
        KernelCheckResult,
        u16,
        PolicyFingerprint,
    ),
    String,
> {
    let (identity, slice, result, checker_schema) =
        check_source_algorithm_e2_result(source, check, symbols, core, snapshot, vc_id)?;
    if !policy
        .kernel_evidence_formats()
        .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
        || policy.checker_schema_version() != checker_schema
        || policy.requires_independent_evidence()
    {
        return Err("algorithm.proof.e2_policy_rejected".to_owned());
    }
    Ok((
        identity,
        slice,
        result,
        checker_schema,
        policy.policy_fingerprint(),
    ))
}

/// Native positive evidence for only the original E2 body-correctness obligation.
/// It grants no aggregate acceptance, status, symbol, promotion or reuse authority.
pub struct NativeE2BodyCorrectness<'core> {
    identity: ProofObligationIdentity,
    slice: mizar_vc::dependency_slice::DependencySlice,
    _result: KernelCheckResult,
    checker_schema: u16,
    snapshot: mizar_session::BuildSnapshotId,
    core: &'core mizar_core::core_ir::CoreIr,
}

impl<'core> NativeE2BodyCorrectness<'core> {
    /// Checks the complete direct-return body and retains its original E2 request.
    pub fn from_source(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &'core mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        let (identity, slice, result, checker_schema, _) = consume_source_algorithm_e2_result(
            source, check, symbols, core, snapshot, vc_id, policy,
        )?;
        let generation =
            mizar_vc::vc_ir::GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1");
        let schema = mizar_vc::vc_ir::VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1");
        let direct = mizar_vc::generator::generate_source_algorithm_direct_return_requests(
            source,
            check,
            symbols,
            core,
            snapshot,
            &generation,
            &schema,
        )?;
        let returns = mizar_vc::generator::generate_source_algorithm_postconditions(
            core,
            snapshot,
            &generation,
            &schema,
        )?;
        // The strict producer authenticates the entire sole-return body. Its retained
        // obligation must be exactly the one checked above, under E2's own schemas.
        if direct.vc(vc_id) != returns.vc(vc_id)
            || !direct
                .generated_formulas()
                .starts_with(returns.generated_formulas())
        {
            return Err("algorithm.proof.invalid_e2_request".to_owned());
        }
        Ok(Self {
            identity,
            slice,
            _result: result,
            checker_schema,
            snapshot,
            core,
        })
    }

    /// Adopts only the retained original E2 request under current policy.
    /// Currentness remains caller-owned; earlier policy success grants no authority.
    #[expect(
        clippy::too_many_arguments,
        reason = "authenticates the complete original request"
    )]
    pub fn adopt_original_request(
        &self,
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
        symbols: &mizar_resolve::env::SymbolEnv,
        core: &mizar_core::core_ir::CoreIr,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        policy: &VerifierPolicy,
    ) -> Result<bool, String> {
        let (identity, slice) =
            source_algorithm_return_obligation_identity(source, check, symbols, snapshot, vc_id)?;
        if identity != self.identity
            || slice != self.slice
            || snapshot != self.snapshot
            || !std::ptr::eq(core, self.core)
        {
            return Ok(false);
        }
        if !policy
            .kernel_evidence_formats()
            .contains(&crate::policy::KernelEvidenceFormat::BuiltinKernelEvidence)
            || policy.checker_schema_version() != self.checker_schema
            || policy.requires_independent_evidence()
        {
            return Err("algorithm.proof.e2_policy_rejected".to_owned());
        }
        Ok(true)
    }
}

/// Accepts the five original direct-return obligations under current policy.
/// Currentness remains caller-owned; raw request states and slices are unchanged.
pub fn accept_source_algorithm_direct_return(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
) -> Result<bool, String> {
    use mizar_vc::{
        generator::{
            generate_source_algorithm_direct_return_requests,
            generate_source_algorithm_postconditions,
        },
        vc_ir::{GenerationSchemaVersion, VcKind, VcSchemaVersion, VcSet},
    };

    let direct = generate_source_algorithm_direct_return_requests(
        source,
        check,
        symbols,
        core,
        snapshot,
        &GenerationSchemaVersion::new("mizar-vc-generation-vc53-direct-return-v1"),
        &VcSchemaVersion::new("mizar-vc-vcset-vc53-direct-return-v1"),
    )?;
    let returns = generate_source_algorithm_postconditions(
        core,
        snapshot,
        &GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1"),
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1"),
    )?;
    let select = |vcs: &VcSet, kind: VcKind| -> Result<VcId, String> {
        let invalid = || "algorithm.proof.invalid_direct_return_request".to_owned();
        let mut matches = vcs.vcs().iter().filter(|vc| vc.kind == kind);
        let selected = matches.next().ok_or_else(invalid)?;
        if matches.next().is_some() {
            return Err(invalid());
        }
        Ok(selected.id)
    };
    let typing_id = select(&direct, VcKind::AlgorithmE1Typing)?;
    let single_id = select(&direct, VcKind::AlgorithmE1SingleValuedness)?;
    let inhabitation_id = select(&direct, VcKind::AlgorithmE1ResultInhabitation)?;
    let normal_return_id = select(&direct, VcKind::AlgorithmE4NormalReturn)?;
    let body_id = select(&returns, VcKind::AlgorithmPostcondition)?;

    let typing =
        NativeE1Typing::from_source(source, check, symbols, core, snapshot, typing_id, policy)?
            .adopt_original_request(source, check, symbols, core, snapshot, typing_id, policy)?;
    let single = NativeE1SingleValuedness::from_source(
        source, check, symbols, core, snapshot, single_id, policy,
    )?
    .adopt_original_request(source, check, symbols, core, snapshot, single_id, policy)?;
    let inhabitation = NativeE1Inhabitation::from_source(
        source,
        check,
        symbols,
        core,
        snapshot,
        inhabitation_id,
        policy,
    )?
    .adopt_original_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        inhabitation_id,
        policy,
    )?;
    let normal_return = NativeE4NormalReturn::from_source(
        source,
        check,
        symbols,
        core,
        snapshot,
        normal_return_id,
        policy,
    )?
    .adopt_original_request(
        source,
        check,
        symbols,
        core,
        snapshot,
        normal_return_id,
        policy,
    )?;
    let body = NativeE2BodyCorrectness::from_source(
        source, check, symbols, core, snapshot, body_id, policy,
    )?
    .adopt_original_request(source, check, symbols, core, snapshot, body_id, policy)?;
    Ok(typing && single && inhabitation && normal_return && body)
}

/// Checks one genuine source algorithm return goal with normal Kernel and policy.
pub fn check_source_algorithm_return_reflexivity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_algorithm_postconditions,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_algorithm_return_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh = mizar_checker::type_checker::check_source_algorithm_types(source, nodes, symbols)?;
    let core = mizar_core::elaborator::lower_source_algorithms(&fresh)?;
    let generation = GenerationSchemaVersion::new("mizar-vc-generation-step5c14-return-v1");
    let vcs = generate_source_algorithm_postconditions(
        &core,
        snapshot,
        &generation,
        &VcSchemaVersion::new("mizar-vc-vcset-step5c14-return-v1"),
    )?;
    let handoff = build_source_algorithm_return_kernel_handoff(&core, &vcs, vc_id, &generation)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("algorithm.proof.invalid_source_evidence".to_owned()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let names = mizar_atp::backend::encode_local_variable_reflexivity_names(&parsed)?;
    let bytes = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("algorithm.proof.parse:{error:?}"))?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("algorithm.proof.kernel_policy_rejected".to_owned());
    }
    let (result, _) =
        check_source_kernel_handoff(&handoff, &parsed, "algorithm.proof.invalid_source_evidence")?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    Ok((result, decision))
}

/// Freshly checks a source theorem's actual ATP candidate under the current policy.
#[expect(
    clippy::type_complexity,
    reason = "Returns the seven actual pipeline values for whole-parent association without a holder"
)]
pub fn check_source_theorem_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policies: (&mizar_vc::discharge::DischargePolicy, &VerifierPolicy),
) -> Result<
    (
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
        mizar_vc::discharge::DischargeOutput,
        mizar_atp::backend::EncodedBackendProblem,
        mizar_atp::backend::BackendCandidateEvidence,
        KernelCheckResult,
        crate::policy::PolicyDecision,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_atp::backend::{BackendCandidatePayload, build_source_theorem_candidate_inputs};
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        discharge::{DischargeInput, try_discharge},
        generator::generate_source_theorem_vcs,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_theorem_discharge_kernel_handoff,
        },
    };

    let fresh =
        mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
            source,
            check.typed_ast(),
            check.scope(),
            symbols,
            check.labels(),
            check.resolved_labels(),
            None,
        )?;
    let invalid = || "theorem.candidate.proof.invalid_source_evidence".to_owned();
    if check.owners() != fresh.owners() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_theorem_skeletons(&fresh, None)?;
    let vcs = generate_source_theorem_vcs(&core, snapshot, encoding.0, encoding.1)?;
    let discharge = try_discharge(DischargeInput {
        vc_set: &vcs,
        policy: policies.0,
    })
    .map_err(|error| error.to_string())?;
    let (encoded, candidate) = build_source_theorem_candidate_inputs(
        &core, &vcs, vc_id, &discharge, policies.0, encoding.2, encoding.3,
    )?;
    let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload() else {
        return Err(invalid());
    };
    let encoded_problem_matches = !bytes.is_empty()
        && candidate.target_binding() == encoded.target_binding()
        && candidate.encoded_problem_hash() == encoded.input_hash()
        && candidate.provenance_hash() == encoded.provenance_hash()
        && candidate.formula_label_refs() == encoded.formula_labels()
        && candidate.symbol_binding_refs() == encoded.symbol_bindings();
    let origin = KernelEvidenceOrigin::AtpFormulaSubstitution;
    let evaluator = ProofPolicyEvaluator::new(policies.1.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedFormulaSubstitution {
        encoded_problem_matches,
    }) {
        return Err("theorem.candidate.proof.kernel_policy_rejected".to_owned());
    }
    let handoff =
        build_source_theorem_discharge_kernel_handoff(&core, &vcs, vc_id, &discharge, policies.0)?;
    let envelope = handoff.canonical_evidence();
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err(invalid()),
    };
    let target = envelope.target_vc();
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(bytes, &parse_context)
        .map_err(|error| format!("theorem.candidate.proof.parse:{error:?}"))?;
    let (result, _) = check_source_kernel_handoff(
        &handoff,
        &parsed,
        "theorem.candidate.proof.invalid_source_evidence",
    )?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    Ok((core, vcs, discharge, encoded, candidate, result, decision))
}

/// Selects one freshly checked ATP theorem candidate and retains its actual pipeline.
#[expect(
    clippy::type_complexity,
    reason = "Returns the eight actual pipeline and selection values without a holder"
)]
pub fn select_source_theorem_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policies: (&mizar_vc::discharge::DischargePolicy, &VerifierPolicy),
) -> Result<
    (
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
        mizar_vc::discharge::DischargeOutput,
        mizar_atp::backend::EncodedBackendProblem,
        mizar_atp::backend::BackendCandidateEvidence,
        KernelCheckResult,
        crate::policy::PolicyDecision,
        crate::selection::ProofSelection,
    ),
    String,
> {
    use crate::{
        policy::CandidatePolicyClass,
        selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner},
    };

    let origin = KernelEvidenceOrigin::AtpFormulaSubstitution;
    let (core, vcs, discharge, encoded, candidate, result, decision) =
        check_source_theorem_candidate(
            source, check, symbols, snapshot, vc_id, encoding, policies,
        )?;
    let id = CandidateSourceId::new(candidate.candidate_id()).map_err(|error| error.to_string())?;
    let evidence = if decision.class == CandidatePolicyClass::KernelVerified {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, origin),
        )
        .ok_or_else(|| "theorem.candidate.proof.invalid_source_selection".to_owned())?
    } else {
        ProofEvidenceCandidate::new(id, decision.clone())
    }
    .with_provenance_hash(candidate.provenance_hash());
    let selection = select_winner(
        &ProofEvidenceSet::new(
            result.target_vc_fingerprint().sort_bytes(),
            encoded.input_hash(),
            policies.1.clone(),
        )
        .with_candidates([evidence]),
    );
    Ok((
        core, vcs, discharge, encoded, candidate, result, decision, selection,
    ))
}

/// Derives current acceptance metadata from the actual checked ATP theorem wire.
#[expect(
    clippy::type_complexity,
    reason = "Returns the actual pipeline and optional metadata without a new holder"
)]
pub fn check_source_theorem_candidate_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policies: (&mizar_vc::discharge::DischargePolicy, &VerifierPolicy),
) -> Result<
    (
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
        mizar_vc::discharge::DischargeOutput,
        mizar_atp::backend::EncodedBackendProblem,
        mizar_atp::backend::BackendCandidateEvidence,
        KernelCheckResult,
        crate::policy::PolicyDecision,
        crate::selection::ProofSelection,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };
    use mizar_atp::backend::BackendCandidatePayload;
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::kernel_evidence_handoff::{
        KernelClauseTautologyPolicy, build_source_theorem_discharge_kernel_handoff,
    };

    let origin = KernelEvidenceOrigin::AtpFormulaSubstitution;
    let (core, vcs, discharge, encoded, candidate, result, decision, selection) =
        select_source_theorem_candidate(
            source, check, symbols, snapshot, vc_id, encoding, policies,
        )?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let accepted = input.accepted_evidence_hash();
    let polarity = input.accepted_goal_polarity();
    let metadata = if decision.class == crate::policy::CandidatePolicyClass::KernelVerified
        && selection.selected_class() == ProofWinnerClass::KernelVerified
        && result.status() == KernelCheckStatus::Accepted
        && !result.policy_taint()
        && result.evidence_check_kind()
            == Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
        && polarity == Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload() else {
            return Err("theorem.candidate.proof.invalid_source_metadata".to_owned());
        };
        let handoff = build_source_theorem_discharge_kernel_handoff(
            &core, &vcs, vc_id, &discharge, policies.0,
        )?;
        let envelope = handoff.canonical_evidence();
        let profile = envelope.kernel_profile();
        let target = envelope.target_vc();
        let tautology = match profile.clause_tautology_policy {
            KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
            KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
            _ => return Err("theorem.candidate.proof.invalid_source_metadata".to_owned()),
        };
        let mut context = FormulaEvidenceParseContext::v1(
            Fingerprint::new(target.algorithm_id, target.digest.clone()),
            KernelProfileRecord::v1(profile.profile_id, tautology),
        );
        context.accepted_schema_versions.insert(2);
        let parsed = parse_formula_evidence(bytes, &context)
            .map_err(|error| format!("theorem.candidate.metadata.parse:{error:?}"))?;
        accepted
            .zip(handoff.local_evidence_component_hashes().ok())
            .map(|(accepted, components)| {
                let [
                    kernel_profile_fingerprint,
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                ] = [
                    ("profile", components[0]),
                    ("formula", components[1]),
                    ("substitutions", components[2]),
                    ("provenance", components[3]),
                ]
                .map(|(kind, digest)| ArtifactHashRef {
                    class: ArtifactHashClass::Interface,
                    schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
                    schema_version: SchemaVersion::new(1, 0),
                    digest,
                });
                KernelAcceptanceMetadata {
                    kernel_profile_fingerprint,
                    verifier_policy_fingerprint: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/verifier-policy".into(),
                        schema_version: SchemaVersion::new(policies.1.schema_version(), 0),
                        digest: policies.1.policy_fingerprint().hash(),
                    },
                    checker_schema_version: SchemaVersion::new(
                        policies.1.checker_schema_version(),
                        0,
                    ),
                    evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
                    target_binding_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: handoff.canonical_hash(),
                    },
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                    formula_context_hash: None,
                    accepted_result_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/kernel-accepted-evidence".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: accepted,
                    },
                }
            })
    } else {
        None
    };
    Ok((
        core, vcs, discharge, encoded, candidate, result, decision, selection, metadata,
    ))
}

/// Returns the actual original graphs and result from one genuine theorem check.
pub fn check_source_theorem_reflexivity_with_original_graph(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
        KernelCheckResult,
        crate::policy::PolicyDecision,
    ),
    String,
> {
    let (result, decision, _, _, _, core, vcs) = check_source_theorem_reflexivity_payload(
        source, check, symbols, snapshot, vc_id, policy, false,
    )?;
    Ok((core, vcs, result, decision))
}

/// Checks genuine original theorem reflexivity and returns its normal policy classification.
pub fn check_source_theorem_reflexivity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    let (result, decision, _, _, _, _, _) = check_source_theorem_reflexivity_payload(
        source, check, symbols, snapshot, vc_id, policy, false,
    )?;
    Ok((result, decision))
}

#[expect(
    clippy::type_complexity,
    reason = "Keeps the shared checked payload explicit without a single-use alias"
)]
fn check_source_theorem_reflexivity_payload(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
    include_metadata: bool,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
    ),
    String,
> {
    check_source_theorem_reflexivity_payload_with_names(
        source,
        check,
        symbols,
        snapshot,
        vc_id,
        policy,
        include_metadata,
        None,
    )
    .map(
        |(result, decision, handoff, bytes, metadata, core, vcs, _)| {
            (result, decision, handoff, bytes, metadata, core, vcs)
        },
    )
}

#[expect(
    clippy::type_complexity,
    clippy::too_many_arguments,
    reason = "Shares the authenticated fresh/replay path without a single-use request type"
)]
fn check_source_theorem_reflexivity_payload_with_names(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
    include_metadata: bool,
    retained_names: Option<&[Vec<u8>]>,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
        Vec<u8>,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
        Vec<Vec<u8>>,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_theorem_vcs,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_theorem_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let fresh =
        mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
            source,
            check.typed_ast(),
            check.scope(),
            symbols,
            check.labels(),
            check.resolved_labels(),
            None,
        )?;
    let invalid = || "theorem.proof.invalid_source_evidence".to_owned();
    if check.owners() != fresh.owners() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_theorem_skeletons(&fresh, None)?;
    let vcs = generate_source_theorem_vcs(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-theorem-local-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let handoff = build_source_theorem_kernel_handoff(&core, &vcs, vc_id)?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let bytes = handoff.encode_local_evidence(None)?;
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err(invalid()),
    };
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let names = if let Some(names) = retained_names {
        names.to_vec()
    } else {
        let parsed = parse_formula_evidence(&bytes, &parse_context)
            .map_err(|error| format!("theorem.proof.parse:{error:?}"))?;
        #[cfg(test)]
        tests::THEOREM_NAME_GENERATIONS.with(|count| count.set(count.get() + 1));
        mizar_atp::backend::encode_local_variable_reflexivity_names(&parsed)?
    };
    let bytes = handoff.encode_local_evidence(Some(&names))?;
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("theorem.proof.parse:{error:?}"))?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("theorem.proof.kernel_policy_rejected".to_owned());
    }
    let (result, _) =
        check_source_kernel_handoff(&handoff, &parsed, "theorem.proof.invalid_source_evidence")?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = if include_metadata {
        use mizar_artifact::{
            proof_witness::KernelAcceptanceMetadata,
            registration_summary::{ArtifactHashClass, ArtifactHashRef},
        };

        let input = KernelPolicyInput::from_kernel_result(&result, origin);
        let accepted = input.accepted_evidence_hash();
        let polarity = input.accepted_goal_polarity();
        if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin
            && result.status() == KernelCheckStatus::Accepted
            && !result.policy_taint()
            && result.evidence_check_kind()
                == Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
            && polarity == Some(AcceptedGoalPolarity::AssertFalseForRefutation)
        {
            accepted
                .zip(handoff.local_evidence_component_hashes().ok())
                .map(|(accepted, components)| {
                    let [
                        kernel_profile_fingerprint,
                        formula_evidence_hash,
                        substitution_evidence_hash,
                        provenance_hash,
                    ] = [
                        ("profile", components[0]),
                        ("formula", components[1]),
                        ("substitutions", components[2]),
                        ("provenance", components[3]),
                    ]
                    .map(|(kind, digest)| ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
                        schema_version: SchemaVersion::new(1, 0),
                        digest,
                    });
                    KernelAcceptanceMetadata {
                        kernel_profile_fingerprint,
                        verifier_policy_fingerprint: ArtifactHashRef {
                            class: ArtifactHashClass::Interface,
                            schema_family: "mizar-proof/verifier-policy".into(),
                            schema_version: SchemaVersion::new(policy.schema_version(), 0),
                            digest: policy.policy_fingerprint().hash(),
                        },
                        checker_schema_version: SchemaVersion::new(
                            policy.checker_schema_version(),
                            0,
                        ),
                        evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
                        target_binding_hash: ArtifactHashRef {
                            class: ArtifactHashClass::Interface,
                            schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
                            schema_version: SchemaVersion::new(1, 0),
                            digest: handoff.canonical_hash(),
                        },
                        formula_evidence_hash,
                        substitution_evidence_hash,
                        provenance_hash,
                        formula_context_hash: None,
                        accepted_result_hash: ArtifactHashRef {
                            class: ArtifactHashClass::Interface,
                            schema_family: "mizar-proof/kernel-accepted-evidence".into(),
                            schema_version: SchemaVersion::new(1, 0),
                            digest: accepted,
                        },
                    }
                })
        } else {
            None
        }
    } else {
        None
    };
    Ok((result, decision, handoff, bytes, metadata, core, vcs, names))
}

/// Returns ordinary acceptance metadata and the exact wire from one genuine theorem check.
pub fn check_source_theorem_reflexivity_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        Vec<u8>,
    ),
    String,
> {
    check_source_theorem_reflexivity_payload(source, check, symbols, snapshot, vc_id, policy, true)
        .map(|(result, decision, _, bytes, metadata, _, _)| (result, decision, metadata, bytes))
}

/// Returns opaque trusted metadata and the exact wire from one fresh source theorem check.
pub fn source_theorem_reflexivity_trusted_witness_metadata_with_wire(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<(crate::witness_store::TrustedKernelWitnessMetadata, Vec<u8>), String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, metadata, wire) =
        check_source_theorem_reflexivity_metadata(source, check, symbols, snapshot, vc_id, policy)?;
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err("theorem.proof.invalid_source_trusted_witness_metadata".to_owned()),
    };
    let trusted = crate::witness_store::TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    Ok((trusted, wire))
}

/// Returns opaque trusted metadata from one fresh source theorem check.
pub fn source_theorem_reflexivity_trusted_witness_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<crate::witness_store::TrustedKernelWitnessMetadata, String> {
    source_theorem_reflexivity_trusted_witness_metadata_with_wire(
        source, check, symbols, snapshot, vc_id, policy,
    )
    .map(|(metadata, _)| metadata)
}

/// Selects freshly checked original theorem reflexivity without an ATP encoding.
pub fn select_source_theorem_reflexivity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, _, _, _, _, _) = check_source_theorem_reflexivity_payload(
        source, check, symbols, snapshot, vc_id, policy, false,
    )?;
    select_source_theorem_reflexivity_result(&result, decision, origin, policy)
}

fn select_source_theorem_reflexivity_result(
    result: &KernelCheckResult,
    decision: crate::policy::PolicyDecision,
    origin: KernelEvidenceOrigin,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let invalid = || "theorem.proof.invalid_source_selection".to_owned();
    let target = result.target_vc_fingerprint().sort_bytes();
    let id = CandidateSourceId::new(format!(
        "source-theorem-reflexivity-v1:{}",
        source_discharge_hex(&target)
    ))
    .map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(result, origin),
        )
        .ok_or_else(invalid)?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Projects original theorem identity, fresh selection and an unpublished checked-wire reference.
pub fn project_source_theorem_reflexivity_witness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        crate::selection::ProofSelection,
        mizar_artifact::proof_witness::ProofWitnessRef,
        Vec<u8>,
    ),
    String,
> {
    use mizar_artifact::{
        proof_witness::{
            EvidenceKind, ProofStatus, ProofWitnessRef, builtin_proof_witness_ref_json,
        },
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalHashDomain, CanonicalJson, HashClass},
    };
    let (identity, _) =
        source_theorem_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, handoff, bytes, metadata, _, _) =
        check_source_theorem_reflexivity_payload(
            source, check, symbols, snapshot, vc_id, policy, true,
        )?;
    let invalid = || "theorem.proof.invalid_source_witness".to_owned();
    if decision.class != crate::policy::CandidatePolicyClass::DischargedBuiltin {
        return Err(invalid());
    }
    let metadata = metadata.ok_or_else(invalid)?;
    let input = KernelPolicyInput::from_kernel_result(&result, origin);
    let polarity = input.accepted_goal_polarity().ok_or_else(invalid)?;
    let selection = select_source_theorem_reflexivity_result(&result, decision, origin, policy)
        .map_err(|_| invalid())?;
    if selection.selected_class() != ProofWinnerClass::DischargedBuiltin {
        return Err(invalid());
    }
    let target_hex = source_discharge_hex(&result.target_vc_fingerprint().sort_bytes());
    let payload_family = "mizar-proof/source-theorem-reflexivity-witness-payload";
    let witness_artifact_hash = ArtifactHashRef {
        class: ArtifactHashClass::Artifact,
        schema_family: payload_family.into(),
        schema_version: SchemaVersion::new(1, 0),
        digest: CanonicalHashDomain::new(
            HashClass::Artifact,
            payload_family,
            SchemaVersion::new(1, 0),
        )
        .hash(&CanonicalJson::string(source_discharge_hex(&bytes)), &[]),
    };
    let obligation = CanonicalJson::object([
        (
            "original_obligation_fingerprint",
            CanonicalJson::string(source_discharge_hex(
                identity.obligation_fingerprint().as_bytes(),
            )),
        ),
        ("checked_target_bytes", CanonicalJson::string(target_hex)),
        (
            "local_context_identity_hash",
            CanonicalJson::string(source_discharge_hex(
                handoff.context_identity_hash().as_bytes(),
            )),
        ),
        (
            "kernel_profile_fingerprint",
            CanonicalJson::string(
                metadata
                    .kernel_profile_fingerprint
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "verifier_policy_fingerprint",
            CanonicalJson::string(
                metadata
                    .verifier_policy_fingerprint
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "checker_schema_version",
            CanonicalJson::string(metadata.checker_schema_version.to_string()),
        ),
        (
            "evidence_schema_version",
            CanonicalJson::string(metadata.evidence_schema_version.to_string()),
        ),
        (
            "target_binding_hash",
            CanonicalJson::string(metadata.target_binding_hash.to_artifact_hash_string()),
        ),
        (
            "formula_evidence_hash",
            CanonicalJson::string(metadata.formula_evidence_hash.to_artifact_hash_string()),
        ),
        (
            "substitution_evidence_hash",
            CanonicalJson::string(
                metadata
                    .substitution_evidence_hash
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "provenance_hash",
            CanonicalJson::string(metadata.provenance_hash.to_artifact_hash_string()),
        ),
        (
            "formula_context_hash",
            metadata
                .formula_context_hash
                .as_ref()
                .map_or_else(CanonicalJson::null, |hash| {
                    CanonicalJson::string(hash.to_artifact_hash_string())
                }),
        ),
        (
            "accepted_result_hash",
            CanonicalJson::string(metadata.accepted_result_hash.to_artifact_hash_string()),
        ),
        (
            "accepted_goal_polarity",
            CanonicalJson::string(polarity.as_str()),
        ),
        (
            "witness_artifact_hash",
            CanonicalJson::string(witness_artifact_hash.to_artifact_hash_string()),
        ),
    ])
    .map_err(|_| invalid())?;
    let obligation_family = "mizar-proof/source-theorem-reflexivity-obligation";
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(3, 0),
        obligation_id: identity.obligation_id().into(),
        obligation_fingerprint: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: obligation_family.into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: CanonicalHashDomain::new(
                HashClass::Interface,
                obligation_family,
                SchemaVersion::new(1, 0),
            )
            .hash(&obligation, &[]),
        },
        proof_status: ProofStatus::DischargedBuiltin,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: format!(
            "proof-witnesses/source-theorem-reflexivity-v1/{}.bin",
            source_discharge_hex(witness_artifact_hash.digest.as_bytes())
        ),
        witness_artifact_hash,
        kernel_acceptance: metadata,
    };
    builtin_proof_witness_ref_json(&reference).map_err(|_| invalid())?;
    Ok((selection, reference, bytes))
}

/// Acquires an internal draft through the original source's genuine proof pipeline.
pub fn source_theorem_reflexivity_witness_draft_from_original(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    policy: &VerifierPolicy,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_checker::type_checker::{SourceVariableSemanticsChecker, TermFormulaChecker};
    use mizar_vc::vc_ir::{GenerationSchemaVersion, VcSchemaVersion};

    let (scope, labels, resolved) = mizar_resolve::symbols::source_proof_inputs(source, symbols)?;
    let (_, _, typed) =
        TermFormulaChecker::check_source_theorem_equalities(source, symbols, &scope)?;
    if scope
        .bindings()
        .iter()
        .any(|binding| binding.kind() == mizar_resolve::names::SourceVariableBindingKind::Reserve)
    {
        return Err("theorems.equality.unsupported_source_types".to_owned());
    }
    let check = SourceVariableSemanticsChecker::check_theorem_skeletons(
        source, &typed, &scope, symbols, &labels, &resolved, None,
    )?;
    let core = mizar_core::elaborator::lower_source_theorem_skeletons(&check, None)?;
    let vcs = mizar_vc::generator::generate_source_theorem_vcs(
        &core,
        snapshot.id,
        &GenerationSchemaVersion::new("source-theorem-local-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let [vc] = vcs.vcs() else {
        return Err("theorem.proof.invalid_source_witness_draft".to_owned());
    };
    source_theorem_reflexivity_witness_draft(
        source,
        &check,
        symbols,
        snapshot,
        vc.id,
        policy,
        witness_path,
    )
}

/// Builds an unpublished canonical witness file from one fresh ATP theorem draft.
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "retains existing source inputs and the complete acquisition tuple"
)]
pub fn source_theorem_candidate_witness_file_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    vc_id: VcId,
    encoding: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policies: (&mizar_vc::discharge::DischargePolicy, &VerifierPolicy),
    witness_path: &str,
) -> Result<
    (
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
            crate::witness_store::ProofWitnessDraft,
        ),
        mizar_artifact::store::CanonicalJson,
        mizar_artifact::proof_witness::ProofWitnessRef,
    ),
    String,
> {
    use crate::witness_store::SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY;
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus, ProofWitnessRef, proof_witness_ref_json},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalJson, artifact_hash_domain},
    };

    let original = source_theorem_candidate_witness_draft(
        source,
        check,
        symbols,
        snapshot,
        vc_id,
        encoding,
        policies,
        witness_path,
    )?;
    let draft = &original.2;
    let metadata = draft.kernel_acceptance();
    let mut acceptance = std::collections::BTreeMap::new();
    for (key, hash) in [
        (
            "kernel_profile_fingerprint",
            &metadata.kernel_profile_fingerprint,
        ),
        (
            "verifier_policy_fingerprint",
            &metadata.verifier_policy_fingerprint,
        ),
        ("target_binding_hash", &metadata.target_binding_hash),
        ("formula_evidence_hash", &metadata.formula_evidence_hash),
        (
            "substitution_evidence_hash",
            &metadata.substitution_evidence_hash,
        ),
        ("provenance_hash", &metadata.provenance_hash),
        ("accepted_result_hash", &metadata.accepted_result_hash),
    ] {
        acceptance.insert(
            key.to_owned(),
            CanonicalJson::string(hash.to_artifact_hash_string()),
        );
    }
    for (key, version) in [
        ("checker_schema_version", metadata.checker_schema_version),
        ("evidence_schema_version", metadata.evidence_schema_version),
    ] {
        acceptance.insert(key.to_owned(), CanonicalJson::string(version.to_string()));
    }
    acceptance.insert(
        "formula_context_hash".to_owned(),
        metadata
            .formula_context_hash
            .as_ref()
            .map_or(CanonicalJson::Null, |hash| {
                CanonicalJson::string(hash.to_artifact_hash_string())
            }),
    );
    let file = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        (
            "schema_family",
            CanonicalJson::string(SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY),
        ),
        (
            "obligation_id",
            CanonicalJson::string(draft.obligation_id()),
        ),
        (
            "obligation_fingerprint",
            CanonicalJson::string(draft.obligation_fingerprint().to_artifact_hash_string()),
        ),
        (
            "payload_schema_family",
            CanonicalJson::string(draft.payload_schema().family()),
        ),
        (
            "payload_schema_version",
            CanonicalJson::string(draft.payload_schema().version().to_string()),
        ),
        (
            "payload_bytes_hex",
            CanonicalJson::string(source_discharge_hex(draft.payload_bytes())),
        ),
        ("kernel_acceptance", CanonicalJson::Object(acceptance)),
    ])
    .map_err(|error| error.to_string())?;
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(2, 0),
        obligation_id: draft.obligation_id().to_owned(),
        obligation_fingerprint: draft.obligation_fingerprint().clone(),
        proof_status: ProofStatus::KernelVerified,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: draft.witness_path().to_owned(),
        witness_artifact_hash: ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY,
            SchemaVersion::new(1, 0),
            artifact_hash_domain(
                SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY,
                SchemaVersion::new(1, 0),
            )
            .hash(&file, &[]),
        ),
        kernel_acceptance: metadata.clone(),
    };
    proof_witness_ref_json(&reference).map_err(|error| error.to_string())?;
    Ok((original, file, reference))
}

/// Builds an unpublished canonical witness file from genuine original-source acquisition.
#[expect(clippy::type_complexity, reason = "retain the acquisition tuple")]
pub fn source_theorem_reflexivity_witness_file_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    policy: &VerifierPolicy,
    witness_path: &str,
) -> Result<
    (
        (
            ProofStatusProjection,
            mizar_vc::dependency_slice::DependencySlice,
            crate::witness_store::ProofWitnessDraft,
        ),
        mizar_artifact::store::CanonicalJson,
        mizar_artifact::proof_witness::ProofWitnessRef,
    ),
    String,
> {
    use crate::witness_store::SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY;
    use mizar_artifact::{
        proof_witness::{
            EvidenceKind, ProofStatus, ProofWitnessRef, builtin_proof_witness_ref_json,
        },
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalJson, artifact_hash_domain},
    };

    let original = source_theorem_reflexivity_witness_draft_from_original(
        source,
        symbols,
        snapshot,
        policy,
        witness_path,
    )?;
    let draft = &original.2;
    let metadata = draft.kernel_acceptance();
    let mut acceptance = std::collections::BTreeMap::new();
    for (key, hash) in [
        (
            "kernel_profile_fingerprint",
            &metadata.kernel_profile_fingerprint,
        ),
        (
            "verifier_policy_fingerprint",
            &metadata.verifier_policy_fingerprint,
        ),
        ("target_binding_hash", &metadata.target_binding_hash),
        ("formula_evidence_hash", &metadata.formula_evidence_hash),
        (
            "substitution_evidence_hash",
            &metadata.substitution_evidence_hash,
        ),
        ("provenance_hash", &metadata.provenance_hash),
        ("accepted_result_hash", &metadata.accepted_result_hash),
    ] {
        acceptance.insert(
            key.to_owned(),
            CanonicalJson::string(hash.to_artifact_hash_string()),
        );
    }
    for (key, version) in [
        ("checker_schema_version", metadata.checker_schema_version),
        ("evidence_schema_version", metadata.evidence_schema_version),
    ] {
        acceptance.insert(key.to_owned(), CanonicalJson::string(version.to_string()));
    }
    acceptance.insert(
        "formula_context_hash".to_owned(),
        metadata
            .formula_context_hash
            .as_ref()
            .map_or(CanonicalJson::Null, |hash| {
                CanonicalJson::string(hash.to_artifact_hash_string())
            }),
    );
    let file = CanonicalJson::object([
        ("schema_version", CanonicalJson::string("1.0")),
        (
            "schema_family",
            CanonicalJson::string(SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY),
        ),
        (
            "obligation_id",
            CanonicalJson::string(draft.obligation_id()),
        ),
        (
            "obligation_fingerprint",
            CanonicalJson::string(draft.obligation_fingerprint().to_artifact_hash_string()),
        ),
        (
            "payload_schema_family",
            CanonicalJson::string(draft.payload_schema().family()),
        ),
        (
            "payload_schema_version",
            CanonicalJson::string(draft.payload_schema().version().to_string()),
        ),
        (
            "payload_bytes_hex",
            CanonicalJson::string(source_discharge_hex(draft.payload_bytes())),
        ),
        ("kernel_acceptance", CanonicalJson::Object(acceptance)),
    ])
    .map_err(|error| error.to_string())?;
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(3, 0),
        obligation_id: draft.obligation_id().to_owned(),
        obligation_fingerprint: draft.obligation_fingerprint().clone(),
        proof_status: ProofStatus::DischargedBuiltin,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: draft.witness_path().to_owned(),
        witness_artifact_hash: ArtifactHashRef::new(
            ArtifactHashClass::Artifact,
            SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY,
            SchemaVersion::new(1, 0),
            artifact_hash_domain(
                SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY,
                SchemaVersion::new(1, 0),
            )
            .hash(&file, &[]),
        ),
        kernel_acceptance: metadata.clone(),
    };
    builtin_proof_witness_ref_json(&reference).map_err(|error| error.to_string())?;
    Ok((original, file, reference))
}

/// Builds an internal witness draft from one fresh ATP theorem check.
#[expect(
    clippy::too_many_arguments,
    reason = "keeps source, snapshot, encoding, policies and path with their existing owners"
)]
pub fn source_theorem_candidate_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    vc_id: VcId,
    encoding: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policies: (&mizar_vc::discharge::DischargePolicy, &VerifierPolicy),
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use crate::{
        selection::{VcProofSelection, merge_artifact_proof_selections},
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};
    use mizar_atp::backend::BackendCandidatePayload;

    let (identity, slice) = source_theorem_obligation_identity_with_schemas(
        source,
        check,
        symbols,
        snapshot.id,
        vc_id,
        (encoding.0, encoding.1),
    )?;
    let origin = KernelEvidenceOrigin::AtpFormulaSubstitution;
    let (_, _, _, _, actual, result, decision, selection, metadata) =
        check_source_theorem_candidate_metadata(
            source,
            check,
            symbols,
            snapshot.id,
            vc_id,
            encoding,
            policies,
        )?;
    let invalid = || "theorem.candidate.proof.invalid_source_witness_draft".to_owned();
    let metadata = match (decision.class, selection.selected_class(), metadata) {
        (
            crate::policy::CandidatePolicyClass::KernelVerified,
            ProofWinnerClass::KernelVerified,
            Some(metadata),
        ) => metadata,
        _ => return Err(invalid()),
    };
    let merged = merge_artifact_proof_selections([VcProofSelection::new(vc_id, selection)], [])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let reference = TrustedUsedAxiomsRef::from_kernel_result(&result, origin)
        .map_err(|error| error.to_string())?;
    let projection = project_status(
        ProofStatusProjectionInput::new(selection, policies.1.clone(), identity)
            .with_trusted_used_axioms(reference.clone()),
    )
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-theorem-candidate-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policies.1.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest)
    .with_trusted_used_axioms_ref(&reference);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-theorem-candidate-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = actual.payload() else {
        return Err(invalid());
    };
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-theorem-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        bytes.clone(),
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Builds an internal draft from one fresh theorem check and retained snapshot metadata.
pub fn source_theorem_reflexivity_witness_draft(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: &mizar_session::BuildSnapshot,
    vc_id: VcId,
    policy: &VerifierPolicy,
    witness_path: &str,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
        crate::witness_store::ProofWitnessDraft,
    ),
    String,
> {
    use mizar_artifact::registration_summary::{ArtifactHashClass, ArtifactHashRef};

    use crate::{
        selection::{VcProofSelection, merge_artifact_proof_selections},
        witness_store::{
            ProofWitnessDraft, ProofWitnessPayloadSchema, ProofWitnessProvenance,
            TrustedKernelWitnessMetadata,
        },
    };

    let (identity, slice) =
        source_theorem_obligation_identity(source, check, symbols, snapshot.id, vc_id)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, metadata, wire) = check_source_theorem_reflexivity_metadata(
        source,
        check,
        symbols,
        snapshot.id,
        vc_id,
        policy,
    )?;
    let invalid = || "theorem.proof.invalid_source_witness_draft".to_owned();
    let metadata = match (decision.class, metadata) {
        (crate::policy::CandidatePolicyClass::DischargedBuiltin, Some(metadata)) => metadata,
        _ => return Err(invalid()),
    };
    let selection = select_source_theorem_reflexivity_result(&result, decision, origin, policy)?;
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc_id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    let reuse = projection.reuse_metadata();
    let provenance = ProofWitnessProvenance::new(
        snapshot.id.fingerprint(),
        "mizar-proof/source-theorem-reflexivity-witness-draft/v1",
        reuse.selected_candidate_id().cloned().ok_or_else(invalid)?,
        origin,
        reuse.vc_fingerprint(),
        reuse.dependency_slice_fingerprint(),
        snapshot.dependency_artifact_fingerprint(),
        policy.policy_fingerprint().hash(),
        metadata.checker_schema_version,
        metadata.evidence_schema_version,
    )
    .map_err(|error| error.to_string())?
    .with_accepted_result_hash(metadata.accepted_result_hash.digest);
    let payload_schema = ProofWitnessPayloadSchema::with_canonical_bytes_required(
        "mizar-proof/source-theorem-reflexivity-checked-wire",
        metadata.evidence_schema_version,
        true,
    )
    .map_err(|error| error.to_string())?;
    let trusted = TrustedKernelWitnessMetadata::from_kernel_policy_input(
        &KernelPolicyInput::from_kernel_result(&result, origin),
        metadata,
    )
    .map_err(|error| error.to_string())?;
    let draft = ProofWitnessDraft::new(
        projection.obligation_id(),
        reuse.obligation_anchor().clone(),
        ArtifactHashRef::new(
            ArtifactHashClass::Interface,
            "mizar-proof/source-theorem-original-obligation",
            SchemaVersion::new(1, 0),
            reuse.obligation_fingerprint(),
        ),
        &projection,
        trusted,
        payload_schema,
        wire,
        witness_path,
        provenance,
    )
    .map_err(|error| error.to_string())?;
    Ok((projection, slice, draft))
}

/// Projects freshly checked ATP theorem status with same-result trusted used axioms.
pub fn project_source_theorem_candidate_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policies: (&mizar_vc::discharge::DischargePolicy, &VerifierPolicy),
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};

    let (identity, slice) = source_theorem_obligation_identity_with_schemas(
        source,
        check,
        symbols,
        snapshot,
        vc_id,
        (encoding.0, encoding.1),
    )?;
    let origin = KernelEvidenceOrigin::AtpFormulaSubstitution;
    let (_, _, _, _, _, result, _, selection) = select_source_theorem_candidate(
        source, check, symbols, snapshot, vc_id, encoding, policies,
    )?;
    let merged = merge_artifact_proof_selections([VcProofSelection::new(vc_id, selection)], [])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged)
        .map_err(|_| "theorem.candidate.proof.invalid_source_status".to_owned())?;
    let reference = if selection.selected_class() == ProofWinnerClass::KernelVerified {
        Some(
            TrustedUsedAxiomsRef::from_kernel_result(&result, origin)
                .map_err(|error| error.to_string())?,
        )
    } else {
        None
    };
    let mut input = ProofStatusProjectionInput::new(selection, policies.1.clone(), identity);
    if let Some(reference) = reference {
        input = input.with_trusted_used_axioms(reference);
    }
    let projection = project_status(input).map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects genuine source theorem reflexivity with its full original dependency slice.
pub fn project_source_theorem_reflexivity_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let (identity, slice) =
        source_theorem_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    let selection =
        select_source_theorem_reflexivity(source, check, symbols, snapshot, vc_id, policy)?;
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc_id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] =
        <[_; 1]>::try_from(merged).map_err(|_| "theorem.proof.invalid_source_status".to_owned())?;
    let projection = project_status(ProofStatusProjectionInput::new(
        selection,
        policy.clone(),
        identity,
    ))
    .map_err(|error| error.to_string())?;
    Ok((projection, slice))
}

/// Projects genuine source theorem reflexivity with same-result trusted used axioms.
pub fn project_source_theorem_reflexivity_used_axioms_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    let (_, _, _, _, projection, slice) = check_source_theorem_reflexivity_with_status(
        source, check, symbols, snapshot, vc_id, policy,
    )?;
    Ok((projection, slice))
}

/// Returns original graphs, Kernel evaluation and trusted status from one genuine check.
pub fn check_source_theorem_reflexivity_with_status(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        mizar_core::core_ir::CoreIr,
        mizar_vc::vc_ir::VcSet,
        KernelCheckResult,
        crate::policy::PolicyDecision,
        ProofStatusProjection,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use crate::selection::{VcProofSelection, merge_artifact_proof_selections};
    let (identity, slice) =
        source_theorem_obligation_identity(source, check, symbols, snapshot, vc_id)?;
    let origin = KernelEvidenceOrigin::BuiltinDischarge;
    let (result, decision, _, _, _, core, vcs) = check_source_theorem_reflexivity_payload(
        source, check, symbols, snapshot, vc_id, policy, false,
    )?;
    let invalid = || "theorem.proof.invalid_source_used_axioms_status".to_owned();
    if decision.class != crate::policy::CandidatePolicyClass::DischargedBuiltin {
        return Err(invalid());
    }
    let selection =
        select_source_theorem_reflexivity_result(&result, decision.clone(), origin, policy)?;
    if selection.selected_class() != ProofWinnerClass::DischargedBuiltin {
        return Err(invalid());
    }
    let reference = TrustedUsedAxiomsRef::from_kernel_result(&result, origin)
        .map_err(|error| error.to_string())?;
    let merged = merge_artifact_proof_selections([], [VcProofSelection::new(vc_id, selection)])
        .map_err(|error| error.to_string())?;
    let [selection] = <[_; 1]>::try_from(merged).map_err(|_| invalid())?;
    let projection = project_status(
        ProofStatusProjectionInput::new(selection, policy.clone(), identity)
            .with_trusted_used_axioms(reference),
    )
    .map_err(|error| error.to_string())?;
    Ok((core, vcs, result, decision, projection, slice))
}

/// Immutable semantic-owner result; completeness does not authorize cache reuse.
#[derive(Debug)]
pub struct AcceptedModuleFootprint {
    incomplete_reasons: Vec<String>,
    contracts: Vec<Hash>,
    implementation: Option<Hash>,
}

impl AcceptedModuleFootprint {
    pub const fn is_complete(&self) -> bool {
        self.implementation.is_some()
    }

    pub fn incomplete_reasons(&self) -> &[String] {
        &self.incomplete_reasons
    }

    pub fn contract_dependencies(&self) -> Option<&[Hash]> {
        self.is_complete().then_some(self.contracts.as_slice())
    }

    pub fn definition_dependencies(&self) -> Option<&[Hash]> {
        self.is_complete().then_some(&[])
    }

    pub fn execution_dependencies(&self) -> Option<&[Hash]> {
        self.is_complete().then_some(&[])
    }

    pub const fn implementation_hash(&self) -> Option<Hash> {
        self.implementation
    }
}

/// Immutable, producer-authenticated evidence for the closed theorem module profile.
/// Raw slices remain incomplete; callers must compose current build/capture inputs.
#[derive(Debug)]
pub struct SourceTheoremModuleReuse {
    footprint: AcceptedModuleFootprint,
    projections: Vec<ProofStatusProjection>,
    raw_slices: Vec<mizar_vc::dependency_slice::DependencySlice>,
    retained: Vec<(ProofObligationIdentity, Hash, Vec<Vec<u8>>)>,
    fresh_count: usize,
    replayed_count: usize,
}

impl SourceTheoremModuleReuse {
    pub const fn footprint(&self) -> &AcceptedModuleFootprint {
        &self.footprint
    }

    pub fn projections(&self) -> &[ProofStatusProjection] {
        &self.projections
    }

    pub fn raw_slices(&self) -> &[mizar_vc::dependency_slice::DependencySlice] {
        &self.raw_slices
    }

    pub const fn fresh_count(&self) -> usize {
        self.fresh_count
    }

    pub const fn replayed_count(&self) -> usize {
        self.replayed_count
    }

    #[must_use]
    pub fn with_dependency_compatibility(
        mut self,
        compatibility: ProofReuseDependencyCompatibility,
    ) -> Self {
        self.projections = self
            .projections
            .into_iter()
            .map(|projection| projection.with_dependency_compatibility(compatibility))
            .collect();
        self
    }
}

/// Accepts every owner of the closed builtin-set reflexivity module profile.
/// Source freshness and the composed frontend/build/cache footprint remain caller-owned.
pub fn source_theorem_module_footprint(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
) -> Result<AcceptedModuleFootprint, String> {
    source_theorem_module_evidence(source, check, symbols, snapshot, policy, None, false)
        .map(|result| result.footprint)
}

/// Produces current trusted statuses, replaying matching retained names through Kernel.
/// Unsupported or incomplete modules never expose partial reuse eligibility.
pub fn source_theorem_module_reuse(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
    previous: Option<&SourceTheoremModuleReuse>,
) -> Result<SourceTheoremModuleReuse, String> {
    source_theorem_module_evidence(source, check, symbols, snapshot, policy, previous, true)
}

fn source_theorem_module_evidence(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
    previous: Option<&SourceTheoremModuleReuse>,
    retain: bool,
) -> Result<SourceTheoremModuleReuse, String> {
    use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson as J, HashClass};
    use mizar_checker::source_statement::{
        SourceStatementRecovery, SourceTheoremRole, SourceTheoremStatus,
    };
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, KernelEvidenceFingerprint, KernelEvidenceProfile,
            KernelFormulaSource, KernelGoalPolarity,
        },
        vc_ir::{AnchorOwner, GenerationSchemaVersion, VcSchemaVersion},
    };

    let incomplete = |reason: &str| {
        Ok(SourceTheoremModuleReuse {
            footprint: AcceptedModuleFootprint {
                incomplete_reasons: vec![reason.to_owned()],
                contracts: Vec::new(),
                implementation: None,
            },
            projections: Vec::new(),
            raw_slices: Vec::new(),
            retained: Vec::new(),
            fresh_count: 0,
            replayed_count: 0,
        })
    };
    let ast = mizar_resolve::symbols::validated_source_symbol_ast(source, symbols)?;
    if mizar_resolve::symbols::source_theorem_module_semantic_payload(&ast, source.module())?
        .is_none()
    {
        return incomplete("theorem.footprint.unsupported_closed_profile");
    };
    let fresh =
        mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
            source,
            check.typed_ast(),
            check.scope(),
            symbols,
            check.labels(),
            check.resolved_labels(),
            None,
        )?;
    if fresh.owners() != check.owners() {
        return Err("theorem.footprint.mismatched_check".to_owned());
    }
    if fresh.owners().iter().any(|(owner, visibility)| {
        owner.role != SourceTheoremRole::Theorem
            || owner.status != SourceTheoremStatus::Unmodified
            || owner.recovery != SourceStatementRecovery::Normal
            || !matches!(*visibility, "public" | "private")
    }) {
        return incomplete("theorem.footprint.unsupported_owner");
    }
    let core = mizar_core::elaborator::lower_source_theorem_skeletons(&fresh, None)?;
    let roots = core
        .obligation_seeds()
        .iter()
        .flat_map(|(_, seed)| seed.context.iter().copied().chain(seed.goal))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    // This validates the original quantified statement and every local guard/goal,
    // including formulas not requested as roots, before the fixed statement below.
    mizar_core::elaborator::source_theorem_formula_payloads(&fresh, &core, &roots)?;
    let vcs = mizar_vc::generator::generate_source_theorem_vcs(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-theorem-local-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let syntax =
        mizar_resolve::symbols::source_theorem_syntax_payloads_from_arena(source, symbols)?;
    let owners = fresh
        .owners()
        .iter()
        .map(|(owner, _)| &owner.symbol)
        .collect::<std::collections::BTreeSet<_>>();
    if owners.is_empty()
        || owners.len() != fresh.owners().len()
        || owners.len()
            != fresh
                .owners()
                .iter()
                .map(|(owner, _)| owner.spelling.as_str())
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        || owners.len() != core.items().len()
        || owners.len() != vcs.vcs().len()
        || owners != syntax.keys().collect()
    {
        return incomplete("theorem.footprint.missing_coverage");
    }
    let hex = |bytes: &[u8]| J::string(source_discharge_hex(bytes));
    let fingerprint = |value: &KernelEvidenceFingerprint| {
        J::array([
            J::string(value.algorithm_id.to_string()),
            hex(&value.digest),
        ])
    };
    let mut projections = Vec::new();
    let mut raw_slices = Vec::new();
    let mut retained = Vec::new();
    let mut fresh_count = 0;
    let mut replayed_count = 0;
    let mut covered = std::collections::BTreeSet::new();
    let mut contracts = Vec::new();
    let mut evidence = Vec::new();
    for vc in vcs.vcs() {
        let AnchorOwner::Theorem(item_id) = &vc.anchor.owner else {
            return incomplete("theorem.footprint.missing_coverage");
        };
        let item = core
            .items()
            .get(*item_id)
            .ok_or_else(|| "theorem.footprint.invalid_owner".to_owned())?;
        let Some((owner, visibility)) = fresh
            .owners()
            .iter()
            .find(|(owner, _)| owner.symbol == item.symbol)
        else {
            return incomplete("theorem.footprint.missing_coverage");
        };
        if !covered.insert(&owner.symbol) {
            return incomplete("theorem.footprint.missing_coverage");
        }
        let contract = J::object([
            ("package", J::string(source.module().package().as_str())),
            ("module", J::string(source.module().path().as_str())),
            ("owner", J::string(&owner.spelling)),
            ("visibility", J::string(*visibility)),
            (
                "statement",
                J::string("forall-set(bound-0,equals(bound-0,bound-0))"),
            ),
            (
                "guarantee",
                J::string("kernel-accepted-untainted-builtin-refutation"),
            ),
        ])
        .map_err(|error| error.to_string())?;
        let contract = CanonicalHashDomain::new(
            HashClass::Interface,
            "mizar-proof/accepted-module-contract",
            SchemaVersion::new(1, 0),
        )
        .hash(&contract, &[]);
        let identity_slice = retain
            .then(|| source_theorem_obligation_identity(source, &fresh, symbols, snapshot, vc.id))
            .transpose()?;
        let previous_names = identity_slice.as_ref().and_then(|(identity, _)| {
            previous
                .filter(|previous| previous.footprint.is_complete())?
                .retained
                .iter()
                .find(|(old_identity, old_policy, _)| {
                    old_identity == identity && *old_policy == policy.policy_fingerprint().hash()
                })
                .map(|(_, _, names)| names.as_slice())
        });
        let replay = previous_names.and_then(|names| {
            check_source_theorem_reflexivity_payload_with_names(
                source,
                &fresh,
                symbols,
                snapshot,
                vc.id,
                policy,
                true,
                Some(names),
            )
            .ok()
            .filter(|(result, decision, _, _, metadata, _, _, _)| {
                result.status() == KernelCheckStatus::Accepted
                    && decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin
                    && metadata.is_some()
            })
        });
        let (result, decision, handoff, _, metadata, checked_core, checked_vcs, names) =
            if let Some(value) = replay {
                replayed_count += 1;
                value
            } else {
                fresh_count += 1;
                match check_source_theorem_reflexivity_payload_with_names(
                    source, &fresh, symbols, snapshot, vc.id, policy, true, None,
                ) {
                    Ok(value) => value,
                    Err(error) => {
                        return incomplete(&format!("theorem.footprint.acceptance:{error}"));
                    }
                }
            };
        if checked_core != core || checked_vcs != vcs {
            return Err("theorem.footprint.mismatched_check".to_owned());
        }
        if metadata.is_none() || !result.used_axioms().is_empty() {
            return incomplete("theorem.footprint.acceptance");
        }
        let envelope = handoff.canonical_evidence();
        if envelope.kernel_profile()
            != KernelEvidenceProfile::v1(1, KernelClauseTautologyPolicy::Reject)
            || !envelope.substitutions().is_empty()
            || envelope.final_goal().polarity != KernelGoalPolarity::AssertFalseForRefutation
        {
            return incomplete("theorem.footprint.unsupported_evidence");
        }
        let mut hypotheses = Vec::new();
        for formula in envelope.formula_evidence() {
            let KernelFormulaSource::LocalHypothesis { local_context_id } = formula.source() else {
                return incomplete("theorem.footprint.unsupported_evidence");
            };
            hypotheses.push(J::array([
                J::string(local_context_id.to_string()),
                fingerprint(formula.formula_fingerprint()),
                hex(formula.formula_bytes()),
            ]));
        }
        // Normalize the actual accepted handoff, replacing source/snapshot/range/debug
        // provenance and allocation-dependent owner ids with authenticated owner syntax.
        // Reflexivity equality instances are derived from these formula bytes by
        // the existing payload checker; this profile has no substitution/import input.
        let accepted_evidence = J::array([
            hex(contract.as_bytes()),
            hex(&syntax[&owner.symbol]),
            J::string(envelope.schema_version().to_string()),
            J::string(envelope.encoding_version().to_string()),
            J::array(envelope.symbol_manifest().iter().map(|entry| {
                J::array([J::string(entry.entry_id.to_string()), hex(&entry.payload)])
            })),
            J::array(envelope.variable_manifest().iter().map(|entry| {
                J::array([J::string(entry.entry_id.to_string()), hex(&entry.payload)])
            })),
            J::array(hypotheses),
            fingerprint(&envelope.final_goal().formula_fingerprint),
            hex(&envelope.final_goal().formula_bytes),
        ]);
        if let Some((identity, slice)) = identity_slice {
            use crate::selection::{
                ProofEvidenceCandidate, ProofEvidenceSet, VcProofSelection,
                merge_artifact_proof_selections, select_winner,
            };
            let origin = KernelEvidenceOrigin::BuiltinDischarge;
            let discharge = J::object([
                ("authenticated_inputs", accepted_evidence.clone()),
                ("proof_names", J::array(names.iter().map(|name| hex(name)))),
                ("policy", hex(policy.policy_fingerprint().hash().as_bytes())),
                (
                    "policy_schema",
                    J::string(policy.schema_version().to_string()),
                ),
                (
                    "checker_schema",
                    J::string(policy.checker_schema_version().to_string()),
                ),
                ("generation_schema", J::string("source-theorem-local-v1")),
                ("vc_schema", J::string("vc-v1")),
                ("kernel_profile", J::string("v1:1:reject")),
                ("evidence_schema", J::string("2")),
                (
                    "candidate_anchor",
                    J::string(identity.obligation_anchor().as_str()),
                ),
            ])
            .map_err(|error| error.to_string())?;
            let discharge = CanonicalHashDomain::new(
                HashClass::Interface,
                "mizar-proof/source-theorem-builtin-discharge",
                SchemaVersion::new(1, 0),
            )
            .hash(&discharge, &[]);
            if decision.class != crate::policy::CandidatePolicyClass::DischargedBuiltin {
                return incomplete("theorem.footprint.acceptance");
            }
            let target = result.target_vc_fingerprint().sort_bytes();
            let id = CandidateSourceId::new(format!(
                "source-theorem-reflexivity-v1:{}",
                source_discharge_hex(&target),
            ))
            .map_err(|error| error.to_string())?;
            let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(
                id,
                &KernelPolicyInput::from_kernel_result(&result, origin),
            )
            .ok_or_else(|| "theorem.footprint.acceptance".to_owned())?
            .with_deterministic_discharge_hash(discharge);
            let selection = select_winner(
                &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
            );
            let merged =
                merge_artifact_proof_selections([], [VcProofSelection::new(vc.id, selection)])
                    .map_err(|error| error.to_string())?;
            let [selection] = <[_; 1]>::try_from(merged)
                .map_err(|_| "theorem.footprint.acceptance".to_owned())?;
            let reference = TrustedUsedAxiomsRef::from_kernel_result(&result, origin)
                .map_err(|error| error.to_string())?;
            let projection = project_status(
                ProofStatusProjectionInput::new(selection, policy.clone(), identity.clone())
                    .with_trusted_used_axioms(reference),
            )
            .map_err(|error| error.to_string())?;
            projections.push(projection);
            raw_slices.push(slice);
            retained.push((identity, policy.policy_fingerprint().hash(), names));
        }
        evidence.push(accepted_evidence);
        contracts.push(contract);
    }
    if covered != owners {
        return incomplete("theorem.footprint.missing_coverage");
    }
    contracts.sort_by_key(|hash| *hash.as_bytes());
    evidence.sort_by_key(mizar_artifact::store::canonical_json_bytes);
    let implementation = J::object([
        ("policy", hex(policy.policy_fingerprint().hash().as_bytes())),
        ("accepted_evidence", J::array(evidence)),
    ])
    .map_err(|error| error.to_string())?;
    Ok(SourceTheoremModuleReuse {
        footprint: AcceptedModuleFootprint {
            incomplete_reasons: Vec::new(),
            contracts,
            implementation: Some(
                CanonicalHashDomain::new(
                    HashClass::Implementation,
                    "mizar-proof/accepted-module-implementation",
                    SchemaVersion::new(1, 0),
                )
                .hash(&implementation, &[]),
            ),
        },
        projections,
        raw_slices,
        retained,
        fresh_count,
        replayed_count,
    })
}

/// Binds original theorem identity to the caller's exact generation and VC schemas.
pub fn source_theorem_obligation_identity_with_schemas(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    schemas: (
        &mizar_vc::vc_ir::GenerationSchemaVersion,
        &mizar_vc::vc_ir::VcSchemaVersion,
    ),
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_artifact::store::{
        CanonicalHashDomain, CanonicalJson, HashClass, canonical_json_bytes,
    };
    use mizar_checker::source_statement::{
        SourceStatementRecovery, SourceTheoremRole, SourceTheoremStatus,
    };
    use mizar_vc::dependency_slice::{DependencySliceInput, try_compute_dependency_slices};

    let fresh =
        mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
            source,
            check.typed_ast(),
            check.scope(),
            symbols,
            check.labels(),
            check.resolved_labels(),
            None,
        )?;
    let invalid = || "theorem.proof.invalid_source_identity".to_owned();
    if check.owners() != fresh.owners() {
        return Err(invalid());
    }
    let core = mizar_core::elaborator::lower_source_theorem_skeletons(&fresh, None)?;
    let roots = core
        .obligation_seeds()
        .iter()
        .flat_map(|(_, seed)| seed.context.iter().copied().chain(seed.goal))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let formulas = mizar_core::elaborator::source_theorem_formula_payloads(&fresh, &core, &roots)?;
    let vcs =
        mizar_vc::generator::generate_source_theorem_vcs(&core, snapshot, schemas.0, schemas.1)?;
    let (vc, goal, context) = vcs.source_theorem_canonical_components(vc_id, &core, &formulas)?;
    let slices = try_compute_dependency_slices(DependencySliceInput {
        vc_set: &vcs,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    let slice = slices
        .slice_for(vc_id)
        .cloned()
        .ok_or_else(|| "theorem.proof.invalid_source_canonical_inputs".to_owned())?;
    let syntax =
        mizar_resolve::symbols::source_theorem_syntax_payloads_from_arena(source, symbols)?;
    let mizar_vc::vc_ir::AnchorOwner::Theorem(item_id) =
        &vcs.vc(vc_id).ok_or_else(invalid)?.anchor.owner
    else {
        return Err(invalid());
    };
    let item = core.items().get(*item_id).ok_or_else(invalid)?;
    let (owner, visibility) = fresh
        .owners()
        .iter()
        .find(|(owner, _)| owner.symbol == item.symbol)
        .ok_or_else(invalid)?;
    if syntax.len() != fresh.owners().len()
        || owner.role != SourceTheoremRole::Theorem
        || owner.status != SourceTheoremStatus::Unmodified
        || owner.recovery != SourceStatementRecovery::Normal
        || !matches!(*visibility, "public" | "private")
    {
        return Err(invalid());
    }
    let syntax = syntax.get(&owner.symbol).ok_or_else(invalid)?;
    let module = owner.symbol.module();
    let owner = CanonicalJson::object([
        (
            "package_id",
            CanonicalJson::string(module.package().as_str()),
        ),
        ("module_path", CanonicalJson::string(module.path().as_str())),
        ("namespace", CanonicalJson::string(module.path().as_str())),
        ("spelling", CanonicalJson::string(&owner.spelling)),
        ("role", CanonicalJson::string("theorem")),
        ("status", CanonicalJson::string("unmodified")),
        ("visibility", CanonicalJson::string(*visibility)),
    ])
    .map_err(|error| error.to_string())?;
    let candidate = mizar_vc::vc_ir::source_theorem_candidate_anchor_hash(
        &canonical_json_bytes(&owner),
        syntax,
        vc,
        goal,
        context,
    )?;
    let candidate = ObligationAnchor::new(format!(
        "source-theorem-candidate-anchor-v1:{}",
        source_discharge_hex(candidate.as_bytes()),
    ))
    .map_err(|error| error.to_string())?;
    let obligation = CanonicalJson::object([
        (
            "obligation_anchor",
            CanonicalJson::string(candidate.as_str()),
        ),
        (
            "vc_fingerprint",
            CanonicalJson::string(source_discharge_hex(vc.hash().as_bytes())),
        ),
        (
            "canonical_goal_hash",
            CanonicalJson::string(source_discharge_hex(goal.as_bytes())),
        ),
        (
            "local_context_fingerprint",
            CanonicalJson::string(source_discharge_hex(context.hash().as_bytes())),
        ),
        (
            "vc_local_dependency_slice_fingerprint",
            CanonicalJson::string(source_discharge_hex(slice.fingerprint().hash().as_bytes())),
        ),
    ])
    .map_err(|error| error.to_string())?;
    let fingerprint = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-theorem-original-obligation",
        SchemaVersion::new(1, 0),
    )
    .hash(&obligation, &[]);
    let identity = ProofObligationIdentity::new(
        candidate.as_str().to_owned(),
        candidate,
        fingerprint,
        vc.hash(),
        context.hash(),
        slice.fingerprint().hash(),
    )
    .map_err(|error| error.to_string())?;
    Ok((identity, slice))
}

/// Binds genuine original theorem content to its full conservative Open dependency slice.
/// Source/snapshot freshness remains caller-owned; this grants no acceptance or reuse authority.
pub fn source_theorem_obligation_identity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    check: &mizar_checker::type_checker::SourceTheoremCheck<'_>,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    source_theorem_obligation_identity_with_schemas(
        source,
        check,
        symbols,
        snapshot,
        vc_id,
        (
            &mizar_vc::vc_ir::GenerationSchemaVersion::new("source-theorem-local-v1"),
            &mizar_vc::vc_ir::VcSchemaVersion::new("vc-v1"),
        ),
    )
}

/// Derives raw canonical VC, goal and visible-context content from one source call.
/// These components do not authorize acceptance, proof reuse or publication.
pub fn source_registration_canonical_components(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<(mizar_vc::vc_ir::CanonicalVcFingerprint, Hash, Hash), String> {
    use mizar_vc::vc_ir::{
        GenerationSchemaVersion, PremiseRef, VcFormulaRef, VcGeneratedFormulaShape, VcSchemaVersion,
    };
    use std::collections::BTreeSet;

    const INVALID: &str = "registration.proof.invalid_source_components";
    let check =
        mizar_checker::registration_resolution::check_source_existential_registration_proof(
            source, nodes, symbols,
        )?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&check)?;
    let vcs = mizar_vc::generator::generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let owners =
        mizar_resolve::symbols::source_registration_owner_payloads_from_arena(source, symbols)?;
    let mut references = Vec::new();
    for vc in vcs.vcs() {
        references.push(vc.goal);
        for premise in &vc.premises {
            let PremiseRef::GeneratedFact { formula } = premise else {
                return Err(INVALID.to_owned());
            };
            references.push(*formula);
        }
    }
    let mut roots = BTreeSet::new();
    let mut visited = BTreeSet::new();
    while let Some(reference) = references.pop() {
        match reference {
            VcFormulaRef::Core(id) => {
                roots.insert(id);
            }
            VcFormulaRef::Generated(id) => {
                if !visited.insert(id) {
                    continue;
                }
                match &vcs
                    .generated_formula(id)
                    .ok_or_else(|| INVALID.to_owned())?
                    .shape
                {
                    VcGeneratedFormulaShape::Ref(child) | VcGeneratedFormulaShape::Not(child) => {
                        references.push(*child);
                    }
                    VcGeneratedFormulaShape::And(children)
                    | VcGeneratedFormulaShape::Or(children) => {
                        references.extend(children);
                    }
                    _ => return Err(INVALID.to_owned()),
                }
            }
            _ => return Err(INVALID.to_owned()),
        }
    }
    let formulas = mizar_core::elaborator::source_registration_formula_payloads(
        &check,
        &core,
        &owners,
        &roots.into_iter().collect::<Vec<_>>(),
    )?;
    let fingerprints = vcs.source_registration_canonical_fingerprints(&core, &formulas)?;
    let full = fingerprints.get(&vc_id).ok_or_else(|| INVALID.to_owned())?;
    let (goal, context) =
        vcs.source_registration_canonical_goal_context(vc_id, &core, &formulas)?;
    Ok((*full, goal, context))
}

/// Binds genuine source producers into a candidate anchor and canonical content.
/// Matching this candidate alone does not authorize proof reuse or acceptance.
pub fn source_registration_candidate_anchor(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ObligationAnchor,
        mizar_vc::vc_ir::CanonicalVcFingerprint,
        Hash,
        Hash,
    ),
    String,
> {
    use mizar_vc::vc_ir::{
        GenerationSchemaVersion, PremiseRef, VcFormulaRef, VcGeneratedFormulaShape, VcSchemaVersion,
    };
    use std::collections::BTreeSet;

    const INVALID: &str = "registration.proof.invalid_source_anchor";
    let check =
        mizar_checker::registration_resolution::check_source_existential_registration_proof(
            source, nodes, symbols,
        )?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&check)?;
    let vcs = mizar_vc::generator::generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let owners =
        mizar_resolve::symbols::source_registration_owner_payloads_from_arena(source, symbols)?;
    let mut references = Vec::new();
    for vc in vcs.vcs() {
        references.push(vc.goal);
        for premise in &vc.premises {
            let PremiseRef::GeneratedFact { formula } = premise else {
                return Err(INVALID.to_owned());
            };
            references.push(*formula);
        }
    }
    let mut roots = BTreeSet::new();
    let mut visited = BTreeSet::new();
    while let Some(reference) = references.pop() {
        match reference {
            VcFormulaRef::Core(id) => {
                roots.insert(id);
            }
            VcFormulaRef::Generated(id) => {
                if !visited.insert(id) {
                    continue;
                }
                match &vcs
                    .generated_formula(id)
                    .ok_or_else(|| INVALID.to_owned())?
                    .shape
                {
                    VcGeneratedFormulaShape::Ref(child) | VcGeneratedFormulaShape::Not(child) => {
                        references.push(*child);
                    }
                    VcGeneratedFormulaShape::And(children)
                    | VcGeneratedFormulaShape::Or(children) => {
                        references.extend(children);
                    }
                    _ => return Err(INVALID.to_owned()),
                }
            }
            _ => return Err(INVALID.to_owned()),
        }
    }
    let formulas = mizar_core::elaborator::source_registration_formula_payloads(
        &check,
        &core,
        &owners,
        &roots.into_iter().collect::<Vec<_>>(),
    )?;
    let fingerprints = vcs.source_registration_canonical_fingerprints(&core, &formulas)?;
    let syntax =
        mizar_resolve::symbols::source_registration_syntax_payloads_from_arena(source, symbols)?;
    let mut item_owners = std::collections::BTreeMap::new();
    let mut item_syntax = std::collections::BTreeMap::new();
    for (id, item) in core.items().iter() {
        if item.kind != mizar_core::core_ir::CoreItemKind::Registration {
            continue;
        }
        item_owners.insert(
            id,
            owners
                .get(&item.symbol)
                .ok_or_else(|| INVALID.to_owned())?
                .clone(),
        );
        item_syntax.insert(
            id,
            syntax
                .get(&item.symbol)
                .ok_or_else(|| INVALID.to_owned())?
                .clone(),
        );
    }
    if item_syntax.len() != syntax.len() {
        return Err(INVALID.to_owned());
    }
    let candidates = vcs.source_registration_candidate_anchor_hashes(
        &core,
        &formulas,
        &item_syntax,
        &item_owners,
    )?;
    let candidate = candidates.get(&vc_id).ok_or_else(|| INVALID.to_owned())?;
    let full = fingerprints.get(&vc_id).ok_or_else(|| INVALID.to_owned())?;
    let (goal, context) =
        vcs.source_registration_canonical_goal_context(vc_id, &core, &formulas)?;
    let anchor = ObligationAnchor::new(format!(
        "source-registration-candidate-anchor-v1:{}",
        source_discharge_hex(candidate.as_bytes()),
    ))
    .map_err(|_| INVALID.to_owned())?;
    Ok((anchor, *full, goal, context))
}

/// Returns the original source VC's conservative dependency slice.
/// The numeric handle and incomplete fingerprint do not authorize reuse or publication.
pub fn source_registration_dependency_slice(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<mizar_vc::dependency_slice::DependencySlice, String> {
    use mizar_vc::{
        dependency_slice::{DependencySliceInput, try_compute_dependency_slices},
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };

    let check =
        mizar_checker::registration_resolution::check_source_existential_registration_proof(
            source, nodes, symbols,
        )?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&check)?;
    let vcs = mizar_vc::generator::generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let slices = try_compute_dependency_slices(DependencySliceInput {
        vc_set: &vcs,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    slices
        .slice_for(vc_id)
        .cloned()
        .ok_or_else(|| "registration.proof.invalid_source_dependency_slice".to_owned())
}

/// Assembles raw original-source identity with its full conservative Open slice.
/// This incomplete VC-local readout does not authorize acceptance, reuse or publication.
pub fn source_registration_obligation_identity(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
) -> Result<
    (
        ProofObligationIdentity,
        mizar_vc::dependency_slice::DependencySlice,
    ),
    String,
> {
    use mizar_artifact::store::{CanonicalHashDomain, CanonicalJson, HashClass};

    let (anchor, vc, goal, context) =
        source_registration_candidate_anchor(source, nodes, symbols, snapshot, vc_id)?;
    let slice = source_registration_dependency_slice(source, nodes, symbols, snapshot, vc_id)?;
    let obligation = CanonicalJson::object([
        ("obligation_anchor", CanonicalJson::string(anchor.as_str())),
        (
            "vc_fingerprint",
            CanonicalJson::string(source_discharge_hex(vc.hash().as_bytes())),
        ),
        (
            "canonical_goal_hash",
            CanonicalJson::string(source_discharge_hex(goal.as_bytes())),
        ),
        (
            "local_context_fingerprint",
            CanonicalJson::string(source_discharge_hex(context.as_bytes())),
        ),
        (
            "vc_local_dependency_slice_fingerprint",
            CanonicalJson::string(source_discharge_hex(slice.fingerprint().hash().as_bytes())),
        ),
    ])
    .map_err(|error| error.to_string())?;
    let fingerprint = CanonicalHashDomain::new(
        HashClass::Interface,
        "mizar-proof/source-registration-original-obligation",
        SchemaVersion::new(1, 0),
    )
    .hash(&obligation, &[]);
    let identity = ProofObligationIdentity::new(
        anchor.as_str().to_owned(),
        anchor,
        fingerprint,
        vc.hash(),
        context,
        slice.fingerprint().hash(),
    )
    .map_err(|error| error.to_string())?;
    Ok((identity, slice))
}

/// One complete local registration input. Only the current resolved source,
/// typed arena and symbol environment are authoritative, as in normal checking.
#[derive(PartialEq, Eq)]
pub struct RegistrationSatProblem {
    core: mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    vc: mizar_vc::vc_ir::VcIr,
    handoff: mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    candidate: Vec<u8>,
    problem: mizar_kernel::sat_encoding::EncodedSatProblem,
}

/// Evidence for the exact SAT step only. This cannot project a proof status.
pub struct RegistrationRefutation {
    input: RegistrationSatProblem,
    method: &'static str,
    checker_version: u16,
    proof: Vec<u8>,
}

impl RegistrationSatProblem {
    /// Rebuild the authoritative registration without invoking an ATP or SAT solver.
    pub fn reconstruct(
        source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
        nodes: &mizar_checker::typed_ast::TypedArena,
        symbols: &mizar_resolve::env::SymbolEnv,
        snapshot: mizar_session::BuildSnapshotId,
        vc_id: VcId,
        candidate: &[u8],
        policy: &VerifierPolicy,
    ) -> Result<Self, String> {
        use crate::policy::{
            DEFAULT_CHECKER_SCHEMA_VERSION, KernelEvidenceFormat, POLICY_SCHEMA_VERSION,
        };
        use mizar_kernel::{
            certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
            checker::prepare_registration_sat,
            clause::{SymbolKind, Term},
            formula_evidence::{Formula, FormulaEvidenceParseContext, parse_formula_evidence},
        };
        use mizar_vc::{
            discharge::{DischargeInput, DischargePolicy, try_discharge},
            generator::generate_source_existential_registration,
            kernel_evidence_handoff::build_source_existential_kernel_handoff,
            vc_ir::{GenerationSchemaVersion, VcSchemaVersion, VcStatus},
        };
        const INVALID: &str = "registration.sat.invalid_candidate";
        if policy.schema_version() != POLICY_SCHEMA_VERSION
            || policy.checker_schema_version() != DEFAULT_CHECKER_SCHEMA_VERSION
            || !policy
                .kernel_evidence_formats()
                .contains(&KernelEvidenceFormat::FormulaSubstitution)
        {
            return Err("registration.sat.unsupported_policy".into());
        }
        let checked =
            mizar_checker::registration_resolution::check_source_existential_registration_proof(
                source, nodes, symbols,
            )?;
        let core = mizar_core::elaborator::lower_source_existential_registration(&checked)?;
        let original = generate_source_existential_registration(
            &core,
            snapshot,
            &GenerationSchemaVersion::new("source-existential-registration-v1"),
            &VcSchemaVersion::new("vc-v1"),
        )?;
        let discharge = try_discharge(DischargeInput {
            vc_set: &original,
            policy: &DischargePolicy::default(),
        })
        .map_err(|error| error.to_string())?;
        let vcs = discharge.vc_set();
        let vc = vcs
            .vc(vc_id)
            .filter(|vc| vc.status == VcStatus::NeedsAtp)
            .ok_or(INVALID)?;
        let limit = vc
            .proof_hint
            .as_ref()
            .and_then(|hint| hint.max_axioms)
            .unwrap_or(128);
        if vc.premises.len() > limit as usize {
            return Err(mizar_atp::problem::AtpProblemError::AxiomBudgetExceeded {
                assembled: vc.premises.len(),
                max_axioms: limit,
            }
            .to_string());
        }
        let handoff = build_source_existential_kernel_handoff(&core, vcs, vc_id)?;
        let (target, context) = source_kernel_context(&handoff, INVALID)?;
        let mut parse = FormulaEvidenceParseContext::v1(
            Fingerprint::new(target.algorithm_id, target.digest.clone()),
            KernelProfileRecord::v1(1, ClauseTautologyPolicy::Reject),
        );
        let original = parse_formula_evidence(&handoff.encode_local_evidence(None)?, &parse)
            .map_err(|error| format!("{error:?}"))?;
        parse.accepted_schema_versions = [2].into();
        let parsed =
            parse_formula_evidence(candidate, &parse).map_err(|error| format!("{error:?}"))?;
        // v2 adds one reflexivity instance for the closed witness actually
        // substituted into every definition. No other payload may change.
        let [(1, Formula::Atom(equality))] = parsed.equality_instances() else {
            return Err(INVALID.into());
        };
        let [choice @ Term::Application { symbol, arguments }, other] =
            equality.arguments.as_slice()
        else {
            return Err(INVALID.into());
        };
        if equality.symbol.kind != SymbolKind::Equality
            || choice != other
            || symbol.kind != SymbolKind::FunctorPredicate
            || !arguments.is_empty()
            || original.substitutions().is_empty()
            || original.substitutions().iter().any(|s| {
                !matches!(s.payload.replacements.as_slice(),
                [replacement] if replacement.actual_term == *choice)
            })
            || parsed.symbol_manifest() != original.symbol_manifest()
            || parsed.variable_manifest() != original.variable_manifest()
            || parsed.formulas().len() != vc.premises.len()
            || parsed.formulas() != original.formulas()
            || parsed.substitutions() != original.substitutions()
            || parsed.provenance() != original.provenance()
            || parsed.final_goal() != original.final_goal()
        {
            return Err(INVALID.into());
        }
        let problem = prepare_registration_sat(&target, &parsed, &context)
            .map_err(|error| format!("{error:?}"))?;
        Ok(Self {
            core,
            snapshot,
            vc: vc.clone(),
            handoff,
            candidate: candidate.to_vec(),
            problem,
        })
    }

    #[must_use]
    pub fn problem(&self) -> &mizar_kernel::sat_encoding::EncodedSatProblem {
        &self.problem
    }

    /// Check untrusted bytes, including saved proofs, against this fresh input.
    pub fn check(self, proof: &[u8]) -> Result<RegistrationRefutation, String> {
        mizar_kernel::sat_checker::check_lrat(&self.problem, proof)?;
        Ok(RegistrationRefutation {
            input: self,
            method: RegistrationRefutation::METHOD,
            checker_version: RegistrationRefutation::CHECKER_VERSION,
            proof: proof.to_vec(),
        })
    }
}

impl RegistrationRefutation {
    const METHOD: &'static str = "text-lrat/ordered-rup/v1";
    const CHECKER_VERSION: u16 = 1;

    #[must_use]
    pub fn proof(&self) -> &[u8] {
        &self.proof
    }

    /// Require the current reconstruction even if the old DIMACS still refutes.
    pub fn replay(&self, current: &RegistrationSatProblem) -> Result<(), String> {
        if self.method != Self::METHOD
            || self.checker_version != Self::CHECKER_VERSION
            || self.input != *current
        {
            return Err("registration.sat.foreign_refutation".into());
        }
        mizar_kernel::sat_checker::check_lrat(current.problem(), &self.proof).map_err(String::from)
    }
}

/// Freshly checks one authentic NeedsAtp registration candidate under the current policy.
/// The returned check and classification do not authorize activation or publication.
pub fn check_source_registration_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    check_source_registration_candidate_payload(
        source,
        nodes,
        symbols,
        snapshot,
        vc_id,
        (encoding.0, encoding.1, false),
        policy,
    )?
    .ok_or_else(|| "registration.proof.invalid_source_candidate".to_owned())
    .map(|(result, decision, _, _, _)| (result, decision))
}

/// Attempts one policy-bounded source candidate screen and fresh normal Kernel check.
/// Absence supplies no checked result, activation or publication authority.
pub fn try_check_source_registration_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policy: &VerifierPolicy,
) -> Result<Option<(KernelCheckResult, crate::policy::PolicyDecision)>, String> {
    check_source_registration_candidate_payload(
        source,
        nodes,
        symbols,
        snapshot,
        vc_id,
        (encoding.0, encoding.1, true),
        policy,
    )
    .map(|output| output.map(|(result, decision, _, _, _)| (result, decision)))
}

/// Freshly checks a source ATP candidate and retains raw same-call metadata.
/// The returned candidate and metadata do not authorize publication or proof reuse.
pub fn check_source_registration_candidate_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_atp::backend::BackendCandidateEvidence,
    ),
    String,
> {
    check_source_registration_candidate_payload(
        source,
        nodes,
        symbols,
        snapshot,
        vc_id,
        (encoding.0, encoding.1, false),
        policy,
    )?
    .ok_or_else(|| "registration.proof.invalid_source_candidate".to_owned())
    .map(|(result, decision, metadata, candidate, _)| (result, decision, metadata, candidate))
}

#[expect(
    clippy::type_complexity,
    reason = "Keeps the shared optional result explicit without a single-use alias"
)]
fn check_source_registration_candidate_payload(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
        bool,
    ),
    policy: &VerifierPolicy,
) -> Result<
    Option<(
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        mizar_atp::backend::BackendCandidateEvidence,
        mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    )>,
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };
    use mizar_atp::backend::{
        BackendCandidatePayload, build_source_registration_candidate_inputs,
        screen_source_registration_candidate,
    };
    use mizar_checker::registration_resolution::check_source_existential_registration_proof;
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        discharge::{DischargeInput, DischargePolicy, try_discharge},
        generator::generate_source_existential_registration,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_existential_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };
    let invalid = || "registration.proof.invalid_source_candidate".to_owned();
    let check = check_source_existential_registration_proof(source, nodes, symbols)?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&check)?;
    let original = generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let discharge = try_discharge(DischargeInput {
        vc_set: &original,
        policy: &DischargePolicy::default(),
    })
    .map_err(|error| format!("registration.proof.discharge:{error:?}"))?;
    let vcs = discharge.vc_set();
    let (encoded, candidate) = if encoding.2 {
        let Some(pair) = screen_source_registration_candidate(
            &core,
            vcs,
            vc_id,
            encoding.0,
            encoding.1,
            policy.instance_search_limits(),
        )?
        else {
            return Ok(None);
        };
        pair
    } else {
        build_source_registration_candidate_inputs(&core, vcs, vc_id, encoding.0, encoding.1)?
    };
    let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = candidate.payload() else {
        return Err(invalid());
    };
    let encoded_problem_matches = !bytes.is_empty()
        && candidate.target_binding() == encoded.target_binding()
        && candidate.encoded_problem_hash() == encoded.input_hash()
        && candidate.provenance_hash() == encoded.provenance_hash()
        && candidate.formula_label_refs() == encoded.formula_labels()
        && candidate.symbol_binding_refs() == encoded.symbol_bindings();
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedFormulaSubstitution {
        encoded_problem_matches,
    }) {
        return Err("registration.proof.kernel_policy_rejected".into());
    }
    let handoff = build_source_existential_kernel_handoff(&core, vcs, vc_id)?;
    let envelope = handoff.canonical_evidence();
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err(invalid()),
    };
    let target = envelope.target_vc();
    let mut parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    parse_context.accepted_schema_versions.insert(2);
    let parsed = parse_formula_evidence(bytes, &parse_context)
        .map_err(|error| format!("registration.proof.parse:{error:?}"))?;
    let (result, _) = check_source_kernel_handoff(
        &handoff,
        &parsed,
        "registration.proof.invalid_source_candidate",
    )?;
    let input = KernelPolicyInput::from_kernel_result(
        &result,
        KernelEvidenceOrigin::AtpFormulaSubstitution,
    );
    let accepted = input.accepted_evidence_hash();
    let polarity = input.accepted_goal_polarity();
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = if decision.class == crate::policy::CandidatePolicyClass::KernelVerified
        && result.status() == KernelCheckStatus::Accepted
        && !result.policy_taint()
        && result.evidence_check_kind()
            == Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
        && polarity == Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        accepted
            .zip(handoff.local_evidence_component_hashes().ok())
            .map(|(accepted, components)| {
                let [
                    kernel_profile_fingerprint,
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                ] = [
                    ("profile", components[0]),
                    ("formula", components[1]),
                    ("substitutions", components[2]),
                    ("provenance", components[3]),
                ]
                .map(|(kind, digest)| ArtifactHashRef {
                    class: ArtifactHashClass::Interface,
                    schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
                    schema_version: SchemaVersion::new(1, 0),
                    digest,
                });
                KernelAcceptanceMetadata {
                    kernel_profile_fingerprint,
                    verifier_policy_fingerprint: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/verifier-policy".into(),
                        schema_version: SchemaVersion::new(policy.schema_version(), 0),
                        digest: policy.policy_fingerprint().hash(),
                    },
                    checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
                    evidence_schema_version: SchemaVersion::new(parsed.schema_version(), 0),
                    target_binding_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: handoff.canonical_hash(),
                    },
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                    formula_context_hash: None,
                    accepted_result_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/kernel-accepted-evidence".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: accepted,
                    },
                }
            })
    } else {
        None
    };
    Ok(Some((result, decision, metadata, candidate, handoff)))
}

/// Freshly checks one authentic direct-premise source discharge candidate.
/// The returned check and classification do not authorize activation or publication.
pub fn check_source_registration_discharge_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<(KernelCheckResult, crate::policy::PolicyDecision), String> {
    check_source_registration_discharge_payload(source, nodes, symbols, snapshot, vc_id, policy)
        .map(|(result, decision, _, _)| (result, decision))
}

/// Freshly checks a source discharge candidate and associates raw same-call metadata.
/// The metadata does not authorize activation, publication, or proof reuse.
pub fn check_source_registration_discharge_metadata(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
    ),
    String,
> {
    check_source_registration_discharge_payload(source, nodes, symbols, snapshot, vc_id, policy)
        .map(|(result, decision, metadata, _)| (result, decision, metadata))
}

fn check_source_registration_discharge_payload(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        KernelCheckResult,
        crate::policy::PolicyDecision,
        Option<mizar_artifact::proof_witness::KernelAcceptanceMetadata>,
        Vec<u8>,
    ),
    String,
> {
    use crate::policy::{PolicyCandidate, ProofPolicyEvaluator};
    use mizar_artifact::{
        proof_witness::KernelAcceptanceMetadata,
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        discharge::{DischargeInput, DischargePolicy, try_discharge},
        generator::generate_source_existential_registration,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_existential_discharge_candidate,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };
    let checked =
        mizar_checker::registration_resolution::check_source_existential_registration_proof(
            source, nodes, symbols,
        )?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&checked)?;
    let original = generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let discharge = try_discharge(DischargeInput {
        vc_set: &original,
        policy: &DischargePolicy::default(),
    })
    .map_err(|error| format!("registration.proof.discharge:{error:?}"))?;
    let handoff =
        build_source_existential_discharge_candidate(&core, &original, vc_id, &discharge)?;
    let bytes = handoff
        .encode_local_evidence(None)
        .map_err(|_| "registration.proof.invalid_source_candidate".to_owned())?;
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: !bytes.is_empty()
            && handoff.context_identity_is_consistent(),
    }) {
        return Err("registration.proof.kernel_policy_rejected".into());
    }
    let envelope = handoff.canonical_evidence();
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
        KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
        _ => return Err("registration.proof.invalid_source_candidate".into()),
    };
    let target = envelope.target_vc();
    let parse_context = FormulaEvidenceParseContext::v1(
        Fingerprint::new(target.algorithm_id, target.digest.clone()),
        KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = parse_formula_evidence(&bytes, &parse_context)
        .map_err(|error| format!("registration.proof.parse:{error:?}"))?;
    let (result, _) = check_source_kernel_handoff(
        &handoff,
        &parsed,
        "registration.proof.invalid_source_candidate",
    )?;
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let accepted = input.accepted_evidence_hash();
    let polarity = input.accepted_goal_polarity();
    let decision = evaluator.evaluate_candidate(&PolicyCandidate::KernelResult(input));
    let metadata = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin
        && result.status() == KernelCheckStatus::Accepted
        && !result.policy_taint()
        && result.evidence_check_kind()
            == Some(mizar_kernel::checker::KernelEvidenceCheckKind::ProofObligation)
        && polarity == Some(AcceptedGoalPolarity::AssertFalseForRefutation)
    {
        accepted
            .zip(handoff.local_evidence_component_hashes().ok())
            .map(|(accepted, components)| {
                let [
                    kernel_profile_fingerprint,
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                ] = [
                    ("profile", components[0]),
                    ("formula", components[1]),
                    ("substitutions", components[2]),
                    ("provenance", components[3]),
                ]
                .map(|(kind, digest)| ArtifactHashRef {
                    class: ArtifactHashClass::Interface,
                    schema_family: format!("mizar-vc/local-evidence-component/{kind}"),
                    schema_version: SchemaVersion::new(1, 0),
                    digest,
                });
                KernelAcceptanceMetadata {
                    kernel_profile_fingerprint,
                    verifier_policy_fingerprint: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/verifier-policy".into(),
                        schema_version: SchemaVersion::new(policy.schema_version(), 0),
                        digest: policy.policy_fingerprint().hash(),
                    },
                    checker_schema_version: SchemaVersion::new(policy.checker_schema_version(), 0),
                    evidence_schema_version: SchemaVersion::new(envelope.schema_version(), 0),
                    target_binding_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-vc/kernel-evidence-handoff-canonical".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: handoff.canonical_hash(),
                    },
                    formula_evidence_hash,
                    substitution_evidence_hash,
                    provenance_hash,
                    formula_context_hash: None,
                    accepted_result_hash: ArtifactHashRef {
                        class: ArtifactHashClass::Interface,
                        schema_family: "mizar-proof/kernel-accepted-evidence".into(),
                        schema_version: SchemaVersion::new(1, 0),
                        digest: accepted,
                    },
                }
            })
    } else {
        None
    };
    Ok((result, decision, metadata, bytes))
}

fn check_source_kernel_handoff(
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    parsed: &mizar_kernel::formula_evidence::ParsedKernelEvidence,
    invalid: &str,
) -> Result<(KernelCheckResult, Option<u16>), String> {
    use mizar_kernel::checker::{
        KernelCheckPolicy, KernelEvidenceCheckInput, KernelEvidenceCheckKind,
        KernelEvidenceCheckLimits, check_kernel_evidence_with_schema,
    };
    let (target, context) = source_kernel_context(handoff, invalid)?;
    Ok(check_kernel_evidence_with_schema(
        KernelEvidenceCheckInput {
            target_vc_fingerprint: &target,
            evidence: parsed,
            formula_context: Some(&context),
            check_kind: KernelEvidenceCheckKind::ProofObligation,
            policy: KernelCheckPolicy::default(),
            limits: KernelEvidenceCheckLimits::default(),
        },
    ))
}

fn source_kernel_context(
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    invalid: &str,
) -> Result<
    (
        mizar_kernel::rejection::TargetVcFingerprint,
        mizar_kernel::checker::FormulaEvidenceContext,
    ),
    String,
> {
    use mizar_kernel::{
        certificate_parser::Fingerprint,
        checker::{
            FormulaEvidenceContext, ImportedFactContextLimits, KernelContextIdentityEntry,
            KernelContextIdentityPayload, KernelContextIdentitySource, KernelFormulaProducerRef,
            KernelVcGeneratedFormulaId,
        },
        rejection::TargetVcFingerprint,
    };
    use mizar_vc::{
        kernel_evidence_handoff::KernelContextIdentitySource as SourceContext, vc_ir::VcFormulaRef,
    };
    let target = handoff.canonical_evidence().target_vc();
    let target = TargetVcFingerprint::new(target.algorithm_id, target.digest.clone());
    let entries = handoff
        .context_identity()
        .entries()
        .iter()
        .map(|entry| {
            let source = match entry.source() {
                SourceContext::LocalHypothesis { local_context_id } => {
                    KernelContextIdentitySource::LocalHypothesis { local_context_id }
                }
                SourceContext::CitedPremise { local_context_id } => {
                    KernelContextIdentitySource::CitedPremise { local_context_id }
                }
                SourceContext::GeneratedVcFact { vc_fact_id } => {
                    KernelContextIdentitySource::GeneratedVcFact { vc_fact_id }
                }
                _ => return Err(invalid.to_owned()),
            };
            let producer = match entry.producer_formula_ref() {
                VcFormulaRef::Core(id) => KernelFormulaProducerRef::Core(id),
                VcFormulaRef::Generated(id) => {
                    KernelFormulaProducerRef::Generated(KernelVcGeneratedFormulaId::new(id.index()))
                }
                _ => return Err(invalid.to_owned()),
            };
            Ok(KernelContextIdentityEntry::new(
                source,
                entry.formula_id(),
                Fingerprint::new(
                    entry.formula_fingerprint().algorithm_id,
                    entry.formula_fingerprint().digest.clone(),
                ),
                producer,
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let requirements = handoff.formula_context_requirements();
    if requirements.is_some_and(|context| {
        !context.imported_axioms.is_empty() || !context.imported_theorems.is_empty()
    }) {
        return Err(invalid.to_owned());
    }
    let context = FormulaEvidenceContext::with_context_identity(
        Some(handoff.context_identity_hash().as_bytes().to_vec()),
        Vec::new(),
        Vec::new(),
        Some(KernelContextIdentityPayload::new(
            target.clone(),
            handoff.canonical_hash(),
            handoff.context_identity_hash(),
            entries,
        )),
        ImportedFactContextLimits::default(),
    )
    .map_err(|error| format!("registration.proof.context:{error:?}"))?;
    Ok((target, context))
}

/// Freshly selects one source-bound candidate under the supplied policy.
/// The selection provides no activation, witness or publication authority.
pub fn select_source_registration_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::{
        policy::CandidatePolicyClass,
        selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner},
    };
    use mizar_vc::{
        discharge::{DischargeInput, DischargePolicy, try_discharge},
        generator::generate_source_existential_registration,
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };
    let (result, decision) = check_source_registration_candidate(
        source,
        nodes,
        symbols,
        snapshot,
        vc_id,
        encoding.clone(),
        policy,
    )?;
    let checked =
        mizar_checker::registration_resolution::check_source_existential_registration_proof(
            source, nodes, symbols,
        )?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&checked)?;
    let original = generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    let discharge = try_discharge(DischargeInput {
        vc_set: &original,
        policy: &DischargePolicy::default(),
    })
    .map_err(|error| format!("registration.proof.discharge:{error:?}"))?;
    let (encoded, actual) = mizar_atp::backend::build_source_registration_candidate_inputs(
        &core,
        discharge.vc_set(),
        vc_id,
        encoding.0,
        encoding.1,
    )?;
    let target = result.target_vc_fingerprint();
    let fingerprint = encoded.target_binding().fingerprint();
    if target.algorithm_id != fingerprint.algorithm_id() || target.digest != fingerprint.digest() {
        return Err("registration.proof.invalid_source_candidate".into());
    }
    let id = CandidateSourceId::new(actual.candidate_id()).map_err(|error| error.to_string())?;
    let candidate = if decision.class == CandidatePolicyClass::KernelVerified {
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(
                &result,
                KernelEvidenceOrigin::AtpFormulaSubstitution,
            ),
        )
        .ok_or_else(|| "registration.proof.invalid_source_candidate".to_owned())?
    } else {
        ProofEvidenceCandidate::new(id, decision)
    }
    .with_provenance_hash(actual.provenance_hash());
    Ok(select_winner(
        &ProofEvidenceSet::new(target.sort_bytes(), encoded.input_hash(), policy.clone())
            .with_candidates([candidate]),
    ))
}

/// Proves the authenticated local existential registration and returns its local database.
pub fn prove_source_existential_registration(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &VerifierPolicy,
) -> Result<mizar_checker::registration_resolution::RegistrationDatabase, String> {
    use crate::policy::{CandidatePolicyClass, PolicyCandidate, ProofPolicyEvaluator};
    use mizar_checker::registration_resolution::{
        ActivationInput, RegistrationDatabase, check_source_existential_registration_proof,
    };
    use mizar_kernel::{
        certificate_parser::{ClauseTautologyPolicy, Fingerprint, KernelProfileRecord},
        formula_evidence::{FormulaEvidenceParseContext, parse_formula_evidence},
    };
    use mizar_vc::{
        generator::generate_source_existential_registration,
        kernel_evidence_handoff::{
            KernelClauseTautologyPolicy, build_source_existential_kernel_handoff,
        },
        vc_ir::{GenerationSchemaVersion, VcSchemaVersion},
    };
    let invalid = || "registration.proof.invalid_source_evidence".to_owned();
    let check = check_source_existential_registration_proof(source, nodes, symbols)?;
    let core = mizar_core::elaborator::lower_source_existential_registration(&check)?;
    let vcs = generate_source_existential_registration(
        &core,
        snapshot,
        &GenerationSchemaVersion::new("source-existential-registration-v1"),
        &VcSchemaVersion::new("vc-v1"),
    )?;
    if vcs.vcs().len() != 2 * check.validations().len() {
        return Err(invalid());
    }
    let evaluator = ProofPolicyEvaluator::new(policy.clone());
    if !evaluator.can_schedule_kernel_check(&PolicyCandidate::UncheckedBuiltinDischarge {
        has_stable_kernel_representation: true,
    }) {
        return Err("registration.proof.kernel_policy_rejected".into());
    }
    let mut hashes = Vec::new();
    for vc in vcs.vcs() {
        let handoff = build_source_existential_kernel_handoff(&core, &vcs, vc.id)?;
        let envelope = handoff.canonical_evidence();
        let profile = envelope.kernel_profile();
        let tautology = match profile.clause_tautology_policy {
            KernelClauseTautologyPolicy::Reject => ClauseTautologyPolicy::Reject,
            KernelClauseTautologyPolicy::Marker => ClauseTautologyPolicy::Marker,
            _ => return Err(invalid()),
        };
        let kernel_profile = KernelProfileRecord::v1(profile.profile_id, tautology);
        let mut equality_instances = Vec::new();
        let target = envelope.target_vc();
        let mut schema = 1u16;
        let parsed = loop {
            let bytes = handoff
                .encode_local_evidence((schema == 2).then_some(equality_instances.as_slice()))
                .map_err(|_| invalid())?;
            let fingerprint = Fingerprint::new(target.algorithm_id, target.digest.clone());
            let mut context = FormulaEvidenceParseContext::v1(fingerprint, kernel_profile.clone());
            if schema == 2 {
                context.accepted_schema_versions.insert(2);
            }
            let parsed = parse_formula_evidence(&bytes, &context)
                .map_err(|error| format!("registration.proof.parse:{error:?}"))?;
            if schema == 2 {
                break parsed;
            }
            equality_instances =
                mizar_atp::backend::encode_closed_choice_reflexivity_names(&parsed)
                    .map_err(|_| invalid())?;
            schema = 2;
        };
        let (result, _) = check_source_kernel_handoff(
            &handoff,
            &parsed,
            "registration.proof.invalid_source_evidence",
        )?;
        let input =
            KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
        if input.status() != KernelCheckStatus::Accepted
            || input.policy_taint()
            || !input.is_proof_obligation()
            || input.accepted_goal_polarity()
                != Some(AcceptedGoalPolarity::AssertFalseForRefutation)
            || evaluator.candidate_class(&PolicyCandidate::KernelResult(input))
                != CandidatePolicyClass::DischargedBuiltin
        {
            return Err(format!("registration.proof.kernel_rejected:{result:?}"));
        }
        hashes.push(handoff.canonical_hash());
    }
    let mut activations = Vec::new();
    for validation in check.validations() {
        let entry = symbols
            .registrations()
            .iter()
            .find(|entry| entry.id() == validation.resolver_registration())
            .ok_or_else(invalid)?;
        let pattern = format!("{:?}", validation.pattern());
        let association = format!(
            "source-existential-registration-v1;source={:?};module={:?};snapshot={snapshot:?};validation={validation:?};core={core:?};vcs={vcs:?};handoffs={hashes:?};policy={:?}",
            source.source_id(),
            source.module(),
            policy.policy_fingerprint()
        );
        let mut fingerprint = StableHasher::new("source-existential-registration-v1");
        fingerprint.field_str("association", &association);
        let fingerprint = fingerprint.finalize();
        let activation = ActivationInput::accepted(
            entry.id(),
            entry.kind(),
            pattern.clone(),
            pattern,
            validation.correctness_provenance().as_str(),
            association,
        )
        .with_validation_kind(validation.pattern().kind())
        .with_fingerprint(format!("{fingerprint:?}"));
        activations.push(activation);
    }
    let database = RegistrationDatabase::from_symbol_env_with_validation(
        symbols,
        check.validations().to_vec(),
        activations,
    );
    if database.activated().len() != check.validations().len()
        || !database.pending().is_empty()
        || !database.rejected().is_empty()
        || !database.diagnostics().is_empty()
    {
        return Err(invalid());
    }
    Ok(database)
}

/// Stable source identity for proof-reuse candidates across edits.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, std::hash::Hash)]
pub struct ObligationAnchor(String);

impl ObligationAnchor {
    /// Creates a non-empty obligation anchor.
    pub fn new(anchor: impl Into<String>) -> Result<Self, StatusProjectionError> {
        let anchor = anchor.into();
        if anchor.is_empty() {
            return Err(StatusProjectionError::EmptyObligationAnchor);
        }
        Ok(Self(anchor))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ObligationAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Stable proof-obligation identity supplied by the VC/artifact producer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofObligationIdentity {
    obligation_id: String,
    obligation_anchor: ObligationAnchor,
    obligation_fingerprint: Hash,
    vc_fingerprint: Hash,
    local_context_fingerprint: Hash,
    dependency_slice_fingerprint: Hash,
}

impl ProofObligationIdentity {
    pub fn new(
        obligation_id: impl Into<String>,
        obligation_anchor: ObligationAnchor,
        obligation_fingerprint: Hash,
        vc_fingerprint: Hash,
        local_context_fingerprint: Hash,
        dependency_slice_fingerprint: Hash,
    ) -> Result<Self, StatusProjectionError> {
        let obligation_id = obligation_id.into();
        if obligation_id.is_empty() {
            return Err(StatusProjectionError::EmptyObligationId);
        }
        Ok(Self {
            obligation_id,
            obligation_anchor,
            obligation_fingerprint,
            vc_fingerprint,
            local_context_fingerprint,
            dependency_slice_fingerprint,
        })
    }

    #[must_use]
    pub fn obligation_id(&self) -> &str {
        &self.obligation_id
    }

    #[must_use]
    pub const fn obligation_anchor(&self) -> &ObligationAnchor {
        &self.obligation_anchor
    }

    #[must_use]
    pub const fn obligation_fingerprint(&self) -> Hash {
        self.obligation_fingerprint
    }

    #[must_use]
    pub const fn vc_fingerprint(&self) -> Hash {
        self.vc_fingerprint
    }

    #[must_use]
    pub const fn local_context_fingerprint(&self) -> Hash {
        self.local_context_fingerprint
    }

    #[must_use]
    pub const fn dependency_slice_fingerprint(&self) -> Hash {
        self.dependency_slice_fingerprint
    }
}

/// Stable diagnostics-owned explanation reference.
#[derive(Clone, Copy, Debug, Eq, PartialEq, std::hash::Hash)]
pub struct ExplanationRef(Hash);

impl ExplanationRef {
    #[must_use]
    pub const fn new(hash: Hash) -> Self {
        Self(hash)
    }

    #[must_use]
    pub const fn hash(self) -> Hash {
        self.0
    }
}

/// Trusted used-axiom reference derived from an accepted proof-obligation
/// kernel result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrustedUsedAxiomsRef {
    accepted_evidence_hash: Hash,
    used_axioms_hash: Hash,
    used_axiom_count: usize,
}

impl TrustedUsedAxiomsRef {
    pub fn from_kernel_result(
        result: &KernelCheckResult,
        origin: KernelEvidenceOrigin,
    ) -> Result<Self, TrustedUsedAxiomsError> {
        trusted_used_axioms_from_kernel_policy_input(
            &KernelPolicyInput::from_kernel_result(result, origin),
            result.used_axioms(),
        )
    }

    #[must_use]
    pub const fn accepted_evidence_hash(&self) -> Hash {
        self.accepted_evidence_hash
    }

    #[must_use]
    pub const fn used_axioms_hash(&self) -> Hash {
        self.used_axioms_hash
    }

    #[must_use]
    pub const fn used_axiom_count(&self) -> usize {
        self.used_axiom_count
    }

    #[cfg(test)]
    pub(crate) const fn for_test(
        accepted_evidence_hash: Hash,
        used_axioms_hash: Hash,
        used_axiom_count: usize,
    ) -> Self {
        Self {
            accepted_evidence_hash,
            used_axioms_hash,
            used_axiom_count,
        }
    }
}

/// Error while deriving trusted used-axiom metadata from kernel output.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TrustedUsedAxiomsError {
    KernelResultNotAccepted,
    KernelResultPolicyTainted,
    MissingAcceptedEvidenceHash,
}

impl fmt::Display for TrustedUsedAxiomsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KernelResultNotAccepted => f.write_str("kernel result is not accepted"),
            Self::KernelResultPolicyTainted => f.write_str("kernel result is policy-tainted"),
            Self::MissingAcceptedEvidenceHash => {
                f.write_str("accepted kernel evidence hash is unavailable")
            }
        }
    }
}

impl Error for TrustedUsedAxiomsError {}

fn trusted_used_axioms_from_kernel_policy_input(
    input: &KernelPolicyInput,
    used_axioms: &[UsedAxiom],
) -> Result<TrustedUsedAxiomsRef, TrustedUsedAxiomsError> {
    if input.status() != KernelCheckStatus::Accepted {
        return Err(TrustedUsedAxiomsError::KernelResultNotAccepted);
    }
    if input.policy_taint() {
        return Err(TrustedUsedAxiomsError::KernelResultPolicyTainted);
    }
    if !input.is_proof_obligation() {
        return Err(TrustedUsedAxiomsError::MissingAcceptedEvidenceHash);
    }

    let accepted_evidence_hash = input
        .accepted_evidence_hash()
        .ok_or(TrustedUsedAxiomsError::MissingAcceptedEvidenceHash)?;

    Ok(TrustedUsedAxiomsRef {
        accepted_evidence_hash,
        used_axioms_hash: hash_used_axioms(used_axioms),
        used_axiom_count: used_axioms.len(),
    })
}

/// Input to proof status projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofStatusProjectionInput {
    selection: ArtifactProofSelection,
    policy: VerifierPolicy,
    identity: ProofObligationIdentity,
    dependency_compatibility: Option<ProofReuseDependencyCompatibility>,
    trusted_used_axioms: Option<TrustedUsedAxiomsRef>,
    explanation_ref: Option<ExplanationRef>,
}

impl ProofStatusProjectionInput {
    #[must_use]
    pub const fn new(
        selection: ArtifactProofSelection,
        policy: VerifierPolicy,
        identity: ProofObligationIdentity,
    ) -> Self {
        Self {
            selection,
            policy,
            identity,
            dependency_compatibility: None,
            trusted_used_axioms: None,
            explanation_ref: None,
        }
    }

    #[must_use]
    pub fn with_dependency_compatibility(
        mut self,
        compatibility: ProofReuseDependencyCompatibility,
    ) -> Self {
        self.dependency_compatibility = Some(compatibility);
        self
    }

    #[must_use]
    pub fn with_trusted_used_axioms(mut self, trusted: TrustedUsedAxiomsRef) -> Self {
        self.trusted_used_axioms = Some(trusted);
        self
    }

    #[must_use]
    pub const fn with_explanation_ref(mut self, explanation_ref: ExplanationRef) -> Self {
        self.explanation_ref = Some(explanation_ref);
        self
    }
}

/// Internal projected proof status before final artifact publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, std::hash::Hash)]
#[non_exhaustive]
pub enum ProjectedProofStatus {
    Accepted,
    ExternallyAttested,
    PolicyAssumed,
    Open,
    Rejected,
    NotRequired,
}

impl ProjectedProofStatus {
    #[must_use]
    pub const fn is_trusted(self) -> bool {
        matches!(self, Self::Accepted)
    }
}

/// Obligation status names currently representable by `mizar-artifact`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, std::hash::Hash)]
#[non_exhaustive]
pub enum CurrentArtifactObligationStatus {
    Accepted,
    Open,
    Rejected,
    ExternallyAttested,
    NotRequired,
}

/// Why a projected status cannot be published into the current artifact schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, std::hash::Hash)]
#[non_exhaustive]
pub enum ArtifactPublicationGap {
    MissingKernelVerifiedWitness,
    DischargedBuiltinWitnessUnsupported,
    PolicyAssumedStatusUnsupported,
}

/// Publication availability for the current artifact schema.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, std::hash::Hash)]
#[non_exhaustive]
pub enum ArtifactStatusPublication {
    Publishable(CurrentArtifactObligationStatus),
    ExternalDependencyGap(ArtifactPublicationGap),
}

impl ArtifactStatusPublication {
    #[must_use]
    pub const fn status(self) -> Option<CurrentArtifactObligationStatus> {
        match self {
            Self::Publishable(status) => Some(status),
            Self::ExternalDependencyGap(_) => None,
        }
    }

    #[must_use]
    pub const fn gap(self) -> Option<ArtifactPublicationGap> {
        match self {
            Self::Publishable(_) => None,
            Self::ExternalDependencyGap(gap) => Some(gap),
        }
    }
}

/// Dependency artifact and schema compatibility metadata for proof reuse.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProofReuseDependencyCompatibility {
    dependency_artifact_fingerprint: Hash,
    dependency_schema_version: SchemaVersion,
    proof_reuse_schema_version: SchemaVersion,
}

impl ProofReuseDependencyCompatibility {
    #[must_use]
    pub const fn new(
        dependency_artifact_fingerprint: Hash,
        dependency_schema_version: SchemaVersion,
        proof_reuse_schema_version: SchemaVersion,
    ) -> Self {
        Self {
            dependency_artifact_fingerprint,
            dependency_schema_version,
            proof_reuse_schema_version,
        }
    }

    #[must_use]
    pub const fn dependency_artifact_fingerprint(self) -> Hash {
        self.dependency_artifact_fingerprint
    }

    #[must_use]
    pub const fn dependency_schema_version(self) -> SchemaVersion {
        self.dependency_schema_version
    }

    #[must_use]
    pub const fn proof_reuse_schema_version(self) -> SchemaVersion {
        self.proof_reuse_schema_version
    }
}

/// Stable identity for the proof evidence selected for possible reuse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofEvidenceReuseIdentity {
    selected_candidate_id: Option<CandidateSourceId>,
    selected_candidate_provenance_hash: Option<Hash>,
    selected_evidence_hash: Option<Hash>,
    selected_proof_witness_hash: Option<Hash>,
    deterministic_discharge_hash: Option<Hash>,
    accepted_goal_polarity: Option<AcceptedGoalPolarity>,
    tie_break_key_hash: Hash,
    selection_reason: &'static str,
}

impl ProofEvidenceReuseIdentity {
    #[must_use]
    pub fn selected_candidate_id(&self) -> Option<&CandidateSourceId> {
        self.selected_candidate_id.as_ref()
    }

    #[must_use]
    pub const fn selected_candidate_provenance_hash(&self) -> Option<Hash> {
        self.selected_candidate_provenance_hash
    }

    #[must_use]
    pub const fn selected_evidence_hash(&self) -> Option<Hash> {
        self.selected_evidence_hash
    }

    #[must_use]
    pub const fn selected_proof_witness_hash(&self) -> Option<Hash> {
        self.selected_proof_witness_hash
    }

    #[must_use]
    pub const fn deterministic_discharge_hash(&self) -> Option<Hash> {
        self.deterministic_discharge_hash
    }

    #[must_use]
    pub const fn accepted_goal_polarity(&self) -> Option<AcceptedGoalPolarity> {
        self.accepted_goal_polarity
    }

    #[must_use]
    pub const fn tie_break_key_hash(&self) -> Hash {
        self.tie_break_key_hash
    }

    #[must_use]
    pub const fn selection_reason(&self) -> &'static str {
        self.selection_reason
    }
}

/// Stable proof-reuse metadata emitted by status projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatusReuseMetadata {
    selected_class: ProofWinnerClass,
    projected_status: ProjectedProofStatus,
    selected_candidate_id: Option<CandidateSourceId>,
    obligation_anchor: ObligationAnchor,
    obligation_fingerprint: Hash,
    vc_fingerprint: Hash,
    local_context_fingerprint: Hash,
    dependency_slice_fingerprint: Hash,
    policy_fingerprint: PolicyFingerprint,
    selected_evidence_hash: Option<Hash>,
    selected_proof_witness_hash: Option<Hash>,
    deterministic_discharge_hash: Option<Hash>,
    accepted_goal_polarity: Option<AcceptedGoalPolarity>,
    trusted_used_axioms_hash: Option<Hash>,
    external_admission_status: Option<ExternalEvidencePublicationStatus>,
    selected_candidate_provenance_hash: Option<Hash>,
    selection_reason: &'static str,
    tie_break_key_hash: Hash,
    dependency_compatibility: Option<ProofReuseDependencyCompatibility>,
    explanation_ref: Option<ExplanationRef>,
    diagnostic_result_id: Option<Hash>,
    proof_reuse_validation_hash: Hash,
}

impl StatusReuseMetadata {
    #[must_use]
    pub const fn selected_class(&self) -> ProofWinnerClass {
        self.selected_class
    }

    #[must_use]
    pub const fn projected_status(&self) -> ProjectedProofStatus {
        self.projected_status
    }

    #[must_use]
    pub fn selected_candidate_id(&self) -> Option<&CandidateSourceId> {
        self.selected_candidate_id.as_ref()
    }

    #[must_use]
    pub const fn obligation_anchor(&self) -> &ObligationAnchor {
        &self.obligation_anchor
    }

    #[must_use]
    pub const fn obligation_fingerprint(&self) -> Hash {
        self.obligation_fingerprint
    }

    #[must_use]
    pub const fn vc_fingerprint(&self) -> Hash {
        self.vc_fingerprint
    }

    #[must_use]
    pub const fn local_context_fingerprint(&self) -> Hash {
        self.local_context_fingerprint
    }

    #[must_use]
    pub const fn dependency_slice_fingerprint(&self) -> Hash {
        self.dependency_slice_fingerprint
    }

    #[must_use]
    pub const fn policy_fingerprint(&self) -> PolicyFingerprint {
        self.policy_fingerprint
    }

    #[must_use]
    pub const fn selected_evidence_hash(&self) -> Option<Hash> {
        self.selected_evidence_hash
    }

    #[must_use]
    pub const fn selected_proof_witness_hash(&self) -> Option<Hash> {
        self.selected_proof_witness_hash
    }

    #[must_use]
    pub const fn deterministic_discharge_hash(&self) -> Option<Hash> {
        self.deterministic_discharge_hash
    }

    #[must_use]
    pub const fn accepted_goal_polarity(&self) -> Option<AcceptedGoalPolarity> {
        self.accepted_goal_polarity
    }

    #[must_use]
    pub const fn trusted_used_axioms_hash(&self) -> Option<Hash> {
        self.trusted_used_axioms_hash
    }

    #[must_use]
    pub const fn external_admission_status(&self) -> Option<ExternalEvidencePublicationStatus> {
        self.external_admission_status
    }

    #[must_use]
    pub const fn selected_candidate_provenance_hash(&self) -> Option<Hash> {
        self.selected_candidate_provenance_hash
    }

    #[must_use]
    pub const fn selection_reason(&self) -> &'static str {
        self.selection_reason
    }

    #[must_use]
    pub const fn tie_break_key_hash(&self) -> Hash {
        self.tie_break_key_hash
    }

    #[must_use]
    pub const fn dependency_compatibility(&self) -> Option<ProofReuseDependencyCompatibility> {
        self.dependency_compatibility
    }

    #[must_use]
    pub const fn explanation_ref(&self) -> Option<ExplanationRef> {
        self.explanation_ref
    }

    #[must_use]
    pub const fn diagnostic_result_id(&self) -> Option<Hash> {
        self.diagnostic_result_id
    }

    #[must_use]
    pub fn proof_evidence_identity(&self) -> ProofEvidenceReuseIdentity {
        ProofEvidenceReuseIdentity {
            selected_candidate_id: self.selected_candidate_id.clone(),
            selected_candidate_provenance_hash: self.selected_candidate_provenance_hash,
            selected_evidence_hash: self.selected_evidence_hash,
            selected_proof_witness_hash: self.selected_proof_witness_hash,
            deterministic_discharge_hash: self.deterministic_discharge_hash,
            accepted_goal_polarity: self.accepted_goal_polarity,
            tie_break_key_hash: self.tie_break_key_hash,
            selection_reason: self.selection_reason,
        }
    }

    #[must_use]
    pub const fn proof_reuse_validation_hash(&self) -> Hash {
        self.proof_reuse_validation_hash
    }

    #[must_use]
    pub const fn cache_reuse_predicate_complete(&self) -> bool {
        if self.dependency_compatibility.is_none() {
            return false;
        }

        match self.selected_class {
            ProofWinnerClass::KernelVerified => self.selected_proof_witness_hash.is_some(),
            ProofWinnerClass::DischargedBuiltin => self.deterministic_discharge_hash.is_some(),
            ProofWinnerClass::PolicyPermittedExternal
            | ProofWinnerClass::PolicyAssumed
            | ProofWinnerClass::PolicyOpen
            | ProofWinnerClass::Rejected
            | ProofWinnerClass::NoSelectableEvidence => false,
        }
    }
}

/// Final status projection result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofStatusProjection {
    vc: VcId,
    obligation_id: String,
    selected_class: ProofWinnerClass,
    projected_status: ProjectedProofStatus,
    artifact_publication: ArtifactStatusPublication,
    accepted_witness_obligation_id: Option<String>,
    trusted_used_axioms: Option<TrustedUsedAxiomsRef>,
    diagnostic_refs: Vec<DiagnosticRef>,
    explanation_ref: Option<ExplanationRef>,
    reuse_metadata: StatusReuseMetadata,
}

impl ProofStatusProjection {
    /// Binds accepted theorem reflexivity to its validated, unpublished witness file.
    pub fn with_source_theorem_witness(
        mut self,
        staged: &crate::witness_store::ProofWitnessStagedRef,
    ) -> Result<Self, String> {
        use mizar_artifact::{
            proof_witness::{EvidenceKind, ProofStatus},
            registration_summary::ArtifactHashClass,
            store::SchemaVersion,
        };

        let invalid = || "source theorem witness status binding mismatch".to_owned();
        let reference = staged.artifact_reference_candidate().ok_or_else(invalid)?;
        let provenance = staged.provenance();
        let reuse = &self.reuse_metadata;
        if self.selected_class != ProofWinnerClass::DischargedBuiltin
            || self.projected_status != ProjectedProofStatus::Accepted
            || staged.selected_class() != self.selected_class
            || staged.payload_schema().family()
                != crate::witness_store::SOURCE_THEOREM_WITNESS_FILE_SCHEMA_FAMILY
            || staged.payload_schema().version() != SchemaVersion::new(1, 0)
            || !staged.payload_schema().canonical_bytes_required()
            || reference.schema_version != SchemaVersion::new(3, 0)
            || reference.proof_status != ProofStatus::DischargedBuiltin
            || reference.evidence_kind != EvidenceKind::FormulaSubstitutionKernelEvidence
            || staged.obligation_fingerprint().class != ArtifactHashClass::Interface
            || staged.obligation_fingerprint().schema_family
                != "mizar-proof/source-theorem-original-obligation"
            || staged.obligation_fingerprint().schema_version != SchemaVersion::new(1, 0)
            || self.obligation_id != staged.obligation_id()
            || reuse.obligation_fingerprint() != staged.obligation_fingerprint().digest
            || reuse.obligation_anchor() != staged.obligation_anchor()
            || reuse.selected_evidence_hash() != Some(staged.selected_evidence_hash())
            || reuse.selected_proof_witness_hash().is_some()
            || reuse.selected_candidate_id() != Some(provenance.selected_candidate_id())
            || provenance.kernel_evidence_origin() != KernelEvidenceOrigin::BuiltinDischarge
            || reuse.vc_fingerprint() != provenance.target_vc_fingerprint()
            || reuse.dependency_slice_fingerprint() != provenance.dependency_slice_fingerprint()
            || reuse.policy_fingerprint().hash() != provenance.verifier_policy_fingerprint()
            || provenance.accepted_result_hash() != Some(staged.selected_evidence_hash())
            || self.trusted_used_axioms.as_ref() != provenance.trusted_used_axioms_ref()
            || reuse.trusted_used_axioms_hash() != provenance.trusted_used_axiom_ref_hash()
        {
            return Err(invalid());
        }
        self.artifact_publication =
            ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted);
        self.accepted_witness_obligation_id = Some(self.obligation_id.clone());
        Ok(self)
    }

    #[must_use]
    pub const fn vc(&self) -> VcId {
        self.vc
    }

    #[must_use]
    pub fn obligation_id(&self) -> &str {
        &self.obligation_id
    }

    #[must_use]
    pub const fn selected_class(&self) -> ProofWinnerClass {
        self.selected_class
    }

    #[must_use]
    pub const fn projected_status(&self) -> ProjectedProofStatus {
        self.projected_status
    }

    #[must_use]
    pub const fn artifact_publication(&self) -> ArtifactStatusPublication {
        self.artifact_publication
    }

    #[must_use]
    pub fn accepted_witness_obligation_id(&self) -> Option<&str> {
        self.accepted_witness_obligation_id.as_deref()
    }

    #[must_use]
    pub const fn trusted_used_axioms(&self) -> Option<&TrustedUsedAxiomsRef> {
        self.trusted_used_axioms.as_ref()
    }

    #[must_use]
    pub fn diagnostic_refs(&self) -> &[DiagnosticRef] {
        &self.diagnostic_refs
    }

    #[must_use]
    pub const fn explanation_ref(&self) -> Option<ExplanationRef> {
        self.explanation_ref
    }

    #[must_use]
    pub const fn reuse_metadata(&self) -> &StatusReuseMetadata {
        &self.reuse_metadata
    }

    /// Attaches artifact/cache-boundary compatibility to an existing projection.
    ///
    /// This has the same supplied-input authority as the projection-input setter.
    /// It preserves the selected class, evidence, status and publication gaps;
    /// it cannot supply a missing witness or deterministic discharge hash.
    /// Completeness, dependency availability and currentness remain caller-owned
    /// and must be checked independently by the cache boundary.
    /// Reattachment replaces the compatibility input; identical inputs produce
    /// the same metadata and validation hash.
    #[must_use]
    pub fn with_dependency_compatibility(
        mut self,
        compatibility: ProofReuseDependencyCompatibility,
    ) -> Self {
        self.reuse_metadata.dependency_compatibility = Some(compatibility);
        self.reuse_metadata.proof_reuse_validation_hash =
            hash_status_reuse_metadata(&self.reuse_metadata);
        self
    }
}

/// Projection error.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum StatusProjectionError {
    EmptyObligationId,
    EmptyObligationAnchor,
    TrustedUsedAxiomsForNonTrustedStatus {
        selected_class: ProofWinnerClass,
    },
    TrustedUsedAxiomsUnavailable {
        selected_class: ProofWinnerClass,
    },
    TrustedUsedAxiomsEvidenceMismatch {
        selected_evidence_hash: Option<Hash>,
        accepted_evidence_hash: Hash,
    },
    PolicyFingerprintMismatch {
        selected_policy_fingerprint: PolicyFingerprint,
        active_policy_fingerprint: PolicyFingerprint,
    },
}

impl fmt::Display for StatusProjectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyObligationId => f.write_str("obligation id must be non-empty"),
            Self::EmptyObligationAnchor => f.write_str("obligation anchor must be non-empty"),
            Self::TrustedUsedAxiomsForNonTrustedStatus { selected_class } => write!(
                f,
                "trusted used_axioms cannot be attached to non-trusted class {selected_class:?}"
            ),
            Self::TrustedUsedAxiomsUnavailable { selected_class } => write!(
                f,
                "selected class {selected_class:?} did not report trusted used_axioms availability"
            ),
            Self::TrustedUsedAxiomsEvidenceMismatch {
                selected_evidence_hash,
                accepted_evidence_hash,
            } => write!(
                f,
                "trusted used_axioms evidence hash {accepted_evidence_hash:?} does not match selected evidence {selected_evidence_hash:?}"
            ),
            Self::PolicyFingerprintMismatch {
                selected_policy_fingerprint,
                active_policy_fingerprint,
            } => write!(
                f,
                "selected policy fingerprint {selected_policy_fingerprint:?} does not match active policy fingerprint {active_policy_fingerprint:?}"
            ),
        }
    }
}

impl Error for StatusProjectionError {}

/// Projects one selected proof outcome into status metadata.
pub fn project_status(
    input: ProofStatusProjectionInput,
) -> Result<ProofStatusProjection, StatusProjectionError> {
    let selected_policy_fingerprint = input
        .selection
        .selection()
        .reuse_metadata()
        .policy_fingerprint();
    let active_policy_fingerprint = input.policy.policy_fingerprint();
    if selected_policy_fingerprint != active_policy_fingerprint {
        return Err(StatusProjectionError::PolicyFingerprintMismatch {
            selected_policy_fingerprint,
            active_policy_fingerprint,
        });
    }

    let selected_class = input.selection.selected_class();
    let projected_status = projected_status(selected_class, &input.policy);
    let artifact_publication = artifact_publication(&input.selection, projected_status);
    let trusted_used_axioms =
        validated_trusted_used_axioms(&input.selection, selected_class, input.trusted_used_axioms)?;
    let accepted_witness_obligation_id = matches!(
        artifact_publication,
        ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted)
    )
    .then(|| input.identity.obligation_id.clone());
    let selection_metadata = input.selection.selection().reuse_metadata();
    let trusted_used_axioms_hash = trusted_used_axioms
        .as_ref()
        .map(TrustedUsedAxiomsRef::used_axioms_hash);

    let mut reuse_metadata = StatusReuseMetadata {
        selected_class,
        projected_status,
        selected_candidate_id: input.selection.selection().selected_candidate_id().cloned(),
        obligation_anchor: input.identity.obligation_anchor.clone(),
        obligation_fingerprint: input.identity.obligation_fingerprint,
        vc_fingerprint: input.identity.vc_fingerprint,
        local_context_fingerprint: input.identity.local_context_fingerprint,
        dependency_slice_fingerprint: input.identity.dependency_slice_fingerprint,
        policy_fingerprint: input.policy.policy_fingerprint(),
        selected_evidence_hash: selection_metadata.selected_evidence_hash(),
        selected_proof_witness_hash: selection_metadata.selected_proof_witness_hash(),
        deterministic_discharge_hash: selection_metadata.deterministic_discharge_hash(),
        accepted_goal_polarity: selection_metadata.accepted_goal_polarity(),
        trusted_used_axioms_hash,
        external_admission_status: selection_metadata.external_admission_status(),
        selected_candidate_provenance_hash: selection_metadata.selected_candidate_provenance_hash(),
        selection_reason: selection_metadata.selection_reason(),
        tie_break_key_hash: selection_metadata.tie_break_key_hash(),
        dependency_compatibility: input.dependency_compatibility,
        explanation_ref: input.explanation_ref,
        diagnostic_result_id: input.selection.selection().diagnostic_result_id(),
        proof_reuse_validation_hash: Hash::from_bytes([0; Hash::BYTE_LEN]),
    };
    reuse_metadata.proof_reuse_validation_hash = hash_status_reuse_metadata(&reuse_metadata);

    Ok(ProofStatusProjection {
        vc: input.selection.vc(),
        obligation_id: input.identity.obligation_id,
        selected_class,
        projected_status,
        artifact_publication,
        accepted_witness_obligation_id,
        trusted_used_axioms,
        diagnostic_refs: input
            .selection
            .selection()
            .ordered_diagnostic_refs()
            .to_vec(),
        explanation_ref: input.explanation_ref,
        reuse_metadata,
    })
}

fn projected_status(
    selected_class: ProofWinnerClass,
    policy: &VerifierPolicy,
) -> ProjectedProofStatus {
    match selected_class {
        ProofWinnerClass::KernelVerified | ProofWinnerClass::DischargedBuiltin => {
            ProjectedProofStatus::Accepted
        }
        ProofWinnerClass::PolicyPermittedExternal => ProjectedProofStatus::ExternallyAttested,
        ProofWinnerClass::PolicyAssumed => ProjectedProofStatus::PolicyAssumed,
        ProofWinnerClass::PolicyOpen => ProjectedProofStatus::Open,
        ProofWinnerClass::Rejected => ProjectedProofStatus::Rejected,
        ProofWinnerClass::NoSelectableEvidence => match policy.open_obligation() {
            OpenObligationMode::AllowPolicyOpen => ProjectedProofStatus::Open,
            OpenObligationMode::Reject | OpenObligationMode::RecordDiagnostic => {
                ProjectedProofStatus::Rejected
            }
        },
    }
}

fn artifact_publication(
    selection: &ArtifactProofSelection,
    projected_status: ProjectedProofStatus,
) -> ArtifactStatusPublication {
    match selection.selected_class() {
        ProofWinnerClass::KernelVerified => {
            let metadata = selection.selection().reuse_metadata();
            if metadata.proof_witness_publication() == ProofWitnessPublication::Available
                && metadata.selected_proof_witness_hash().is_some()
            {
                ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Accepted)
            } else {
                ArtifactStatusPublication::ExternalDependencyGap(
                    ArtifactPublicationGap::MissingKernelVerifiedWitness,
                )
            }
        }
        ProofWinnerClass::DischargedBuiltin => ArtifactStatusPublication::ExternalDependencyGap(
            ArtifactPublicationGap::DischargedBuiltinWitnessUnsupported,
        ),
        ProofWinnerClass::PolicyAssumed => ArtifactStatusPublication::ExternalDependencyGap(
            ArtifactPublicationGap::PolicyAssumedStatusUnsupported,
        ),
        ProofWinnerClass::PolicyPermittedExternal => ArtifactStatusPublication::Publishable(
            CurrentArtifactObligationStatus::ExternallyAttested,
        ),
        ProofWinnerClass::PolicyOpen => {
            ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Open)
        }
        ProofWinnerClass::Rejected => {
            ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Rejected)
        }
        ProofWinnerClass::NoSelectableEvidence => match projected_status {
            ProjectedProofStatus::Open => {
                ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Open)
            }
            ProjectedProofStatus::Rejected => {
                ArtifactStatusPublication::Publishable(CurrentArtifactObligationStatus::Rejected)
            }
            ProjectedProofStatus::Accepted
            | ProjectedProofStatus::ExternallyAttested
            | ProjectedProofStatus::PolicyAssumed
            | ProjectedProofStatus::NotRequired => {
                unreachable!("no-selectable evidence projects only to open or rejected statuses")
            }
        },
    }
}

fn validated_trusted_used_axioms(
    selection: &ArtifactProofSelection,
    selected_class: ProofWinnerClass,
    trusted_used_axioms: Option<TrustedUsedAxiomsRef>,
) -> Result<Option<TrustedUsedAxiomsRef>, StatusProjectionError> {
    let Some(trusted_used_axioms) = trusted_used_axioms else {
        return Ok(None);
    };

    if !selected_class.is_trusted() {
        return Err(StatusProjectionError::TrustedUsedAxiomsForNonTrustedStatus { selected_class });
    }
    if !selection.selection().trusted_used_axioms_available() {
        return Err(StatusProjectionError::TrustedUsedAxiomsUnavailable { selected_class });
    }

    let selected_evidence_hash = selection
        .selection()
        .reuse_metadata()
        .selected_evidence_hash();
    if selected_evidence_hash != Some(trusted_used_axioms.accepted_evidence_hash()) {
        return Err(StatusProjectionError::TrustedUsedAxiomsEvidenceMismatch {
            selected_evidence_hash,
            accepted_evidence_hash: trusted_used_axioms.accepted_evidence_hash(),
        });
    }

    Ok(Some(trusted_used_axioms))
}

fn hash_status_reuse_metadata(metadata: &StatusReuseMetadata) -> Hash {
    let mut hash = StableHasher::new(PROOF_REUSE_VALIDATION_HASH_DOMAIN);
    hash.field_str(
        "selected_class",
        proof_winner_class_key(metadata.selected_class),
    );
    hash.field_str(
        "projected_status",
        projected_proof_status_key(metadata.projected_status),
    );
    hash.field_optional_str(
        "selected_candidate_id",
        metadata
            .selected_candidate_id
            .as_ref()
            .map(CandidateSourceId::as_str),
    );
    hash.field_str("obligation_anchor", metadata.obligation_anchor.as_str());
    hash.field_hash("obligation_fingerprint", metadata.obligation_fingerprint);
    hash.field_hash("vc_fingerprint", metadata.vc_fingerprint);
    hash.field_hash(
        "local_context_fingerprint",
        metadata.local_context_fingerprint,
    );
    hash.field_hash(
        "dependency_slice_fingerprint",
        metadata.dependency_slice_fingerprint,
    );
    hash.field_hash("policy_fingerprint", metadata.policy_fingerprint.hash());
    hash.field_optional_hash("selected_evidence_hash", metadata.selected_evidence_hash);
    hash.field_optional_hash(
        "selected_proof_witness_hash",
        metadata.selected_proof_witness_hash,
    );
    hash.field_optional_hash(
        "deterministic_discharge_hash",
        metadata.deterministic_discharge_hash,
    );
    hash.field_optional_str(
        "accepted_goal_polarity",
        metadata
            .accepted_goal_polarity
            .map(AcceptedGoalPolarity::as_str),
    );
    hash.field_optional_hash(
        "trusted_used_axioms_hash",
        metadata.trusted_used_axioms_hash,
    );
    hash.field_optional_str(
        "external_admission_status",
        metadata
            .external_admission_status
            .map(external_publication_status_key),
    );
    hash.field_optional_hash(
        "selected_candidate_provenance_hash",
        metadata.selected_candidate_provenance_hash,
    );
    hash.field_str("selection_reason", metadata.selection_reason);
    hash.field_hash("tie_break_key_hash", metadata.tie_break_key_hash);
    hash_dependency_compatibility(&mut hash, metadata.dependency_compatibility);
    hash.field_optional_hash(
        "explanation_ref",
        metadata.explanation_ref.map(ExplanationRef::hash),
    );
    hash.field_optional_hash("diagnostic_result_id", metadata.diagnostic_result_id);
    hash.finalize()
}

fn hash_dependency_compatibility(
    hash: &mut StableHasher,
    compatibility: Option<ProofReuseDependencyCompatibility>,
) {
    hash.field_bool("dependency_compatibility_present", compatibility.is_some());
    if let Some(compatibility) = compatibility {
        hash.field_hash(
            "dependency_artifact_fingerprint",
            compatibility.dependency_artifact_fingerprint(),
        );
        hash_schema_version(
            hash,
            "dependency_schema_version",
            compatibility.dependency_schema_version(),
        );
        hash_schema_version(
            hash,
            "proof_reuse_schema_version",
            compatibility.proof_reuse_schema_version(),
        );
    }
}

fn hash_schema_version(hash: &mut StableHasher, label: &str, version: SchemaVersion) {
    hash.field_u16(&format!("{label}_major"), version.major());
    hash.field_u16(&format!("{label}_minor"), version.minor());
}

fn proof_winner_class_key(class: ProofWinnerClass) -> &'static str {
    match class {
        ProofWinnerClass::KernelVerified => "kernel_verified",
        ProofWinnerClass::DischargedBuiltin => "discharged_builtin",
        ProofWinnerClass::PolicyPermittedExternal => "policy_permitted_external",
        ProofWinnerClass::PolicyAssumed => "policy_assumed",
        ProofWinnerClass::PolicyOpen => "policy_open",
        ProofWinnerClass::Rejected => "rejected",
        ProofWinnerClass::NoSelectableEvidence => "no_selectable_evidence",
    }
}

fn projected_proof_status_key(status: ProjectedProofStatus) -> &'static str {
    match status {
        ProjectedProofStatus::Accepted => "accepted",
        ProjectedProofStatus::ExternallyAttested => "externally_attested",
        ProjectedProofStatus::PolicyAssumed => "policy_assumed",
        ProjectedProofStatus::Open => "open",
        ProjectedProofStatus::Rejected => "rejected",
        ProjectedProofStatus::NotRequired => "not_required",
    }
}

fn external_publication_status_key(status: ExternalEvidencePublicationStatus) -> &'static str {
    match status {
        ExternalEvidencePublicationStatus::RejectedByPolicy => "rejected_by_policy",
        ExternalEvidencePublicationStatus::ExternallyAttestedDevelopment => {
            "externally_attested_development"
        }
        ExternalEvidencePublicationStatus::ExternallyAttestedOpenDiagnostic => {
            "externally_attested_open_diagnostic"
        }
        ExternalEvidencePublicationStatus::ExternallyAttestedPolicyPermitted => {
            "externally_attested_policy_permitted"
        }
    }
}

fn hash_used_axioms(used_axioms: &[UsedAxiom]) -> Hash {
    let mut hash = StableHasher::new(USED_AXIOMS_HASH_DOMAIN);
    hash.field_u64("used_axiom_count", used_axioms.len() as u64);
    for axiom in used_axioms {
        hash.field_str("namespace", imported_fact_namespace_key(axiom.namespace));
        hash.field_u32("imported_fact_id", axiom.imported_fact_id);
        hash.field_u8(
            "statement_fingerprint_algorithm",
            axiom.statement_fingerprint.algorithm_id,
        );
        hash.field_bytes(
            "statement_fingerprint_digest",
            &axiom.statement_fingerprint.digest,
        );
    }
    hash.finalize()
}

fn imported_fact_namespace_key(
    namespace: mizar_kernel::checker::ImportedFactNamespace,
) -> &'static str {
    match namespace {
        mizar_kernel::checker::ImportedFactNamespace::ImportedAxiom => "imported_axiom",
        mizar_kernel::checker::ImportedFactNamespace::ImportedTheorem => "imported_theorem",
        _ => "unknown",
    }
}

struct StableHasher {
    lanes: [u64; 4],
    length: u64,
}

impl StableHasher {
    fn new(domain: &str) -> Self {
        let mut hasher = Self {
            lanes: [
                0x6d_69_7a_61_72_2d_70_72,
                0x6f_6f_66_2d_73_74_61_74,
                0x75_73_2d_61_78_69_6f,
                0x6d_73_2d_68_61_73_68,
            ],
            length: 0,
        };
        hasher.field_str("domain", domain);
        hasher
    }

    fn field_str(&mut self, label: &str, value: &str) {
        self.field_bytes(label, value.as_bytes());
    }

    fn field_bool(&mut self, label: &str, value: bool) {
        self.field_bytes(label, &[u8::from(value)]);
    }

    fn field_u8(&mut self, label: &str, value: u8) {
        self.field_bytes(label, &[value]);
    }

    fn field_u16(&mut self, label: &str, value: u16) {
        self.field_bytes(label, &value.to_le_bytes());
    }

    fn field_u32(&mut self, label: &str, value: u32) {
        self.field_bytes(label, &value.to_le_bytes());
    }

    fn field_u64(&mut self, label: &str, value: u64) {
        self.field_bytes(label, &value.to_le_bytes());
    }

    fn field_hash(&mut self, label: &str, value: Hash) {
        self.field_bytes(label, value.as_bytes());
    }

    fn field_optional_hash(&mut self, label: &str, value: Option<Hash>) {
        match value {
            Some(value) => {
                self.field_u8(&format!("{label}_tag"), 0);
                self.field_hash(label, value);
            }
            None => self.field_u8(&format!("{label}_tag"), 1),
        }
    }

    fn field_optional_str(&mut self, label: &str, value: Option<&str>) {
        match value {
            Some(value) => {
                self.field_u8(&format!("{label}_tag"), 0);
                self.field_str(label, value);
            }
            None => self.field_u8(&format!("{label}_tag"), 1),
        }
    }

    fn field_bytes(&mut self, label: &str, value: &[u8]) {
        self.feed_bytes(&(label.len() as u64).to_le_bytes());
        self.feed_bytes(label.as_bytes());
        self.feed_bytes(&(value.len() as u64).to_le_bytes());
        self.feed_bytes(value);
    }

    fn feed_bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            let lane = self.length as usize % self.lanes.len();
            let mixed = self.length.rotate_left((lane as u32) + 7);
            self.lanes[lane] ^= u64::from(*byte)
                .wrapping_add(0x9e37_79b9_7f4a_7c15)
                .wrapping_add(mixed);
            self.lanes[lane] = self.lanes[lane]
                .rotate_left(13 + lane as u32)
                .wrapping_mul(0x1000_0000_01b3);
            self.length = self.length.wrapping_add(1);
        }
    }

    fn finalize(mut self) -> Hash {
        self.lanes[0] ^= self.length;
        self.lanes[1] ^= self.length.rotate_left(17);
        self.lanes[2] ^= self.lanes[0].rotate_left(9);
        self.lanes[3] ^= self.lanes[1].rotate_left(13);

        let mut bytes = [0_u8; Hash::BYTE_LEN];
        for (chunk, lane) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(self.lanes) {
            chunk.copy_from_slice(&lane.to_be_bytes());
        }
        Hash::from_bytes(bytes)
    }
}

/// Selects a freshly checked source discharge candidate without an ATP encoding.
pub fn select_source_registration_discharge_candidate(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<crate::selection::ProofSelection, String> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    let invalid = || "registration.proof.invalid_source_candidate".to_owned();
    let (result, decision, metadata) = check_source_registration_discharge_metadata(
        source, nodes, symbols, snapshot, vc_id, policy,
    )?;
    let target = result.target_vc_fingerprint().sort_bytes();
    let mut id = String::from("source-registration-discharge-v1:");
    id.push_str(&source_discharge_hex(&target));
    let id = CandidateSourceId::new(id).map_err(|_| invalid())?;
    let candidate = if decision.class == crate::policy::CandidatePolicyClass::DischargedBuiltin {
        let metadata = metadata.ok_or_else(invalid)?;
        ProofEvidenceCandidate::from_trusted_kernel_input(
            id,
            &KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge),
        )
        .ok_or_else(invalid)?
        .with_provenance_hash(metadata.provenance_hash.digest)
    } else {
        ProofEvidenceCandidate::new(id, decision)
    };
    Ok(select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    ))
}

/// Projects fresh source discharge selection, an unpublished reference and checked bytes.
pub fn project_source_registration_discharge_witness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    policy: &VerifierPolicy,
) -> Result<
    (
        crate::selection::ProofSelection,
        mizar_artifact::proof_witness::ProofWitnessRef,
        Vec<u8>,
    ),
    String,
> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    use mizar_artifact::{
        proof_witness::{
            EvidenceKind, ProofStatus, ProofWitnessRef, builtin_proof_witness_ref_json,
        },
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalHashDomain, CanonicalJson, HashClass},
    };
    let invalid = || "registration.proof.invalid_source_candidate".to_owned();
    let (result, decision, metadata, bytes) = check_source_registration_discharge_payload(
        source, nodes, symbols, snapshot, vc_id, policy,
    )?;
    if decision.class != crate::policy::CandidatePolicyClass::DischargedBuiltin {
        return Err(invalid());
    }
    let metadata = metadata.ok_or_else(invalid)?;
    let input =
        KernelPolicyInput::from_kernel_result(&result, KernelEvidenceOrigin::BuiltinDischarge);
    let polarity = input.accepted_goal_polarity().ok_or_else(invalid)?;
    let target = result.target_vc_fingerprint().sort_bytes();
    let target_hex = source_discharge_hex(&target);
    let id = CandidateSourceId::new(format!("source-registration-discharge-v1:{target_hex}"))
        .map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(id.clone(), &input)
        .ok_or_else(invalid)?
        .with_provenance_hash(metadata.provenance_hash.digest);
    let selection = select_winner(
        &ProofEvidenceSet::new(target, None, policy.clone()).with_candidates([candidate]),
    );
    let payload_family = "mizar-proof/source-registration-discharge-witness-payload";
    let witness_artifact_hash = ArtifactHashRef {
        class: ArtifactHashClass::Artifact,
        schema_family: payload_family.into(),
        schema_version: SchemaVersion::new(1, 0),
        digest: CanonicalHashDomain::new(
            HashClass::Artifact,
            payload_family,
            SchemaVersion::new(1, 0),
        )
        .hash(&CanonicalJson::string(source_discharge_hex(&bytes)), &[]),
    };
    let obligation = CanonicalJson::object([
        ("original_target_bytes", CanonicalJson::string(target_hex)),
        (
            "kernel_profile_fingerprint",
            CanonicalJson::string(
                metadata
                    .kernel_profile_fingerprint
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "verifier_policy_fingerprint",
            CanonicalJson::string(
                metadata
                    .verifier_policy_fingerprint
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "checker_schema_version",
            CanonicalJson::string(metadata.checker_schema_version.to_string()),
        ),
        (
            "evidence_schema_version",
            CanonicalJson::string(metadata.evidence_schema_version.to_string()),
        ),
        (
            "target_binding_hash",
            CanonicalJson::string(metadata.target_binding_hash.to_artifact_hash_string()),
        ),
        (
            "formula_evidence_hash",
            CanonicalJson::string(metadata.formula_evidence_hash.to_artifact_hash_string()),
        ),
        (
            "substitution_evidence_hash",
            CanonicalJson::string(
                metadata
                    .substitution_evidence_hash
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "provenance_hash",
            CanonicalJson::string(metadata.provenance_hash.to_artifact_hash_string()),
        ),
        (
            "formula_context_hash",
            metadata
                .formula_context_hash
                .as_ref()
                .map_or_else(CanonicalJson::null, |hash| {
                    CanonicalJson::string(hash.to_artifact_hash_string())
                }),
        ),
        (
            "accepted_result_hash",
            CanonicalJson::string(metadata.accepted_result_hash.to_artifact_hash_string()),
        ),
        (
            "accepted_goal_polarity",
            CanonicalJson::string(polarity.as_str()),
        ),
        (
            "witness_artifact_hash",
            CanonicalJson::string(witness_artifact_hash.to_artifact_hash_string()),
        ),
    ])
    .map_err(|_| invalid())?;
    let obligation_family = "mizar-proof/source-registration-discharge-obligation";
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(3, 0),
        obligation_id: id.as_str().into(),
        obligation_fingerprint: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: obligation_family.into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: CanonicalHashDomain::new(
                HashClass::Interface,
                obligation_family,
                SchemaVersion::new(1, 0),
            )
            .hash(&obligation, &[]),
        },
        proof_status: ProofStatus::DischargedBuiltin,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: format!(
            "proof-witnesses/source-registration-discharge-v1/{}.bin",
            source_discharge_hex(witness_artifact_hash.digest.as_bytes())
        ),
        witness_artifact_hash,
        kernel_acceptance: metadata,
    };
    builtin_proof_witness_ref_json(&reference).map_err(|_| invalid())?;
    Ok((selection, reference, bytes))
}

/// Projects fresh source ATP selection, an unpublished reference and checked bytes.
pub fn project_source_registration_candidate_witness(
    source: &mizar_resolve::resolved_ast::SurfaceResolvedArena,
    nodes: &mizar_checker::typed_ast::TypedArena,
    symbols: &mizar_resolve::env::SymbolEnv,
    snapshot: mizar_session::BuildSnapshotId,
    vc_id: VcId,
    encoding: (
        mizar_atp::problem::LogicProfile,
        mizar_atp::problem::ConcreteFormat,
    ),
    policy: &VerifierPolicy,
) -> Result<
    (
        crate::selection::ProofSelection,
        mizar_artifact::proof_witness::ProofWitnessRef,
        Vec<u8>,
    ),
    String,
> {
    use crate::selection::{ProofEvidenceCandidate, ProofEvidenceSet, select_winner};
    use mizar_artifact::{
        proof_witness::{EvidenceKind, ProofStatus, ProofWitnessRef, proof_witness_ref_json},
        registration_summary::{ArtifactHashClass, ArtifactHashRef},
        store::{CanonicalHashDomain, CanonicalJson, HashClass},
    };
    use mizar_atp::backend::BackendCandidatePayload;
    let invalid = || "registration.proof.invalid_source_candidate".to_owned();
    let (result, decision, metadata, actual, handoff) =
        check_source_registration_candidate_payload(
            source,
            nodes,
            symbols,
            snapshot,
            vc_id,
            (encoding.0, encoding.1, false),
            policy,
        )?
        .ok_or_else(invalid)?;
    if decision.class != crate::policy::CandidatePolicyClass::KernelVerified {
        return Err(invalid());
    }
    let metadata = metadata.ok_or_else(invalid)?;
    let input = KernelPolicyInput::from_kernel_result(
        &result,
        KernelEvidenceOrigin::AtpFormulaSubstitution,
    );
    let polarity = input.accepted_goal_polarity().ok_or_else(invalid)?;
    let target = result.target_vc_fingerprint();
    let fingerprint = actual.target_binding().fingerprint();
    if target.algorithm_id != fingerprint.algorithm_id() || target.digest != fingerprint.digest() {
        return Err(invalid());
    }
    let id = CandidateSourceId::new(actual.candidate_id()).map_err(|_| invalid())?;
    let candidate = ProofEvidenceCandidate::from_trusted_kernel_input(id.clone(), &input)
        .ok_or_else(invalid)?
        .with_provenance_hash(actual.provenance_hash());
    let target = target.sort_bytes();
    let selection = select_winner(
        &ProofEvidenceSet::new(
            target.clone(),
            actual.encoded_problem_hash(),
            policy.clone(),
        )
        .with_candidates([candidate]),
    );
    if selection.selected_class() != ProofWinnerClass::KernelVerified {
        return Err(invalid());
    }
    let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = actual.payload() else {
        return Err(invalid());
    };
    let bytes = bytes.clone();
    let payload_family = "mizar-proof/source-registration-candidate-witness-payload";
    let witness_artifact_hash = ArtifactHashRef {
        class: ArtifactHashClass::Artifact,
        schema_family: payload_family.into(),
        schema_version: SchemaVersion::new(1, 0),
        digest: CanonicalHashDomain::new(
            HashClass::Artifact,
            payload_family,
            SchemaVersion::new(1, 0),
        )
        .hash(&CanonicalJson::string(source_discharge_hex(&bytes)), &[]),
    };
    let obligation = CanonicalJson::object([
        (
            "checked_target_bytes",
            CanonicalJson::string(source_discharge_hex(&target)),
        ),
        (
            "local_context_identity_hash",
            CanonicalJson::string(source_discharge_hex(
                handoff.context_identity_hash().as_bytes(),
            )),
        ),
        ("candidate_id", CanonicalJson::string(actual.candidate_id())),
        (
            "encoded_problem_hash",
            CanonicalJson::string(source_discharge_hex(
                actual.encoded_problem_hash().as_bytes(),
            )),
        ),
        (
            "atp_provenance_hash",
            CanonicalJson::string(source_discharge_hex(actual.provenance_hash().as_bytes())),
        ),
        (
            "kernel_profile_fingerprint",
            CanonicalJson::string(
                metadata
                    .kernel_profile_fingerprint
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "verifier_policy_fingerprint",
            CanonicalJson::string(
                metadata
                    .verifier_policy_fingerprint
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "checker_schema_version",
            CanonicalJson::string(metadata.checker_schema_version.to_string()),
        ),
        (
            "evidence_schema_version",
            CanonicalJson::string(metadata.evidence_schema_version.to_string()),
        ),
        (
            "target_binding_hash",
            CanonicalJson::string(metadata.target_binding_hash.to_artifact_hash_string()),
        ),
        (
            "formula_evidence_hash",
            CanonicalJson::string(metadata.formula_evidence_hash.to_artifact_hash_string()),
        ),
        (
            "substitution_evidence_hash",
            CanonicalJson::string(
                metadata
                    .substitution_evidence_hash
                    .to_artifact_hash_string(),
            ),
        ),
        (
            "provenance_hash",
            CanonicalJson::string(metadata.provenance_hash.to_artifact_hash_string()),
        ),
        (
            "formula_context_hash",
            metadata
                .formula_context_hash
                .as_ref()
                .map_or_else(CanonicalJson::null, |hash| {
                    CanonicalJson::string(hash.to_artifact_hash_string())
                }),
        ),
        (
            "accepted_result_hash",
            CanonicalJson::string(metadata.accepted_result_hash.to_artifact_hash_string()),
        ),
        (
            "accepted_goal_polarity",
            CanonicalJson::string(polarity.as_str()),
        ),
        (
            "witness_artifact_hash",
            CanonicalJson::string(witness_artifact_hash.to_artifact_hash_string()),
        ),
    ])
    .map_err(|_| invalid())?;
    let obligation_family = "mizar-proof/source-registration-candidate-obligation";
    let reference = ProofWitnessRef {
        schema_version: SchemaVersion::new(2, 0),
        obligation_id: id.as_str().into(),
        obligation_fingerprint: ArtifactHashRef {
            class: ArtifactHashClass::Interface,
            schema_family: obligation_family.into(),
            schema_version: SchemaVersion::new(1, 0),
            digest: CanonicalHashDomain::new(
                HashClass::Interface,
                obligation_family,
                SchemaVersion::new(1, 0),
            )
            .hash(&obligation, &[]),
        },
        proof_status: ProofStatus::KernelVerified,
        evidence_kind: EvidenceKind::FormulaSubstitutionKernelEvidence,
        witness_path: format!(
            "proof-witnesses/source-registration-candidate-v1/{}.bin",
            source_discharge_hex(witness_artifact_hash.digest.as_bytes())
        ),
        witness_artifact_hash,
        kernel_acceptance: metadata,
    };
    proof_witness_ref_json(&reference).map_err(|_| invalid())?;
    Ok((selection, reference, bytes))
}

#[cfg(test)]
mod tests;
