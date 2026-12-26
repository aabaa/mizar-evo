use super::*;

/// Capture the complete local production sequent independently of search or validity.
/// Neither this projection nor a matching receipt checks source correspondence.
pub fn export_source_sequent(
    frontend: &FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>,
    witness: &mizar_frontend::orchestration::CommentMetadata,
    check: &mizar_checker::source_sequent::SourceSequentCheck<'_>,
    snapshot: mizar_session::BuildSnapshotId,
) -> Result<Vec<u8>, String> {
    let source = &frontend.source;
    let current = mizar_resolve::resolved_ast::SurfaceResolvedArena::lower_edition_bound_frontend(
        frontend,
        Some(source),
        Some(witness),
    )?;
    if &current != check.source() || current.module() != check.definition_source().module() {
        return Err("source-sequent.export.foreign_source".into());
    }
    project_sequent(check, snapshot, sequent_syntax(frontend, witness)?, None)
}

impl crate::driver::ImportedSourceSequent<'_> {
    fn project(&self) -> Result<(Vec<u8>, mizar_resolve::imports::ModuleResolver), String> {
        let invalid = "source-sequent.export.import_inventory";
        let mut syntax = std::collections::BTreeMap::new();
        let resolver = mizar_resolve::imports::ModuleResolver::load_with_frontends(
            &self.workspace,
            self.entry,
            self.expected_source,
            self.snapshot,
            &mizar_session::InMemorySessionIdAllocator::new(),
            &Default::default(),
            |module, output, witness| {
                if syntax.len() == 2 {
                    return Err(invalid.into());
                }
                syntax.insert(module.clone(), sequent_syntax(output, witness)?);
                Ok(())
            },
        )?;
        let check = mizar_proof::claim::check_imported_contract(&resolver, self.contract)?;
        let definition = syntax
            .remove(check.definition_source().module())
            .ok_or(invalid)?;
        let theorem = syntax.remove(check.source().module()).ok_or(invalid)?;
        let sources = serde_json::json!({"definition": definition, "theorem": theorem});
        let bytes = project_sequent(&check, self.snapshot, sources, Some(self.contract))?;
        Ok((bytes, resolver))
    }

    /// Export the locked syntax and open production obligation without running search.
    pub fn export(&self) -> Result<Vec<u8>, String> {
        self.project().map(|(bytes, _)| bytes)
    }

    /// Rebuild the export, then check untrusted LRAT against the fresh Kernel input.
    pub fn validity_receipt(
        &self,
        policy: &mizar_proof::policy::VerifierPolicy,
        export: &[u8],
        lrat: &[u8],
        stored: Option<&[u8]>,
    ) -> Result<Vec<u8>, String> {
        let (current, resolver) = self.project()?;
        if current != export {
            return Err("source-sequent.export.inventory_mismatch".into());
        }
        let evidence = mizar_proof::claim::evaluate_imported_source_sequent(
            &resolver,
            self.contract,
            self.snapshot,
            policy,
            |_| Ok(lrat.to_vec()),
        )?;
        sequent_receipt(export, evidence, Some(lrat), stored)
    }
}

fn sequent_syntax(
    frontend: &FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>,
    witness: &mizar_frontend::orchestration::CommentMetadata,
) -> Result<serde_json::Value, String> {
    use serde_json::json;
    let source = &frontend.source;
    let invalid = || "source-sequent.export.unsupported_inventory".to_owned();
    let span = |r: mizar_session::SourceRange| [r.start, r.end];
    let tokens = frontend
        .tokens
        .tokens
        .iter()
        .map(|t| json!([format!("{:?}", t.kind), t.text.as_ref(), span(t.span)]))
        .collect::<Vec<_>>();
    Ok(json!({
        "original": witness.original_text().as_bytes(),
        "source_unit": source.canonical_disk_bytes().ok_or_else(invalid)?,
        "preprocessing": frontend.preprocessed.canonical_bytes().ok_or_else(invalid)?,
        "tokens": tokens, "ast": frontend.ast.as_ref().and_then(|ast| ast.canonical_bytes()).ok_or_else(invalid)?,
        "cache_keys": frontend.cache_keys.canonical_bytes().ok_or_else(invalid)?,
    }))
}

fn project_sequent(
    check: &mizar_checker::source_sequent::SourceSequentCheck<'_>,
    snapshot: mizar_session::BuildSnapshotId,
    syntax: serde_json::Value,
    contract: Option<&mizar_artifact::store::CanonicalJson>,
) -> Result<Vec<u8>, String> {
    use mizar_atp::{
        backend::EncodedBackendProblem,
        problem::{ConcreteFormat, LogicProfile},
    };
    use mizar_core::core_ir::CoreFormulaKind as F;
    use mizar_proof::claim::source_claim_identity;
    use mizar_vc::vc_ir::{PremiseRef, SeedOriginRef, SeedVcMapping, VcFormulaRef};
    use serde_json::json;

    let invalid = || "source-sequent.export.unsupported_inventory".to_owned();
    let (core, vcs) = mizar_vc::generator::generate_source_sequent(check, snapshot)?;
    let (seed_id, seed) = unique(core.obligation_seeds().iter()).ok_or_else(invalid)?;
    let ([account], [vc]) = (vcs.seed_accounting(), vcs.vcs()) else {
        return Err(invalid());
    };
    let goal = seed.goal.ok_or_else(invalid)?;
    if account.origin != (SeedOriginRef::ExistingCore { seed: seed_id })
        || account.mapping != (SeedVcMapping::One { vc: vc.id })
        || account.handoff != vc.seed.handoff
        || account.seed_status != mizar_core::core_ir::ObligationSeedStatus::Active
        || vc.status != mizar_vc::vc_ir::VcStatus::Open
        || goal.index() != check.roots().1
        || seed.context.len() != usize::from(check.cited())
        || vc.goal != VcFormulaRef::Core(goal)
        || !vcs.generated_formulas().is_empty()
        || !vc.local_context.policy_inputs().is_empty()
        || vc.local_context.entries().len() != seed.context.len()
        || vc.premises.len() != seed.context.len()
    {
        return Err(invalid());
    }
    let mut context = Vec::new();
    for ((entry, premise), id) in vc
        .local_context
        .entries()
        .iter()
        .zip(&vc.premises)
        .zip(&seed.context)
    {
        if entry.formula != Some(VcFormulaRef::Core(*id))
            || *premise != PremiseRef::LocalContext(entry.id)
            || id.index() != check.roots().0
        {
            return Err(invalid());
        }
        context.push(json!({"id": entry.id.index(), "formula": id.index(),
            "role": "positive_cited_definition", "kind": format!("{:?}", entry.kind)}));
    }
    let problem = mizar_atp::translator::translate_source_sequent(
        check,
        &core,
        &vcs,
        LogicProfile::source_sequent().map_err(|e| e.to_string())?,
        None,
    )?;
    let input = EncodedBackendProblem::encode(&problem, ConcreteFormat::Tptp)?;
    let target = problem.target_binding().fingerprint();
    let span = |r: mizar_session::SourceRange| {
        if contract.is_none() {
            return Ok(json!([r.start, r.end]));
        }
        let source = if r.source_id == check.definition_source().source_id() {
            "definition"
        } else if r.source_id == check.source().source_id() {
            "theorem"
        } else {
            return Err(invalid());
        };
        Ok(json!([source, r.start, r.end]))
    };
    let (predicate, theorem) = check.symbols();
    let definition = source_claim_identity(predicate);
    let (def_range, theorem_range) = check.ranges();
    let (_, _, _, _, theorem_binders) = check.formulas().nth(goal.index()).ok_or_else(invalid)?;
    let mut roots = std::collections::BTreeSet::from([check.membership().as_str()]);
    let mut prerequisites = std::collections::BTreeSet::new();
    let mut bindings = Vec::new();
    for (id, name, ty, range) in check.bindings() {
        bindings.push(json!({"id": id, "name": name, "type": ty.as_str(), "span": span(range)?}));
        if theorem_binders.contains(&id) {
            prerequisites.insert(ty.as_str());
        } else {
            roots.insert(ty.as_str());
        }
    }
    if check.cited() {
        prerequisites.insert(&definition);
    }
    let mut terms = Vec::new();
    for (id, range, binding) in check.terms() {
        terms.push(json!({"id": id, "binding": binding, "span": span(range)?}));
    }
    let mut formulas = Vec::new();
    for (id, f) in core.formulas().iter() {
        let node = match &f.kind {
            F::TypePred { subject, ty } => json!(["guard", ty.as_str(), subject.index()]),
            F::Membership { element, set } => json!([
                "in",
                check.membership().as_str(),
                element.index(),
                set.index()
            ]),
            F::Atom { predicate, args } => json!([
                "atom",
                source_claim_identity(predicate),
                args.iter().map(|id| id.index()).collect::<Vec<_>>()
            ]),
            F::And(parts) => json!(["and", parts.iter().map(|id| id.index()).collect::<Vec<_>>()]),
            F::Implies {
                premise,
                conclusion,
            } => json!(["implies", premise.index(), conclusion.index()]),
            F::Iff { left, right } => json!(["iff", left.index(), right.index()]),
            F::Forall { binders, body } => json!([
                "forall",
                binders
                    .iter()
                    .map(|b| b.ty_guard.map(|g| [b.var.index(), g.index()]))
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(invalid)?,
                body.index()
            ]),
            _ => return Err(invalid()),
        };
        let mizar_core::core_ir::CoreSourceAnchor::SourceRange(range) = f.source.anchor else {
            return Err(invalid());
        };
        formulas.push(json!({"id": id.index(), "span": span(range)?, "node": node}));
    }
    if contract.is_some() {
        // Core anchors imported formulas at the citation. Keep the original coordinates too.
        for (id, _, range, _, _) in check.formulas() {
            formulas.get_mut(id).ok_or_else(invalid)?["origin"] = span(range)?;
        }
    }
    let (interface, digest) =
        mizar_resolve::resolved_ast::builtin_tg_interface().ok_or_else(invalid)?;
    let row = json!({
        "seed": seed_id.index(), "handoff": account.handoff.index(), "vc": vc.id.index(),
        "owner": seed.owner.index(), "path": seed.local_path.as_str(), "kind": format!("{:?}", vc.kind),
        "theorem": source_claim_identity(theorem), "span": span(theorem_range)?,
        "context": context, "goal": goal.index(), "polarity": "assert_false_for_refutation",
        "prerequisites": prerequisites,
        "target": [target.algorithm_id(), mizar_session::lower_hex(target.digest())],
        "translation": {"profile": input.logic_profile_name(), "fof": input.input_text(),
            "labels": input.formula_labels(), "symbols": input.symbol_bindings(),
            "input_hash": input.input_hash().to_lower_hex(), "provenance": input.provenance_hash().to_lower_hex()},
    });
    let mut export = json!({
        "schema": "source-sequent/v1", "syntax": syntax,
        "snapshot": snapshot.to_published_schema_string().map_err(|e| e.to_string())?,
        "production": {"tg_interface": interface, "tg_digest": digest.to_lower_hex(),
            "bindings": bindings, "terms": terms, "formulas": formulas,
            "definition": {"predicate": definition, "span": span(def_range)?, "parameters": check.parameters(),
                "body": check.definiens(), "formula": check.roots().0, "prerequisites": roots},
            "rows": [row], "vc_schema": vcs.schema_version().as_str(),
            "generation_schema": vc.anchor.generation_schema_version.as_str()},
        "observations": {"seed": format!("{:?}", account.seed_status), "vc": format!("{:?}", vc.status)},
        "gaps": ["Checker: no independent definition introduction license or staged background",
                "Formal: source correspondence and reference coverage unchecked"]
    });
    if let Some(contract) = contract {
        export["schema"] = json!("imported-source-sequent/v1");
        export["production"]["definition"]["contract"] =
            json!(mizar_artifact::store::canonical_json_bytes(contract));
        export["production"]["rows"][0]["citation"] =
            json!({"predicate": definition, "span": span(check.citation().ok_or_else(invalid)?)?});
    }
    serde_json::to_vec(&export).map_err(|e| e.to_string())
}

