# Task VC53-PROOF-CALLER-ENSURES-E1-E2-SELECTION: caller prerequisite selection

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-E2-SELECTION.md).
Status: frozen bounded selection. Tier: full; new public semantic APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: checked ensures [typing](VC53-PROOF-CALLER-ENSURES-E1-TYPING-EVIDENCE.md), [single-valuedness](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-EVIDENCE.md), [inhabitation](VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-EVIDENCE.md), [E2](VC53-PROOF-CALLER-ENSURES-E2-EVIDENCE.md), and [E4 selection pattern](VC53-PROOF-CALLER-ENSURES-E4-SELECTION.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2/E3](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [checked evidence](../../mizar-proof/en/status.md#checked-caller-ensures-e1-typing-evidence), [selection](../../mizar-proof/en/selection.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; four genuine checked roles lack source-bound selection facades. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `select_source_unary_caller_ensures_e1_typing`, `select_source_unary_caller_ensures_e1_single_valuedness`, `select_source_unary_caller_ensures_e1_inhabitation`, and `select_source_unary_caller_ensures_e2` in Proof status.rs, each taking `(source, typed, symbols, core, request, policy)` and returning existing `Result<ProofSelection, String>`.
Each calls its matching unchanged `check_source_unary_caller_ensures_*` exactly once first with identical six inputs, propagating exact errors and precedence. Add no duplicate authentication, lowering, identity, handoff or Kernel check.
Inline the unchanged E4 selection pattern in each facade: actual result's `target_vc_fingerprint().sort_bytes()` supplies the evidence-set target and lowercase-hex candidate suffix. Prefixes are respectively `source-unary-caller-ensures-e1-typing-v1:`, `source-unary-caller-ensures-e1-single-valuedness-v1:`, `source-unary-caller-ensures-e1-inhabitation-v1:`, and `source-unary-caller-ensures-e2-v1:`.
Actual `DischargedBuiltin` requires existing `ProofEvidenceCandidate::from_trusted_kernel_input` from that result and `BuiltinDischarge`; None fails with role-specific `algorithm.proof.invalid_caller_ensures_{e1_typing,e1_single_valuedness,e1_inhabitation,e2}_selection`. Otherwise pass the actual decision into existing untrusted `ProofEvidenceCandidate::new`.
Call unchanged `select_winner` on one candidate in `ProofEvidenceSet::new(actual_target, None, policy.clone())`; return its actual selection including rejected outcomes. No new hash, priority, provenance, witness, fallback policy or selection rule.
Preserve processed/original identity separation, raw tuple/identity/slice, Open/unknown/IncompleteUncacheable/cache-miss states, inputs, prior products and legacy refusals. Selection data grants no later authority.
Exclude aggregate acceptance/status, receipts/currentness/live revalidation, footprints/cache collectors, promotion, publication, durable transport association, later authority and owner-gated scope. No new type/field/holder/helper, detached input, parallel representation or lower-stage change.
Files: Proof status.rs, paired status/plan documents, existing algorithm regressions and this contract pair. No language-intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases covering all four roles through existing algorithm fixture families and matrices; no duplicate low-level matrix or new shared fixture. Confirm one genuine four-role selection setup before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz).
1. Genuine source: independent existing checker/result-to-candidate/selector oracle equals whole selection for each role; actual processed target, trusted hash/polarity, current policy, DischargedBuiltin and absent optional metadata.
2. Repeat, rename/trivia/equal-spelling/owner/terminating variants: stable selections follow actual processed targets; raw tuple/identity/slice, inputs and earlier products remain unchanged.
3. Eligible policies match independent selector/current fingerprint; missing Builtin, wrong schema and other-format compensation preserve matching checker refusals; recovery succeeds.
4. Existing complete request/Core drift and calibrated foreign/stale/forged source/typed/environment controls preserve matching checker errors before denied policy; fresh valid changes/clones succeed independently.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve matching checker and legacy refusals.
6. Existing independent literal Kernel oracle and binding negatives remain passing; no new public test seam or duplicated reduction matrix.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed selection/policy/authentication obligations run; unchanged heavy participant/name-byte/snapshot/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; all four actual selections preserve raw prerequisites and excluded authority.
