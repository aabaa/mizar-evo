# Task VC53-PROOF-CALLER-ENSURES-E1-E2-METADATA: same-call prerequisite metadata

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-E2-METADATA.md).
Status: frozen bounded producers. Tier: full; four new public semantic APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [checked wire](VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-WIRE.md), [E4 metadata](VC53-PROOF-CALLER-ENSURES-E4-METADATA.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [Proof evidence](../../mizar-proof/en/status.md#checked-caller-ensures-e1-single-valuedness-evidence), [metadata map](../../mizar-proof/en/status.md#source-theorem-reflexivity-metadata-and-checked-wire), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; four checked-wire producers retain genuine metadata inputs but expose no metadata. No language-intent gap or external prerequisite.

## Frozen scope and design
Add `produce_source_unary_caller_ensures_e1_typing_metadata`, `produce_source_unary_caller_ensures_e1_single_valuedness_metadata`, `produce_source_unary_caller_ensures_e1_inhabitation_metadata`, and `produce_source_unary_caller_ensures_e2_metadata` in Proof status.rs. Each takes `(source, typed, symbols, core, request, policy)` and returns existing `Result<(KernelCheckResult, PolicyDecision, Vec<u8>, Option<KernelAcceptanceMetadata>), String>`.
Move each checked-wire body into its metadata producer, retaining its actual result, unchanged decision and entire exact parsed/checked wire. Derive optional metadata only from the same-call genuine handoff, parsed evidence, actual result and supplied policy, using E4's guarded field map. Share the map privately across the four real call sites; no new public type, field, adapter, schema or payload profile.
Require actual DischargedBuiltin, Accepted, untainted ProofObligation, AssertFalseForRefutation, a real accepted evidence hash and successful local component hashes for Some; otherwise None without changing errors or decision. Use explicit BuiltinDischarge origin, actual parsed evidence version, current policy/configured checker version, canonical processed handoff target and existing component/accepted-result hash families. Keep formula_context_hash None and original/processed identity separation.
Each triple producer delegates exactly once on identical inputs, propagates errors and discards only metadata; legacy pairs remain unchanged. Preserve authentication, encoding, limits, errors/order and policy behavior. No replay, re-encoding, second checking or detached caller metadata.
Exclude trusted markers, handoff exposure, drafts, aggregate/whole-algorithm authority and later authority. Preserve all five larger deferrals: effective configuration/policy binding; retained-currentness receipts/lifecycle; complete cache collectors/source-bound compatibility; promotion definition/group association/all-member acceptance; durable transport authenticated aggregate production. Owner-gated scope stays out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract pair. Lower-stage production, spec/.miz/expectation/trace, audit coverage/owner/deferral and AGENTS/protocol remain unchanged.

## Test matrix and exit
Cap: four cases across the existing four role evidence fixture families in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs); reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Establish genuine success for all roles before extending controls; no new shared fixture or changed test intent.
1. Genuine ensures caller for every role: whole metadata equals independently derived guarded field map using oracle handoff/parsed evidence/real Kernel result/current policy; schema equals actual parsed version; target is processed and distinct from original. Whole wire/result/decision equal independent oracle and legacy triple/pair; repetition and input/prior-product purity hold.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and policy matrix: exact oracle/parity/repeatability; metadata reflects current policy; denied format/schema preserve exact errors/recovery. Do not fabricate unreachable rejected/None results.
3. Existing request/Core/typed/source/environment and combined-error matrices: preserve exact upstream errors before denied policy and prior-product purity.
4. Existing malformed/unsupported/no-clause/direct-return controls retain upstream/legacy refusals and later-authority boundaries.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed four-role metadata/wire/error/policy checks run; unchanged heavy participants/name-byte/snapshot-policy, complete-cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine same-call plain optional metadata without changing legacy behavior or authority.