/// Rebuild the exact inventory before invoking Proof. Compare any stored observation
/// with the complete fresh receipt, including the actual candidate and Kernel input.
pub fn source_sequent_validity_receipt(
    frontend: &FrontendOutput<<MizarParserSeam as ParserSeam>::Ast>,
    witness: &mizar_frontend::orchestration::CommentMetadata,
    check: &mizar_checker::source_sequent::SourceSequentCheck<'_>,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &mizar_proof::policy::VerifierPolicy,
    export: &[u8],
    stored: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    let current = export_source_sequent(frontend, witness, check, snapshot)?;
    if current != export {
        return Err("source-sequent.export.inventory_mismatch".into());
    }
    let evidence =
        mizar_proof::claim::evaluate_source_sequent_with_evidence(check, snapshot, policy)?;
    sequent_receipt(export, evidence, None, stored)
}

fn sequent_receipt(
    export: &[u8],
    (claim, candidate, problem): mizar_proof::claim::SequentEvidence,
    lrat: Option<&[u8]>,
    stored: Option<&[u8]>,
) -> Result<Vec<u8>, String> {
    use mizar_artifact::{claim::claim_closure_json, store::canonical_json_bytes};
    use serde_json::json;

    let mut hash = mizar_session::domain_hasher(if lrat.is_some() {
        "mizar-driver/imported-source-sequent/v1"
    } else {
        "mizar-driver/source-sequent/v1"
    });
    hash.update(export);
    let mut receipt = json!({
        "schema": "source-sequent-validity/v1", "export": hash.finalize().to_hex().as_str(),
        "target": [problem.target_vc().algorithm_id, mizar_session::lower_hex(&problem.target_vc().digest)],
        "candidate": candidate, "sat_problem": problem.canonical_bytes(),
        "claim": canonical_json_bytes(&claim_closure_json(claim.record())?),
    });
    if let Some(proof) = lrat {
        receipt["schema"] = json!("imported-source-sequent-validity/v1");
        receipt["lrat"] = json!(proof);
    }
    let receipt = serde_json::to_vec(&receipt).map_err(|e| e.to_string())?;
    if stored.is_some_and(|bytes| bytes != receipt) {
        return Err("source-sequent.export.validity_mismatch".into());
    }
    Ok(receipt)
}

