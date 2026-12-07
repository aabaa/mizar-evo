# Task VC53-PROOF-CALLER-ENSURES-E1-E2-STATUS: caller prerequisite status

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-E2-STATUS.md).
Status: frozen bounded projections. Tier: full; four new public semantic APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [E1/E2 selection](VC53-PROOF-CALLER-ENSURES-E1-E2-SELECTION.md) and [E4 status composition](VC53-PROOF-CALLER-ENSURES-E4-STATUS.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2/E3](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [associations and identities](../../mizar-proof/en/status.md), [E4 composition](../../mizar-proof/en/status.md#caller-ensures-e4-status-projection), [merger](../../mizar-proof/en/selection.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; four genuine selected roles lack source-bound status facades. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `project_source_unary_caller_ensures_e1_typing_status`, `project_source_unary_caller_ensures_e1_single_valuedness_status`, `project_source_unary_caller_ensures_e1_inhabitation_status`, and `project_source_unary_caller_ensures_e2_status` in Proof status.rs. Each takes `(source, typed, symbols, core, request, policy)` and returns existing `Result<(ProofStatusProjection, DependencySlice), String>`.
Each E1 facade first constructs its matching unchanged `SourceUnaryCallerE1*Association::from_source_with_ensures`, then obtains `obligation_identity_with_ensures` on identical five source inputs. E2 uses unchanged `SourceUnaryCallerE2Association::from_source` and ordinary `obligation_identity`. Preserve upstream errors; None fails with internal role-specific `algorithm.proof.invalid_caller_ensures_{e1_typing,e1_single_valuedness,e1_inhabitation,e2}_status`.
Then call the matching unchanged ensures selector exactly once on the same six inputs, preserving errors. Inline unchanged E4 composition: empty portfolio and exactly one `VcProofSelection::new(slice.vc(), selection)` in Builtin stream through unchanged `merge_artifact_proof_selections`; preserve Display errors and require one output using the same internal error.
Pass actual merged selection, cloned current policy and actual original identity through unchanged `ProofStatusProjectionInput::new`/`project_status`, preserving Display errors and using no optional setters. Return whole actual projection/full untouched original slice atomically.
Processed evidence stays distinct from original identity; no rebinding. Preserve internal Accepted/Builtin, `ExternalDependencyGap(DischargedBuiltinWitnessUnsupported)`, absent optional metadata/witness/compatibility/discharge data, and raw Open/unknown/IncompleteUncacheable/cache-miss states. Inputs, prior products and legacy refusals remain unchanged.
Each facade grants only its role's projection data. Aggregate status requires distinct role association because local VcId(0) selections collide; exclude aggregation and whole-algorithm acceptance. Also exclude receipts/currentness/live revalidation, footprints/cache collectors, promotion, publication, durable transport association, later authority and owner-gated scope.
No new type, field, holder, helper, duplicate authentication, lowering, Kernel check or candidate construction. Lower-stage producers, identities, selectors, merger and projector remain unchanged.
Files: Proof status.rs, paired status/plan documents, existing algorithm regressions and this contract pair. No spec/.miz/expectation/trace/audit-status, diagnostics, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases covering all four roles through existing fixture families and matrices, without duplicate low-level matrices or new shared fixtures. Confirm one genuine four-role projection setup before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz).
1. Genuine source: independent association/original identity/full slice, actual selector, singleton Builtin merge and projector oracle equal whole pair for each role; processed/original identities stay distinct, current policy and absent optional metadata are exact.
2. Repeat, cloned arenas and existing rename/trivia/equal-spelling/owner/terminating variants: fresh whole projections follow independent pipelines; inputs, original raw tuples/slices and prior products remain unchanged.
3. Eligible policies match current projection; denied Builtin, wrong schema and other-format compensation preserve matching selector refusal after identity; recovery succeeds.
4. Existing complete request/Core drift and foreign/stale/forged source/typed/environment controls: actual association/identity errors precede denied policy; fresh valid changes succeed.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve upstream and legacy refusals.
6. Original full slices retain Open, nonempty entries/unknowns, IncompleteUncacheable, requires_cache_miss and no reuse authority; Builtin publication gap and None optional fields persist. Existing literal Kernel/binding/selection negatives remain passing.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed projection/merge/identity/error-order obligations run; unchanged heavy participant/name-byte/snapshot-policy/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; whole original slices and all excluded authority preserved.
