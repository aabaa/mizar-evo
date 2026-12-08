# Task VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-WIRE: exact prerequisite wire

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-WIRE.md).
Status: frozen bounded producers. Tier: full; four new public semantic APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [E1/E2 selection](VC53-PROOF-CALLER-ENSURES-E1-E2-SELECTION.md), [E4 checked wire](VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [Proof evidence](../../mizar-proof/en/status.md#checked-caller-ensures-e1-single-valuedness-evidence), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; four existing checkers discard their exact checked bytes. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `produce_source_unary_caller_ensures_e1_typing_checked_wire`, `produce_source_unary_caller_ensures_e1_single_valuedness_checked_wire`, `produce_source_unary_caller_ensures_e1_inhabitation_checked_wire`, and `produce_source_unary_caller_ensures_e2_checked_wire` in Proof status.rs. Each takes `(source, typed, symbols, core, request, policy)` and returns existing `Result<(KernelCheckResult, PolicyDecision, Vec<u8>), String>`.
Move each existing matching checker body unchanged into its producer, returning its actual result, unchanged decision and entire local `bytes` passed to parsing and normal Kernel checking in that call. Preserve authentication, original/processed identity separation, encoding, limits, errors/order and current-policy behavior. No re-encoding, extra checking or detached input.
Each legacy `check_source_unary_caller_ensures_*` delegates exactly once on identical inputs, propagates errors and returns the original pair while discarding bytes. Existing consumers remain unchanged.
No new type, field, helper, adapter, schema, payload profile or metadata. Bytes alone grant no aggregate or whole-algorithm authority. Preserve all five larger deferrals: effective configuration/policy binding; retained-currentness receipts and lifecycle enforcement; complete cache collectors/source-bound compatibility; promotion definition/group association and all-member acceptance; durable transport authenticated aggregate production. Owner-gated scope and all later authority stay excluded.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract pair. Lower-stage production, spec/.miz/expectation/trace, audit coverage/owner/deferral and AGENTS/protocol remain unchanged.

## Test matrix and exit
Cap: four cases across the existing four role evidence fixture families in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs); reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Establish genuine success for all roles before extending controls; no new shared fixture or changed test intent.
1. Genuine ensures caller for every role: exact whole bytes equal independently assembled handoff wire; normal Kernel oracle equals actual result; legacy pair equals producer pair; repeated same-input production is identical. Preserve existing literal Kernel negatives.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and policy matrix: exact wire/Kernel oracle, legacy parity and repeatability; denied format/schema preserve exact errors and valid recovery.
3. Existing request/Core/typed/source/environment and combined-error matrices: preserve exact upstream errors before denied policy; inputs and prior products remain unchanged.
4. Existing malformed/unsupported/no-clause/direct-return controls preserve upstream and legacy refusals; bytes grant no later authority.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed four-role wire/error/policy checks run; unchanged heavy participant/name-byte/snapshot-policy, complete-cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; exact same-call checked wire returned without changing legacy behavior or authority.