impl<'a> crate::registry::SourceLoadInputs<'a> {
    /// Snapshots the bounded raw theorem inventory as untrusted translation-validation input.
    pub fn native_theorem_obligation_export_with_core_vc_parents(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
    ) -> Result<Option<Vec<u8>>, String> {
        use mizar_core::core_ir::{
            CoreFormulaKind, CoreNodeRef, CoreProofNodeKind, CoreSourceAnchor,
        };
        use mizar_vc::vc_ir::{
            AnchorCompleteness, AnchorOwner, HashMarker, SeedOriginRef, SeedVcMapping, VcFormulaRef,
        };
        use serde_json::json;
        let invalid =
            || "native theorem obligation export requires authentic bounded material".to_owned();
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err(invalid());
        };
        let core_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremCore")
        }))
        .ok_or_else(invalid)?
        .as_output_ref();
        let vc_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremVC")
        }))
        .ok_or_else(invalid)?
        .as_output_ref();
        let storage = publisher.storage();
        let handle = storage
            .typed_handle::<mizar_vc::vc_ir::VcSet>(vc_parent, &OutputKind::new("SourceTheoremVC"))
            .map_err(|error| error.to_string())?;
        let vcs = storage.get(&handle).map_err(|error| error.to_string())?;
        if vcs.vcs().is_empty() {
            return Err(invalid());
        }
        let handle = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                core_parent,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let core = storage.get(&handle).map_err(|error| error.to_string())?;
        let Some(metadata) =
            self.native_theorem_source_metadata(module, "native theorem obligation export")?
        else {
            return Ok(None);
        };
        let (arena, env, _, typed, _) = metadata.as_ref();
        let (scope, labels, resolved) = mizar_resolve::symbols::source_proof_inputs(arena, env)?;
        let check =
            mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
                arena, typed, &scope, env, &labels, &resolved, None,
            )?;
        let roots = core
            .obligation_seeds()
            .iter()
            .flat_map(|(_, seed)| seed.context.iter().copied().chain(seed.goal))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let formulas =
            mizar_core::elaborator::source_theorem_formula_payloads(&check, &core, &roots)?;
        let semantic = mizar_core::elaborator::source_theorem_core_semantic_payload(&check, &core)?;
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(invalid)?;
        let (source, _) = self.native_source(version).ok_or_else(invalid)?;
        let origin =
            |source: &mizar_core::core_ir::CoreSourceRef| -> Result<serde_json::Value, String> {
                let CoreSourceAnchor::SourceRange(range) = &source.anchor else {
                    return Err(invalid());
                };
                Ok(
                    json!({"source": range.source_id.to_nonportable_provenance_string(),
                "start": range.start, "end": range.end,
                "provenance": source.provenance.iter().map(|row| json!({
                    "phase": format!("{:?}", row.phase), "key": row.key.as_str()
                })).collect::<Vec<_>>()}),
                )
            };
        let formula_rows = formulas
            .iter()
            .map(|(id, bytes)| {
                Ok(json!({"id": id.index(), "bytes": bytes,
                "source": origin(&core.formulas().get(*id).ok_or_else(invalid)?.source)?}))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut seed_rows = Vec::new();
        let mut vc_rows = Vec::new();
        let mut vc_observations = Vec::new();
        let mut seed_observations = Vec::new();
        let provenance = |rows: &[mizar_vc::vc_ir::VcProvenance]| {
            rows.iter().map(|row| json!({
            "phase": format!("{:?}", row.phase), "key": row.key.as_str(), "core": row.core.as_ref().map(|core| json!({
                "phase": format!("{:?}", core.phase), "key": core.key.as_str()
            }))
        })).collect::<Vec<_>>()
        };
        let anchor_hash = |marker: &HashMarker| -> Result<serde_json::Value, String> {
            Ok(match marker {
                HashMarker::Available(hash) => {
                    json!({"kind": "Available", "digest": mizar_session::lower_hex(hash.as_bytes())})
                }
                HashMarker::Unavailable { reason } => {
                    json!({"kind": "Unavailable", "owner": "mizar-vc", "reason": reason.as_str()})
                }
                HashMarker::ConservativeUnknown { reason } => {
                    json!({"kind": "ConservativeUnknown", "owner": "mizar-vc", "reason": reason.as_str()})
                }
                _ => return Err(invalid()),
            })
        };
        for (seed_id, seed) in core.obligation_seeds().iter() {
            let accounting = unique(
                vcs.seed_accounting()
                    .iter()
                    .filter(|row| row.origin == SeedOriginRef::ExistingCore { seed: seed_id }),
            )
            .ok_or_else(invalid)?;
            let SeedVcMapping::One { vc: vc_id } = accounting.mapping else {
                return Err(invalid());
            };
            let core_refs = seed
                .core_refs
                .iter()
                .map(|reference| {
                    let (kind, id) = match reference {
                        CoreNodeRef::Item(id) => ("item", id.index()),
                        CoreNodeRef::Formula(id) => ("formula", id.index()),
                        CoreNodeRef::Proof(id) => ("proof", id.index()),
                        CoreNodeRef::ProofNode(id) => ("proof_node", id.index()),
                        _ => return Err(invalid()),
                    };
                    Ok(json!({"kind": kind, "id": id}))
                })
                .collect::<Result<Vec<_>, String>>()?;
            seed_rows.push(json!({"id": seed_id.index(), "owner": seed.owner.index(),
                "kind": "theorem_proof", "goal": seed.goal.map(|id| id.index()),
                "context": seed.context.iter().map(|id| id.index()).collect::<Vec<_>>(),
                "local_path": seed.local_path.as_str(), "semantic_origin": seed.semantic_origin.as_str(),
                "source": origin(&seed.source)?, "handoff": accounting.handoff.index(), "vc": vc_id.index(), "core_refs": core_refs,
                "provenance": seed.provenance.iter().map(|row| json!({"phase": format!("{:?}", row.phase), "key": row.key.as_str()})).collect::<Vec<_>>()}));
            seed_observations.push(
                json!({"id": seed_id.index(), "status": format!("{:?}", seed.status),
                "intake_status": format!("{:?}", accounting.seed_status)}),
            );
        }
        for vc in vcs.vcs() {
            let Some(handoff) =
                self.native_theorem_kernel_handoff_with_core_vc_parents(input, publisher, vc.id)?
            else {
                return Ok(None);
            };
            let (canonical_vc, canonical_goal, canonical_context) =
                vcs.source_theorem_canonical_components(vc.id, &core, &formulas)?;
            let accounting = vcs
                .seed_accounting_for(vc.seed.handoff)
                .ok_or_else(invalid)?;
            let SeedOriginRef::ExistingCore { seed: seed_id } = accounting.origin else {
                return Err(invalid());
            };
            let seed = core.obligation_seeds().get(seed_id).ok_or_else(invalid)?;
            let item = core.items().get(seed.owner).ok_or_else(invalid)?;
            let (_, proof) = unique(
                core.proofs()
                    .iter()
                    .filter(|(_, proof)| proof.item == seed.owner),
            )
            .ok_or_else(invalid)?;
            let CoreProofNodeKind::IntroduceBinder { binder: local, .. } =
                &core.proof_nodes().get(proof.root).ok_or_else(invalid)?.kind
            else {
                return Err(invalid());
            };
            let CoreFormulaKind::Forall { binders, body } = &core
                .formulas()
                .get(proof.proposition)
                .ok_or_else(invalid)?
                .kind
            else {
                return Err(invalid());
            };
            let [original_binder] = binders.as_slice() else {
                return Err(invalid());
            };
            let mut premises = Vec::new();
            for entry in vc.local_context.entries() {
                let Some(VcFormulaRef::Core(id)) = entry.formula else {
                    return Err(invalid());
                };
                premises.push(json!({"context_id": entry.id.index(), "formula": id.index(),
                    "role": if Some(id) == local.ty_guard { "type_guard" } else { "earlier_theorem_citation" },
                    "producer_role": "ProofAssumption", "source": origin(&core.formulas().get(id).ok_or_else(invalid)?.source)?,
                    "provenance": provenance(&entry.provenance),
                    "admissibility": "conditional_generation_only"}));
            }
            let envelope = handoff.canonical_evidence();
            let request_formulas = envelope.formula_evidence().iter().map(|formula| {
                let Some(VcFormulaRef::Core(id)) = formula.producer_formula_ref() else { return Err(invalid()); };
                Ok(json!({"id": formula.formula_id(), "source": format!("{:?}", formula.source()),
                    "producer_formula": id.index(), "bytes": formula.formula_bytes()}))
            }).collect::<Result<Vec<_>, String>>()?;
            let dropped = seed
                .context
                .iter()
                .filter(|id| Some(**id) != local.ty_guard)
                .map(|id| id.index())
                .collect::<Vec<_>>();
            let mut transitive = std::collections::BTreeSet::new();
            let mut pending = item.dependencies.clone();
            while let Some(id) = pending.pop() {
                if transitive.insert(id) {
                    pending.extend(&core.items().get(id).ok_or_else(invalid)?.dependencies);
                }
            }
            let manifest = |rows: &[mizar_vc::kernel_evidence_handoff::KernelManifestEntry]| {
                rows.iter()
                    .map(|row| json!({"id": row.entry_id, "bytes": row.payload}))
                    .collect::<Vec<_>>()
            };
            let goal = envelope.final_goal();
            let profile = envelope.kernel_profile();
            let AnchorOwner::Theorem(anchor_owner) = vc.anchor.owner else {
                return Err(invalid());
            };
            let completeness = match &vc.anchor.completeness {
                AnchorCompleteness::Complete => json!({"kind": "Complete", "missing": []}),
                AnchorCompleteness::Incomplete { missing } => {
                    json!({"kind": "Incomplete", "missing": missing.iter().map(|ingredient| format!("{ingredient:?}")).collect::<Vec<_>>()})
                }
                _ => return Err(invalid()),
            };
            vc_rows.push(json!({"id": vc.id.index(), "seed": seed_id.index(), "handoff": vc.seed.handoff.index(),
                "kind": format!("{:?}", vc.kind), "provenance": provenance(&vc.provenance),
                "owner": {"id": seed.owner.index(), "symbol": item.symbol.fqn().as_str(), "source": origin(&item.source)?},
                "source": origin(&vc.source.primary)?,
                "anchor": {"local_path": vc.anchor.local_path.as_str(), "semantic_origin": vc.anchor.semantic_origin.as_str(),
                    "generation_schema": vc.anchor.generation_schema_version.as_str(),
                    "owner": {"kind": "Theorem", "id": anchor_owner.index()}, "kind": format!("{:?}", vc.anchor.kind),
                    "label": vc.anchor.label.as_ref().map(|label| json!({"role": format!("{:?}", label.role), "hint": label.hint.as_ref().map(|hint| hint.as_str())})),
                    "source_range": vc.anchor.source_range.map(|range| json!({"source": range.source_id.to_nonportable_provenance_string(), "start": range.start, "end": range.end})),
                    "provenance": provenance(&vc.anchor.provenance), "source_shape_hash": anchor_hash(&vc.anchor.source_shape_hash)?,
                    "canonical_goal_hash": anchor_hash(&vc.anchor.canonical_goal_hash)?, "canonical_context_hash": anchor_hash(&vc.anchor.canonical_context_hash)?,
                    "completeness": completeness},
                "original": {"premises": premises, "goal": seed.goal.map(|id| id.index()), "polarity": "AssertFalseForRefutation"},
                "prerequisites": {"direct": item.dependencies.iter().map(|id| id.index()).collect::<Vec<_>>(),
                    "transitive": transitive.iter().map(|id| id.index()).collect::<Vec<_>>(), "edge_kind": "source_theorem_citation"},
                "variables": {"source_binder": {"id": original_binder.var.index(), "name": original_binder.source_name,
                    "role": original_binder.role.as_str(), "source": origin(&original_binder.source)?, "slot": 0,
                    "proposition": {"core_formula_id": proof.proposition.index(), "container": "core_semantic_bytes",
                        "item_index": seed.owner.index(), "framed_field_ordinal_1based": 8,
                        "module_item_wrapped": core.items().len() > 1},
                    "guard": {"core_formula_id": original_binder.ty_guard.map(|id| id.index()), "path": "proposition/Forall/binders/0/ty_guard",
                        "source": original_binder.ty_guard.map(|id| origin(&core.formulas().get(id).ok_or_else(invalid)?.source)).transpose()?},
                    "body": {"core_formula_id": body.index(), "path": "proposition/Forall/body", "source": origin(&core.formulas().get(*body).ok_or_else(invalid)?.source)?}},
                    "local": {"id": local.var.index(), "name": local.source_name, "role": local.role.as_str(),
                        "source": origin(&local.source)?, "free_slot": 0, "guard": local.ty_guard.map(|id| id.index())},
                    "assignment": {"kind": "forall_instantiation", "source_bound_slot": 0,
                        "local_free_slot": 0, "request_variable": 0}, "binder_order": [original_binder.var.index()]},
                "request": {"relation": if dropped.is_empty() { "same_sequent" } else { "stronger_guard_only_sequent" },
                    "requested_check_kind": "ProofObligation",
                    "dropped_original_formulas": dropped, "justification": "set reflexivity does not require cited theorem premises",
                    "original_identity": {"vc": mizar_session::lower_hex(canonical_vc.hash().as_bytes()),
                        "goal": mizar_session::lower_hex(canonical_goal.as_bytes()),
                        "context": mizar_session::lower_hex(canonical_context.hash().as_bytes())},
                    "symbol_manifest": manifest(envelope.symbol_manifest()), "variable_manifest": manifest(envelope.variable_manifest()),
                    "symbols": [{"id": 0, "meaning": "equality", "arity": 2}, {"id": 1, "meaning": "set_type_predicate", "arity": 1}],
                    "formulas": request_formulas, "goal": {"producer_formula": seed.goal.map(|id| id.index()),
                        "bytes": goal.formula_bytes, "polarity": format!("{:?}", goal.polarity)},
                    "substitutions": [], "profile": {"id": profile.profile_id, "clause_schema": profile.clause_schema_version,
                        "clause_encoding": profile.clause_encoding_version, "tautology_policy": format!("{:?}", profile.clause_tautology_policy),
                        "certificate_hash_input": format!("{:?}", profile.certificate_hash_input_algorithm)}}}));
            vc_observations.push(json!({"id": vc.id.index(), "status": format!("{:?}", vc.status),
                "request_target": {"algorithm": envelope.target_vc().algorithm_id, "bytes": envelope.target_vc().digest}}));
        }
        let gaps = [
            ("raw_source_input_and_loading_maps", "Session/Frontend", "Source bytes are the captured normalized loaded UTF-8 text; raw pre-normalization bytes and loading-map bodies are not exported."),
            ("other_and_request_only_producers", "VC/Driver", "Only the bounded raw source theorem producer is inventoried; registration, Algorithm, native and request-only duties are unavailable."),
            ("declaration_events_environments_signatures", "Checker/Resolve", "Historical declaration events, exact S_i and old/new signatures are not supplied by this producer."),
            ("admitted_backgrounds_and_introduction_licenses", "Checker/Proof", "Exact B_i, closed well-formed B_0 and stage-local introduction licenses are unavailable; terminal Core cannot reconstruct them."),
            ("actual_check_backend_evidence_cache_associations", "Driver/Kernel/ATP/Cache", "This read-only raw export invokes no check, backend, evidence consumer or cache evidence association; requests are not actual checks."),
            ("native_to_fol_and_terminal_signature_coverage", "Kernel/VC", "Native-to-FOL justification and independent model/reduct coverage are unavailable."),
        ].into_iter().map(|(field, owner, reason)| json!({"field": field, "owner": owner, "reason": reason})).collect::<Vec<_>>();
        let content = json!({"profile": "source-set-reflexivity-v1",
            "source": {"bytes": source.source_text.as_bytes(), "id": source.source_id.to_nonportable_provenance_string(),
                "encoding": "UTF-8", "stage": "captured_normalized_loaded_text", "origin": format!("{:?}", source.origin),
                "package": source.package_id.as_str(), "module": source.module_path.as_str(), "path": source.normalized_path.as_str(),
                "hash": mizar_session::lower_hex(source.source_hash.as_bytes()), "edition": source.edition.as_str()},
            "identities": {"snapshot": mizar_session::lower_hex(input.snapshot.fingerprint().as_bytes()),
                "input_hash": mizar_session::lower_hex(input.identities().input_hash().as_bytes()),
                "dependency_hashes": input.identities().dependency_hashes().iter().map(|hash| mizar_session::lower_hex(hash.as_bytes())).collect::<Vec<_>>(),
                "toolchain": self.snapshot.toolchain.identity(), "verifier_config_hash": mizar_session::lower_hex(self.snapshot.verifier_config_hash.as_bytes()),
                "lockfile_hash": mizar_session::lower_hex(self.snapshot.lockfile_hash.as_bytes()),
                "dependency_artifacts": self.snapshot.dependency_artifacts.iter().map(|artifact| json!({
                    "artifact": artifact.artifact, "content_hash": mizar_session::lower_hex(artifact.content_hash.as_bytes())
                })).collect::<Vec<_>>(),
                "parent_outputs": [format!("{:?}", core_parent.output()), format!("{:?}", vc_parent.output())],
                "parent_storage_schema": 1, "vc_schema": vcs.schema_version().as_str()},
            "codecs": {"core": if core.items().len() == 1 { "mizar-core/source-theorem-core-semantics/v1" } else { "mizar-core/source-theorem-core-semantics/module/v1" },
                "formula": "mizar-core/source-theorem-formula/v1",
                "request_formula": "mizar-vc-kernel-evidence-handoff-v1/formula-wire-v1", "manifest": "mizar-vc-kernel-evidence-handoff-v1/manifest-v1"},
            "core_semantic_bytes": semantic, "formulas": formula_rows, "seeds": seed_rows, "vcs": vc_rows, "generated_formulas": [],
            "completeness": {"bounded_inventory": true, "materialized_logical_content": true, "source_obligation_closure": false,
                "stage_admission": false, "actual_check_association": false, "independent_staged_fol": false}, "gaps": gaps});
        let bytes = serde_json::to_vec(&content).map_err(|error| error.to_string())?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"mizar-driver/obligation-export/content/v1\0");
        hasher.update(&bytes);
        let content_id = hasher.finalize().to_hex().to_string();
        serde_json::to_vec(&json!({"schema_version": 1, "content_id": content_id, "content": content,
            "observations": {"content_id": content_id, "stage": "raw", "vcs": vc_observations, "seeds": seed_observations, "checks": []}}))
            .map(Some).map_err(|error| error.to_string())
    }

    /// Associates source-authenticated Core and VCs with an untrusted local handoff.
    pub fn native_theorem_kernel_handoff_with_core_vc_parents(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        vc_id: mizar_vc::vc_ir::VcId,
    ) -> Result<Option<mizar_vc::kernel_evidence_handoff::VcKernelEvidenceHandoff>, String> {
        if input.parent_outputs().len() != 2 {
            return Err("native theorem kernel handoff requires two parents".to_owned());
        }
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem kernel handoff requires a module".to_owned());
        };
        let core_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::Elaboration)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremCore")
        }))
        .ok_or_else(|| "native theorem kernel handoff requires one Core parent".to_owned())?;
        let vc_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::VcGenerate)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremVC")
        }))
        .ok_or_else(|| "native theorem kernel handoff requires one VC parent".to_owned())?;
        let core_ref = core_parent.as_output_ref();
        let vc_ref = vc_parent.as_output_ref();
        let storage = publisher.storage();
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let named = vec![NamedInputHash {
            name: "source".to_owned(),
            domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
            digest: input.identities().input_hash(),
        }];
        for parent in [core_ref, vc_ref] {
            storage
                .validate_handle(parent)
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(input.snapshot, parent, OutputAuthorization::Published)
                .map_err(|error| error.to_string())?;
            if parent.snapshot() != input.snapshot
                || parent.work_unit() != &work_unit
                || parent.schema_version() != SchemaVersion::new(1)
                || parent.lineage().named_input_hashes != named
            {
                return Err("native theorem kernel handoff parent binding mismatch".to_owned());
            }
        }
        if vc_ref.lineage().parents.len() != 2
            || !vc_ref.lineage().parents.contains(&core_ref.output())
        {
            return Err(
                "native theorem kernel handoff requires Core and Preparation ancestry".to_owned(),
            );
        }
        let preparation = vc_ref
            .lineage()
            .parents
            .iter()
            .find(|id| **id != core_ref.output())
            .and_then(|id| publisher.registry().output_lineage(*id))
            .ok_or_else(|| {
                "native theorem kernel handoff requires registered Preparation ancestry".to_owned()
            })?;
        if preparation.phase != IrPipelinePhase::from(PipelinePhase::AlgorithmPreparation)
            || preparation.output_kind != OutputKind::new("SourceTheoremPreparation")
            || preparation.snapshot != input.snapshot
            || preparation.work_unit != work_unit
            || preparation.named_input_hashes != named
            || preparation.parents != vec![core_ref.output()]
        {
            return Err("native theorem kernel handoff Preparation ancestry mismatch".to_owned());
        }
        let sole_core = PhaseInput::new(
            input.work_unit.clone(),
            mizar_ir::dispatch_input::PhaseDispatchInputBundle::new(
                input.snapshot,
                input.identities().input_hash(),
                input.identities().dependency_hashes().to_vec(),
                vec![core_parent.clone()],
            )
            .map_err(|error| error.to_string())?,
        );
        if self
            .native_theorem_preparation_with_core_parent(&sole_core, publisher)?
            .is_none()
        {
            return Ok(None);
        }
        let core = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                core_ref,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let core = storage.get(&core).map_err(|error| error.to_string())?;
        let vcs = storage
            .typed_handle::<mizar_vc::vc_ir::VcSet>(vc_ref, &OutputKind::new("SourceTheoremVC"))
            .map_err(|error| error.to_string())?;
        let vcs = storage.get(&vcs).map_err(|error| error.to_string())?;
        if vcs.snapshot() != input.snapshot {
            return Err("native theorem kernel handoff VC snapshot mismatch".to_owned());
        }
        let handoff = mizar_vc::kernel_evidence_handoff::build_source_theorem_kernel_handoff(
            &core, &vcs, vc_id,
        )?;
        for parent in [core_ref, vc_ref] {
            storage
                .validate_handle(parent)
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(input.snapshot, parent, OutputAuthorization::Published)
                .map_err(|error| error.to_string())?;
        }
        Ok(Some(handoff))
    }

    /// Runs actual deterministic discharge after authenticating both original parents.
    pub fn native_theorem_discharge_with_core_vc_parents(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        vc_id: mizar_vc::vc_ir::VcId,
        policy: &mizar_vc::discharge::DischargePolicy,
    ) -> Result<Option<mizar_vc::discharge::DischargeOutput>, String> {
        if self
            .native_theorem_kernel_handoff_with_core_vc_parents(input, publisher, vc_id)?
            .is_none()
        {
            return Ok(None);
        }
        let core_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::Elaboration)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremCore")
        }))
        .ok_or_else(|| "native theorem discharge requires one Core parent".to_owned())?;
        let vc_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::VcGenerate)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremVC")
        }))
        .ok_or_else(|| "native theorem discharge requires one VC parent".to_owned())?;
        let core_ref = core_parent.as_output_ref();
        let vc_ref = vc_parent.as_output_ref();
        let storage = publisher.storage();
        let vcs = storage
            .typed_handle::<mizar_vc::vc_ir::VcSet>(vc_ref, &OutputKind::new("SourceTheoremVC"))
            .map_err(|error| error.to_string())?;
        let vcs = storage.get(&vcs).map_err(|error| error.to_string())?;
        let output = mizar_vc::discharge::try_discharge(mizar_vc::discharge::DischargeInput {
            vc_set: &vcs,
            policy,
        })
        .map_err(|error| error.to_string())?;
        for parent in [core_ref, vc_ref] {
            storage
                .validate_handle(parent)
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(input.snapshot, parent, OutputAuthorization::Published)
                .map_err(|error| error.to_string())?;
        }
        Ok(Some(output))
    }

    /// Publishes genuine module discharge data with its actual Core and original VC parents.
    pub fn publish_native_theorem_discharge(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        vc_id: mizar_vc::vc_ir::VcId,
        policy: &mizar_vc::discharge::DischargePolicy,
    ) -> Result<
        Option<mizar_ir::storage::PhaseOutputRef<mizar_vc::discharge::DischargeOutput>>,
        String,
    > {
        let Some(discharge) =
            self.native_theorem_discharge_with_core_vc_parents(input, publisher, vc_id, policy)?
        else {
            return Ok(None);
        };
        let core_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::Elaboration)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremCore")
        }))
        .ok_or_else(|| "native theorem discharge publication requires one Core parent".to_owned())?
        .as_output_ref();
        let vc_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::VcGenerate)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremVC")
        }))
        .ok_or_else(|| "native theorem discharge publication requires one VC parent".to_owned())?
        .as_output_ref();
        let storage = publisher.storage();
        let typed = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                core_parent,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let core = storage.get(&typed).map_err(|error| error.to_string())?;
        let typed_vcs = storage
            .typed_handle::<mizar_vc::vc_ir::VcSet>(vc_parent, &OutputKind::new("SourceTheoremVC"))
            .map_err(|error| error.to_string())?;
        let vcs = storage.get(&typed_vcs).map_err(|error| error.to_string())?;
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem discharge publication requires a module".to_owned());
        };
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(|| {
            "native theorem discharge publication requires one captured source".to_owned()
        })?;
        let (source, _) = self.native_source(version).ok_or_else(|| {
            "native theorem discharge publication capture binding failed".to_owned()
        })?;
        let package = self
            .build_plan
            .packages
            .iter()
            .find(|package| package.package_id == module.package)
            .ok_or_else(|| {
                "native theorem discharge publication requires a bound package".to_owned()
            })?;
        let PackagePlanSource::Workspace { root, .. } = &package.source else {
            return Err(
                "native theorem discharge publication requires a workspace package".to_owned(),
            );
        };
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(
                PathBuf::from(self.snapshot.workspace_root.as_str()).join(root),
            )),
            self.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .map_err(|error| error.to_string())?;
        if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
            return Ok(None);
        }
        let Some(ast) = output.ast.as_ref() else {
            return Ok(None);
        };
        let resolver_module =
            mizar_resolve::resolved_ast::ModuleId::new(module.package.clone(), module.path.clone());
        let Some(core_semantic_bytes) =
            native_theorem_core_semantic_payload(ast, &resolver_module, &core)?
        else {
            return Ok(None);
        };
        let generation_schema = &vcs
            .vc(vc_id)
            .ok_or_else(|| {
                "native theorem discharge publication requires the selected VC".to_owned()
            })?
            .anchor
            .generation_schema_version;
        let limit = policy.computation_limit.max_steps.to_le_bytes();
        let domain = b"mizar-driver/native-theorem-discharge-content/v1\0";
        let fields = [
            core_semantic_bytes.as_slice(),
            generation_schema.as_str().as_bytes(),
            vcs.schema_version().as_str().as_bytes(),
            policy.computation_limit.policy.as_str().as_bytes(),
            limit.as_slice(),
        ];
        let Some(semantic_bytes) = framing::encode(domain, &fields, 32 * 1024 * 1024) else {
            return Ok(None);
        };
        let Some(core_bytes) =
            super::core::native_theorem_core_storage_framing(ast, &resolver_module)
        else {
            return Ok(None);
        };
        let Some(vc_bytes) =
            native_theorem_vc_storage_framing(&core_bytes, generation_schema, vcs.schema_version())
        else {
            return Ok(None);
        };
        let Some(storage_bytes) = native_theorem_discharge_storage_framing(&vc_bytes, policy)
        else {
            return Ok(None);
        };
        let storage_hash = Hash::from_bytes(blake3::derive_key(
            "mizar-driver/native-theorem-discharge-storage-side-table/v1",
            &storage_bytes,
        ));
        let phase = IrPipelinePhase::from(PipelinePhase::VcDischarge);
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let output_kind = OutputKind::new("SourceTheoremDischarge");
        let decode = publication::retained_native_decoder(&storage_bytes, &discharge);
        for parent in input.parent_outputs() {
            storage
                .validate_handle(parent.as_output_ref())
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(
                    input.snapshot,
                    parent.as_output_ref(),
                    OutputAuthorization::Published,
                )
                .map_err(|error| error.to_string())?;
        }
        let (origin, target) = source_publication_route(&version.origin);
        publish_native_output(
            publisher,
            input.snapshot,
            (phase, work_unit, output_kind),
            |slot, phase, work_unit, output_kind| PublishOutputInput {
                slot,
                snapshot: input.snapshot,
                phase,
                work_unit,
                output_kind,
                schema_version: SchemaVersion::new(1),
                payload: discharge,
                canonical_payload: Some(semantic_bytes),
                storage_payload: Some(storage_bytes),
                decode,
                parents: input
                    .parent_outputs()
                    .iter()
                    .map(|parent| parent.as_output_ref().clone())
                    .collect(),
                named_input_hashes: vec![NamedInputHash {
                    name: "source".to_owned(),
                    domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
                    digest: source_input_hash(version),
                }],
                side_tables: IrSideTables {
                    source_maps: vec![SideTableRecord::new(
                        "discharge-theorem-storage",
                        version.normalized_path.as_str(),
                        storage_hash,
                    )],
                    ..IrSideTables::default()
                },
                origin,
                target,
            },
        )
        .map(Some)
        .map_err(|error| error.to_string())
    }
    /// Generates whole native VCs after authenticating Core and Preparation parents.
    pub fn native_theorem_vcs_with_core_preparation_parents(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        generation_schema: &mizar_vc::vc_ir::GenerationSchemaVersion,
        vc_schema: &mizar_vc::vc_ir::VcSchemaVersion,
    ) -> Result<Option<mizar_vc::vc_ir::VcSet>, String> {
        if input.parent_outputs().len() != 2 {
            return Err("native theorem vc requires two parents".to_owned());
        }
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem vc requires a module".to_owned());
        };
        let core_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::Elaboration)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremCore")
        }))
        .ok_or_else(|| "native theorem vc requires one Core parent".to_owned())?;
        let preparation_parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase()
                == &IrPipelinePhase::from(PipelinePhase::AlgorithmPreparation)
                && parent.as_output_ref().output_kind()
                    == &OutputKind::new("SourceTheoremPreparation")
        }))
        .ok_or_else(|| "native theorem vc requires one Preparation parent".to_owned())?;
        let core_ref = core_parent.as_output_ref();
        let preparation_ref = preparation_parent.as_output_ref();
        let storage = publisher.storage();
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let named = vec![NamedInputHash {
            name: "source".to_owned(),
            domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
            digest: input.identities().input_hash(),
        }];
        for parent in [core_ref, preparation_ref] {
            storage
                .validate_handle(parent)
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(input.snapshot, parent, OutputAuthorization::Published)
                .map_err(|error| error.to_string())?;
            if parent.snapshot() != input.snapshot
                || parent.work_unit() != &work_unit
                || parent.schema_version() != SchemaVersion::new(1)
                || parent.lineage().named_input_hashes != named
            {
                return Err("native theorem vc parent binding mismatch".to_owned());
            }
        }
        if preparation_ref.lineage().parents != vec![core_ref.output()] {
            return Err("native theorem vc Preparation parent link mismatch".to_owned());
        }
        let sole_core = PhaseInput::new(
            input.work_unit.clone(),
            mizar_ir::dispatch_input::PhaseDispatchInputBundle::new(
                input.snapshot,
                input.identities().input_hash(),
                input.identities().dependency_hashes().to_vec(),
                vec![core_parent.clone()],
            )
            .map_err(|error| error.to_string())?,
        );
        let Some(actual_preparation) =
            self.native_theorem_preparation_with_core_parent(&sole_core, publisher)?
        else {
            return Ok(None);
        };
        let preparation = storage
            .typed_handle::<(
                mizar_core::control_flow::ControlFlowOutput,
                mizar_core::control_flow::ObligationSeedHandoff,
            )>(
                preparation_ref,
                &OutputKind::new("SourceTheoremPreparation"),
            )
            .map_err(|error| error.to_string())?;
        let retained = storage
            .get(&preparation)
            .map_err(|error| error.to_string())?;
        if *retained != actual_preparation {
            return Err("native theorem vc complete Preparation mismatch".to_owned());
        }
        let core = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                core_ref,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let core = storage.get(&core).map_err(|error| error.to_string())?;
        let vcs = mizar_vc::generator::generate_source_theorem_vcs(
            &core,
            input.snapshot,
            generation_schema,
            vc_schema,
        )?;
        for parent in [core_ref, preparation_ref] {
            storage
                .validate_handle(parent)
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(input.snapshot, parent, OutputAuthorization::Published)
                .map_err(|error| error.to_string())?;
        }
        Ok(Some(vcs))
    }

    /// Seals bounded VCs with their authenticated Core and Preparation parents.
    pub fn publish_native_theorem_vcs_with_core_preparation_parents(
        self,
        input: &PhaseInput,
        publisher: &mizar_ir::publisher::PhaseOutputPublisher,
        generation_schema: &mizar_vc::vc_ir::GenerationSchemaVersion,
        vc_schema: &mizar_vc::vc_ir::VcSchemaVersion,
    ) -> Result<Option<mizar_ir::storage::PhaseOutputRef<mizar_vc::vc_ir::VcSet>>, String> {
        let Some(vcs) = self.native_theorem_vcs_with_core_preparation_parents(
            input,
            publisher,
            generation_schema,
            vc_schema,
        )?
        else {
            return Ok(None);
        };
        let parent = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::Elaboration)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremCore")
        }))
        .ok_or_else(|| "native theorem vc publication requires one Core parent".to_owned())?
        .as_output_ref();
        let storage = publisher.storage();
        let typed = storage
            .typed_handle::<mizar_core::core_ir::CoreIr>(
                parent,
                &OutputKind::new("SourceTheoremCore"),
            )
            .map_err(|error| error.to_string())?;
        let core = storage.get(&typed).map_err(|error| error.to_string())?;
        let WorkUnit::Module { module } = &input.work_unit else {
            return Err("native theorem vc publication requires a module".to_owned());
        };
        let version = unique(self.snapshot.source_versions.iter().filter(|version| {
            version.package_id == module.package && version.module_path == module.path
        }))
        .ok_or_else(|| "native theorem vc publication requires one captured source".to_owned())?;
        let (source, _) = self
            .native_source(version)
            .ok_or_else(|| "native theorem vc publication capture binding failed".to_owned())?;
        let package = self
            .build_plan
            .packages
            .iter()
            .find(|package| package.package_id == module.package)
            .ok_or_else(|| "native theorem vc publication requires a bound package".to_owned())?;
        let PackagePlanSource::Workspace { root, .. } = &package.source else {
            return Err("native theorem vc publication requires a workspace package".to_owned());
        };
        let output = Frontend::new(
            FrontendSourceLoader::new(DiskSourceLoader::new(
                PathBuf::from(self.snapshot.workspace_root.as_str()).join(root),
            )),
            self.dependency_lexical_provider(&[]),
            MizarParserSeam,
        )
        .run_loaded(source)
        .map_err(|error| error.to_string())?;
        if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
            return Ok(None);
        }
        let Some(ast) = output.ast.as_ref() else {
            return Ok(None);
        };
        let resolver_module =
            mizar_resolve::resolved_ast::ModuleId::new(module.package.clone(), module.path.clone());
        let Some(core_semantic_bytes) =
            native_theorem_core_semantic_payload(ast, &resolver_module, &core)?
        else {
            return Ok(None);
        };
        let domain = b"mizar-driver/native-theorem-vc-content/v1\0";
        let fields = [
            generation_schema.as_str().as_bytes(),
            vcs.schema_version().as_str().as_bytes(),
            core_semantic_bytes.as_slice(),
        ];
        let Some(semantic_bytes) = framing::encode(domain, &fields, 32 * 1024 * 1024) else {
            return Ok(None);
        };
        let Some(core_bytes) =
            super::core::native_theorem_core_storage_framing(ast, &resolver_module)
        else {
            return Ok(None);
        };
        let Some(storage_bytes) =
            native_theorem_vc_storage_framing(&core_bytes, generation_schema, vcs.schema_version())
        else {
            return Ok(None);
        };
        let storage_hash = Hash::from_bytes(blake3::derive_key(
            "mizar-driver/native-theorem-vc-storage-side-table/v1",
            &storage_bytes,
        ));
        let phase = IrPipelinePhase::from(PipelinePhase::VcGenerate);
        let work_unit = IrWorkUnit::new(module_work_unit_label(
            module.package.as_str(),
            module.path.as_str(),
        ));
        let output_kind = OutputKind::new("SourceTheoremVC");
        let decode = publication::retained_native_decoder(&storage_bytes, &vcs);
        for parent in input.parent_outputs() {
            storage
                .validate_handle(parent.as_output_ref())
                .map_err(|error| error.to_string())?;
            publisher
                .validate_output(
                    input.snapshot,
                    parent.as_output_ref(),
                    OutputAuthorization::Published,
                )
                .map_err(|error| error.to_string())?;
        }
        let (origin, target) = source_publication_route(&version.origin);
        publish_native_output(
            publisher,
            input.snapshot,
            (phase, work_unit, output_kind),
            |slot, phase, work_unit, output_kind| PublishOutputInput {
                slot,
                snapshot: input.snapshot,
                phase,
                work_unit,
                output_kind,
                schema_version: SchemaVersion::new(1),
                payload: vcs,
                canonical_payload: Some(semantic_bytes),
                storage_payload: Some(storage_bytes),
                decode,
                parents: input
                    .parent_outputs()
                    .iter()
                    .map(|parent| parent.as_output_ref().clone())
                    .collect(),
                named_input_hashes: vec![NamedInputHash {
                    name: "source".to_owned(),
                    domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
                    digest: source_input_hash(version),
                }],
                side_tables: IrSideTables {
                    source_maps: vec![SideTableRecord::new(
                        "generate-theorem-vc-storage",
                        version.normalized_path.as_str(),
                        storage_hash,
                    )],
                    ..IrSideTables::default()
                },
                origin,
                target,
            },
        )
        .map(Some)
        .map_err(|error| error.to_string())
    }
}
pub(crate) struct SourceTheoremVcGenerationService {
    pub(crate) generation_schema: mizar_vc::vc_ir::GenerationSchemaVersion,
    pub(crate) vc_schema: mizar_vc::vc_ir::VcSchemaVersion,
}

