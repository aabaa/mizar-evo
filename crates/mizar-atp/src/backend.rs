//! Backend child-process runner, guarded Vampire extraction and classification boundary.
//!
//! This module implements the task-14 runner specified in
//! [backend.md](../../../doc/design/mizar-atp/en/backend.md). It launches
//! untrusted backend processes, records deterministic run metadata, and offers
//! classification and bounded source candidate transport and SAT screening.
//! Guarded Vampire extraction uses the instance finder or the checked local
//! sequent's scoped substitutions. It does not translate backend proofs, accept
//! proofs, publish witnesses, or trust backend proof objects, logs, unsat cores,
//! traces, or used-axiom reports.

pub mod smt_model;

use crate::problem::{AtpProblemId, AtpTargetBinding, ConcreteFormat, ExpectedBackendResult};
use mizar_session::Hash;
use std::{
    error::Error,
    ffi::OsStr,
    fmt::{self, Write as _},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Associates existing observed source choices with their original Kernel terms.
pub fn source_registration_ground_term_correspondence(
    core: &mizar_core::core_ir::CoreIr,
    vc_set: &mizar_vc::vc_ir::VcSet,
    vc_id: mizar_vc::vc_ir::VcId,
    logic_profile: crate::problem::LogicProfile,
) -> Result<std::collections::BTreeMap<crate::problem::AtpTerm, mizar_kernel::clause::Term>, String>
{
    use crate::problem::{AtpFormulaTree, AtpSourceRef, AtpTerm};
    use mizar_vc::{
        kernel_evidence_handoff::KernelFormulaSource,
        vc_ir::{PremiseRef, VcFormulaRef},
    };
    let problem = crate::translator::translate_source_existential_registration(
        core,
        vc_set,
        vc_id,
        logic_profile,
    )?;
    let handoff = mizar_vc::kernel_evidence_handoff::build_source_existential_kernel_handoff(
        core, vc_set, vc_id,
    )?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        mizar_vc::kernel_evidence_handoff::KernelClauseTautologyPolicy::Reject => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Reject
        }
        mizar_vc::kernel_evidence_handoff::KernelClauseTautologyPolicy::Marker => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Marker
        }
        _ => return Err("unsupported source kernel profile".to_owned()),
    };
    let context = mizar_kernel::formula_evidence::FormulaEvidenceParseContext::v1(
        mizar_kernel::certificate_parser::Fingerprint::new(
            target.algorithm_id,
            target.digest.clone(),
        ),
        mizar_kernel::certificate_parser::KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = mizar_kernel::formula_evidence::parse_formula_evidence(
        &handoff.encode_local_evidence(None)?,
        &context,
    )
    .map_err(|error| format!("{error:?}"))?;
    let invalid = || "registration.atp.invalid_ground_term_correspondence".to_owned();
    let observed = problem
        .observed_ground_terms()
        .map_err(|error| error.to_string())?;
    if observed.len() != 1 {
        return Err(invalid());
    }
    let term = *observed.first().ok_or_else(invalid)?;
    let AtpTerm::Function { arguments, .. } = term else {
        return Err(invalid());
    };
    if !arguments.is_empty() {
        return Err(invalid());
    }
    let mut axioms = problem.axioms().iter().filter(|axiom| matches!(
        axiom.formula(), Some(AtpFormulaTree::Atom(atom)) if atom.predicate().as_str() == "builtin:set"
    ));
    let axiom = axioms.next().ok_or_else(invalid)?;
    if axioms.next().is_some() {
        return Err(invalid());
    }
    let Some(AtpFormulaTree::Atom(atom)) = axiom.formula() else {
        return Err(invalid());
    };
    if atom.arguments() != std::slice::from_ref(term) {
        return Err(invalid());
    }
    let anchor = problem
        .provenance()
        .iter()
        .find(|row| row.id() == axiom.provenance())
        .ok_or_else(invalid)?;
    let AtpSourceRef::GeneratedVcFact(binding) = anchor.source() else {
        return Err(invalid());
    };
    let vc = vc_set.vc(vc_id).ok_or_else(invalid)?;
    let mut references = vc.premises.iter().filter_map(|premise| match premise {
        PremiseRef::GeneratedFact {
            formula: VcFormulaRef::Generated(id),
        } if binding.as_str() == format!("generated:{}", id.index() + 1) => {
            Some(VcFormulaRef::Generated(*id))
        }
        _ => None,
    });
    let reference = references.next().ok_or_else(invalid)?;
    if references.next().is_some() {
        return Err(invalid());
    }
    let mut originals = envelope.formula_evidence().iter().filter(|entry| {
        entry.producer_formula_ref() == Some(reference)
            && matches!(entry.source(), KernelFormulaSource::GeneratedVcFact { .. })
    });
    let original = originals.next().ok_or_else(invalid)?;
    if originals.next().is_some() {
        return Err(invalid());
    }
    let entry = parsed
        .formulas()
        .iter()
        .find(|entry| entry.formula_id == original.formula_id())
        .ok_or_else(invalid)?;
    if !matches!((original.source(), &entry.source),
        (KernelFormulaSource::GeneratedVcFact { vc_fact_id: original }, mizar_kernel::formula_evidence::FormulaSource::GeneratedVcFact { vc_fact_id: parsed }) if original == parsed)
        || entry.formula_fingerprint.algorithm_id != original.formula_fingerprint().algorithm_id
        || entry.formula_fingerprint.digest != original.formula_fingerprint().digest
        || entry.provenance_id != original.provenance_id()
    {
        return Err(invalid());
    }
    let original_provenance = envelope
        .provenance()
        .iter()
        .find(|row| row.provenance_id == original.provenance_id())
        .ok_or_else(invalid)?;
    let parsed_provenance = parsed
        .provenance()
        .iter()
        .find(|row| row.provenance_id == entry.provenance_id)
        .ok_or_else(invalid)?;
    if parsed_provenance.target_vc.algorithm_id != original_provenance.target_vc.algorithm_id
        || parsed_provenance.target_vc.digest != original_provenance.target_vc.digest
        || parsed_provenance.formula_fingerprint.algorithm_id
            != original_provenance.formula_fingerprint.algorithm_id
        || parsed_provenance.formula_fingerprint.digest
            != original_provenance.formula_fingerprint.digest
        || parsed_provenance.payload != original_provenance.payload
        || anchor.payload().as_str()
            != format!(
                "mizar-vc-handoff-provenance:{}",
                hex(&original_provenance.payload)
            )
    {
        return Err(invalid());
    }
    let mizar_kernel::formula_evidence::Formula::Atom(kernel_atom) = &entry.formula else {
        return Err(invalid());
    };
    let [kernel_term] = kernel_atom.arguments.as_slice() else {
        return Err(invalid());
    };
    if kernel_atom.symbol.kind != mizar_kernel::clause::SymbolKind::BuiltinRelation
        || kernel_atom.arity != 1
        || !matches!(kernel_term, mizar_kernel::clause::Term::Application { symbol, arguments }
            if symbol.kind == mizar_kernel::clause::SymbolKind::FunctorPredicate && arguments.is_empty())
    {
        return Err(invalid());
    }
    let [guard] = problem.type_context().guards() else {
        return Err(invalid());
    };
    let guard_anchor = problem
        .provenance()
        .iter()
        .find(|row| row.id() == guard.provenance())
        .ok_or_else(invalid)?;
    if Some(guard.formula()) != axiom.formula()
        || guard_anchor.source() != anchor.source()
        || guard_anchor.payload() != anchor.payload()
    {
        return Err(invalid());
    }
    Ok(std::collections::BTreeMap::from([(
        term.clone(),
        kernel_term.clone(),
    )]))
}

/// Binds explicit untrusted local claims to a genuine problem encoding. Acceptance
/// requires independent Kernel checking against the original handoff context.
pub fn build_local_candidate_inputs(
    problem: &crate::problem::AtpProblem,
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    format: ConcreteFormat,
    goal_polarity: mizar_vc::kernel_evidence_handoff::KernelGoalPolarity,
    formula_sources: &[(u32, mizar_vc::kernel_evidence_handoff::KernelFormulaSource)],
) -> Result<(EncodedBackendProblem, BackendCandidateEvidence), String> {
    let encoded = EncodedBackendProblem::encode(problem, format)?;
    crate::instance_finder::find_instance_evidence(problem, &encoded, handoff, None, None)?;
    let bytes = handoff.encode_local_candidate_evidence(goal_polarity, formula_sources, None)?;
    let mut hash = StableHasher::new("mizar-atp/local-candidate/v1");
    hash.field_bytes("encoded-input-hash", encoded.input_hash().as_bytes());
    hash.field_bytes("encoded-metadata-hash", encoded.metadata_hash().as_bytes());
    hash.field_bytes("formula-substitution-bytes", &bytes);
    let candidate = BackendCandidateEvidence::new(
        format!("local-candidate-v1:{}", hex(hash.finalize().as_bytes())),
        BackendCandidatePayload::FormulaSubstitutionBytes(bytes),
        encoded.target_binding().clone(),
        encoded.input_hash(),
        encoded.provenance_hash(),
        encoded.formula_labels().to_vec(),
        encoded.symbol_bindings().to_vec(),
    )
    .map_err(|error| error.to_string())?;
    Ok((encoded, candidate))
}

/// Builds unchecked theorem candidates from actual scoped problems and local evidence.
pub fn build_source_theorem_candidate_inputs(
    core: &mizar_core::core_ir::CoreIr,
    original: &mizar_vc::vc_ir::VcSet,
    vc_id: mizar_vc::vc_ir::VcId,
    discharge: &mizar_vc::discharge::DischargeOutput,
    policy: &mizar_vc::discharge::DischargePolicy,
    logic_profile: crate::problem::LogicProfile,
    concrete_format: ConcreteFormat,
) -> Result<(EncodedBackendProblem, BackendCandidateEvidence), String> {
    use crate::problem::{AtpFingerprint, AtpFormulaTree, AtpSymbolSource, AtpTargetBinding};
    use mizar_core::core_ir::{CoreFormulaKind, CoreTermKind};
    use mizar_vc::kernel_evidence_handoff::{KernelClauseTautologyPolicy, KernelFormulaSource};
    let problem = crate::translator::translate_source_theorem_sequent(
        core,
        original,
        vc_id,
        discharge,
        policy,
        logic_profile,
    )?;
    let encoded = EncodedBackendProblem::encode(&problem, concrete_format)?;
    let handoff = mizar_vc::kernel_evidence_handoff::build_source_theorem_discharge_kernel_handoff(
        core, original, vc_id, discharge, policy,
    )?;
    let invalid = || "theorem.candidate.invalid_projection".to_owned();
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let binding = AtpTargetBinding::new(
        AtpFingerprint::new(target.algorithm_id, target.digest.clone())
            .map_err(|error| error.to_string())?,
        format!(
            "mizar-vc-kernel-evidence-handoff:{}",
            hex(handoff.canonical_hash().as_bytes())
        ),
    )
    .map_err(|error| error.to_string())?;
    if problem.target_binding() != &binding || encoded.target_binding() != &binding {
        return Err(invalid());
    }
    let vc = discharge.vc_set().vc(vc_id).ok_or_else(invalid)?;
    let [context] = vc.local_context.entries() else {
        return Err(invalid());
    };
    let reference = context.formula.ok_or_else(invalid)?;
    let mizar_vc::vc_ir::VcFormulaRef::Core(guard_id) = reference else {
        return Err(invalid());
    };
    let CoreFormulaKind::TypePred { subject, .. } =
        &core.formulas().get(guard_id).ok_or_else(invalid)?.kind
    else {
        return Err(invalid());
    };
    let CoreTermKind::Var(local) = &core.terms().get(*subject).ok_or_else(invalid)?.kind else {
        return Err(invalid());
    };
    let Some(AtpFormulaTree::Forall { binders, .. }) = problem.conjecture().formula() else {
        return Err(invalid());
    };
    let [binder] = binders.as_slice() else {
        return Err(invalid());
    };
    if !problem.symbol_map().iter().any(|row| row.backend_symbol() == binder.variable()
        && matches!(row.source(), AtpSymbolSource::GeneratedBinder(source) if source.as_str() == format!("proof-let:{}", local.index()))) {
        return Err(invalid());
    }
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        KernelClauseTautologyPolicy::Reject => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Reject
        }
        KernelClauseTautologyPolicy::Marker => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Marker
        }
        _ => return Err(invalid()),
    };
    let parse_context = mizar_kernel::formula_evidence::FormulaEvidenceParseContext::v1(
        mizar_kernel::certificate_parser::Fingerprint::new(
            target.algorithm_id,
            target.digest.clone(),
        ),
        mizar_kernel::certificate_parser::KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = mizar_kernel::formula_evidence::parse_formula_evidence(
        &handoff.encode_local_evidence(None)?,
        &parse_context,
    )
    .map_err(|error| format!("{error:?}"))?;
    let [variable] = parsed.variable_manifest() else {
        return Err(invalid());
    };
    let [guard] = envelope.formula_evidence() else {
        return Err(invalid());
    };
    let [parsed_guard] = parsed.formulas() else {
        return Err(invalid());
    };
    let context_id = u32::try_from(context.id.index().checked_add(1).ok_or_else(invalid)?)
        .map_err(|_| invalid())?;
    if guard.producer_formula_ref() != Some(reference)
        || envelope.final_goal().producer_formula_ref != vc.goal
        || !matches!(guard.source(), KernelFormulaSource::LocalHypothesis { local_context_id } if *local_context_id == context_id)
        || !matches!(&parsed_guard.source, mizar_kernel::formula_evidence::FormulaSource::LocalHypothesis { local_context_id } if *local_context_id == context_id)
        || parsed_guard.formula_id != guard.formula_id()
    {
        return Err(invalid());
    }
    let (
        mizar_kernel::formula_evidence::Formula::Atom(guard_atom),
        mizar_kernel::formula_evidence::Formula::Atom(goal_atom),
    ) = (&parsed_guard.formula, &parsed.final_goal().formula)
    else {
        return Err(invalid());
    };
    let term = mizar_kernel::clause::Term::Variable(variable.variable_id);
    if guard_atom.symbol.kind != mizar_kernel::clause::SymbolKind::BuiltinRelation
        || guard_atom.arguments.as_slice() != std::slice::from_ref(&term)
        || goal_atom.symbol.kind != mizar_kernel::clause::SymbolKind::Equality
        || goal_atom.arguments != [term.clone(), term]
    {
        return Err(invalid());
    }
    let names = encode_local_variable_reflexivity_names(&parsed)?;
    let wire = handoff.encode_local_evidence(Some(&names))?;
    let candidate = BackendCandidateEvidence::new(
        format!(
            "source-theorem-candidate-v1:{}",
            hex(encoded.metadata_hash().as_bytes())
        ),
        BackendCandidatePayload::FormulaSubstitutionBytes(wire),
        encoded.target_binding().clone(),
        encoded.input_hash(),
        encoded.provenance_hash(),
        encoded.formula_labels().to_vec(),
        encoded.symbol_bindings().to_vec(),
    )
    .map_err(|error| error.to_string())?;
    Ok((encoded, candidate))
}

