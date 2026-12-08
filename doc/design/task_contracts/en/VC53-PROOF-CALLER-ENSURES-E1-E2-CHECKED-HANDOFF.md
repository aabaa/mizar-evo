# Task VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-HANDOFF: same-call checked handoffs

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-HANDOFF.md).
Status: frozen bounded producers. Tier: full; four new public semantic APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [same-call metadata](VC53-PROOF-CALLER-ENSURES-E1-E2-METADATA.md), [trusted metadata and wire](VC53-PROOF-CALLER-ENSURES-E1-E2-TRUSTED-METADATA-WIRE.md), [E4 handoff](VC53-PROOF-CALLER-ENSURES-E4-CHECKED-HANDOFF.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [Proof evidence](../../mizar-proof/en/status.md#checked-caller-ensures-e1-single-valuedness-evidence), [metadata map](../../mizar-proof/en/status.md#source-theorem-reflexivity-metadata-and-checked-wire), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; each genuine checked handoff exists inside its metadata producer but is discarded. No language-intent gap or external prerequisite.

## Frozen scope and design
Add `produce_source_unary_caller_ensures_e1_typing_checked_handoff`, `produce_source_unary_caller_ensures_e1_single_valuedness_checked_handoff`, `produce_source_unary_caller_ensures_e1_inhabitation_checked_handoff`, and `produce_source_unary_caller_ensures_e2_checked_handoff` in Proof status.rs. Each takes `(source, typed, symbols, core, request, policy)` and returns existing `Result<(KernelCheckResult, PolicyDecision, Vec<u8>, Option<KernelAcceptanceMetadata>, VcKernelEvidenceHandoff), String>`.
Move each unchanged metadata body into its producer and return its owned genuine handoff as the fifth value. Preserve actual parsed schema, metadata guards/field map, policy/error order, exact checked wire, original/processed identity and lower-stage behavior.
Each legacy metadata producer delegates exactly once on identical inputs, propagates errors and discards only the handoff. Other legacy producers and trusted binder retain signatures and behavior. No re-encoding, duplicate checking, detached caller products, new type, field, helper, adapter, schema or payload profile.
Handoff/local-context exposure supplies no replay enforcement, aggregate/whole-algorithm authority, drafts or later authority. Exclude all five larger gaps: effective configuration/policy binding; retained-currentness receipts/lifecycle; complete cache collectors/source-bound compatibility; promotion definition/group association/all-member acceptance; durable transport authenticated aggregate production. Mixed-group specification issues and owner-gated SMT work stay out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract pair. Lower-stage production, spec/.miz/expectation/trace, audit coverage/owner/deferral and AGENTS/protocol remain unchanged.

## Test matrix and exit
Cap: four existing role fixture families in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs), reusing the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Confirm genuine success for all roles before extending controls; no new shared fixture or changed test intent.
1. Genuine ensures caller per role: whole handoff equals independent oracle, local context agrees with parse/check context, processed target remains distinct from original identity; exact wire/result/decision/metadata match independent oracle and legacy tuples. Preserve repetition and input/prior-product purity.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and policy matrix: whole handoff/exact wire agree with oracle and current-policy metadata; denied format/schema preserve upstream errors/recovery. Do not fabricate unreachable rejected/None results.
3. Existing request/Core/typed/source/environment and combined-error matrices: exact legacy errors, including before denied policy; prior returned handoff/product purity.
4. Existing malformed/unsupported/no-clause/direct-return controls retain upstream refusals and legacy/later-authority boundaries.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed four-role handoff/wire/error/policy checks run; unchanged heavy participants/name-byte/snapshot-policy, complete-cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; return same-call owned checked handoffs without changing legacy behavior or authority.