impl PhaseService for SourceTheoremVcGenerationService {
    fn phase(&self) -> PhaseDescriptor {
        PhaseDescriptor::new(
            "SourceTheoremVcGeneration",
            PhaseOwner::MizarVc,
            vec![PipelinePhase::VcGenerate],
            format!(
                "mizar-vc/source-theorem-vc-publication/v1;generation={}:{};vc={}:{}",
                self.generation_schema.as_str().len(),
                self.generation_schema.as_str(),
                self.vc_schema.as_str().len(),
                self.vc_schema.as_str(),
            ),
            "SourceTheoremVC",
        )
        .expect("source theorem VC generation descriptor is fixed and valid")
    }

    fn cache_key(&self, _input: &PhaseInput, _context: &PhaseCacheContext) -> PhaseCacheIntent {
        PhaseCacheIntent::NoKey {
            reason: "source theorem VC generation has no complete dependency footprint".to_owned(),
        }
    }

    fn execute(&self, input: PhaseInput, context: PhaseExecutionContext<'_>) -> PhaseResult {
        if context.common.snapshot != input.snapshot || context.common.work_unit != input.work_unit
        {
            return blocking();
        }
        if let Some(token) = context.cancellation {
            return if token.snapshot == input.snapshot {
                PhaseResult {
                    status: PhaseStatus::Cancelled,
                    ..blocking()
                }
            } else {
                blocking()
            };
        }
        let Some(publisher) = context.output_publisher else {
            return blocking();
        };
        let Some(inputs) = context.source_load else {
            return blocking();
        };
        if inputs.snapshot.id != input.snapshot
            || publisher.validate_current_snapshot(input.snapshot).is_err()
        {
            return blocking();
        }
        match inputs.publish_native_theorem_vcs_with_core_preparation_parents(
            &input,
            &publisher,
            &self.generation_schema,
            &self.vc_schema,
        ) {
            Ok(Some(handle)) => PhaseResult {
                output_refs: vec![handle.erase()],
                ..PhaseResult::complete()
            },
            Ok(None) | Err(_) => blocking(),
        }
    }
}

