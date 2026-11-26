# Task VC53-PROOF-CALLER-ENSURES-E4-SELECTION: caller existential selection
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-SELECTION.md).
Status: frozen bounded selection. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [checked E4 evidence](VC53-PROOF-CALLER-ENSURES-E4-EVIDENCE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [checked E4](../../mizar-proof/en/status.md#checked-caller-ensures-e4-evidence), [selection](../../mizar-proof/en/selection.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; checked E4 lacks a source-bound selection facade. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `select_source_unary_caller_ensures_e4(source, typed, symbols, core, request, policy)` in Proof status.rs returning existing `Result<ProofSelection, String>`.
Call unchanged `check_source_unary_caller_ensures_e4` exactly once first with identical six inputs; propagate its exact errors and precedence. Add no duplicate authentication, lowering, identity, handoff or Kernel check.
Use that actual result's `target_vc_fingerprint().sort_bytes()` as the evidence-set target and stable candidate-id suffix (existing lowercase hex encoder, prefix `source-unary-caller-ensures-e4-v1:`).
For actual `DischargedBuiltin`, require existing `ProofEvidenceCandidate::from_trusted_kernel_input` from that result and `BuiltinDischarge`; None fails with `algorithm.proof.invalid_caller_ensures_e4_selection`. Otherwise pass the actual decision into existing untrusted `ProofEvidenceCandidate::new`.
Call unchanged `select_winner` on one candidate in existing `ProofEvidenceSet::new(actual_target, None, policy.clone())`. Return its actual selection, including rejected outcomes. Add no hashes, priorities, provenance, witnesses, fallback policy or selection rules.
This is selection data only: preserve original raw existential, identity/slice, Open/unknown/IncompleteUncacheable/cache-miss states, legacy refusals, inputs and prior products. No detached input, new type/field/holder/helper or parallel representation.
Exclude E1/E2 selection, acceptance/status aggregation, receipts/currentness, footprints/cache, promotion, publication, durable storage, later authority and owner-gated scope. Lower-stage production and selector remain unchanged.
Files: Proof status.rs and paired status/plan documents, existing algorithm regressions, this contract pair. No spec/.miz/expectation/trace/audit-status, diagnostics, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases in existing algorithm regressions. Extend genuine existing fixtures; first confirm one genuine facade selection before expanding the matrix. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) and authentic lowering.
1. Genuine source: independent existing checker/result-to-candidate/selector oracle equals whole selection; actual processed target, trusted accepted hash/polarity, current policy, DischargedBuiltin and absent optional metadata.
2. Repeat, rename/trivia/equal-spelling/owner/terminating variants: stable selections follow actual processed targets; raw tuple/identity/slice, inputs and earlier products stay unchanged.
3. Eligible policy variations match the independent selector/current fingerprint; missing Builtin, wrong schema and other-format compensation preserve checker refusals; recovery succeeds.
4. Complete existing request/Core drift and calibrated foreign/stale/forged source/typed/environment controls preserve checker errors before denied policy; fresh valid changes/clones succeed independently.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve checker and legacy refusals.
6. Existing upstream literal Kernel oracle and binding negatives remain passing; no new public seam or duplicate low-level matrix.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed selection/policy/authentication obligations run; unchanged heavy participant/name-byte/snapshot/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; actual E4 selection preserves the original existential and all excluded authority.
