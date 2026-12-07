# Task VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-NATIVE: clause-bearing caller single-valuedness native adoption

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-NATIVE.md).
Status: frozen bounded native adoption. Tier: full; new public semantic APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [ensures single-valuedness consumer](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-POLICY.md), [existing native holder](VC53-PROOF-CALLER-E1-SINGLE-VALUEDNESS-NATIVE.md).
Authority: [§§20.1.2, 20.2.6, 20.7.2, 20.13.1 E1/E3](../../../spec/en/20.algorithm_and_verification.md).
Invariants: [native single-valuedness adoption](../../mizar-proof/en/status.md#native-caller-e1-single-valuedness-adoption), [single-valuedness association](../../mizar-proof/en/status.md#arena-local-caller-e1-single-valuedness-association), [current-policy consumer](../../mizar-proof/en/status.md#caller-e1-single-valuedness-current-policy-consumption).
Gap: source_drift/test_gap; authenticated ensures single-valuedness and current-policy consumption exist without bounded native composition. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `NativeUnaryCallerE1SingleValuedness::from_source_with_ensures(source, typed, symbols, core, request, policy) -> Result<Self, String>` and `adopt_original_request_with_ensures` with the same six inputs and `Result<bool, String>`.
Construction calls unchanged `consume_source_unary_caller_ensures_e1_single_valuedness` exactly once on identical inputs, preserving errors; discard only the fingerprint and retain the whole association in the existing field.
Adoption FIRST calls unchanged association `matches_source_with_ensures`, preserving authentication errors before whole-request/tuple and pointer-identical Core mismatch returns false, including under denied policy. On a match freshly call the same ensures consumer once on identical inputs under supplied current policy, preserving upstream errors and `algorithm.proof.unary_caller_e1_single_valuedness_policy_rejected`, then return true for only the original single-valuedness sub-obligation.
Every adoption reevaluates policy; previous success grants no authority. The additional Kernel check avoids schema storage or stamping. Preserve the original guard/context/schema, fresh binder and actual caller input; currentness remains caller-owned. Equal cloned Core refuses old holder; fresh construction adopts its own arena.
Legacy constructors/rechecks/adoption, passive/native identity and legacy policy consumption remain unchanged and refuse caller ensures, including identity on the new holder. No identity prerequisite, new type, field, helper, fixture, copied payload, storage or detached construction.
Exclude lower-stage production, typing, E2/E4 changes, whole acceptance/status, currentness receipts, complete footprints/cache, promotion/publication, later authority and owner-gated scope. No language-intent, diagnostic, spec/.miz/expectation/trace/audit-status, AGENTS or protocol changes.
Files: Proof status.rs, existing [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs), paired Proof status/plan documents and this contract. [Runner design](../../mizar-test/en/harness.md#algorithm--logic) remains test owner; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: four existing ensures fixture families; establish genuine successful construction/adoption before expanding. No new shared fixture.
1. Existing rename/trivia/equal-spelling/owner/optional-terminating variants construct/adopt repeatedly; retain independent whole request/tuple/Kernel, original guard/schema/fresh-binder/actual-input and purity oracles. Legacy adoption/identity refuse the new holder.
2. Eligible policies construct/adopt; empty/FormulaSubstitution-only, missing Builtin, wrong actual schema and other-format compensation refuse with the existing single-valuedness policy error. Earlier success cannot authorize denied policy; eligible recovery succeeds.
3. Existing complete request/Core drift and calibrated foreign/stale/forged source/typed/environment/combined-error matrices preserve exact upstream errors before mismatch before denied policy. Authentic changed inputs construct/adopt together; old holder refuses them and equal cloned Core after authentication; fresh cloned-Core holder succeeds; original recovers.
4. Existing unsupported/malformed/no-clause/direct-return controls preserve producer refusals; legacy clause-bearing identity/policy/native, child/E4/inhabitation/direct-return and raw unknown/incomplete/cache-miss boundaries remain; no-clause successes stay unchanged. No later authority follows.
Reuse existing oracles and [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz); no changed test intent.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed adoption/authentication/policy matrices run; unchanged heavy evidence/cache/aggregate-acceptance/edit-versus-clean defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; adopt only original arena-local caller single-valuedness under current eligible policy, preserving legacy and later-authority boundaries.