pub(crate) struct SourceTheoremVcDischargeService {
    pub(crate) policy: mizar_vc::discharge::DischargePolicy,
}

impl PhaseService for SourceTheoremVcDischargeService {
    fn phase(&self) -> PhaseDescriptor {
        PhaseDescriptor::new(
            "SourceTheoremVcDischarge",
            PhaseOwner::MizarVc,
            vec![PipelinePhase::VcDischarge],
            format!(
                "mizar-vc/source-theorem-discharge-publication/v1;computation_policy={}:{};max_steps={}",
                self.policy.computation_limit.policy.as_str().len(),
                self.policy.computation_limit.policy.as_str(),
                self.policy.computation_limit.max_steps,
            ),
            "SourceTheoremDischarge",
        )
        .expect("source theorem VC discharge descriptor is fixed and valid")
    }

    fn cache_key(&self, _input: &PhaseInput, _context: &PhaseCacheContext) -> PhaseCacheIntent {
        PhaseCacheIntent::NoKey {
            reason: "source theorem VC discharge has no complete dependency footprint".to_owned(),
        }
    }

    fn execute(&self, input: PhaseInput, context: PhaseExecutionContext<'_>) -> PhaseResult {
        if context.common.snapshot != input.snapshot || context.common.work_unit != input.work_unit
        {
            return blocking();
        }
        if let Some(token) = context.cancellation {
            return if token.snapshot == input.snapshot {
                PhaseResult {
                    status: PhaseStatus::Cancelled,
                    ..blocking()
                }
            } else {
                blocking()
            };
        }
        let Some(publisher) = context.output_publisher else {
            return blocking();
        };
        let Some(inputs) = context.source_load else {
            return blocking();
        };
        if inputs.snapshot.id != input.snapshot
            || publisher.validate_current_snapshot(input.snapshot).is_err()
        {
            return blocking();
        }
        let WorkUnit::Vc { module, .. } = &input.work_unit else {
            return blocking();
        };
        let Some(parent) = unique(input.parent_outputs().iter().filter(|parent| {
            parent.as_output_ref().phase() == &IrPipelinePhase::from(PipelinePhase::VcGenerate)
                && parent.as_output_ref().output_kind() == &OutputKind::new("SourceTheoremVC")
        })) else {
            return blocking();
        };
        let Ok(handle) = publisher.storage().typed_handle::<mizar_vc::vc_ir::VcSet>(
            parent.as_output_ref(),
            &OutputKind::new("SourceTheoremVC"),
        ) else {
            return blocking();
        };
        let Ok(vcs) = publisher.storage().get(&handle) else {
            return blocking();
        };
        let Some(vc) = vcs.vcs().first() else {
            return blocking();
        };
        let Ok(bundle) = mizar_ir::dispatch_input::PhaseDispatchInputBundle::new(
            input.snapshot,
            input.identities().input_hash(),
            input.identities().dependency_hashes().to_vec(),
            input.parent_outputs().to_vec(),
        ) else {
            return blocking();
        };
        let module_input = PhaseInput::new(
            WorkUnit::Module {
                module: module.clone(),
            },
            bundle,
        );
        match inputs.publish_native_theorem_discharge(
            &module_input,
            &publisher,
            vc.id,
            &self.policy,
        ) {
            Ok(Some(handle)) => PhaseResult {
                output_refs: vec![handle.erase()],
                ..PhaseResult::complete()
            },
            Ok(None) | Err(_) => blocking(),
        }
    }
}