/// Builds bound, unchecked candidate transport from authentic source producers.
pub fn build_source_registration_candidate_inputs(
    core: &mizar_core::core_ir::CoreIr,
    vc_set: &mizar_vc::vc_ir::VcSet,
    vc_id: mizar_vc::vc_ir::VcId,
    logic_profile: crate::problem::LogicProfile,
    concrete_format: ConcreteFormat,
) -> Result<(EncodedBackendProblem, BackendCandidateEvidence), String> {
    use crate::problem::{AtpFormulaTree, AtpSourceRef};
    use mizar_vc::{
        kernel_evidence_handoff::{
            KernelEvidenceHandoffInput, KernelFormulaPayload, KernelFormulaProjection,
            KernelFormulaSource, KernelSubstitutionPayload, build_kernel_evidence_handoff,
        },
        vc_ir::{PremiseRef, VcFormulaRef},
    };
    let problem = crate::translator::translate_source_existential_registration(
        core,
        vc_set,
        vc_id,
        logic_profile.clone(),
    )?;
    let encoded = EncodedBackendProblem::encode(&problem, concrete_format)?;
    let handoff = mizar_vc::kernel_evidence_handoff::build_source_existential_kernel_handoff(
        core, vc_set, vc_id,
    )?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        mizar_vc::kernel_evidence_handoff::KernelClauseTautologyPolicy::Reject => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Reject
        }
        mizar_vc::kernel_evidence_handoff::KernelClauseTautologyPolicy::Marker => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Marker
        }
        _ => return Err("unsupported source kernel profile".to_owned()),
    };
    let context = mizar_kernel::formula_evidence::FormulaEvidenceParseContext::v1(
        mizar_kernel::certificate_parser::Fingerprint::new(
            target.algorithm_id,
            target.digest.clone(),
        ),
        mizar_kernel::certificate_parser::KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    let parsed = mizar_kernel::formula_evidence::parse_formula_evidence(
        &handoff.encode_local_evidence(None)?,
        &context,
    )
    .map_err(|error| format!("{error:?}"))?;
    let ground =
        source_registration_ground_term_correspondence(core, vc_set, vc_id, logic_profile)?;
    let invalid = || "registration.atp.invalid_structured_substitution".to_owned();
    let vc = vc_set.vc(vc_id).ok_or_else(invalid)?;
    let (_, replacement) = ground.first_key_value().ok_or_else(invalid)?;
    if ground.len() != 1 {
        return Err(invalid());
    }
    let mizar_kernel::clause::Term::Application { symbol, arguments } = replacement else {
        return Err(invalid());
    };
    if symbol.kind != mizar_kernel::clause::SymbolKind::FunctorPredicate || !arguments.is_empty() {
        return Err(invalid());
    }
    let mut quantified = std::collections::BTreeMap::new();
    let mut profile_formal = None;
    let mut ground_reference = None;
    for axiom in problem.axioms() {
        let anchor = problem
            .provenance()
            .iter()
            .find(|row| row.id() == axiom.provenance())
            .ok_or_else(invalid)?;
        let AtpSourceRef::GeneratedVcFact(binding) = anchor.source() else {
            return Err(invalid());
        };
        let mut references = vc.premises.iter().filter_map(|premise| match premise {
            PremiseRef::GeneratedFact {
                formula: VcFormulaRef::Generated(id),
            } if binding.as_str() == format!("generated:{}", id.index() + 1) => {
                Some(VcFormulaRef::Generated(*id))
            }
            _ => None,
        });
        let reference = references.next().ok_or_else(invalid)?;
        if references.next().is_some() {
            return Err(invalid());
        }
        let mut originals = envelope.formula_evidence().iter().filter(|entry| {
            entry.producer_formula_ref() == Some(reference)
                && matches!(entry.source(), KernelFormulaSource::GeneratedVcFact { .. })
        });
        let original = originals.next().ok_or_else(invalid)?;
        if originals.next().is_some() {
            return Err(invalid());
        }
        let entry = parsed
            .formulas()
            .iter()
            .find(|entry| entry.formula_id == original.formula_id())
            .ok_or_else(invalid)?;
        if !matches!((original.source(), &entry.source),
            (KernelFormulaSource::GeneratedVcFact { vc_fact_id: original }, mizar_kernel::formula_evidence::FormulaSource::GeneratedVcFact { vc_fact_id: parsed }) if original == parsed)
            || entry.formula_fingerprint.algorithm_id != original.formula_fingerprint().algorithm_id
            || entry.formula_fingerprint.digest != original.formula_fingerprint().digest
            || entry.provenance_id != original.provenance_id()
        {
            return Err(invalid());
        }
        let provenance = envelope
            .provenance()
            .iter()
            .find(|row| row.provenance_id == original.provenance_id())
            .ok_or_else(invalid)?;
        let parsed_provenance = parsed
            .provenance()
            .iter()
            .find(|row| row.provenance_id == entry.provenance_id)
            .ok_or_else(invalid)?;
        if provenance.target_vc != *target
            || provenance.formula_fingerprint != *original.formula_fingerprint()
            || parsed_provenance.target_vc.algorithm_id != provenance.target_vc.algorithm_id
            || parsed_provenance.target_vc.digest != provenance.target_vc.digest
            || parsed_provenance.formula_fingerprint.algorithm_id
                != provenance.formula_fingerprint.algorithm_id
            || parsed_provenance.formula_fingerprint.digest != provenance.formula_fingerprint.digest
            || parsed_provenance.payload != provenance.payload
            || anchor.payload().as_str()
                != format!("mizar-vc-handoff-provenance:{}", hex(&provenance.payload))
        {
            return Err(invalid());
        }
        match axiom.formula().ok_or_else(invalid)? {
            AtpFormulaTree::Forall { binders, body } => {
                let [binder] = binders.as_slice() else {
                    return Err(invalid());
                };
                let mut formal = None;
                if binder.sort().is_some()
                    || !match_source_substitution_body(
                        body,
                        &entry.formula,
                        binder.variable(),
                        &ground,
                        &mut formal,
                    )
                {
                    return Err(invalid());
                }
                let formal = formal.ok_or_else(invalid)?;
                if profile_formal.is_some_and(|previous| previous != formal)
                    || quantified
                        .insert(reference, (formal, provenance.payload.clone()))
                        .is_some()
                {
                    return Err(invalid());
                }
                profile_formal = Some(formal);
            }
            AtpFormulaTree::Atom(atom) if atom.predicate().as_str() == "builtin:set" => {
                if ground_reference.replace(reference).is_some() {
                    return Err(invalid());
                }
            }
            _ => return Err(invalid()),
        }
    }
    if !matches!(vc.premises.first(), Some(PremiseRef::GeneratedFact { formula }) if Some(*formula) == ground_reference)
    {
        return Err(invalid());
    }
    let mut substitutions = Vec::new();
    for (index, premise) in vc.premises.iter().skip(1).enumerate() {
        let PremiseRef::GeneratedFact { formula } = premise else {
            return Err(invalid());
        };
        let (formal, provenance_payload) = quantified.remove(formula).ok_or_else(invalid)?;
        let substitution_id = u32::try_from(index).map_err(|_| invalid())?;
        let mut binder_context_encoding = 1u16.to_be_bytes().to_vec();
        binder_context_encoding.extend(0u32.to_be_bytes());
        binder_context_encoding.extend(1u32.to_be_bytes());
        binder_context_encoding.extend(formal.0.to_be_bytes());
        binder_context_encoding.extend(0u32.to_be_bytes());
        let mut payload = substitution_id.to_be_bytes().to_vec();
        payload.push(1);
        payload.extend(0u32.to_be_bytes());
        payload.extend(1u32.to_be_bytes());
        payload.extend(formal.0.to_be_bytes());
        payload.extend([2, 2]);
        payload.extend(symbol.id.0.to_be_bytes());
        payload.extend(0u32.to_be_bytes());
        payload.push(1);
        substitutions.push(KernelSubstitutionPayload {
            substitution_id,
            source_formula: *formula,
            binder_context_encoding,
            payload,
            freshness_witnesses: Vec::new(),
            free_variable_constraints: Vec::new(),
            provenance_payload,
        });
    }
    if !quantified.is_empty() {
        return Err(invalid());
    }
    let mut formula_payloads = Vec::new();
    for entry in envelope.formula_evidence() {
        let provenance = envelope
            .provenance()
            .iter()
            .find(|row| row.provenance_id == entry.provenance_id())
            .ok_or_else(invalid)?;
        formula_payloads.push(KernelFormulaPayload {
            formula_ref: entry.producer_formula_ref().ok_or_else(invalid)?,
            projection: KernelFormulaProjection {
                formula_fingerprint: entry.formula_fingerprint().clone(),
                formula_bytes: entry.formula_bytes().to_vec(),
                provenance_payload: provenance.payload.clone(),
            },
        });
    }
    let goal = envelope.final_goal();
    let provenance = envelope
        .provenance()
        .iter()
        .find(|row| row.provenance_id == goal.provenance_id)
        .ok_or_else(invalid)?;
    formula_payloads.push(KernelFormulaPayload {
        formula_ref: goal.producer_formula_ref,
        projection: KernelFormulaProjection {
            formula_fingerprint: goal.formula_fingerprint.clone(),
            formula_bytes: goal.formula_bytes.clone(),
            provenance_payload: provenance.payload.clone(),
        },
    });
    let rebuilt = build_kernel_evidence_handoff(KernelEvidenceHandoffInput {
        vc_set,
        vc: vc_id,
        goal_polarity: goal.polarity,
        kernel_profile: profile,
        symbol_manifest: envelope.symbol_manifest(),
        variable_manifest: envelope.variable_manifest(),
        formula_payloads: &formula_payloads,
        imported_formula_payloads: &[],
        substitutions: &substitutions,
        formula_context: None,
        discharge_output: None,
    })
    .map_err(|error| error.to_string())?;
    if !rebuilt.context_identity_is_consistent()
        || !handoff.context_identity_is_consistent()
        || rebuilt.canonical_hash_input() != handoff.canonical_hash_input()
        || rebuilt.canonical_hash() != handoff.canonical_hash()
        || rebuilt.context_identity() != handoff.context_identity()
    {
        return Err(invalid());
    }
    let rebuilt_parsed = mizar_kernel::formula_evidence::parse_formula_evidence(
        &rebuilt.encode_local_evidence(None)?,
        &context,
    )
    .map_err(|error| format!("{error:?}"))?;
    let names = encode_closed_choice_reflexivity_names(&rebuilt_parsed)?;
    let bytes = rebuilt.encode_local_evidence(Some(&names))?;
    let mut hash = StableHasher::new("mizar-atp/source-registration-candidate/v1");
    hash.field_bytes("encoded-input-hash", encoded.input_hash().as_bytes());
    hash.field_bytes("encoded-metadata-hash", encoded.metadata_hash().as_bytes());
    hash.field_u64(
        "target-fingerprint-algorithm",
        u64::from(encoded.target_binding().fingerprint().algorithm_id()),
    );
    hash.field_bytes("formula-substitution-bytes", &bytes);
    let candidate = BackendCandidateEvidence::new(
        format!("source-registration-v1:{}", hex(hash.finalize().as_bytes())),
        BackendCandidatePayload::FormulaSubstitutionBytes(bytes),
        encoded.target_binding().clone(),
        encoded.input_hash(),
        encoded.provenance_hash(),
        encoded.formula_labels().to_vec(),
        encoded.symbol_bindings().to_vec(),
    )
    .map_err(|error| error.to_string())?;
    Ok((encoded, candidate))
}

fn match_source_substitution_body(
    source: &crate::problem::AtpFormulaTree,
    kernel: &mizar_kernel::formula_evidence::Formula,
    binder: &crate::problem::AtpSymbolName,
    ground: &std::collections::BTreeMap<crate::problem::AtpTerm, mizar_kernel::clause::Term>,
    formal: &mut Option<mizar_kernel::clause::VariableId>,
) -> bool {
    use crate::problem::{AtpFormulaTree, AtpTerm};
    match (source, kernel) {
        (AtpFormulaTree::Not(source), mizar_kernel::formula_evidence::Formula::Not(kernel)) => {
            return match_source_substitution_body(source, kernel, binder, ground, formal);
        }
        (AtpFormulaTree::And(source), mizar_kernel::formula_evidence::Formula::And(kernel))
        | (AtpFormulaTree::Or(source), mizar_kernel::formula_evidence::Formula::Or(kernel)) => {
            return source.len() == kernel.len()
                && source.iter().zip(kernel).all(|(source, kernel)| {
                    match_source_substitution_body(source, kernel, binder, ground, formal)
                });
        }
        _ => {}
    }
    let mizar_kernel::formula_evidence::Formula::Atom(atom) = kernel else {
        return false;
    };
    let arguments = match source {
        AtpFormulaTree::Atom(source)
            if (source.predicate().as_str() == "builtin:set"
                && atom.symbol.kind == mizar_kernel::clause::SymbolKind::BuiltinRelation
                && atom.arity == 1)
                || (source.predicate().as_str().starts_with("attribute:")
                    && atom.symbol.kind == mizar_kernel::clause::SymbolKind::Predicate) =>
        {
            source.arguments().iter().collect::<Vec<_>>()
        }
        AtpFormulaTree::Equality { left, right }
            if atom.symbol.kind == mizar_kernel::clause::SymbolKind::Equality
                && atom.arity == 2 =>
        {
            vec![left, right]
        }
        _ => return false,
    };
    if usize::try_from(atom.arity).ok() != Some(arguments.len())
        || atom.arguments.len() != arguments.len()
    {
        return false;
    }
    arguments
        .into_iter()
        .zip(&atom.arguments)
        .all(|(source, kernel)| match (source, kernel) {
            (AtpTerm::Variable(variable), mizar_kernel::clause::Term::Variable(actual))
                if variable == binder =>
            {
                if formal.is_some_and(|previous| previous != *actual) {
                    return false;
                }
                *formal = Some(*actual);
                true
            }
            (AtpTerm::Function { arguments, .. }, _) if arguments.is_empty() => {
                ground.get(source) == Some(kernel)
            }
            _ => false,
        })
}

