# Task VC53-PROOF-CALLER-ENSURES-E4-CHECKED-HANDOFF: same-call checked handoff
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-CHECKED-HANDOFF.md).
Status: frozen bounded producer. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [same-call metadata](VC53-PROOF-CALLER-ENSURES-E4-METADATA.md), [trusted metadata and wire](VC53-PROOF-CALLER-ENSURES-E4-TRUSTED-METADATA-WIRE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [checked E4](../../mizar-proof/en/status.md#checked-caller-ensures-e4-evidence), [metadata map](../../mizar-proof/en/status.md#source-theorem-reflexivity-metadata-and-checked-wire), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; the genuine checked handoff exists inside the metadata producer but is discarded. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `produce_source_unary_caller_ensures_e4_checked_handoff(source, typed, symbols, core, request, policy)` in Proof status.rs, returning existing `Result<(KernelCheckResult, PolicyDecision, Vec<u8>, Option<KernelAcceptanceMetadata>, VcKernelEvidenceHandoff), String>`.
Move the existing metadata producer body into this same-six-input producer and return its owned genuine handoff after the unchanged result, decision, exact checked wire and optional metadata. Preserve actual parsed schema, metadata guards/field map, policy/error order, original/processed identity and all lower-stage behavior.
The legacy metadata producer delegates exactly once on identical inputs, propagates errors and discards only the handoff. Other legacy producers and trusted binder retain their signatures and behavior. No re-encoding, duplicate checking, detached caller products, new type, field, helper, adapter, schema or payload profile.
Exposing the handoff and its local context supplies no authenticated replay enforcement, currentness evidence/source/configuration binding or live revalidation, complete footprints/cache collectors, promotion, publication, durable transport association or later authority. Owner-gated scope stays out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Lower-stage production, spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: four existing fixture families; reuse genuine setup and independent handoff/wire/Kernel oracle in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs) and the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Confirm genuine success before expanding; no new shared fixture or changed test intent.
1. Genuine ensures caller: whole returned handoff equals independent oracle; its local context agrees with the parse/check context, its processed target remains distinct from original identity, and exact wire/result/decision/metadata match the independent oracle and legacy tuples. Preserve input/prior-product purity and repeatability.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and policy matrix: whole handoff and exact wire remain consistent with independent oracle and current-policy metadata; denied format/schema preserve upstream errors/recovery. Do not fabricate unreachable rejected/None results.
3. Existing request/Core/typed/source/environment and combined-error matrices: exact legacy errors, including before denied policy; prior returned handoff/product purity.
4. Existing malformed/unsupported/no-clause/direct-return controls retain upstream refusals and legacy/later-authority boundaries.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed E4 handoff/wire/error/policy checks run; unaffected heavy evidence participants/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; return the same-call owned checked handoff without changing legacy behavior or authority.