/// Stores genuine raw VCs through lossless Core storage and deterministic regeneration.
pub fn native_theorem_vc_storage_bytes(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
    vcs: &mizar_vc::vc_ir::VcSet,
    snapshot: mizar_session::BuildSnapshotId,
    generation_schema: &mizar_vc::vc_ir::GenerationSchemaVersion,
) -> Result<Option<Vec<u8>>, String> {
    let Some(core_bytes) = native_theorem_core_storage_bytes(ast, module, core)? else {
        return Ok(None);
    };
    let Some(bytes) =
        native_theorem_vc_storage_framing(&core_bytes, generation_schema, vcs.schema_version())
    else {
        return Ok(None);
    };
    publication::record_storage_producer_call!();
    let expected = mizar_vc::generator::generate_source_theorem_vcs(
        core,
        snapshot,
        generation_schema,
        vcs.schema_version(),
    )?;
    if expected != *vcs {
        return Ok(None);
    }
    Ok(Some(bytes))
}

pub(super) fn native_theorem_vc_storage_framing(
    core_bytes: &[u8],
    generation_schema: &mizar_vc::vc_ir::GenerationSchemaVersion,
    vc_schema: &mizar_vc::vc_ir::VcSchemaVersion,
) -> Option<Vec<u8>> {
    let domain = b"mizar-driver/native-theorem-vc-storage/v1\0";
    let fields = [
        generation_schema.as_str().as_bytes(),
        vc_schema.as_str().as_bytes(),
        core_bytes,
    ];
    framing::encode(domain, &fields, 32 * 1024 * 1024)
}

