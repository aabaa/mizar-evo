# Task VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE: exact checked caller wire
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE.md).
Status: frozen bounded producer. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [E4 evidence](VC53-PROOF-CALLER-ENSURES-E4-EVIDENCE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [checked E4](../../mizar-proof/en/status.md#checked-caller-ensures-e4-evidence), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; the existing checker discards its exact checked bytes. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `produce_source_unary_caller_ensures_e4_checked_wire(source, typed, symbols, core, request, policy)` in Proof status.rs, returning existing `Result<(KernelCheckResult, PolicyDecision, Vec<u8>), String>`.
Move the existing E4 checker body unchanged into this same-input producer, returning its actual result, unchanged decision and entire local `bytes` passed to parsing and normal Kernel checking in that call. Preserve authentication, original/processed identity separation, encoding, limits, error strings/order and current-policy behavior. No re-encoding, extra checking or detached input.
The legacy `check_source_unary_caller_ensures_e4` delegates exactly once on identical inputs, propagates errors and returns the original pair while discarding bytes. Existing consumers remain unchanged.
No new type, field, helper, adapter, schema or payload profile. Bytes alone grant no replay, currentness receipt/live revalidation, complete footprint/cache collector, promotion, publication, durable transport association or later authority; owner-gated scope stays excluded.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Lower-stage production, spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: four existing fixture families; reuse existing setup and independent wire/Kernel oracle in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs) and the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Establish genuine success before expansion; no new shared fixture or changed test intent.
1. Genuine ensures caller: exact whole bytes equal independently assembled handoff wire; normal Kernel oracle equals actual result; legacy pair equals producer pair. Repeated same-input production is identical; existing wrong equality/variable/reflexivity/context/target controls remain.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and current-policy matrix: preserve actual result and unchanged decision, exact legacy parity and repeatability; denied format/schema retain exact errors and recovery.
3. Existing request/Core/typed/source/environment and combined-error matrices: producer preserves exact upstream errors, including before denied policy; input/prior-product purity holds.
4. Existing malformed/unsupported/no-clause/direct-return controls retain upstream refusals and legacy authority boundaries; no later authority follows from bytes.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed E4 wire/error/policy checks run; unaffected heavy evidence participants/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; exact same-call checked wire is returned without changing legacy behavior or authority.