/// Screens one unchanged source candidate under explicit caller-owned work bounds.
pub fn screen_source_registration_candidate(
    core: &mizar_core::core_ir::CoreIr,
    vc_set: &mizar_vc::vc_ir::VcSet,
    vc_id: mizar_vc::vc_ir::VcId,
    logic_profile: crate::problem::LogicProfile,
    concrete_format: ConcreteFormat,
    limits: Option<[u64; 4]>,
) -> Result<Option<(EncodedBackendProblem, BackendCandidateEvidence)>, String> {
    let pair = build_source_registration_candidate_inputs(
        core,
        vc_set,
        vc_id,
        logic_profile.clone(),
        concrete_format,
    )?;
    let pool = source_registration_ground_term_correspondence(core, vc_set, vc_id, logic_profile)?;
    let Some(limits) = limits else {
        return Ok(None);
    };
    let handoff = mizar_vc::kernel_evidence_handoff::build_source_existential_kernel_handoff(
        core, vc_set, vc_id,
    )?;
    let envelope = handoff.canonical_evidence();
    let target = envelope.target_vc();
    let profile = envelope.kernel_profile();
    let tautology = match profile.clause_tautology_policy {
        mizar_vc::kernel_evidence_handoff::KernelClauseTautologyPolicy::Reject => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Reject
        }
        mizar_vc::kernel_evidence_handoff::KernelClauseTautologyPolicy::Marker => {
            mizar_kernel::certificate_parser::ClauseTautologyPolicy::Marker
        }
        _ => return Err("unsupported source kernel profile".to_owned()),
    };
    let mut context = mizar_kernel::formula_evidence::FormulaEvidenceParseContext::v1(
        mizar_kernel::certificate_parser::Fingerprint::new(
            target.algorithm_id,
            target.digest.clone(),
        ),
        mizar_kernel::certificate_parser::KernelProfileRecord::v1(profile.profile_id, tautology),
    );
    context.accepted_schema_versions.insert(2);
    let BackendCandidatePayload::FormulaSubstitutionBytes(bytes) = pair.1.payload() else {
        return Err("unsupported source candidate payload".to_owned());
    };
    let parsed = mizar_kernel::formula_evidence::parse_formula_evidence(bytes, &context)
        .map_err(|error| format!("{error:?}"))?;
    for (count, limit) in [
        pool.len(),
        parsed.substitutions().len(),
        parsed.equality_instances().len(),
        1,
    ]
    .into_iter()
    .zip(limits)
    {
        let count =
            u64::try_from(count).map_err(|_| "source candidate work count overflow".to_owned())?;
        if count > limit {
            return Ok(None);
        }
    }
    let encoded = mizar_kernel::sat_encoding::encode_formula_evidence(
        &parsed,
        &mizar_kernel::sat_encoding::SatEncodingContext::v1(),
    )
    .map_err(|error| format!("{error:?}"))?;
    let query = mizar_kernel::sat_checker::check_sat_problem(
        &encoded,
        &mizar_kernel::sat_checker::SatCheckContext::v1(),
    );
    if query.is_unsat() {
        Ok(Some(pair))
    } else {
        Ok(None)
    }
}

/// Encodes untrusted reflexivity names from the caller's actual parsed v1 evidence.
pub fn encode_closed_choice_reflexivity_names(
    parsed: &mizar_kernel::formula_evidence::ParsedKernelEvidence,
) -> Result<Vec<Vec<u8>>, String> {
    let invalid = || "unsupported closed-choice reflexivity input".to_owned();
    if parsed.schema_version() != 1 {
        return Err(invalid());
    }
    let mut equalities = parsed
        .symbol_manifest()
        .iter()
        .filter(|entry| entry.symbol.kind == mizar_kernel::clause::SymbolKind::Equality);
    let equality = equalities.next().ok_or_else(invalid)?.symbol;
    if equalities.next().is_some() {
        return Err(invalid());
    }
    let mut choices = std::collections::BTreeSet::new();
    for substitution in parsed.substitutions() {
        if substitution.payload.payload_kind != 1
            || !substitution.payload.rewrite_path.segments.is_empty()
        {
            return Err(invalid());
        }
        let [replacement] = substitution.payload.replacements.as_slice() else {
            return Err(invalid());
        };
        let mizar_kernel::clause::Term::Application { symbol, arguments } =
            &replacement.actual_term
        else {
            return Err(invalid());
        };
        if symbol.kind != mizar_kernel::clause::SymbolKind::FunctorPredicate
            || !arguments.is_empty()
            || replacement.replacement_role != 1
        {
            return Err(invalid());
        }
        choices.insert(*symbol);
    }
    let mut names = Vec::new();
    for (index, choice) in choices.into_iter().enumerate() {
        let id = u32::try_from(index)
            .ok()
            .and_then(|index| index.checked_add(1))
            .ok_or_else(invalid)?;
        let mut item = id.to_be_bytes().to_vec();
        item.push(1);
        item.extend(equality.id.0.to_be_bytes());
        item.extend([2, 2]);
        item.extend(choice.id.0.to_be_bytes());
        item.extend(0u32.to_be_bytes());
        names.push(item);
    }
    Ok(names)
}

/// Encodes one untrusted reflexivity name using the actual final-goal variable.
pub fn encode_local_variable_reflexivity_names(
    parsed: &mizar_kernel::formula_evidence::ParsedKernelEvidence,
) -> Result<Vec<Vec<u8>>, String> {
    let invalid = || "unsupported local-variable reflexivity input".to_owned();
    if parsed.schema_version() != 1
        || !parsed.substitutions().is_empty()
        || parsed.final_goal().polarity
            != mizar_kernel::formula_evidence::GoalPolarity::AssertFalseForRefutation
    {
        return Err(invalid());
    }
    let mizar_kernel::formula_evidence::Formula::Atom(atom) = &parsed.final_goal().formula else {
        return Err(invalid());
    };
    if atom.symbol.kind != mizar_kernel::clause::SymbolKind::Equality {
        return Err(invalid());
    }
    let [
        mizar_kernel::clause::Term::Variable(left),
        mizar_kernel::clause::Term::Variable(right),
    ] = atom.arguments.as_slice()
    else {
        return Err(invalid());
    };
    if left != right {
        return Err(invalid());
    }
    let mut name = 1u32.to_be_bytes().to_vec();
    name.push(1);
    name.extend(atom.symbol.id.0.to_be_bytes());
    name.push(1);
    name.extend(left.0.to_be_bytes());
    Ok(vec![name])
}

/// Encodes one untrusted transitivity name for an explicit actual variable chain.
pub fn encode_local_variable_transitivity_names(
    parsed: &mizar_kernel::formula_evidence::ParsedKernelEvidence,
    middle: mizar_kernel::clause::VariableId,
) -> Result<Vec<Vec<u8>>, String> {
    let invalid = || "unsupported local-variable transitivity input".to_owned();
    if parsed.schema_version() != 1
        || !parsed.substitutions().is_empty()
        || parsed.final_goal().polarity
            != mizar_kernel::formula_evidence::GoalPolarity::AssertFalseForRefutation
    {
        return Err(invalid());
    }
    let mizar_kernel::formula_evidence::Formula::Atom(goal) = &parsed.final_goal().formula else {
        return Err(invalid());
    };
    if goal.symbol.kind != mizar_kernel::clause::SymbolKind::Equality {
        return Err(invalid());
    }
    let [
        mizar_kernel::clause::Term::Variable(left),
        mizar_kernel::clause::Term::Variable(right),
    ] = goal.arguments.as_slice()
    else {
        return Err(invalid());
    };
    for (from, to) in [(left, &middle), (&middle, right)] {
        if !parsed.formulas().iter().any(|entry| {
            let mizar_kernel::formula_evidence::Formula::Atom(atom) = &entry.formula else {
                return false;
            };
            atom.symbol == goal.symbol
                && matches!(
                    atom.arguments.as_slice(),
                    [mizar_kernel::clause::Term::Variable(actual_from),
                     mizar_kernel::clause::Term::Variable(actual_to)]
                    if actual_from == from && actual_to == to
                )
        }) {
            return Err(invalid());
        }
    }
    let mut name = 1u32.to_be_bytes().to_vec();
    name.push(3);
    name.extend(goal.symbol.id.0.to_be_bytes());
    for variable in [left, &middle, right] {
        name.push(1);
        name.extend(variable.0.to_be_bytes());
    }
    Ok(vec![name])
}

/// Selects the first actual variable chain within an explicit candidate bound.
pub fn select_local_variable_transitivity_names(
    parsed: &mizar_kernel::formula_evidence::ParsedKernelEvidence,
    max_equality_candidates: Option<u64>,
) -> Option<Vec<Vec<u8>>> {
    let mut remaining = max_equality_candidates?;
    for variable in parsed.variable_manifest() {
        if remaining == 0 {
            break;
        }
        remaining -= 1;
        if let Ok(names) = encode_local_variable_transitivity_names(parsed, variable.variable_id) {
            return Some(names);
        }
    }
    None
}

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

const INPUT_HASH_DOMAIN: &str = "mizar-atp/backend-input/v1";
const COMMAND_HASH_DOMAIN: &str = "mizar-atp/backend-command/v1";
const STREAM_HASH_DOMAIN: &str = "mizar-atp/backend-stream/v1";
const METADATA_HASH_DOMAIN: &str = "mizar-atp/backend-metadata/v1";
const TEMP_COUNTER_DOMAIN: &str = "mizar-atp/backend-temp/v1";
const DEFAULT_CAPTURE_LIMIT: usize = 64 * 1024;
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_KILL_GRACE: Duration = Duration::from_millis(500);

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendRunId(String);

