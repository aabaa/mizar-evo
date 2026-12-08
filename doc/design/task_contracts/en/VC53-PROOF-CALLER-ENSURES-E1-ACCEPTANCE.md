# Task VC53-PROOF-CALLER-ENSURES-E1-ACCEPTANCE: clause-bearing caller E1 conjunction

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-ACCEPTANCE.md).
Status: frozen bounded E1 composition. Tier: full; a new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: native ensures [typing](VC53-PROOF-CALLER-ENSURES-E1-TYPING-NATIVE.md), [single-valuedness](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-NATIVE.md), [inhabitation](VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-NATIVE.md).
Authority: [§§20.1.2, 20.2.6, 20.7.2, 20.13.1 E1/E3](../../../spec/en/20.algorithm_and_verification.md).
Invariants: native [typing](../../mizar-proof/en/status.md#native-caller-e1-typing-adoption), [single-valuedness](../../mizar-proof/en/status.md#native-caller-e1-single-valuedness-adoption), [inhabitation](../../mizar-proof/en/status.md#native-caller-e1-inhabitation-adoption).
Gap: source_drift/test_gap; genuine same-input success of all three native roles exists, but no bounded E1 conjunction API. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `accept_source_unary_caller_ensures_e1(source, typed, symbols, core, request, policy) -> Result<bool, String>` in Proof status.rs.
Inline fresh `from_source_with_ensures` followed immediately by `adopt_original_request_with_ensures` on each existing native holder, in fixed typing, single-valuedness, inhabitation order. Pass identical six inputs throughout; propagate every lower error unchanged. Evaluate all three roles unless an error returns, then return their boolean conjunction.
Use only existing native/association/Kernel/current-policy behavior. Every invocation freshly authenticates and checks under the supplied policy; prior success grants no authority and currentness remains caller-owned. Preserve original guard/context/schema, fresh binders, actual caller input and input/product purity.
No new holder, type, field, helper, receipt, schema storage, identity prerequisite, cross-family identity comparison, detached evidence, symbol introduction or lower-stage changes.
Only the three existing clause-bearing E1 prerequisites are conjoined. Exclude E2/E4 or whole caller acceptance/status, currentness receipts, complete footprints/cache, promotion/publication, later authority and owner-gated scope. No language-intent, diagnostic, spec/.miz/expectation/trace/audit-status, AGENTS or protocol changes.
Files: Proof status.rs, existing [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs), paired Proof status/plan documents and this contract. [Runner design](../../mizar-test/en/harness.md#algorithm--logic) remains test owner; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: four existing ensures fixture families; confirm genuine API success in the existing simultaneous-success setup before expanding. No new shared fixture.
1. Genuine rename/trivia/equal-spelling/owner/optional-terminating variants succeed repeatedly, agreeing with existing independently checked three-role results; input/product purity and later-authority/raw graph boundaries remain unchanged.
2. Existing eligible-policy variants succeed; empty/FormulaSubstitution-only, missing Builtin, wrong actual schema and other-format compensation preserve the first typing policy error. Denial after success refuses; eligible recovery succeeds.
3. Existing complete request/Core drift and calibrated foreign/stale/forged source/typed/environment/combined-error matrices preserve the first lower typing error even under denied policy. Authentic changed inputs and equal cloned Core freshly succeed together; originals recover.
4. Existing unsupported/malformed/no-clause/direct-return controls preserve lower producer errors; legacy native/identity/policy behavior and child/E2/E4/direct-return boundaries remain unchanged. No later authority follows.
Reuse existing oracles and [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz); no changed test intent.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed composition/authentication/policy matrices run; unchanged heavy evidence/cache/aggregate-status/edit-versus-clean defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; conjoin only three original arena-local caller ensures E1 prerequisites under current eligible policy, preserving legacy and later-authority boundaries.
