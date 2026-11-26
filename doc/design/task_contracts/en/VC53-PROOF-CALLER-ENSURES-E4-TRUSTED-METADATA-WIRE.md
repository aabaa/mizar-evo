# Task VC53-PROOF-CALLER-ENSURES-E4-TRUSTED-METADATA-WIRE: same-call trusted metadata and wire
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-TRUSTED-METADATA-WIRE.md).
Status: frozen bounded producer. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [same-call metadata](VC53-PROOF-CALLER-ENSURES-E4-METADATA.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [checked E4](../../mizar-proof/en/status.md#checked-caller-ensures-e4-evidence), [existing binder](../../mizar-proof/en/status.md#source-theorem-trusted-witness-metadata-with-wire), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; same-call E4 metadata and wire exist but no opaque trusted pair producer. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `produce_source_unary_caller_ensures_e4_trusted_metadata_with_wire(source, typed, symbols, core, request, policy)` in Proof status.rs, returning existing `Result<(TrustedKernelWitnessMetadata, Vec<u8>), String>`.
Set `BuiltinDischarge` origin before calling the unchanged same-six-input metadata producer exactly once. Propagate its errors first; require its actual `DischargedBuiltin` decision and `Some` metadata, otherwise return internal `algorithm.proof.invalid_caller_ensures_e4_trusted_metadata`.
Bind that same actual result and metadata through unchanged crate-private `TrustedKernelWitnessMetadata::from_kernel_policy_input` and `KernelPolicyInput::from_kernel_result` with the prior origin; propagate binder errors via Display. Return its exact wire by move, without replay, re-encoding or second checking.
Legacy pair/triple/metadata producers, binder, eligibility/field map, policy/error order, original/processed identity and raw Open/incomplete/cache-miss boundaries remain unchanged. No detached caller result, decision, metadata, wire or trusted marker is accepted; add no type, field, helper, adapter, schema or payload profile.
Exclude replay authenticated handoff/context, currentness evidence/configuration binding and live revalidation, complete footprints/cache collectors, promotion, publication, durable transport association and all later authority. Owner-gated scope stays out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Lower-stage production, spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: four existing fixture families; reuse genuine setup and independent handoff/wire/Kernel oracle in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs) and the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Confirm genuine success before expanding; no new shared fixture or changed test intent.
1. Genuine ensures caller: compare whole kernel_acceptance and trusted_kernel_evidence with independently derived real-result/public-factory values using BuiltinDischarge, plus selected class/origin/hash and exact oracle wire. Preserve legacy tuples, input/prior-product purity and repeatability.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and policy matrix: same trusted fields and exact wire under current policy; denied format/schema preserve upstream errors/recovery. Do not fabricate unreachable rejected/None metadata; review defensive class/None guards statically.
3. Existing request/Core/typed/source/environment and combined-error matrices: exact upstream errors, including before denied policy; prior trusted-product purity.
4. Existing malformed/unsupported/no-clause/direct-return controls retain upstream refusals and legacy/later-authority boundaries.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed E4 trusted/wire/error/policy checks run; unaffected heavy evidence participants/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; same-call opaque trusted metadata and exact wire returned without changing legacy behavior or authority.