/// Replays raw VCs in the caller's existing source, module and snapshot context.
pub fn native_theorem_vc_from_storage_bytes(
    bytes: &[u8],
    source_id: mizar_session::SourceId,
    module: &mizar_resolve::resolved_ast::ModuleId,
    snapshot: mizar_session::BuildSnapshotId,
) -> Result<Option<mizar_vc::vc_ir::VcSet>, String> {
    let Some(fields) = framing::decode::<3>(
        bytes,
        b"mizar-driver/native-theorem-vc-storage/v1\0",
        32 * 1024 * 1024,
    ) else {
        return Ok(None);
    };
    let (Ok(generation), Ok(schema)) = (
        std::str::from_utf8(fields[0]),
        std::str::from_utf8(fields[1]),
    ) else {
        return Ok(None);
    };
    let generation = mizar_vc::vc_ir::GenerationSchemaVersion::new(generation);
    let schema = mizar_vc::vc_ir::VcSchemaVersion::new(schema);
    let Some(core) = native_theorem_core_from_storage_bytes(fields[2], source_id, module)? else {
        return Ok(None);
    };
    publication::record_storage_producer_call!();
    mizar_vc::generator::generate_source_theorem_vcs(&core, snapshot, &generation, &schema)
        .map(Some)
}

/// Stores genuine raw algorithm VCs through lossless Core storage and regeneration.
pub fn native_algorithm_vc_storage_bytes(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
    vcs: &mizar_vc::vc_ir::VcSet,
    snapshot: mizar_session::BuildSnapshotId,
    generation_schema: &mizar_vc::vc_ir::GenerationSchemaVersion,
) -> Result<Option<Vec<u8>>, String> {
    let generalized = core.algorithm_source().is_some()
        && generation_schema.as_str() == mizar_vc::generator::ALGORITHM_GENERATION_V2
        && vcs.schema_version().as_str() == mizar_vc::generator::ALGORITHM_VC_V2;
    if !generalized
        && (generation_schema.as_str() == mizar_vc::generator::ALGORITHM_GENERATION_V2
            || vcs.schema_version().as_str() == mizar_vc::generator::ALGORITHM_VC_V2
            || super::core::requires_algorithm_core_v2(core))
    {
        return Ok(None);
    }
    let Some(core_bytes) = native_algorithm_core_storage_bytes(ast, module, core)? else {
        return Ok(None);
    };
    let domain: &[u8] = if generalized {
        b"mizar-driver/native-algorithm-vc-storage/v2\0"
    } else {
        b"mizar-driver/native-algorithm-vc-storage/v1\0"
    };
    let fields = [
        generation_schema.as_str().as_bytes(),
        vcs.schema_version().as_str().as_bytes(),
        core_bytes.as_slice(),
    ];
    let Some(size) = framing::checked_size(domain, &fields, 32 * 1024 * 1024) else {
        return Ok(None);
    };
    let expected = mizar_vc::generator::generate_source_algorithm_postconditions(
        core,
        snapshot,
        generation_schema,
        vcs.schema_version(),
    )?;
    if expected != *vcs {
        return Ok(None);
    }
    let Some(bytes) = framing::encode(domain, &fields, size) else {
        return Ok(None);
    };
    Ok(Some(bytes))
}

/// Rebinds stored algorithm syntax to the supplied source, module and snapshot.
pub fn native_algorithm_vc_from_storage_bytes(
    bytes: &[u8],
    source_id: mizar_session::SourceId,
    module: &mizar_resolve::resolved_ast::ModuleId,
    snapshot: mizar_session::BuildSnapshotId,
) -> Result<Option<mizar_vc::vc_ir::VcSet>, String> {
    let Some(fields) = framing::decode::<3>(
        bytes,
        b"mizar-driver/native-algorithm-vc-storage/v1\0",
        32 * 1024 * 1024,
    ) else {
        return Ok(None);
    };
    let (Ok(generation), Ok(schema)) = (
        std::str::from_utf8(fields[0]),
        std::str::from_utf8(fields[1]),
    ) else {
        return Ok(None);
    };
    if generation == mizar_vc::generator::ALGORITHM_GENERATION_V2
        || schema == mizar_vc::generator::ALGORITHM_VC_V2
    {
        return Ok(None);
    }
    let generation = mizar_vc::vc_ir::GenerationSchemaVersion::new(generation);
    let Some(core) = native_algorithm_core_from_storage_bytes(fields[2], source_id, module)? else {
        return Ok(None);
    };
    if super::core::requires_algorithm_core_v2(&core) {
        return Ok(None);
    }
    regenerate_stored_algorithm_vcs(&core, snapshot, &generation, schema).map(Some)
}

fn regenerate_stored_algorithm_vcs(
    core: &mizar_core::core_ir::CoreIr,
    snapshot: mizar_session::BuildSnapshotId,
    generation: &mizar_vc::vc_ir::GenerationSchemaVersion,
    schema: &str,
) -> Result<mizar_vc::vc_ir::VcSet, String> {
    let schema = mizar_vc::vc_ir::VcSchemaVersion::new(schema);
    mizar_vc::generator::generate_source_algorithm_postconditions(
        core, snapshot, generation, &schema,
    )
}

/// Replays v2 raw obligations against authoritative current syntax, never proof evidence.
/// The supplied snapshot is regenerated; this stream is not a policy or dependency cache.
pub fn native_algorithm_vc_v2_from_storage_bytes(
    bytes: &[u8],
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    snapshot: mizar_session::BuildSnapshotId,
) -> Result<Option<mizar_vc::vc_ir::VcSet>, String> {
    let Some(fields) = framing::decode::<3>(
        bytes,
        b"mizar-driver/native-algorithm-vc-storage/v2\0",
        32 * 1024 * 1024,
    ) else {
        return Ok(None);
    };
    if fields[0] != mizar_vc::generator::ALGORITHM_GENERATION_V2.as_bytes()
        || fields[1] != mizar_vc::generator::ALGORITHM_VC_V2.as_bytes()
    {
        return Ok(None);
    }
    let Some(core) = native_algorithm_core_from_storage_bytes(fields[2], ast.source_id, module)?
    else {
        return Ok(None);
    };
    let Some(current) = native_algorithm_core_storage_bytes(ast, module, &core)? else {
        return Ok(None);
    };
    if current.as_slice() != fields[2] {
        return Ok(None);
    }
    let generation =
        mizar_vc::vc_ir::GenerationSchemaVersion::new(mizar_vc::generator::ALGORITHM_GENERATION_V2);
    let vcs = regenerate_stored_algorithm_vcs(
        &core,
        snapshot,
        &generation,
        mizar_vc::generator::ALGORITHM_VC_V2,
    )?;
    let replayed =
        native_algorithm_vc_storage_bytes(ast, module, &core, &vcs, snapshot, &generation)?;
    Ok((replayed.as_deref() == Some(bytes)).then_some(vcs))
}

/// Stores genuine discharge through one opaque original-VC stream and explicit policy.
pub fn native_theorem_discharge_storage_bytes(
    ast: &<MizarParserSeam as ParserSeam>::Ast,
    module: &mizar_resolve::resolved_ast::ModuleId,
    core: &mizar_core::core_ir::CoreIr,
    input: mizar_vc::discharge::DischargeInput<'_>,
    output: &mizar_vc::discharge::DischargeOutput,
    generation_schema: &mizar_vc::vc_ir::GenerationSchemaVersion,
) -> Result<Option<Vec<u8>>, String> {
    let Some(original) = native_theorem_vc_storage_bytes(
        ast,
        module,
        core,
        input.vc_set,
        input.vc_set.snapshot(),
        generation_schema,
    )?
    else {
        return Ok(None);
    };
    let Some(bytes) = native_theorem_discharge_storage_framing(&original, input.policy) else {
        return Ok(None);
    };
    publication::record_storage_producer_call!();
    let actual = mizar_vc::discharge::try_discharge(input).map_err(|error| error.to_string())?;
    if actual != *output {
        return Ok(None);
    }
    Ok(Some(bytes))
}

pub(super) fn native_theorem_discharge_storage_framing(
    original: &[u8],
    policy: &mizar_vc::discharge::DischargePolicy,
) -> Option<Vec<u8>> {
    let domain = b"mizar-driver/native-theorem-discharge-storage/v1\0";
    let limit = policy.computation_limit.max_steps.to_le_bytes();
    let fields = [
        original,
        policy.computation_limit.policy.as_str().as_bytes(),
        limit.as_slice(),
    ];
    framing::encode(domain, &fields, 32 * 1024 * 1024)
}

/// Replays all discharge rows in an existing source, module, snapshot and policy context.
pub fn native_theorem_discharge_from_storage_bytes(
    bytes: &[u8],
    source_id: mizar_session::SourceId,
    module: &mizar_resolve::resolved_ast::ModuleId,
    snapshot: mizar_session::BuildSnapshotId,
    policy: &mizar_vc::discharge::DischargePolicy,
) -> Result<Option<mizar_vc::discharge::DischargeOutput>, String> {
    let Some(fields) = framing::decode::<3>(
        bytes,
        b"mizar-driver/native-theorem-discharge-storage/v1\0",
        32 * 1024 * 1024,
    ) else {
        return Ok(None);
    };
    let (Ok(key), Ok(limit)) = (
        std::str::from_utf8(fields[1]),
        <[u8; 4]>::try_from(fields[2]),
    ) else {
        return Ok(None);
    };
    let Some(vcs) = native_theorem_vc_from_storage_bytes(fields[0], source_id, module, snapshot)?
    else {
        return Ok(None);
    };
    if key != policy.computation_limit.policy.as_str()
        || u32::from_le_bytes(limit) != policy.computation_limit.max_steps
    {
        return Ok(None);
    }
    publication::record_storage_producer_call!();
    mizar_vc::discharge::try_discharge(mizar_vc::discharge::DischargeInput {
        vc_set: &vcs,
        policy,
    })
    .map(Some)
    .map_err(|error| error.to_string())
}

