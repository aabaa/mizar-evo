# Task VC53-PROOF-CALLER-ENSURES-E4-STATUS: caller existential status
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-STATUS.md).
Status: frozen bounded projection. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [E4 selection](VC53-PROOF-CALLER-ENSURES-E4-SELECTION.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [association](../../mizar-proof/en/status.md#arena-local-caller-e4-association), [selection](../../mizar-proof/en/status.md#caller-ensures-e4-selection), [projector](../../mizar-proof/en/status.md), [merger](../../mizar-proof/en/selection.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; actual E4 selection lacks a source-bound status facade. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `project_source_unary_caller_ensures_e4_status(source, typed, symbols, core, request, policy)` in Proof status.rs, returning existing `Result<(ProofStatusProjection, DependencySlice), String>`.
First construct unchanged `SourceUnaryCallerE4Association::from_source_with_ensures` on the five source inputs, then obtain its unchanged `obligation_identity_with_ensures` on identical inputs. Preserve upstream errors; None fails with internal `algorithm.proof.invalid_caller_ensures_e4_status`.
Call unchanged E4 selector exactly once on the same six inputs after original identity succeeds, preserving errors. Add no duplicate authentication beyond these existing composition steps, no policy gate, lowering, Kernel check or candidate construction.
Merge empty portfolio and exactly one `VcProofSelection::new(slice.vc(), selection)` in the Builtin stream through unchanged `merge_artifact_proof_selections`. Preserve Display errors; require one output using the same internal status error.
Pass actual merged selection, cloned current policy and actual original identity into unchanged `ProofStatusProjectionInput::new`/`project_status`; preserve Display errors. Use no optional setters. Return whole actual projection/full untouched original slice atomically.
Keep processed evidence target distinct from original identity; no forged rebinding. Genuine output retains internal Accepted/Builtin and `ExternalDependencyGap(DischargedBuiltinWitnessUnsupported)`, absent optional metadata/witness/compatibility/discharge data, and raw Open/unknown/IncompleteUncacheable/cache-miss slice states.
This grants only existing E4 projection data, not whole-algorithm acceptance. Exclude other role facades/aggregation, currentness binding/revalidation, footprints/cache collectors, promotion, publication, durable storage, later authority and owner-gated scope.
No new type, field, holder, helper or parallel representation. Lower-stage producers, selector, merger and projector remain unchanged.
Files: Proof status.rs and paired status/plan documents, existing algorithm regressions, this contract pair. No spec/.miz/expectation/trace/audit-status, public diagnostics, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases in existing algorithm regressions. Extend genuine existing fixtures; confirm one genuine facade call before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) and authentic lowering.
1. Genuine source: independent association/original identity/full slice, actual selector, singleton Builtin merge and projector oracle equal whole pair; processed/original identities remain distinct, current policy and absent optional metadata are exact.
2. Repeat, cloned arenas and existing rename/trivia/equal-spelling/owner/terminating variants: fresh whole projections follow independent pipeline; inputs, original raw tuple/slice and prior products remain unchanged.
3. Eligible policy variants match current projection; denied Builtin, wrong schema and other-format compensation preserve actual selector refusal after identity; recovery succeeds.
4. Existing complete request/Core drift and foreign/stale/forged source/typed/environment controls: actual association/identity errors precede denied policy; fresh valid changes succeed.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve actual upstream and legacy refusals.
6. Raw slice remains Open with nonempty entries/unknowns, IncompleteUncacheable, requires_cache_miss and no reuse authority; Builtin publication gap and None optional fields persist. Existing literal Kernel/binding/selection negatives remain passing without duplicate low-level matrices.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed projection/merge/identity/error-order obligations run; unchanged heavy participant/name-byte/snapshot-policy/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; whole original slice and all excluded authority preserved.
