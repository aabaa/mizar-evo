# Task VC53-PROOF-CALLER-ENSURES-STATUS: caller role status tuple
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-STATUS.md).
Status: frozen bounded composition. Tier: full; one new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [E1/E2 status](VC53-PROOF-CALLER-ENSURES-E1-E2-STATUS.md), [E4 status](VC53-PROOF-CALLER-ENSURES-E4-STATUS.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2/E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [role projections](../../mizar-proof/en/status.md#caller-ensures-e1-and-e2-status-projections), [E4 projection](../../mizar-proof/en/status.md#caller-ensures-e4-status-projection), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; genuine role projectors exist but lack a bounded simultaneous facade. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `project_source_unary_caller_ensures_status(source, typed, symbols, core, request, policy)` in Proof status.rs, using the existing six input types.
Return `Result<((ProofStatusProjection, DependencySlice), (ProofStatusProjection, DependencySlice), (ProofStatusProjection, DependencySlice), (ProofStatusProjection, DependencySlice), (ProofStatusProjection, DependencySlice)), String>` without a holder, alias, field or helper.
Call existing `project_source_unary_caller_ensures_e1_typing_status`, `project_source_unary_caller_ensures_e1_single_valuedness_status`, `project_source_unary_caller_ensures_e1_inhabitation_status`, `project_source_unary_caller_ensures_e2_status`, then `project_source_unary_caller_ensures_e4_status`, each exactly once on identical six inputs.
Use sequential fallible composition: preserve the first upstream error unchanged and return no partial tuple. Successful tuple positions 0 through 4 retain the whole unchanged projection/slice pairs in that order.
Fixed role positions distinguish local `VcId(0)` collisions without identity remapping or a cross-role merger. Preserve original/processed identity separation, current policy, absent optional metadata, Builtin publication gap and all original Open/unknown/incomplete/cache-miss slice states.
No duplicate authentication, policy gate, lowering, Kernel check, selector or candidate construction; all lower-stage projectors and products stay unchanged. Inputs and prior products stay unchanged.
This is bounded role projection data only. Exclude whole-algorithm acceptance, receipts/currentness/live revalidation, complete footprints/cache collectors and evidence compatibility, promotion, publication, durable transport association, later authority and all owner-gated scope.
Files: Proof status.rs, paired status/plan documents, existing algorithm regressions and this contract pair. No spec/.miz/expectation/trace/audit-status, diagnostics, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases using existing simultaneous genuine fixtures and matrices; no duplicate low-level matrices or new shared fixtures. Confirm one genuine five-role facade setup before expanding.
1. Existing genuine simultaneous child-call fixture in algorithm regressions: compare every whole tuple position to its independently called existing role projector; verify simultaneous local VC collisions retain distinct role products. Keep the [direct-return corpus fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) unchanged.
2. Repeat and cloned arenas plus existing valid source variants: fresh tuple equals current individual role projections; inputs and prior products remain unchanged.
3. Existing eligible and denied/schema/other-format policy variants: preserve the first individual role error or exact current tuple; valid recovery succeeds.
4. Existing request/Core/source/typed/environment drift controls: preserve the first role error in fixed order, including upstream errors before policy refusal; fresh valid changes succeed.
5. Existing unsupported/malformed/reversed/no-clause/direct-return controls: match sequential individual projector errors without changing legacy refusals.
6. Retain whole raw slices and optional-field absence/publication gap through whole-pair equality and existing role assertions; no duplicate literal Kernel/binding/selection matrices.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed composition/role-position/error-order checks run; unaffected heavy participant/name-byte/snapshot-policy/cache/currentness/resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; five whole original pairs and all excluded authority preserved.
