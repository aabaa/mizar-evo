# Task VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-NATIVE-IDENTITY: native clause-bearing caller single-valuedness identity

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-NATIVE-IDENTITY.md).
Status: frozen bounded identity. Tier: full; new public API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [ensures adoption](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-NATIVE.md), [passive ensures identity](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-IDENTITY.md).
Authority: [§20.1.2, §20.2.6, §20.4.1, §20.7.2, §20.13.1 E1](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [native adoption](../../mizar-proof/en/status.md#native-caller-e1-single-valuedness-adoption), [whole association](../../mizar-proof/en/status.md#arena-local-caller-e1-single-valuedness-association), [runner owner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; ensures adoption and passive identity exist without their native identity composition. No language-intent gap or external prerequisite.

## Frozen scope
Add only `NativeUnaryCallerE1SingleValuedness::obligation_identity_with_ensures(source, typed, symbols, core, request, policy)` returning `Result<Option<(ProofObligationIdentity, DependencySlice)>, String>`. FIRST call unchanged `adopt_original_request_with_ensures` once on identical six inputs; propagate errors and return None on false. On true return the retained association's unchanged `obligation_identity_with_ensures` on identical five source inputs, preserving every identity and whole raw-slice field.
Authentication precedes whole-request/descriptor/exact-arena mismatch, then current-policy refusal. Earlier success grants no authority; currentness remains caller-owned. Canonical equality across arenas grants no association or adoption.
No new producers, fields, helpers, fixtures or lower-stage production changes. Preserve all legacy APIs/refusals, child/direct-return controls and raw Open/unknown/IncompleteUncacheable/cache-miss boundaries. Exclude other E1/E2/E4 identities, whole acceptance/status, currentness receipts, complete footprints/cache, promotion/publication, broader profiles and owner-gated scope.
Files: Proof status.rs, existing runner/tests/algorithm.rs, paired Proof status/plan documents and this contract. No language intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol changes; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: four existing ensures fixture families; pass one genuine native identity setup before expansion, without new shared fixtures. Reuse independent whole-tuple oracles and the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz); no changed test intent.
1. Existing genuine rename/trivia/equal-spelling/owner/terminating variants: compare native identity and whole slice with independently verified passive tuples; repeat/purity, eligible policies, denied formats/schema and valid recovery. Passive identity remains policy-independent; legacy identity still refuses.
2. Existing complete request/Core drift and calibrated source/typed/environment/combined-error matrices: exact upstream errors before denied policy; authenticated cross-source or cloned-arena mismatch returns None, fresh own-arena holders succeed.
3. Existing unsupported/malformed clauses: exact upstream errors remain ahead of policy; prior genuine identity recovers unchanged.
4. Existing no-clause/direct-return controls: preserve ensures refusals, legacy successes and raw-state/later-authority boundaries.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed identity/policy/authentication matrices run; unaffected heavy evidence/cache/aggregate-status/edit-versus-clean obligations defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; native identity follows unchanged ensures adoption under current policy and preserves excluded authority.
