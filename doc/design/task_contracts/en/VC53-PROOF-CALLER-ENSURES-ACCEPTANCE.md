# Task VC53-PROOF-CALLER-ENSURES-ACCEPTANCE: bounded caller ensures conjunction
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-ACCEPTANCE.md).
Status: frozen bounded composition. Tier: full; a new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [E1 conjunction](VC53-PROOF-CALLER-ENSURES-E1-ACCEPTANCE.md), [native E2](VC53-PROOF-CALLER-E2-NATIVE.md), [native ensures E4](VC53-PROOF-CALLER-ENSURES-E4-NATIVE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1–E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [E1](../../mizar-proof/en/status.md#caller-ensures-e1-conjunction), [E2](../../mizar-proof/en/status.md#native-caller-e2-adoption), [E4](../../mizar-proof/en/status.md#native-caller-e4-adoption); [runner/test design](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; same-input native prerequisites exist without their bounded conjunction. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `accept_source_unary_caller_ensures(source, typed, symbols, core, request, policy) -> Result<bool, String>` in Proof status.rs.
Inline call the unchanged E1 conjunction, then freshly construct/adopt `NativeUnaryCallerE2` via `from_source`/`adopt_original_request`, then freshly construct/adopt `NativeUnaryCallerE4Existential` via `from_source_with_ensures`/`adopt_original_request_with_ensures`. Pass identical six inputs throughout, immediately adopt each new holder, preserve lower errors unchanged, evaluate all unless an error returns, and return the three booleans' conjunction.
Every invocation authenticates and checks supplied current policy anew; prior success grants no authority and currentness remains caller-owned. Preserve original guard/context/schema, fresh binders, caller input and input/product purity.
No new holder, type, field, helper, receipt, storage, identity comparison/prerequisite, symbol, generic status, cache, promotion, publication or owner-gated authority. This is only a bounded boolean conjunction, not whole accepted-definition authority.
No lower-stage production, language-intent, diagnostic, spec/.miz/expectation/trace/audit-status, AGENTS or protocol changes.
Files: Proof status.rs, existing [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs), paired Proof status/plan documents and this contract. Audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: four existing fixture families; confirm genuine same-input E1/E2/E4 success in the existing setup before expansion. No new shared fixture.
1. Genuine rename/trivia/equal-spelling/owner/optional-terminating variants repeatedly succeed, agreeing with independently checked E1/E2/E4 results; preserve input/product purity and later-authority/raw graph boundaries.
2. Eligible policies succeed; empty/FormulaSubstitution-only, missing Builtin, wrong actual schema and other-format compensation retain first E1 typing policy error. Denial after success refuses and eligible recovery succeeds.
3. Complete existing request/Core drift and calibrated foreign/stale/forged source/typed/environment/combined-error matrices retain the first lower error even under denied policy. Authentic changed inputs and equal cloned Core freshly succeed; originals recover.
4. Unsupported/malformed/no-clause/direct-return controls preserve lower producer errors; legacy native/identity/policy and child/direct-return boundaries remain unchanged. No later authority follows.
Reuse existing oracles and [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz); no changed test intent.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed composition/authentication/policy matrices run; unchanged heavy evidence/cache/aggregate-status/edit-versus-clean defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; only original arena-local caller ensures E1/E2/E4 results conjoined under current eligible policy without later authority.