impl BackendRunId {
    pub fn new(value: impl Into<String>) -> Result<Self, BackendConfigError> {
        let value = value.into();
        reject_empty("run_id", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BackendProfileId(String);

impl BackendProfileId {
    pub fn new(value: impl Into<String>) -> Result<Self, BackendConfigError> {
        let value = value.into();
        reject_empty("profile_id", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BackendKind(String);

impl BackendKind {
    pub fn new(value: impl Into<String>) -> Result<Self, BackendConfigError> {
        let value = value.into();
        reject_empty("backend_kind", &value)?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedBackendProblem {
    problem_id: AtpProblemId,
    target_binding: AtpTargetBinding,
    expected_result: ExpectedBackendResult,
    concrete_format: ConcreteFormat,
    logic_profile_name: String,
    logic_fragment: String,
    input_text: Vec<u8>,
    input_hash: Hash,
    formula_labels: Vec<String>,
    symbol_bindings: Vec<String>,
    provenance_hash: Hash,
    metadata_hash: Hash,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedBackendProblemParts {
    pub problem_id: AtpProblemId,
    pub target_binding: AtpTargetBinding,
    pub expected_result: ExpectedBackendResult,
    pub concrete_format: ConcreteFormat,
    pub logic_profile_name: String,
    pub logic_fragment: String,
    pub input_text: Vec<u8>,
    pub formula_labels: Vec<String>,
    pub symbol_bindings: Vec<String>,
    pub provenance_hash: Hash,
}

impl EncodedBackendProblem {
    /// Binds the actual concrete encoder output to its immutable source problem.
    pub fn encode(
        problem: &crate::problem::AtpProblem,
        concrete_format: ConcreteFormat,
    ) -> Result<Self, String> {
        use crate::problem::{AtpSymbolSource, LogicFragment};
        let (input_text, formula_labels, symbol_rows) = match concrete_format {
            ConcreteFormat::Tptp => {
                let output = crate::tptp_encoder::encode_tptp(
                    problem,
                    crate::tptp_encoder::TptpDialect::Fof,
                )
                .map_err(|error| error.to_string())?;
                (
                    output.text().as_bytes().to_vec(),
                    output
                        .formula_labels()
                        .iter()
                        .map(|row| row.label().to_owned())
                        .collect(),
                    output
                        .symbol_bindings()
                        .iter()
                        .map(|row| {
                            (
                                row.atp_symbol().as_str().to_owned(),
                                row.tptp_name().to_owned(),
                                row.source().clone(),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            }
            ConcreteFormat::SmtLib => {
                let output = crate::smtlib_encoder::encode_smtlib(
                    problem,
                    crate::smtlib_encoder::SmtLibDialect::Uninterpreted,
                )
                .map_err(|error| error.to_string())?;
                (
                    output.text().as_bytes().to_vec(),
                    output
                        .assertion_labels()
                        .iter()
                        .map(|row| row.label().to_owned())
                        .collect(),
                    output
                        .symbol_bindings()
                        .iter()
                        .map(|row| {
                            (
                                row.atp_symbol().as_str().to_owned(),
                                row.smtlib_symbol().to_owned(),
                                row.source().clone(),
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            }
        };
        let symbol_bindings = symbol_rows
            .into_iter()
            .map(|(atp, backend, source)| {
                let source = match source {
                    AtpSymbolSource::MizarSymbol(binding) => format!(
                        "mizar={}:{}",
                        binding.as_str().len(),
                        hex(binding.as_str().as_bytes()),
                    ),
                    AtpSymbolSource::GeneratedBinder(binding) => format!(
                        "binder={}:{}",
                        binding.as_str().len(),
                        hex(binding.as_str().as_bytes()),
                    ),
                    AtpSymbolSource::TypeGuard(id) => format!("guard={}", id.index()),
                };
                format!(
                    "a={}:{};b={}:{};s={source}",
                    atp.len(),
                    hex(atp.as_bytes()),
                    backend.len(),
                    hex(backend.as_bytes())
                )
            })
            .collect();
        let logic_fragment = match problem.logic_profile().fragment() {
            LogicFragment::Fof => "fof",
            LogicFragment::TffLike => "tff-like",
            LogicFragment::SmtLibUninterpreted => "smtlib-uninterpreted",
        };
        let mut provenance = StableHasher::new("mizar-atp/backend-source-provenance/v1");
        provenance.field_bytes("source-problem-id", problem.problem_id().hash().as_bytes());
        Self::new(EncodedBackendProblemParts {
            problem_id: problem.problem_id(),
            target_binding: problem.target_binding().clone(),
            expected_result: problem.expected_result(),
            concrete_format,
            logic_profile_name: problem.logic_profile().name().as_str().to_owned(),
            logic_fragment: logic_fragment.to_owned(),
            input_text,
            formula_labels,
            symbol_bindings,
            provenance_hash: provenance.finalize(),
        })
        .map_err(|error| error.to_string())
    }

    pub fn new(parts: EncodedBackendProblemParts) -> Result<Self, BackendConfigError> {
        reject_empty("logic_profile_name", &parts.logic_profile_name)?;
        reject_empty("logic_fragment", &parts.logic_fragment)?;
        if parts.input_text.is_empty() {
            return Err(BackendConfigError::EmptyField {
                field: "input_text",
            });
        }
        let formula_labels = sorted_unique("formula_labels", parts.formula_labels)?;
        let symbol_bindings = sorted_unique("symbol_bindings", parts.symbol_bindings)?;
        let input_hash = hash_input(
            parts.concrete_format,
            &parts.logic_profile_name,
            &parts.logic_fragment,
            &parts.input_text,
        );
        let metadata_hash = hash_metadata(
            &parts.target_binding,
            &formula_labels,
            &symbol_bindings,
            parts.provenance_hash,
        );

        Ok(Self {
            problem_id: parts.problem_id,
            target_binding: parts.target_binding,
            expected_result: parts.expected_result,
            concrete_format: parts.concrete_format,
            logic_profile_name: parts.logic_profile_name,
            logic_fragment: parts.logic_fragment,
            input_text: parts.input_text,
            input_hash,
            formula_labels,
            symbol_bindings,
            provenance_hash: parts.provenance_hash,
            metadata_hash,
        })
    }

    pub const fn problem_id(&self) -> AtpProblemId {
        self.problem_id
    }

    pub const fn target_binding(&self) -> &AtpTargetBinding {
        &self.target_binding
    }

    pub const fn expected_result(&self) -> ExpectedBackendResult {
        self.expected_result
    }

    pub const fn concrete_format(&self) -> ConcreteFormat {
        self.concrete_format
    }

    pub fn logic_profile_name(&self) -> &str {
        &self.logic_profile_name
    }

    pub fn logic_fragment(&self) -> &str {
        &self.logic_fragment
    }

    pub fn input_text(&self) -> &[u8] {
        &self.input_text
    }

    pub const fn input_hash(&self) -> Hash {
        self.input_hash
    }

    pub fn formula_labels(&self) -> &[String] {
        &self.formula_labels
    }

    pub fn symbol_bindings(&self) -> &[String] {
        &self.symbol_bindings
    }

    pub const fn provenance_hash(&self) -> Hash {
        self.provenance_hash
    }

    pub const fn metadata_hash(&self) -> Hash {
        self.metadata_hash
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendProfile {
    profile_id: BackendProfileId,
    backend_kind: BackendKind,
    concrete_format: ConcreteFormat,
    version_probe: Option<BackendVersionProbe>,
    requires_candidate_evidence: bool,
    deterministic_priority: u32,
}

impl BackendProfile {
    pub fn new(
        profile_id: BackendProfileId,
        backend_kind: BackendKind,
        concrete_format: ConcreteFormat,
    ) -> Self {
        Self {
            profile_id,
            backend_kind,
            concrete_format,
            version_probe: None,
            requires_candidate_evidence: true,
            deterministic_priority: 0,
        }
    }

    pub fn with_version_probe(mut self, version_probe: BackendVersionProbe) -> Self {
        self.version_probe = Some(version_probe);
        self
    }

    pub const fn with_deterministic_priority(mut self, priority: u32) -> Self {
        self.deterministic_priority = priority;
        self
    }

    pub const fn profile_id(&self) -> &BackendProfileId {
        &self.profile_id
    }

    pub const fn backend_kind(&self) -> &BackendKind {
        &self.backend_kind
    }

    pub const fn concrete_format(&self) -> ConcreteFormat {
        self.concrete_format
    }

    pub const fn version_probe(&self) -> Option<&BackendVersionProbe> {
        self.version_probe.as_ref()
    }

    pub const fn requires_candidate_evidence(&self) -> bool {
        self.requires_candidate_evidence
    }

    pub const fn deterministic_priority(&self) -> u32 {
        self.deterministic_priority
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendVersionProbe {
    executable: PathBuf,
    args: Vec<String>,
    timeout: Duration,
}

impl BackendVersionProbe {
    pub fn new(
        executable: impl Into<PathBuf>,
        args: Vec<String>,
        timeout: Duration,
    ) -> Result<Self, BackendConfigError> {
        let executable = executable.into();
        reject_empty_path("version_probe.executable", &executable)?;
        Ok(Self {
            executable,
            args,
            timeout,
        })
    }

    pub fn executable(&self) -> &Path {
        self.executable.as_path()
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    pub const fn timeout(&self) -> Duration {
        self.timeout
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendCommand {
    executable: PathBuf,
    semantic_executable_id: Option<String>,
    args: Vec<String>,
    environment: BackendEnvironmentPolicy,
    working_directory: BackendWorkingDirectoryPolicy,
}

impl BackendCommand {
    pub fn new(
        executable: impl Into<PathBuf>,
        args: Vec<String>,
    ) -> Result<Self, BackendConfigError> {
        let executable = executable.into();
        reject_empty_path("command.executable", &executable)?;
        Ok(Self {
            executable,
            semantic_executable_id: None,
            args,
            environment: BackendEnvironmentPolicy::new(Vec::new())?,
            working_directory: BackendWorkingDirectoryPolicy::Inherit,
        })
    }

    pub fn with_semantic_executable_id(
        mut self,
        semantic_executable_id: impl Into<String>,
    ) -> Result<Self, BackendConfigError> {
        let semantic_executable_id = semantic_executable_id.into();
        reject_empty("semantic_executable_id", &semantic_executable_id)?;
        self.semantic_executable_id = Some(semantic_executable_id);
        Ok(self)
    }

    pub fn with_environment(mut self, environment: BackendEnvironmentPolicy) -> Self {
        self.environment = environment;
        self
    }

    pub fn with_working_directory(
        mut self,
        working_directory: BackendWorkingDirectoryPolicy,
    ) -> Self {
        self.working_directory = working_directory;
        self
    }

    pub fn executable(&self) -> &Path {
        self.executable.as_path()
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    pub const fn environment(&self) -> &BackendEnvironmentPolicy {
        &self.environment
    }

    pub const fn working_directory(&self) -> &BackendWorkingDirectoryPolicy {
        &self.working_directory
    }

    pub fn semantic_executable_id(&self) -> String {
        self.semantic_executable_id
            .clone()
            .unwrap_or_else(|| semantic_path_id(&self.executable))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendEnvironmentPolicy {
    vars: Vec<(String, String)>,
}

impl BackendEnvironmentPolicy {
    pub fn new(vars: Vec<(String, String)>) -> Result<Self, BackendConfigError> {
        let mut vars = vars;
        for (key, _) in &vars {
            reject_empty("environment.key", key)?;
        }
        vars.sort_by(|left, right| left.0.cmp(&right.0));
        for pair in vars.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(BackendConfigError::DuplicateEnvironmentKey {
                    key: pair[0].0.clone(),
                });
            }
        }
        Ok(Self { vars })
    }

    pub fn vars(&self) -> &[(String, String)] {
        &self.vars
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendWorkingDirectoryPolicy {
    Inherit,
    Directory(PathBuf),
}

impl BackendWorkingDirectoryPolicy {
    fn hash_kind(&self) -> &'static str {
        match self {
            Self::Inherit => "inherit",
            Self::Directory(_) => "explicit-directory",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendIoMode {
    Stdin,
    PrivateProblemFile,
}

impl BackendIoMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Stdin => "stdin",
            Self::PrivateProblemFile => "private-problem-file",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendLimitRequirement {
    BestEffort,
    Required,
}

impl BackendLimitRequirement {
    const fn as_str(self) -> &'static str {
        match self {
            Self::BestEffort => "best-effort",
            Self::Required => "required",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendResourceLimits {
    wall_timeout: Duration,
    kill_grace: Duration,
    stdout_bytes: usize,
    stderr_bytes: usize,
    platform_limits: Vec<(String, BackendLimitRequirement)>,
}

impl BackendResourceLimits {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn with_wall_timeout(mut self, timeout: Duration) -> Self {
        self.wall_timeout = timeout;
        self
    }

    pub const fn with_kill_grace(mut self, kill_grace: Duration) -> Self {
        self.kill_grace = kill_grace;
        self
    }

    pub const fn with_stdout_limit(mut self, bytes: usize) -> Self {
        self.stdout_bytes = bytes;
        self
    }

    pub const fn with_stderr_limit(mut self, bytes: usize) -> Self {
        self.stderr_bytes = bytes;
        self
    }

    pub fn with_unsupported_platform_limit(
        mut self,
        name: impl Into<String>,
        requirement: BackendLimitRequirement,
    ) -> Result<Self, BackendConfigError> {
        let name = name.into();
        reject_empty("platform_limit.name", &name)?;
        self.platform_limits.push((name, requirement));
        self.platform_limits
            .sort_by(|left, right| left.0.cmp(&right.0));
        Ok(self)
    }

    pub const fn wall_timeout(&self) -> Duration {
        self.wall_timeout
    }

    pub const fn kill_grace(&self) -> Duration {
        self.kill_grace
    }

    pub const fn stdout_bytes(&self) -> usize {
        self.stdout_bytes
    }

    pub const fn stderr_bytes(&self) -> usize {
        self.stderr_bytes
    }

    pub fn platform_limits(&self) -> &[(String, BackendLimitRequirement)] {
        &self.platform_limits
    }

    fn has_required_unsupported_limits(&self) -> bool {
        self.platform_limits
            .iter()
            .any(|(_, requirement)| *requirement == BackendLimitRequirement::Required)
    }

    fn unsupported_limit_diagnostics(&self) -> Vec<BackendDiagnostic> {
        self.platform_limits
            .iter()
            .map(|(name, requirement)| {
                BackendDiagnostic::new(
                    "unsupported_resource_limit",
                    format!(
                        "platform resource limit `{name}` is unsupported ({})",
                        requirement.as_str()
                    ),
                )
            })
            .collect()
    }
}

impl Default for BackendResourceLimits {
    fn default() -> Self {
        Self {
            wall_timeout: DEFAULT_TIMEOUT,
            kill_grace: DEFAULT_KILL_GRACE,
            stdout_bytes: DEFAULT_CAPTURE_LIMIT,
            stderr_bytes: DEFAULT_CAPTURE_LIMIT,
            platform_limits: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackendCancellationToken {
    cancelled: Arc<AtomicBool>,
    portfolio_cancelled: Option<Arc<AtomicBool>>,
}

impl BackendCancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
            || self
                .portfolio_cancelled
                .as_ref()
                .is_some_and(|cancelled| cancelled.load(Ordering::SeqCst))
    }
}

impl Default for BackendCancellationToken {
    fn default() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            portfolio_cancelled: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackendRunInput {
    run_id: BackendRunId,
    encoded_problem: EncodedBackendProblem,
    profile: BackendProfile,
    command: BackendCommand,
    resource_limits: BackendResourceLimits,
    io_mode: BackendIoMode,
    cancellation: BackendCancellationToken,
    random_seed: Option<u64>,
}

impl BackendRunInput {
    pub(crate) fn with_portfolio_cancellation(
        mut self,
        cancellation: &BackendCancellationToken,
    ) -> Self {
        self.cancellation.portfolio_cancelled = Some(cancellation.cancelled.clone());
        self
    }

    pub fn new(
        run_id: BackendRunId,
        encoded_problem: EncodedBackendProblem,
        profile: BackendProfile,
        command: BackendCommand,
        resource_limits: BackendResourceLimits,
        io_mode: BackendIoMode,
        cancellation: BackendCancellationToken,
    ) -> Self {
        Self {
            run_id,
            encoded_problem,
            profile,
            command,
            resource_limits,
            io_mode,
            cancellation,
            random_seed: None,
        }
    }

    pub const fn with_random_seed(mut self, random_seed: u64) -> Self {
        self.random_seed = Some(random_seed);
        self
    }

    pub const fn run_id(&self) -> &BackendRunId {
        &self.run_id
    }

    pub const fn encoded_problem(&self) -> &EncodedBackendProblem {
        &self.encoded_problem
    }

    pub const fn profile(&self) -> &BackendProfile {
        &self.profile
    }

    pub const fn command(&self) -> &BackendCommand {
        &self.command
    }

    pub const fn resource_limits(&self) -> &BackendResourceLimits {
        &self.resource_limits
    }

    pub const fn io_mode(&self) -> BackendIoMode {
        self.io_mode
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BackendRunMetadataConfig {
    semantic_executable_id: String,
    args: Vec<String>,
    environment: Vec<(String, String)>,
    working_directory_policy_kind: &'static str,
    io_mode: BackendIoMode,
    random_seed: Option<u64>,
    resource_limits: BackendResourceLimits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendRunResult {
    run_id: BackendRunId,
    encoded_problem: EncodedBackendProblem,
    backend_kind: BackendKind,
    profile_id: BackendProfileId,
    command_fingerprint: Hash,
    metadata_config: BackendRunMetadataConfig,
    version_record: Option<BackendVersionRecord>,
    status: BackendRunStatus,
    observed_result: Option<BackendObservedResult>,
    candidate_evidence: Option<BackendCandidateEvidence>,
    counterexample: Option<BackendCounterexample>,
    stdout: BackendStreamCapture,
    stderr: BackendStreamCapture,
    exit_status: Option<BackendExitStatus>,
    termination: BackendTermination,
    elapsed: Duration,
    child_reaped: bool,
    diagnostics: Vec<BackendDiagnostic>,
}

impl BackendRunResult {
    pub const fn run_id(&self) -> &BackendRunId {
        &self.run_id
    }

    pub const fn encoded_problem(&self) -> &EncodedBackendProblem {
        &self.encoded_problem
    }

    pub const fn backend_kind(&self) -> &BackendKind {
        &self.backend_kind
    }

    pub const fn profile_id(&self) -> &BackendProfileId {
        &self.profile_id
    }

    pub const fn command_fingerprint(&self) -> Hash {
        self.command_fingerprint
    }

    pub const fn version_record(&self) -> Option<&BackendVersionRecord> {
        self.version_record.as_ref()
    }

    pub const fn status(&self) -> BackendRunStatus {
        self.status
    }

    pub const fn observed_result(&self) -> Option<BackendObservedResult> {
        self.observed_result
    }

    pub const fn candidate_evidence(&self) -> Option<&BackendCandidateEvidence> {
        self.candidate_evidence.as_ref()
    }

    pub const fn counterexample(&self) -> Option<&BackendCounterexample> {
        self.counterexample.as_ref()
    }

    pub const fn stdout(&self) -> &BackendStreamCapture {
        &self.stdout
    }

    pub const fn stderr(&self) -> &BackendStreamCapture {
        &self.stderr
    }

    pub const fn exit_status(&self) -> Option<BackendExitStatus> {
        self.exit_status
    }

    pub const fn termination(&self) -> BackendTermination {
        self.termination
    }

    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub const fn child_reaped(&self) -> bool {
        self.child_reaped
    }

    pub fn diagnostics(&self) -> &[BackendDiagnostic] {
        &self.diagnostics
    }

    pub fn metadata(&self) -> BackendRunMetadata {
        BackendRunMetadata {
            run_id: self.run_id.clone(),
            problem_id: self.encoded_problem.problem_id(),
            backend_kind: self.backend_kind.clone(),
            profile_id: self.profile_id.clone(),
            concrete_format: self.encoded_problem.concrete_format(),
            encoded_input_hash: self.encoded_problem.input_hash(),
            encoded_metadata_hash: self.encoded_problem.metadata_hash(),
            command_fingerprint: self.command_fingerprint,
            semantic_executable_id: self.metadata_config.semantic_executable_id.clone(),
            args: self.metadata_config.args.clone(),
            environment: self.metadata_config.environment.clone(),
            working_directory_policy_kind: self.metadata_config.working_directory_policy_kind,
            io_mode: self.metadata_config.io_mode,
            random_seed: self.metadata_config.random_seed,
            resource_limits: self.metadata_config.resource_limits.clone(),
            version_record: self.version_record.clone(),
            status: self.status,
            observed_result: self.observed_result,
            termination: self.termination,
            exit_status: self.exit_status,
            child_reaped: self.child_reaped,
            elapsed: self.elapsed,
            stdout: self.stdout.clone(),
            stderr: self.stderr.clone(),
            diagnostics: self.diagnostics.clone(),
        }
    }

    fn with_diagnostic(&mut self, key: &'static str, message: impl Into<String>) {
        self.diagnostics.push(BackendDiagnostic::new(key, message));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendRunMetadata {
    run_id: BackendRunId,
    problem_id: AtpProblemId,
    backend_kind: BackendKind,
    profile_id: BackendProfileId,
    concrete_format: ConcreteFormat,
    encoded_input_hash: Hash,
    encoded_metadata_hash: Hash,
    command_fingerprint: Hash,
    semantic_executable_id: String,
    args: Vec<String>,
    environment: Vec<(String, String)>,
    working_directory_policy_kind: &'static str,
    io_mode: BackendIoMode,
    random_seed: Option<u64>,
    resource_limits: BackendResourceLimits,
    version_record: Option<BackendVersionRecord>,
    status: BackendRunStatus,
    observed_result: Option<BackendObservedResult>,
    termination: BackendTermination,
    exit_status: Option<BackendExitStatus>,
    child_reaped: bool,
    elapsed: Duration,
    stdout: BackendStreamCapture,
    stderr: BackendStreamCapture,
    diagnostics: Vec<BackendDiagnostic>,
}

impl BackendRunMetadata {
    pub const fn run_id(&self) -> &BackendRunId {
        &self.run_id
    }

    pub const fn problem_id(&self) -> AtpProblemId {
        self.problem_id
    }

    pub const fn backend_kind(&self) -> &BackendKind {
        &self.backend_kind
    }

    pub const fn profile_id(&self) -> &BackendProfileId {
        &self.profile_id
    }

    pub const fn concrete_format(&self) -> ConcreteFormat {
        self.concrete_format
    }

    pub const fn encoded_input_hash(&self) -> Hash {
        self.encoded_input_hash
    }

    pub const fn encoded_metadata_hash(&self) -> Hash {
        self.encoded_metadata_hash
    }

    pub const fn command_fingerprint(&self) -> Hash {
        self.command_fingerprint
    }

    pub fn semantic_executable_id(&self) -> &str {
        &self.semantic_executable_id
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    pub fn environment(&self) -> &[(String, String)] {
        &self.environment
    }

    pub const fn working_directory_policy_kind(&self) -> &'static str {
        self.working_directory_policy_kind
    }

    pub const fn io_mode(&self) -> BackendIoMode {
        self.io_mode
    }

    pub const fn random_seed(&self) -> Option<u64> {
        self.random_seed
    }

    pub const fn resource_limits(&self) -> &BackendResourceLimits {
        &self.resource_limits
    }

    pub const fn version_record(&self) -> Option<&BackendVersionRecord> {
        self.version_record.as_ref()
    }

    pub const fn status(&self) -> BackendRunStatus {
        self.status
    }

    pub const fn observed_result(&self) -> Option<BackendObservedResult> {
        self.observed_result
    }

    pub const fn termination(&self) -> BackendTermination {
        self.termination
    }

    pub const fn exit_status(&self) -> Option<BackendExitStatus> {
        self.exit_status
    }

    pub const fn child_reaped(&self) -> bool {
        self.child_reaped
    }

    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub const fn stdout(&self) -> &BackendStreamCapture {
        &self.stdout
    }

    pub const fn stderr(&self) -> &BackendStreamCapture {
        &self.stderr
    }

    pub fn diagnostics(&self) -> &[BackendDiagnostic] {
        &self.diagnostics
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendRunStatus {
    Proved,
    Counterexample,
    Timeout,
    Unknown,
    Error,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendObservedResult {
    Unsat,
    Sat,
    CounterSatisfiable,
    Unknown,
    Malformed,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendTermination {
    NotStarted,
    Exited,
    Timeout,
    Cancelled,
    SpawnFailure,
    ProcessError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackendExitStatus {
    code: Option<i32>,
    success: bool,
}

impl BackendExitStatus {
    pub const fn code(self) -> Option<i32> {
        self.code
    }

    pub const fn success(self) -> bool {
        self.success
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendStreamCapture {
    retained: Vec<u8>,
    hash: Hash,
    total_bytes: u64,
    truncated: bool,
    incomplete: bool,
}

impl BackendStreamCapture {
    pub fn retained_bytes(&self) -> &[u8] {
        &self.retained
    }

    pub const fn hash(&self) -> Hash {
        self.hash
    }

    pub const fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub const fn truncated(&self) -> bool {
        self.truncated
    }

    pub const fn incomplete(&self) -> bool {
        self.incomplete
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendVersionRecord {
    success: bool,
    stdout: BackendStreamCapture,
    stderr: BackendStreamCapture,
    exit_status: Option<BackendExitStatus>,
    parsed_version: Option<String>,
    diagnostics: Vec<BackendDiagnostic>,
}

impl BackendVersionRecord {
    pub const fn success(&self) -> bool {
        self.success
    }

    pub const fn stdout(&self) -> &BackendStreamCapture {
        &self.stdout
    }

    pub const fn stderr(&self) -> &BackendStreamCapture {
        &self.stderr
    }

    pub const fn exit_status(&self) -> Option<BackendExitStatus> {
        self.exit_status
    }

    pub fn parsed_version(&self) -> Option<&str> {
        self.parsed_version.as_deref()
    }

    pub fn diagnostics(&self) -> &[BackendDiagnostic] {
        &self.diagnostics
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendCandidateEvidence {
    candidate_id: String,
    payload: BackendCandidatePayload,
    target_binding: AtpTargetBinding,
    encoded_problem_hash: Hash,
    provenance_hash: Hash,
    formula_label_refs: Vec<String>,
    symbol_binding_refs: Vec<String>,
}

impl BackendCandidateEvidence {
    pub fn new(
        candidate_id: impl Into<String>,
        payload: BackendCandidatePayload,
        target_binding: AtpTargetBinding,
        encoded_problem_hash: Hash,
        provenance_hash: Hash,
        formula_label_refs: Vec<String>,
        symbol_binding_refs: Vec<String>,
    ) -> Result<Self, BackendConfigError> {
        let candidate_id = candidate_id.into();
        reject_empty("candidate_id", &candidate_id)?;
        if payload.is_empty_formula_substitution_payload() {
            return Err(BackendConfigError::EmptyField {
                field: "candidate_payload",
            });
        }
        Ok(Self {
            candidate_id,
            payload,
            target_binding,
            encoded_problem_hash,
            provenance_hash,
            formula_label_refs: sorted_unique("candidate.formula_label_refs", formula_label_refs)?,
            symbol_binding_refs: sorted_unique(
                "candidate.symbol_binding_refs",
                symbol_binding_refs,
            )?,
        })
    }

    pub fn candidate_id(&self) -> &str {
        &self.candidate_id
    }

    pub const fn payload(&self) -> &BackendCandidatePayload {
        &self.payload
    }

    pub const fn target_binding(&self) -> &AtpTargetBinding {
        &self.target_binding
    }

    pub const fn encoded_problem_hash(&self) -> Hash {
        self.encoded_problem_hash
    }

    pub const fn provenance_hash(&self) -> Hash {
        self.provenance_hash
    }

    pub fn formula_label_refs(&self) -> &[String] {
        &self.formula_label_refs
    }

    pub fn symbol_binding_refs(&self) -> &[String] {
        &self.symbol_binding_refs
    }

    fn mismatch(&self, problem: &EncodedBackendProblem) -> Option<&'static str> {
        if !self.payload.is_formula_substitution_candidate() {
            return Some("unsupported_candidate_payload");
        }
        if self.target_binding != *problem.target_binding() {
            return Some("candidate_target_mismatch");
        }
        if self.encoded_problem_hash != problem.input_hash() {
            return Some("candidate_input_hash_mismatch");
        }
        if self.provenance_hash != problem.provenance_hash() {
            return Some("candidate_provenance_mismatch");
        }
        if self.formula_label_refs != problem.formula_labels() {
            return Some("candidate_label_mismatch");
        }
        if self.symbol_binding_refs != problem.symbol_bindings() {
            return Some("candidate_symbol_mismatch");
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendCandidatePayload {
    FormulaSubstitutionBytes(Vec<u8>),
    FormulaSubstitutionRef(String),
    BackendProofMethod(Vec<u8>),
    BackendLog(Vec<u8>),
    UnsatCore(Vec<u8>),
    SmtProofObject(Vec<u8>),
    TstpTrace(Vec<u8>),
    ResolutionTrace(Vec<u8>),
    UsedAxioms(Vec<u8>),
}

impl BackendCandidatePayload {
    pub fn is_formula_substitution_candidate(&self) -> bool {
        matches!(
            self,
            Self::FormulaSubstitutionBytes(bytes) if !bytes.is_empty()
        ) || matches!(self, Self::FormulaSubstitutionRef(reference) if !reference.trim().is_empty())
    }

    fn is_empty_formula_substitution_payload(&self) -> bool {
        matches!(self, Self::FormulaSubstitutionBytes(bytes) if bytes.is_empty())
            || matches!(self, Self::FormulaSubstitutionRef(reference) if reference.trim().is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendCounterexample {
    payload: Vec<u8>,
    provenance_mapped: bool,
}

impl BackendCounterexample {
    pub fn new(
        payload: impl Into<Vec<u8>>,
        provenance_mapped: bool,
    ) -> Result<Self, BackendConfigError> {
        let payload = payload.into();
        if payload.is_empty() {
            return Err(BackendConfigError::EmptyField {
                field: "counterexample.payload",
            });
        }
        Ok(Self {
            payload,
            provenance_mapped,
        })
    }

    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    pub const fn provenance_mapped(&self) -> bool {
        self.provenance_mapped
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendObservation {
    observed_result: BackendObservedResult,
    candidate_evidence: Option<BackendCandidateEvidence>,
    counterexample: Option<BackendCounterexample>,
    requires_complete_output: bool,
}

impl BackendObservation {
    pub const fn new(observed_result: BackendObservedResult) -> Self {
        Self {
            observed_result,
            candidate_evidence: None,
            counterexample: None,
            requires_complete_output: true,
        }
    }

    pub fn with_candidate_evidence(mut self, candidate_evidence: BackendCandidateEvidence) -> Self {
        self.candidate_evidence = Some(candidate_evidence);
        self
    }

    pub fn with_counterexample(mut self, counterexample: BackendCounterexample) -> Self {
        self.counterexample = Some(counterexample);
        self
    }

    pub const fn without_complete_output_requirement(mut self) -> Self {
        self.requires_complete_output = false;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendDiagnostic {
    key: String,
    message: String,
}

impl BackendDiagnostic {
    pub fn new(key: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            message: message.into(),
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackendConfigError {
    EmptyField { field: &'static str },
    DuplicateField { field: &'static str, value: String },
    DuplicateEnvironmentKey { key: String },
}

impl fmt::Display for BackendConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField { field } => write!(formatter, "empty backend field `{field}`"),
            Self::DuplicateField { field, value } => {
                write!(
                    formatter,
                    "duplicate backend field `{field}` value `{value}`"
                )
            }
            Self::DuplicateEnvironmentKey { key } => {
                write!(formatter, "duplicate backend environment key `{key}`")
            }
        }
    }
}

impl Error for BackendConfigError {}

const VAMPIRE_ARGS: [&str; 8] = [
    "--mode",
    "vampire",
    "--input_syntax",
    "tptp",
    "--proof",
    "tptp",
    "--output_axiom_names",
    "on",
];

/// Run a guarded search on the replayed, closed source sequent. The candidate
/// names substitutions only. It has no authority to add formulas or grant status.
pub fn run_source_sequent_vampire(
    check: &mizar_core::source_sequent::SourceSequentCheck<'_>,
    core: &mizar_core::core_ir::CoreIr,
    vcs: &mizar_vc::vc_ir::VcSet,
    limits: Option<[u64; 4]>,
) -> Result<BackendRunResult, String> {
    use mizar_core::core_ir::{CoreFormulaId, CoreFormulaKind as F, CoreTermKind};
    let invalid = || "source-sequent.atp.invalid_candidate".to_owned();
    let profile = crate::problem::LogicProfile::source_sequent().map_err(|e| e.to_string())?;
    let problem = crate::translator::translate_source_sequent(check, core, vcs, profile, None)?;
    let (definition, goal) = check.roots();
    let kind = |i| {
        core.formulas()
            .get(CoreFormulaId::new(i))
            .map(|f| &f.kind)
            .ok_or_else(invalid)
    };
    let F::Forall { binders, .. } = kind(goal)? else {
        return Err(invalid());
    };
    let F::Forall { binders: inner, .. } = kind(check.definiens())? else {
        return Err(invalid());
    };
    let occurrences = core
        .formulas()
        .iter()
        .filter_map(|(id, f)| match &f.kind {
            F::Atom { args, .. } if id.index() > definition => Some((id.index(), args)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let Some([terms, instances, _, queries]) = limits else {
        return Err(invalid());
    };
    if !check.cited()
        || terms < (binders.len() + inner.len()) as u64
        || instances < occurrences.len() as u64
        || queries == 0
    {
        return Err(invalid());
    }
    let executable =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tools/provers/vampire-4.9/vampire");
    let timeout = Duration::from_secs(10);
    let config = |e: BackendConfigError| e.to_string();
    let profile = BackendProfile::new(
        BackendProfileId::new("source-sequent").map_err(config)?,
        BackendKind::new("vampire").map_err(config)?,
        ConcreteFormat::Tptp,
    )
    .with_version_probe(
        BackendVersionProbe::new(&executable, vec!["--version".into()], timeout).map_err(config)?,
    );
    let input = BackendRunInput::new(
        BackendRunId::new("source-sequent").map_err(config)?,
        EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp)?,
        profile,
        BackendCommand::new(executable, VAMPIRE_ARGS.map(str::to_owned).into()).map_err(config)?,
        // Source-qualified FOF names recur throughout the proof report.
        BackendResourceLimits::new()
            .with_wall_timeout(timeout)
            .with_stdout_limit(1024 * 1024),
        BackendIoMode::PrivateProblemFile,
        Default::default(),
    );
    let result = run_guarded_vampire(input, &problem);
    Ok(extract_vampire_candidate(result, &problem, |encoded, _| {
        let digest = hex(encoded.target_binding().fingerprint().digest());
        let mut wire = format!("refute-v1 {digest} {definition} {goal}\n");
        let first = check.bindings().count();
        for (i, binder) in binders.iter().chain(inner).enumerate() {
            writeln!(wire, "fresh {} {}", binder.var.index(), first + i).unwrap();
        }
        let actual = |id| {
            let CoreTermKind::Var(var) = core.terms().get(id).ok_or_else(invalid)?.kind else {
                return Err(invalid());
            };
            binders
                .iter()
                .position(|b| b.var == var)
                .map(|i| first + i)
                .ok_or_else(invalid)
        };
        // Core emits the condition's occurrences before the single conclusion.
        let witness = first + binders.len();
        for (i, (id, args)) in occurrences.iter().enumerate() {
            let [x, y] = args.as_slice() else {
                return Err(invalid());
            };
            let sign = if i + 1 == occurrences.len() { '-' } else { '+' };
            writeln!(
                wire,
                "{sign} {id} {} {} {witness}",
                actual(*x)?,
                actual(*y)?
            )
            .unwrap();
        }
        let hash = mizar_session::bridge_fingerprint_hash(
            "mizar-atp/source-sequent-candidate/v1",
            wire.as_bytes(),
        );
        BackendCandidateEvidence::new(
            format!("source-sequent-v1:{}", hash.to_lower_hex()),
            BackendCandidatePayload::FormulaSubstitutionBytes(wire.into_bytes()),
            encoded.target_binding().clone(),
            encoded.input_hash(),
            encoded.provenance_hash(),
            encoded.formula_labels().to_vec(),
            encoded.symbol_bindings().to_vec(),
        )
        .map(Some)
        .map_err(config)
    }))
}

/// Runs only the provisioned Vampire 4.9 with genuine deterministic FOF input.
///
/// The command must use `--mode vampire --input_syntax tptp --proof tptp
/// --output_axiom_names on`, an empty environment allowlist, and a same-binary
/// `--version` probe. Limits and the original kernel handoff pass unchanged to
/// the instance finder. A returned `Proved` remains a candidate classification.
pub fn run_vampire_backend(
    input: BackendRunInput,
    problem: &crate::problem::AtpProblem,
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    limits: Option<[u64; 4]>,
) -> BackendRunResult {
    extract_vampire_evidence(
        run_guarded_vampire(input, problem),
        problem,
        handoff,
        limits,
    )
}

fn run_guarded_vampire(
    input: BackendRunInput,
    problem: &crate::problem::AtpProblem,
) -> BackendRunResult {
    let pinned = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.tools/provers/vampire-4.9/vampire")
        .canonicalize();
    let configured = input.command.executable.canonicalize();
    let valid_command = pinned.is_ok()
        && pinned.as_ref().ok() == configured.as_ref().ok()
        && input.command.args == VAMPIRE_ARGS
        && input.command.environment.vars.is_empty()
        && input.command.executable.is_absolute()
        && input.profile.backend_kind.as_str() == "vampire"
        && input.profile.concrete_format == ConcreteFormat::Tptp
        && input.profile.version_probe.as_ref().is_some_and(|probe| {
            probe.executable.canonicalize().as_ref().ok() == pinned.as_ref().ok()
                && probe.args == ["--version"]
                && probe.executable.is_absolute()
        });
    if !valid_command
        || problem.logic_profile().fragment() != crate::problem::LogicFragment::Fof
        || input.encoded_problem.concrete_format() != ConcreteFormat::Tptp
        || !EncodedBackendProblem::encode(problem, ConcreteFormat::Tptp)
            .is_ok_and(|encoded| encoded == input.encoded_problem)
    {
        return base_result(
            &input,
            BaseResultParts {
                command_fingerprint: command_fingerprint(&input),
                version_record: None,
                status: BackendRunStatus::Error,
                termination: BackendTermination::NotStarted,
                exit_status: None,
                stdout: empty_capture("stdout"),
                stderr: empty_capture("stderr"),
                elapsed: Duration::ZERO,
                child_reaped: false,
                diagnostics: vec![BackendDiagnostic::new(
                    "vampire_guarded_input_rejected",
                    "guarded extraction requires the pinned executable, command, probe and genuine FOF encoding",
                )],
            },
        );
    }
    run_backend_inner(input, true)
}

fn pinned_vampire_version(record: &BackendVersionRecord) -> bool {
    record.success
        && !record.stdout.truncated()
        && !record.stderr.truncated()
        && !record.stdout.incomplete()
        && !record.stderr.incomplete()
        && std::str::from_utf8(record.stdout.retained_bytes())
            .ok()
            .and_then(|text| text.lines().next())
            .and_then(|line| line.strip_prefix("Vampire 4.9"))
            .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with(' '))
}

fn extract_vampire_evidence(
    result: BackendRunResult,
    problem: &crate::problem::AtpProblem,
    handoff: &mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff,
    limits: Option<[u64; 4]>,
) -> BackendRunResult {
    extract_vampire_candidate(result, problem, |encoded, report| {
        crate::instance_finder::find_instance_evidence(problem, encoded, handoff, limits, report)
    })
}

fn extract_vampire_candidate(
    mut result: BackendRunResult,
    problem: &crate::problem::AtpProblem,
    find: impl FnOnce(
        &EncodedBackendProblem,
        Option<&[String]>,
    ) -> Result<Option<BackendCandidateEvidence>, String>,
) -> BackendRunResult {
    // A failed run is never handed to the finder, even if a retained prefix
    // looks successful. Stderr is never an extraction input.
    if result.status != BackendRunStatus::Unknown {
        return result;
    }
    if result.termination != BackendTermination::Exited
        || !result.child_reaped
        || !result.exit_status.is_some_and(BackendExitStatus::success)
        || result.stdout.truncated()
        || result.stderr.truncated()
        || result.stdout.incomplete()
        || result.stderr.incomplete()
    {
        result.status = BackendRunStatus::Error;
        result.with_diagnostic(
            "vampire_extraction_rejected",
            "backend process or output-capture checks failed",
        );
        return result;
    }
    let parsed = std::str::from_utf8(result.stdout.retained_bytes())
        .map_err(|_| "stdout is not UTF-8")
        .and_then(parse_vampire_stdout);
    let (observed, mut report) = match parsed {
        Ok(parsed) => parsed,
        Err(message) => {
            result.with_diagnostic("vampire_output_malformed", message);
            return classify_backend_observation(
                result,
                BackendObservation::new(BackendObservedResult::Malformed),
            );
        }
    };
    let mut observation = BackendObservation::new(observed);
    if observed == BackendObservedResult::Unsat
        && result.encoded_problem.expected_result() == ExpectedBackendResult::Unsat
    {
        // Only actual premise labels may restrict the finder. An unmappable
        // report is discarded whole, preserving the all-premise fallback.
        let labels =
            crate::tptp_encoder::encode_tptp(problem, crate::tptp_encoder::TptpDialect::Fof)
                .expect("guarded caller checked the genuine encoding");
        if report.as_ref().is_some_and(|names| {
            names.iter().any(|name| {
                !labels.formula_labels().iter().any(|row| {
                    row.label() == name
                        && matches!(row.item(), crate::tptp_encoder::TptpFormulaItem::Axiom(_))
                })
            })
        }) {
            report = None;
            result.with_diagnostic("vampire_advisory_discarded", "used-input report contains an unknown or non-premise label; searching all encoded premises");
        }
        match find(&result.encoded_problem, report.as_deref()) {
            Ok(Some(candidate)) => observation = observation.with_candidate_evidence(candidate),
            Ok(None) => {}
            Err(message) => {
                result.status = BackendRunStatus::Error;
                result.with_diagnostic("vampire_finder_rejected", message);
            }
        }
    }
    classify_backend_observation(result, observation)
}

// Read only SZS status and names in input-source annotations. Formula bodies,
// inference steps and substitutions are opaque and cannot become evidence.
pub(crate) fn parse_vampire_stdout(
    text: &str,
) -> Result<(BackendObservedResult, Option<Vec<String>>), &'static str> {
    let mut status = None;
    let mut proof = false;
    let mut seen_proof = false;
    let mut record = String::new();
    let mut names = std::collections::BTreeSet::new();
    let mut reported = false;
    for line in text.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("% SZS status") {
            let mut tokens = value.split_whitespace();
            let token = tokens.next().ok_or("missing SZS status")?;
            if status.is_some()
                || !value.starts_with(' ')
                || !token.bytes().all(|byte| byte.is_ascii_alphabetic())
                || tokens.next().is_some_and(|token| token != "for")
            {
                return Err("malformed or duplicate SZS status");
            }
            status = Some(match token {
                "Theorem" | "Unsatisfiable" | "ContradictoryAxioms" => BackendObservedResult::Unsat,
                "Satisfiable" => BackendObservedResult::Sat,
                "CounterSatisfiable" => BackendObservedResult::CounterSatisfiable,
                "Unknown" | "GaveUp" | "Timeout" | "ResourceOut" => BackendObservedResult::Unknown,
                _ => BackendObservedResult::Unsupported,
            });
        } else if let Some(suffix) = line.strip_prefix("% SZS output start Proof") {
            if (!suffix.is_empty() && suffix != " for" && !suffix.starts_with(" for "))
                || proof
                || seen_proof
            {
                return Err("duplicate proof report");
            }
            proof = true;
            seen_proof = true;
        } else if let Some(suffix) = line.strip_prefix("% SZS output end Proof") {
            if (!suffix.is_empty() && suffix != " for" && !suffix.starts_with(" for "))
                || !proof
                || !record.is_empty()
            {
                return Err("incomplete proof report");
            }
            proof = false;
        } else if proof && !line.is_empty() && !line.starts_with('%') {
            record.push_str(line);
            record.push('\n');
            if line.ends_with(".") {
                let open = record.find('(').ok_or("malformed input report")?;
                if !matches!(record[..open].trim(), "fof" | "cnf") {
                    return Err("unsupported input report record");
                }
                let body = record[open + 1..]
                    .trim()
                    .strip_suffix('.')
                    .and_then(|body| body.trim().strip_suffix(')'))
                    .ok_or("malformed input report")?;
                let fields = vampire_record_fields(body)?;
                if fields.len() < 3 {
                    return Err("malformed input report");
                }
                if fields[1].trim() == "axiom"
                    && let Some(source) = fields.get(3)
                    && source.trim().starts_with("file")
                {
                    let args = source
                        .trim()
                        .strip_prefix("file(")
                        .ok_or("malformed input-name annotation")?;
                    let args = args
                        .strip_suffix(')')
                        .ok_or("malformed input-name annotation")?;
                    let args = vampire_record_fields(args)?;
                    if args.len() != 2 {
                        return Err("malformed input-name annotation");
                    }
                    let file = args[0].trim();
                    let quoted_file = file
                        .strip_prefix('\'')
                        .and_then(|file| file.strip_suffix('\''))
                        .is_some_and(|body| {
                            let mut escaped = false;
                            for c in body.chars() {
                                if escaped {
                                    if !matches!(c, '\'' | '\\') {
                                        return false;
                                    }
                                    escaped = false;
                                } else if c == '\\' {
                                    escaped = true;
                                } else if c == '\'' || c.is_control() {
                                    return false;
                                }
                            }
                            !escaped
                        });
                    let plain_file = file.starts_with(|c: char| c.is_ascii_lowercase())
                        && file.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
                    if !quoted_file && !plain_file {
                        return Err("malformed input-file annotation");
                    }
                    let name = args[1].trim();
                    if name.is_empty()
                        || !name
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                    {
                        return Err("malformed input name");
                    }
                    names.insert(name.to_owned());
                    reported = true;
                }
                record.clear();
            }
        }
    }
    if proof || !record.is_empty() {
        return Err("incomplete proof report");
    }
    Ok((
        status.ok_or("missing SZS status")?,
        reported.then(|| names.into_iter().collect()),
    ))
}

// Structural splitting is needed only to locate input-source fields. It does
// not interpret a formula or any backend proof inference.
pub(crate) fn vampire_record_fields(text: &str) -> Result<Vec<&str>, &'static str> {
    let mut fields = Vec::new();
    let mut stack = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    let mut start = 0;
    for (offset, character) in text.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && character == '\\' {
            escaped = true;
            continue;
        }
        if character == '\'' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        match character {
            '(' | '[' => stack.push(character),
            ')' | ']' => {
                if stack.pop() != Some(if character == ')' { '(' } else { '[' }) {
                    return Err("unbalanced input report");
                }
            }
            ',' if stack.is_empty() => {
                fields.push(&text[start..offset]);
                start = offset + 1;
            }
            _ => {}
        }
    }
    if quoted || escaped || !stack.is_empty() {
        return Err("incomplete input report");
    }
    fields.push(&text[start..]);
    Ok(fields)
}

pub fn run_backend(input: BackendRunInput) -> BackendRunResult {
    run_backend_inner(input, false)
}

fn run_backend_inner(input: BackendRunInput, require_vampire_version: bool) -> BackendRunResult {
    let command_fingerprint = command_fingerprint(&input);
    let mut diagnostics = input.resource_limits.unsupported_limit_diagnostics();
    if input.resource_limits.has_required_unsupported_limits() {
        diagnostics.push(BackendDiagnostic::new(
            "required_resource_limit_unsupported",
            "one or more required platform resource limits are unsupported",
        ));
        return base_result(
            &input,
            BaseResultParts {
                command_fingerprint,
                version_record: None,
                status: BackendRunStatus::Error,
                termination: BackendTermination::NotStarted,
                exit_status: None,
                stdout: empty_capture("stdout"),
                stderr: empty_capture("stderr"),
                elapsed: Duration::ZERO,
                child_reaped: false,
                diagnostics,
            },
        );
    }

    if input.cancellation.is_cancelled() {
        diagnostics.push(BackendDiagnostic::new(
            "cancelled_before_spawn",
            "backend run was cancelled before process spawn",
        ));
        return base_result(
            &input,
            BaseResultParts {
                command_fingerprint,
                version_record: None,
                status: BackendRunStatus::Cancelled,
                termination: BackendTermination::Cancelled,
                exit_status: None,
                stdout: empty_capture("stdout"),
                stderr: empty_capture("stderr"),
                elapsed: Duration::ZERO,
                child_reaped: false,
                diagnostics,
            },
        );
    }

    let version_record = match input.profile.version_probe() {
        Some(probe) => {
            let record = run_version_probe(probe, &input);
            if !record.success() {
                diagnostics.extend(record.diagnostics().iter().cloned());
                diagnostics.push(BackendDiagnostic::new(
                    "version_probe_failed",
                    "backend version probe did not complete successfully",
                ));
                let (status, termination) = if input.cancellation.is_cancelled() {
                    diagnostics.push(BackendDiagnostic::new(
                        "version_probe_cancelled",
                        "backend version probe was cancelled before the main run",
                    ));
                    (BackendRunStatus::Cancelled, BackendTermination::Cancelled)
                } else {
                    (BackendRunStatus::Error, BackendTermination::NotStarted)
                };
                return base_result(
                    &input,
                    BaseResultParts {
                        command_fingerprint,
                        version_record: Some(record),
                        status,
                        termination,
                        exit_status: None,
                        stdout: empty_capture("stdout"),
                        stderr: empty_capture("stderr"),
                        elapsed: Duration::ZERO,
                        child_reaped: false,
                        diagnostics,
                    },
                );
            }
            Some(record)
        }
        None => None,
    };

    if require_vampire_version && !version_record.as_ref().is_some_and(pinned_vampire_version) {
        diagnostics.push(BackendDiagnostic::new(
            "vampire_version_mismatch",
            "guarded extraction requires a complete Vampire 4.9 version probe before solving",
        ));
        return base_result(
            &input,
            BaseResultParts {
                command_fingerprint,
                version_record,
                status: BackendRunStatus::Error,
                termination: BackendTermination::NotStarted,
                exit_status: None,
                stdout: empty_capture("stdout"),
                stderr: empty_capture("stderr"),
                elapsed: Duration::ZERO,
                child_reaped: false,
                diagnostics,
            },
        );
    }

    let temp_problem = if input.io_mode == BackendIoMode::PrivateProblemFile {
        match PrivateProblemFile::create(input.encoded_problem.input_text()) {
            Ok(file) => Some(file),
            Err(error) => {
                diagnostics.push(BackendDiagnostic::new(
                    "private_problem_file_failed",
                    format!("private problem-file creation failed: {error}"),
                ));
                return base_result(
                    &input,
                    BaseResultParts {
                        command_fingerprint,
                        version_record,
                        status: BackendRunStatus::Error,
                        termination: BackendTermination::NotStarted,
                        exit_status: None,
                        stdout: empty_capture("stdout"),
                        stderr: empty_capture("stderr"),
                        elapsed: Duration::ZERO,
                        child_reaped: false,
                        diagnostics,
                    },
                );
            }
        }
    } else {
        None
    };

    let mut args = input.command.args.clone();
    if let Some(problem_file) = &temp_problem {
        args.push(problem_file.path().display().to_string());
    }
    #[cfg(all(test, unix))]
    tests::record_pipe_stage("prepare");
    let stdin_file = if input.io_mode == BackendIoMode::Stdin {
        match PrivateProblemFile::create(input.encoded_problem.input_text()) {
            Ok(file) => Some(file),
            Err(error) => {
                diagnostics.push(BackendDiagnostic::new(
                    "stdin_spool_file_failed",
                    format!("private stdin spool creation failed: {error}"),
                ));
                return base_result(
                    &input,
                    BaseResultParts {
                        command_fingerprint,
                        version_record,
                        status: BackendRunStatus::Error,
                        termination: BackendTermination::NotStarted,
                        exit_status: None,
                        stdout: empty_capture("stdout"),
                        stderr: empty_capture("stderr"),
                        elapsed: Duration::ZERO,
                        child_reaped: false,
                        diagnostics,
                    },
                );
            }
        }
    } else {
        None
    };

    let stdin_source = match stdin_file.as_ref().map(PrivateProblemFile::open_read) {
        Some(Ok(file)) => Some(file),
        Some(Err(error)) => {
            diagnostics.push(BackendDiagnostic::new(
                "stdin_spool_file_failed",
                format!("private stdin spool could not be opened for reading: {error}"),
            ));
            if let Some(file) = stdin_file {
                diagnostics.extend(file.cleanup_diagnostics());
            }
            return base_result(
                &input,
                BaseResultParts {
                    command_fingerprint,
                    version_record,
                    status: BackendRunStatus::Error,
                    termination: BackendTermination::NotStarted,
                    exit_status: None,
                    stdout: empty_capture("stdout"),
                    stderr: empty_capture("stderr"),
                    elapsed: Duration::ZERO,
                    child_reaped: false,
                    diagnostics,
                },
            );
        }
        None => None,
    };

    #[cfg(all(test, unix))]
    tests::record_pipe_stage("stdin_staging");
    let execution = execute_process(ProcessRequest {
        executable: input.command.executable.clone(),
        args,
        environment: input.command.environment.clone(),
        working_directory: input.command.working_directory.clone(),
        stdin_source,
        timeout: input.resource_limits.wall_timeout,
        kill_grace: input.resource_limits.kill_grace,
        stdout_limit: input.resource_limits.stdout_bytes,
        stderr_limit: input.resource_limits.stderr_bytes,
        cancellation: input.cancellation.clone(),
    });

    if let Some(problem_file) = temp_problem {
        diagnostics.extend(problem_file.cleanup_diagnostics());
    }
    if let Some(file) = stdin_file {
        diagnostics.extend(file.cleanup_diagnostics());
    }

    let status = process_status(&execution);
    diagnostics.extend(execution.diagnostics);
    base_result(
        &input,
        BaseResultParts {
            command_fingerprint,
            version_record,
            status,
            termination: execution.termination,
            exit_status: execution.exit_status,
            stdout: execution.stdout,
            stderr: execution.stderr,
            elapsed: execution.elapsed,
            child_reaped: execution.child_reaped,
            diagnostics,
        },
    )
}

pub fn classify_backend_observation(
    mut result: BackendRunResult,
    observation: BackendObservation,
) -> BackendRunResult {
    result.observed_result = Some(observation.observed_result);
    result.candidate_evidence = observation.candidate_evidence;
    result.counterexample = observation.counterexample;

    if result.status != BackendRunStatus::Unknown {
        result.with_diagnostic(
            "proved_rejected_process_status",
            "process status prevents backend candidate proof classification",
        );
        return result;
    }

    if result.stdout.incomplete() || result.stderr.incomplete() {
        result.status = BackendRunStatus::Error;
        result.with_diagnostic(
            "proved_rejected_incomplete_output",
            "incomplete backend output cannot be used for proof classification",
        );
        return result;
    }

    if observation.requires_complete_output
        && (result.stdout.truncated() || result.stderr.truncated())
    {
        result.status = BackendRunStatus::Error;
        result.with_diagnostic(
            "proved_rejected_incomplete_output",
            "complete retained backend output is required for mock classification",
        );
        return result;
    }

    match observation.observed_result {
        BackendObservedResult::Unsat => {
            if result.encoded_problem.expected_result() != ExpectedBackendResult::Unsat {
                result.with_diagnostic(
                    "proved_rejected_expected_result",
                    "observed result does not match expected backend polarity",
                );
                return result;
            }
            let Some(candidate) = result.candidate_evidence.as_ref() else {
                result.with_diagnostic(
                    "proved_rejected_missing_candidate",
                    "formula/substitution candidate evidence is required",
                );
                return result;
            };
            if let Some(key) = candidate.mismatch(&result.encoded_problem) {
                result.with_diagnostic(
                    key,
                    "candidate evidence metadata or payload does not match encoded problem",
                );
                return result;
            }
            result.status = BackendRunStatus::Proved;
        }
        BackendObservedResult::Sat | BackendObservedResult::CounterSatisfiable => {
            if result
                .counterexample
                .as_ref()
                .is_some_and(BackendCounterexample::provenance_mapped)
            {
                result.status = BackendRunStatus::Counterexample;
            } else {
                result.with_diagnostic(
                    "counterexample_unmapped",
                    "counterexample status is diagnostic-only and requires provenance mapping",
                );
            }
        }
        BackendObservedResult::Unknown | BackendObservedResult::Unsupported => {
            result.with_diagnostic(
                "backend_result_unknown",
                "backend output did not produce a supported proof candidate",
            );
        }
        BackendObservedResult::Malformed => {
            result.status = BackendRunStatus::Error;
            result.with_diagnostic(
                "backend_result_malformed",
                "backend output was malformed for mock classification",
            );
        }
    }

    result
}

struct BaseResultParts {
    command_fingerprint: Hash,
    version_record: Option<BackendVersionRecord>,
    status: BackendRunStatus,
    termination: BackendTermination,
    exit_status: Option<BackendExitStatus>,
    stdout: BackendStreamCapture,
    stderr: BackendStreamCapture,
    elapsed: Duration,
    child_reaped: bool,
    diagnostics: Vec<BackendDiagnostic>,
}

fn base_result(input: &BackendRunInput, parts: BaseResultParts) -> BackendRunResult {
    BackendRunResult {
        run_id: input.run_id.clone(),
        encoded_problem: input.encoded_problem.clone(),
        backend_kind: input.profile.backend_kind.clone(),
        profile_id: input.profile.profile_id.clone(),
        command_fingerprint: parts.command_fingerprint,
        metadata_config: metadata_config(input),
        version_record: parts.version_record,
        status: parts.status,
        observed_result: None,
        candidate_evidence: None,
        counterexample: None,
        stdout: parts.stdout,
        stderr: parts.stderr,
        exit_status: parts.exit_status,
        termination: parts.termination,
        elapsed: parts.elapsed,
        child_reaped: parts.child_reaped,
        diagnostics: parts.diagnostics,
    }
}

fn metadata_config(input: &BackendRunInput) -> BackendRunMetadataConfig {
    BackendRunMetadataConfig {
        semantic_executable_id: input.command.semantic_executable_id(),
        args: input.command.args.clone(),
        environment: input.command.environment.vars.clone(),
        working_directory_policy_kind: input.command.working_directory.hash_kind(),
        io_mode: input.io_mode,
        random_seed: input.random_seed,
        resource_limits: input.resource_limits.clone(),
    }
}

pub(crate) fn backend_run_command_fingerprint(input: &BackendRunInput) -> Hash {
    command_fingerprint(input)
}

#[cfg(test)]
pub(crate) fn synthetic_backend_result(
    input: &BackendRunInput,
    status: BackendRunStatus,
) -> BackendRunResult {
    synthetic_backend_result_with_diagnostics(input, status, Vec::new())
}

#[cfg(test)]
pub(crate) fn synthetic_backend_result_with_diagnostics(
    input: &BackendRunInput,
    status: BackendRunStatus,
    diagnostics: Vec<BackendDiagnostic>,
) -> BackendRunResult {
    let (termination, exit_status, child_reaped) = match status {
        BackendRunStatus::Proved | BackendRunStatus::Counterexample | BackendRunStatus::Unknown => {
            (
                BackendTermination::Exited,
                Some(BackendExitStatus {
                    code: Some(0),
                    success: true,
                }),
                true,
            )
        }
        BackendRunStatus::Timeout => (BackendTermination::Timeout, None, true),
        BackendRunStatus::Error => (BackendTermination::ProcessError, None, true),
        BackendRunStatus::Cancelled => (BackendTermination::Cancelled, None, true),
    };

    base_result(
        input,
        BaseResultParts {
            command_fingerprint: command_fingerprint(input),
            version_record: None,
            status,
            termination,
            exit_status,
            stdout: empty_capture("stdout"),
            stderr: empty_capture("stderr"),
            elapsed: Duration::ZERO,
            child_reaped,
            diagnostics,
        },
    )
}

fn process_status(execution: &ProcessExecution) -> BackendRunStatus {
    match execution.termination {
        BackendTermination::Timeout => BackendRunStatus::Timeout,
        BackendTermination::Cancelled => BackendRunStatus::Cancelled,
        BackendTermination::SpawnFailure | BackendTermination::ProcessError => {
            BackendRunStatus::Error
        }
        BackendTermination::NotStarted => BackendRunStatus::Error,
        BackendTermination::Exited => {
            if execution
                .exit_status
                .is_some_and(BackendExitStatus::success)
            {
                BackendRunStatus::Unknown
            } else {
                BackendRunStatus::Error
            }
        }
    }
}

fn run_version_probe(probe: &BackendVersionProbe, input: &BackendRunInput) -> BackendVersionRecord {
    let execution = execute_process(ProcessRequest {
        executable: probe.executable.clone(),
        args: probe.args.clone(),
        environment: input.command.environment.clone(),
        working_directory: input.command.working_directory.clone(),
        stdin_source: None,
        timeout: probe.timeout,
        kill_grace: input.resource_limits.kill_grace,
        stdout_limit: input
            .resource_limits
            .stdout_bytes
            .min(DEFAULT_CAPTURE_LIMIT),
        stderr_limit: input
            .resource_limits
            .stderr_bytes
            .min(DEFAULT_CAPTURE_LIMIT),
        cancellation: input.cancellation.clone(),
    });
    let success = execution.termination == BackendTermination::Exited
        && execution
            .exit_status
            .is_some_and(BackendExitStatus::success)
        && !execution.stdout.incomplete()
        && !execution.stderr.incomplete();
    let parsed_version = success
        .then(|| {
            String::from_utf8_lossy(execution.stdout.retained_bytes())
                .trim()
                .to_owned()
        })
        .filter(|version| !version.is_empty());

    BackendVersionRecord {
        success,
        stdout: execution.stdout,
        stderr: execution.stderr,
        exit_status: execution.exit_status,
        parsed_version,
        diagnostics: execution.diagnostics,
    }
}

struct ProcessRequest {
    executable: PathBuf,
    args: Vec<String>,
    environment: BackendEnvironmentPolicy,
    working_directory: BackendWorkingDirectoryPolicy,
    stdin_source: Option<File>,
    timeout: Duration,
    kill_grace: Duration,
    stdout_limit: usize,
    stderr_limit: usize,
    cancellation: BackendCancellationToken,
}

struct ProcessExecution {
    stdout: BackendStreamCapture,
    stderr: BackendStreamCapture,
    exit_status: Option<BackendExitStatus>,
    termination: BackendTermination,
    elapsed: Duration,
    child_reaped: bool,
    diagnostics: Vec<BackendDiagnostic>,
}

fn execute_process(request: ProcessRequest) -> ProcessExecution {
    let start = Instant::now();
    let mut command = Command::new(&request.executable);
    command.args(&request.args);
    command.env_clear();
    for (key, value) in request.environment.vars() {
        command.env(key, value);
    }
    if let BackendWorkingDirectoryPolicy::Directory(directory) = &request.working_directory {
        command.current_dir(directory);
    }
    if let Some(stdin_source) = request.stdin_source {
        command.stdin(Stdio::from(stdin_source));
    } else {
        command.stdin(Stdio::null());
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut diagnostics = Vec::new();
    #[cfg(all(test, unix))]
    tests::record_pipe_stage("command_setup");
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            diagnostics.push(BackendDiagnostic::new(
                "spawn_failed",
                format!(
                    "failed to spawn backend executable `{}`: {error}",
                    request.executable.display()
                ),
            ));
            return ProcessExecution {
                stdout: empty_capture("stdout"),
                stderr: empty_capture("stderr"),
                exit_status: None,
                termination: BackendTermination::SpawnFailure,
                elapsed: start.elapsed(),
                child_reaped: false,
                diagnostics,
            };
        }
    };

    #[cfg(all(test, unix))]
    tests::record_pipe_stage("spawn");
    let stdout_handle = child
        .stdout
        .take()
        .map(|stdout| spawn_capture_reader("stdout", stdout, request.stdout_limit));
    let stderr_handle = child
        .stderr
        .take()
        .map(|stderr| spawn_capture_reader("stderr", stderr, request.stderr_limit));

    let mut termination = BackendTermination::ProcessError;
    let mut exit_status = None;
    let mut child_reaped = false;

    loop {
        if request.cancellation.is_cancelled() {
            let _ = child.kill();
            termination = BackendTermination::Cancelled;
            match child.wait() {
                Ok(status) => {
                    exit_status = Some(exit_status_from(status));
                    child_reaped = true;
                }
                Err(error) => diagnostics.push(BackendDiagnostic::new(
                    "wait_failed",
                    format!("failed to wait for cancelled backend: {error}"),
                )),
            }
            break;
        }

        match child.try_wait() {
            Ok(Some(status)) => {
                exit_status = Some(exit_status_from(status));
                termination = BackendTermination::Exited;
                child_reaped = true;
                break;
            }
            Ok(None) => {}
            Err(error) => {
                diagnostics.push(BackendDiagnostic::new(
                    "wait_failed",
                    format!("failed to poll backend process: {error}"),
                ));
                let _ = child.kill();
                let _ = child.wait();
                child_reaped = true;
                break;
            }
        }

        if start.elapsed() >= request.timeout {
            let _ = child.kill();
            termination = BackendTermination::Timeout;
            match wait_after_kill(&mut child, request.kill_grace) {
                Ok(reaped) => {
                    child_reaped = reaped;
                }
                Err(error) => diagnostics.push(BackendDiagnostic::new(
                    "wait_failed",
                    format!("failed to wait for timed out backend: {error}"),
                )),
            }
            break;
        }

        thread::sleep(poll_sleep_duration(start, request.timeout));
    }

    #[cfg(all(test, unix))]
    tests::record_pipe_stage("child_exit_observed");
    let stdout = join_capture_reader(
        stdout_handle,
        "stdout",
        request.kill_grace,
        &mut diagnostics,
    );
    #[cfg(all(test, unix))]
    tests::record_pipe_stage("stdout_join");
    let stderr = join_capture_reader(
        stderr_handle,
        "stderr",
        request.kill_grace,
        &mut diagnostics,
    );
    #[cfg(all(test, unix))]
    tests::record_pipe_stage("stderr_join");
    if stdout.incomplete() {
        diagnostics.push(BackendDiagnostic::new(
            "stdout_incomplete",
            "stdout stream was not completely drained",
        ));
    }
    if stderr.incomplete() {
        diagnostics.push(BackendDiagnostic::new(
            "stderr_incomplete",
            "stderr stream was not completely drained",
        ));
    }
    if exit_status.is_some_and(|status| !status.success())
        && termination == BackendTermination::Exited
    {
        diagnostics.push(BackendDiagnostic::new(
            "process_crash",
            "backend process exited with a non-zero status",
        ));
    }

    ProcessExecution {
        stdout,
        stderr,
        exit_status,
        termination,
        elapsed: start.elapsed(),
        child_reaped,
        diagnostics,
    }
}

fn wait_after_kill(child: &mut std::process::Child, kill_grace: Duration) -> io::Result<bool> {
    let start = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            return Ok(true);
        }
        if start.elapsed() >= kill_grace {
            let _ = child.kill();
            child.wait()?;
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn poll_sleep_duration(start: Instant, timeout: Duration) -> Duration {
    let elapsed = start.elapsed();
    let remaining = timeout.saturating_sub(elapsed);
    remaining
        .min(Duration::from_millis(10))
        .max(Duration::from_millis(1))
}

fn spawn_capture_reader(
    stream_name: &'static str,
    mut reader: impl Read + Send + 'static,
    limit: usize,
) -> thread::JoinHandle<BackendStreamCapture> {
    thread::spawn(move || {
        let mut retained = Vec::with_capacity(limit.min(8192));
        let mut hash = StableHasher::new(STREAM_HASH_DOMAIN);
        hash.field_str("stream", stream_name);
        let mut total_bytes = 0_u64;
        let mut truncated = false;
        let mut incomplete = false;
        let mut buffer = [0_u8; 8192];

        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => {
                    let bytes = &buffer[..read];
                    hash.feed_bytes(bytes);
                    total_bytes = total_bytes.saturating_add(read as u64);
                    let remaining = limit.saturating_sub(retained.len());
                    if remaining > 0 {
                        let keep = remaining.min(read);
                        retained.extend_from_slice(&bytes[..keep]);
                        if keep < read {
                            truncated = true;
                        }
                    } else {
                        truncated = true;
                    }
                }
                Err(_) => {
                    incomplete = true;
                    break;
                }
            }
        }
        hash.field_u64("total-bytes", total_bytes);
        BackendStreamCapture {
            retained,
            hash: hash.finalize(),
            total_bytes,
            truncated,
            incomplete,
        }
    })
}

fn join_capture_reader(
    handle: Option<thread::JoinHandle<BackendStreamCapture>>,
    stream_name: &'static str,
    join_grace: Duration,
    diagnostics: &mut Vec<BackendDiagnostic>,
) -> BackendStreamCapture {
    let Some(handle) = handle else {
        return empty_capture(stream_name);
    };
    let start = Instant::now();
    while !handle.is_finished() {
        if start.elapsed() >= join_grace {
            diagnostics.push(BackendDiagnostic::new(
                "capture_reader_incomplete",
                format!("{stream_name} capture reader did not finish before join grace"),
            ));
            return BackendStreamCapture {
                incomplete: true,
                ..empty_capture(stream_name)
            };
        }
        thread::sleep(poll_sleep_duration(start, join_grace));
    }
    match handle.join() {
        Ok(capture) => capture,
        Err(_) => {
            diagnostics.push(BackendDiagnostic::new(
                "capture_thread_panicked",
                format!("{stream_name} capture thread panicked"),
            ));
            BackendStreamCapture {
                incomplete: true,
                ..empty_capture(stream_name)
            }
        }
    }
}

fn empty_capture(stream_name: &'static str) -> BackendStreamCapture {
    let mut hash = StableHasher::new(STREAM_HASH_DOMAIN);
    hash.field_str("stream", stream_name);
    hash.field_u64("total-bytes", 0);
    BackendStreamCapture {
        retained: Vec::new(),
        hash: hash.finalize(),
        total_bytes: 0,
        truncated: false,
        incomplete: false,
    }
}

struct PrivateProblemFile {
    directory: PathBuf,
    path: PathBuf,
}

impl PrivateProblemFile {
    fn create(input: &[u8]) -> io::Result<Self> {
        let root = std::env::temp_dir();
        for _ in 0..128 {
            let directory = root.join(temp_name());
            match create_private_directory(&directory) {
                Ok(()) => {
                    let path = directory.join("problem.input");
                    let write_result = (|| {
                        let mut file = create_private_file(&path)?;
                        file.write_all(input)?;
                        file.flush()
                    })();
                    match write_result {
                        Ok(()) => return Ok(Self { directory, path }),
                        Err(error) => {
                            let _ = fs::remove_file(&path);
                            let _ = fs::remove_dir(&directory);
                            return Err(error);
                        }
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate a unique private backend directory",
        ))
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn open_read(&self) -> io::Result<File> {
        File::open(&self.path)
    }

    fn cleanup_diagnostics(self) -> Vec<BackendDiagnostic> {
        let mut diagnostics = Vec::new();
        if let Err(error) = fs::remove_file(&self.path)
            && error.kind() != io::ErrorKind::NotFound
        {
            diagnostics.push(BackendDiagnostic::new(
                "temp_problem_file_cleanup_failed",
                format!("failed to remove private problem file: {error}"),
            ));
        }
        if let Err(error) = fs::remove_dir(&self.directory)
            && error.kind() != io::ErrorKind::NotFound
        {
            diagnostics.push(BackendDiagnostic::new(
                "temp_problem_dir_cleanup_failed",
                format!("failed to remove private backend directory: {error}"),
            ));
        }
        diagnostics
    }
}

fn temp_name() -> String {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_nanos();
    let mut hash = StableHasher::new(TEMP_COUNTER_DOMAIN);
    hash.field_u64("pid", u64::from(std::process::id()));
    hash.field_u64("counter", counter);
    hash.field_bytes("time", &now.to_le_bytes());
    format!("mizar-atp-backend-{}", hex(hash.finalize().as_bytes()))
}

#[cfg(unix)]
fn create_private_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.mode(0o700);
    builder.create(path)?;
    if let Err(error) = verify_private_directory(path) {
        let _ = fs::remove_dir(path);
        return Err(error);
    }
    Ok(())
}

#[cfg(not(unix))]
fn create_private_directory(path: &Path) -> io::Result<()> {
    fs::create_dir(path)
}

#[cfg(unix)]
fn create_private_file(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    verify_private_file(&file)?;
    Ok(file)
}

#[cfg(not(unix))]
fn create_private_file(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

#[cfg(unix)]
fn verify_private_directory(path: &Path) -> io::Result<()> {
    let mode = fs::metadata(path)?.permissions().mode();
    if mode & 0o077 == 0 {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "private backend directory has group or world permissions",
        ))
    }
}

#[cfg(unix)]
fn verify_private_file(file: &File) -> io::Result<()> {
    let mode = file.metadata()?.permissions().mode();
    if mode & 0o077 == 0 {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "private backend problem file has group or world permissions",
        ))
    }
}

fn exit_status_from(status: ExitStatus) -> BackendExitStatus {
    BackendExitStatus {
        code: status.code(),
        success: status.success(),
    }
}

fn command_fingerprint(input: &BackendRunInput) -> Hash {
    let mut hash = StableHasher::new(COMMAND_HASH_DOMAIN);
    hash.field_str("backend-kind", input.profile.backend_kind().as_str());
    hash.field_str("profile-id", input.profile.profile_id().as_str());
    hash.field_str(
        "format",
        concrete_format_name(input.profile.concrete_format()),
    );
    hash.field_str("executable", &input.command.semantic_executable_id());
    for arg in input.command.args() {
        hash.field_str("arg", arg);
    }
    for (key, value) in input.command.environment().vars() {
        hash.field_str("env-key", key);
        hash.field_str("env-value", value);
    }
    hash.field_str(
        "working-directory-policy",
        input.command.working_directory().hash_kind(),
    );
    hash.field_str("io-mode", input.io_mode.as_str());
    hash.field_u64("random-seed", input.random_seed.unwrap_or(0));
    hash.field_bool("random-seed-present", input.random_seed.is_some());
    hash.field_u64(
        "wall-timeout-ms",
        duration_millis_u64(input.resource_limits.wall_timeout()),
    );
    hash.field_u64(
        "kill-grace-ms",
        duration_millis_u64(input.resource_limits.kill_grace()),
    );
    hash.field_u64("stdout-limit", input.resource_limits.stdout_bytes() as u64);
    hash.field_u64("stderr-limit", input.resource_limits.stderr_bytes() as u64);
    for (name, requirement) in input.resource_limits.platform_limits() {
        hash.field_str("platform-limit", name);
        hash.field_str("platform-limit-requirement", requirement.as_str());
    }
    hash.finalize()
}

fn hash_input(
    concrete_format: ConcreteFormat,
    logic_profile_name: &str,
    logic_fragment: &str,
    input_text: &[u8],
) -> Hash {
    let mut hash = StableHasher::new(INPUT_HASH_DOMAIN);
    hash.field_str("format", concrete_format_name(concrete_format));
    hash.field_str("logic-profile-name", logic_profile_name);
    hash.field_str("logic-fragment", logic_fragment);
    hash.field_bytes("input-text", input_text);
    hash.finalize()
}

fn hash_metadata(
    target_binding: &AtpTargetBinding,
    formula_labels: &[String],
    symbol_bindings: &[String],
    provenance_hash: Hash,
) -> Hash {
    let mut hash = StableHasher::new(METADATA_HASH_DOMAIN);
    hash.field_bytes("target-fingerprint", target_binding.fingerprint().digest());
    hash.field_str(
        "target-producer",
        target_binding.producer_binding().as_str(),
    );
    for label in formula_labels {
        hash.field_str("formula-label", label);
    }
    for symbol in symbol_bindings {
        hash.field_str("symbol-binding", symbol);
    }
    hash.field_bytes("provenance-hash", provenance_hash.as_bytes());
    hash.finalize()
}

struct StableHasher {
    lanes: [u64; 4],
    length: u64,
}

impl StableHasher {
    fn new(domain: &str) -> Self {
        let mut hasher = Self {
            lanes: [
                0x6d_69_7a_61_72_2d_61_74,
                0x70_2d_62_61_63_6b_65_6e,
                0x64_2d_68_61_73_68_2d_76,
                0x31_2d_63_61_6e_6f_6e_69,
            ],
            length: 0,
        };
        hasher.field_str("domain", domain);
        hasher
    }

    fn field_str(&mut self, label: &str, value: &str) {
        self.field_bytes(label, value.as_bytes());
    }

    fn field_u64(&mut self, label: &str, value: u64) {
        self.field_bytes(label, &value.to_le_bytes());
    }

    fn field_bool(&mut self, label: &str, value: bool) {
        self.field_bytes(label, &[u8::from(value)]);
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
            let mixed = self.length.rotate_left((lane as u32) + 5);
            self.lanes[lane] ^= u64::from(*byte)
                .wrapping_add(0x9e37_79b9_7f4a_7c15)
                .wrapping_add(mixed);
            self.lanes[lane] = self.lanes[lane]
                .rotate_left(11 + lane as u32)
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

fn duration_millis_u64(duration: Duration) -> u64 {
    duration.as_millis().try_into().unwrap_or(u64::MAX)
}

fn concrete_format_name(format: ConcreteFormat) -> &'static str {
    match format {
        ConcreteFormat::Tptp => "tptp",
        ConcreteFormat::SmtLib => "smtlib",
    }
}

fn semantic_path_id(path: &Path) -> String {
    path.file_name()
        .and_then(OsStr::to_str)
        .filter(|name| !name.is_empty())
        .map_or_else(|| path.display().to_string(), ToOwned::to_owned)
}

fn reject_empty(field: &'static str, value: &str) -> Result<(), BackendConfigError> {
    if value.trim().is_empty() {
        Err(BackendConfigError::EmptyField { field })
    } else {
        Ok(())
    }
}

fn reject_empty_path(field: &'static str, path: &Path) -> Result<(), BackendConfigError> {
    if path.as_os_str().is_empty() {
        Err(BackendConfigError::EmptyField { field })
    } else {
        Ok(())
    }
}

fn sorted_unique(
    field: &'static str,
    mut values: Vec<String>,
) -> Result<Vec<String>, BackendConfigError> {
    for value in &values {
        reject_empty(field, value)?;
    }
    values.sort();
    for pair in values.windows(2) {
        if pair[0] == pair[1] {
            return Err(BackendConfigError::DuplicateField {
                field,
                value: pair[0].clone(),
            });
        }
    }
    Ok(values)
}

fn hex(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut encoded, "{byte:02x}").expect("write string");
    }
    encoded
}

#[cfg(all(test, unix))]
pub(crate) static PRIVATE_TEMP_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(all(test, unix))]
mod tests;