pub(crate) struct SourceTheoremReflexivityKernelCheckService {
    pub(crate) verifier_policy: mizar_proof::policy::VerifierPolicy,
}

impl PhaseService for SourceTheoremReflexivityKernelCheckService {
    fn phase(&self) -> PhaseDescriptor {
        PhaseDescriptor::new(
            "SourceTheoremReflexivityKernelCheck",
            PhaseOwner::MizarKernelProof,
            vec![PipelinePhase::KernelCheck],
            format!(
                "mizar-proof/source-theorem-reflexivity-kernel-status/v1;verifier_policy={}",
                self.verifier_policy.policy_fingerprint().to_lower_hex(),
            ),
            "SourceTheoremReflexivityKernelStatus",
        )
        .expect("source theorem reflexivity Kernel descriptor is fixed and valid")
    }

    fn cache_key(&self, _input: &PhaseInput, _context: &PhaseCacheContext) -> PhaseCacheIntent {
        PhaseCacheIntent::NoKey {
            reason: "source theorem reflexivity Kernel check has no complete dependency footprint"
                .to_owned(),
        }
    }

    fn execute(&self, input: PhaseInput, context: PhaseExecutionContext<'_>) -> PhaseResult {
        if context.common.snapshot != input.snapshot || context.common.work_unit != input.work_unit
        {
            return blocking();
        }
        if let Some(token) = context.cancellation {
            return if token.snapshot == input.snapshot {
                PhaseResult {
                    status: PhaseStatus::Cancelled,
                    ..blocking()
                }
            } else {
                blocking()
            };
        }
        let Some(publisher) = context.output_publisher else {
            return blocking();
        };
        let Some(inputs) = context.source_load else {
            return blocking();
        };
        if inputs.snapshot.id != input.snapshot
            || publisher.validate_current_snapshot(input.snapshot).is_err()
        {
            return blocking();
        }
        let result = (|| -> Option<PhaseResult> {
            let WorkUnit::EvidenceCandidate { module, .. } = &input.work_unit else {
                return None;
            };
            if input.parent_outputs().len() != 3 {
                return None;
            }
            let mut parents = Vec::new();
            for (phase, kind) in [
                (PipelinePhase::Elaboration, "SourceTheoremCore"),
                (
                    PipelinePhase::AlgorithmPreparation,
                    "SourceTheoremPreparation",
                ),
                (PipelinePhase::VcGenerate, "SourceTheoremVC"),
            ] {
                parents.push(unique(input.parent_outputs().iter().filter(|parent| {
                    parent.as_output_ref().phase() == &IrPipelinePhase::from(phase)
                        && parent.as_output_ref().output_kind() == &OutputKind::new(kind)
                }))?);
            }
            let work_unit = IrWorkUnit::new(module_work_unit_label(
                module.package.as_str(),
                module.path.as_str(),
            ));
            let named = vec![NamedInputHash {
                name: "source".to_owned(),
                domain: SOURCE_UNIT_CACHE_KEY_VERSION.to_owned(),
                digest: input.identities().input_hash(),
            }];
            let storage = publisher.storage();
            for parent in &parents {
                let parent = parent.as_output_ref();
                storage.validate_handle(parent).ok()?;
                publisher
                    .validate_output(input.snapshot, parent, OutputAuthorization::Published)
                    .ok()?;
                if parent.snapshot() != input.snapshot
                    || parent.work_unit() != &work_unit
                    || parent.schema_version() != SchemaVersion::new(1)
                    || parent.lineage().named_input_hashes != named
                {
                    return None;
                }
            }
            let core_ref = parents[0].as_output_ref();
            let preparation_ref = parents[1].as_output_ref();
            let vc_ref = parents[2].as_output_ref();
            if preparation_ref.lineage().parents != vec![core_ref.output()]
                || vc_ref.lineage().parents.len() != 2
                || !vc_ref.lineage().parents.contains(&core_ref.output())
                || !vc_ref.lineage().parents.contains(&preparation_ref.output())
            {
                return None;
            }
            let core = storage
                .typed_handle::<mizar_core::core_ir::CoreIr>(
                    core_ref,
                    &OutputKind::new("SourceTheoremCore"),
                )
                .ok()?;
            let core = storage.get(&core).ok()?;
            let vcs = storage
                .typed_handle::<mizar_vc::vc_ir::VcSet>(vc_ref, &OutputKind::new("SourceTheoremVC"))
                .ok()?;
            let vcs = storage.get(&vcs).ok()?;
            let vc = vcs.vcs().first()?;
            let module_input = PhaseInput::new(
                WorkUnit::Module {
                    module: module.clone(),
                },
                mizar_ir::dispatch_input::PhaseDispatchInputBundle::new(
                    input.snapshot,
                    input.identities().input_hash(),
                    input.identities().dependency_hashes().to_vec(),
                    vec![parents[0].clone(), parents[1].clone()],
                )
                .ok()?,
            );
            let actual_vcs = inputs
                .native_theorem_vcs_with_core_preparation_parents(
                    &module_input,
                    &publisher,
                    &vc.anchor.generation_schema_version,
                    vcs.schema_version(),
                )
                .ok()??;
            if actual_vcs != *vcs {
                return None;
            }
            let version = unique(inputs.snapshot.source_versions.iter().filter(|version| {
                version.package_id == module.package && version.module_path == module.path
            }))?;
            if source_input_hash(version) != input.identities().input_hash() {
                return None;
            }
            let (source, _) = inputs.native_source(version)?;
            let package = inputs
                .build_plan
                .packages
                .iter()
                .find(|package| package.package_id == module.package)?;
            let PackagePlanSource::Workspace { root, .. } = &package.source else {
                return None;
            };
            let output = Frontend::new(
                FrontendSourceLoader::new(DiskSourceLoader::new(
                    PathBuf::from(inputs.snapshot.workspace_root.as_str()).join(root),
                )),
                inputs.dependency_lexical_provider(&[]),
                MizarParserSeam,
            )
            .run_loaded(source)
            .ok()?;
            if !output.diagnostics.is_empty() || output.cache_keys.ast.is_none() {
                return None;
            }
            let ast = output.ast.as_ref()?;
            let resolver_module = mizar_resolve::resolved_ast::ModuleId::new(
                module.package.clone(),
                module.path.clone(),
            );
            let (arena, env) = mizar_resolve::symbols::source_theorem_module_original_inputs(
                ast,
                &resolver_module,
            )
            .ok()??;
            mizar_resolve::symbols::source_theorem_module_candidates(ast, &arena, &env).ok()??;
            let scope =
                mizar_resolve::names::SourceVariableScopeResolver::resolve_proof_occurrences(
                    mizar_resolve::names::SourceVariableScopeInput::new(
                        ast,
                        &resolver_module,
                        &env,
                    ),
                )
                .ok()?;
            let metadata =
                mizar_checker::type_checker::check_source_theorem_metadata(&arena, &env, &scope)
                    .ok()?;
            let (scope, labels, resolved) =
                mizar_resolve::symbols::source_proof_inputs(&arena, &env).ok()?;
            let check = mizar_checker::type_checker::SourceVariableSemanticsChecker::check_theorem_skeletons(
                &arena, &metadata.2, &scope, &env, &labels, &resolved, None,
            ).ok()?;
            let checked = mizar_proof::status::check_source_theorem_reflexivity_with_status(
                &arena,
                &check,
                &env,
                input.snapshot,
                vc.id,
                &self.verifier_policy,
            )
            .ok()?;
            if checked.0 != *core || checked.1 != *vcs {
                return None;
            }
            for parent in &parents {
                storage.validate_handle(parent.as_output_ref()).ok()?;
                publisher
                    .validate_output(
                        input.snapshot,
                        parent.as_output_ref(),
                        OutputAuthorization::Published,
                    )
                    .ok()?;
            }
            publisher.validate_current_snapshot(input.snapshot).ok()?;
            let bytes = format!(
                "{}:{checked:?}",
                self.verifier_policy.policy_fingerprint().to_lower_hex()
            )
            .into_bytes();
            let retained_bytes = bytes.clone();
            let retained = checked.clone();
            let (origin, target) = source_publication_route(&version.origin);
            let handle = publish_native_output(
                &publisher,
                input.snapshot,
                (
                    IrPipelinePhase::from(PipelinePhase::KernelCheck),
                    work_unit,
                    OutputKind::new("SourceTheoremReflexivityKernelStatus"),
                ),
                |slot, phase, work_unit, output_kind| PublishOutputInput {
                    slot,
                    snapshot: input.snapshot,
                    phase,
                    work_unit,
                    output_kind,
                    schema_version: SchemaVersion::new(1),
                    payload: checked,
                    canonical_payload: Some(bytes.clone()),
                    storage_payload: Some(bytes),
                    decode: BlobDecoder::new(move |bytes| {
                        if bytes == retained_bytes {
                            Ok(retained.clone())
                        } else {
                            Err(BlobDecodeError::new(
                                "invalid retained reflexivity Kernel status",
                            ))
                        }
                    }),
                    parents: parents
                        .iter()
                        .map(|parent| parent.as_output_ref().clone())
                        .collect(),
                    named_input_hashes: named,
                    side_tables: IrSideTables::default(),
                    origin,
                    target,
                },
            )
            .ok()?;
            Some(PhaseResult {
                output_refs: vec![handle.erase()],
                ..PhaseResult::complete()
            })
        })();
        result.unwrap_or_else(blocking)
    }
}
