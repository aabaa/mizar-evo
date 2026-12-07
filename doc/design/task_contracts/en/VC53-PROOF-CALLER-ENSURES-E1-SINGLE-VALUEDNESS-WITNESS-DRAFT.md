# Task VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-WITNESS-DRAFT: unpublished caller draft

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-WITNESS-DRAFT.md).
Status: frozen bounded producer. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [metadata](VC53-PROOF-CALLER-ENSURES-E1-E2-METADATA.md), [typing Draft](VC53-PROOF-CALLER-ENSURES-E1-TYPING-WITNESS-DRAFT.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [E1 evidence](../../mizar-proof/en/status.md#checked-caller-ensures-e1-single-valuedness-evidence), [selection/projection](../../mizar-proof/en/status.md#caller-ensures-e1-and-e2-status-projections), [Draft](../../mizar-proof/en/witness_store.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; checked metadata/wire and original projection exist, but no atomic unpublished E1 single-valuedness Draft producer. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `produce_source_unary_caller_ensures_e1_single_valuedness_witness_draft(source, typed, symbols, core, request, policy, snapshot, witness_path)` in Proof status.rs; the last inputs are `&BuildSnapshot` and `&str`. Return existing `Result<(ProofStatusProjection, DependencySlice, ProofWitnessDraft), String>`.
First obtain the authentic ensures association and whole original identity/slice as the existing E1 single-valuedness projector does. Set BuiltinDischarge origin before calling the unchanged six-input metadata producer exactly once; preserve upstream errors. Require actual DischargedBuiltin and Some metadata, otherwise internal `algorithm.proof.invalid_caller_ensures_e1_single_valuedness_witness_draft`; use that error for impossible missing identity/candidate/singleton data.
Inline the existing E1 single-valuedness candidate grammar from all actual checked target sort bytes, trusted candidate factory, selector, singleton merge at the original slice VC and projector against original identity/current policy. Derive selection and trusted metadata from that same actual result/decision; never call the checking selector or projector facade again.
Use existing provenance/schema/binder/Draft constructors and Display errors. Provenance retains supplied snapshot/dependency fingerprints, current policy, selected candidate, Builtin origin, original VC/slice fingerprints, actual checker/evidence versions and accepted result hash. Snapshot provenance is metadata only; accept no currentness claim.
Use producer `mizar-proof/source-unary-caller-ensures-e1-single-valuedness-witness-draft/v1`, canonical-required payload family `mizar-proof/source-unary-caller-ensures-e1-single-valuedness-checked-wire` with actual schema-2 evidence version, and Interface 1.0 `mizar-proof/source-unary-caller-ensures-e1-single-valuedness-original-obligation` with original fingerprint. Move exact checked bytes into Draft; return projection, full raw slice and unpublished Draft atomically. Preserve normal path validation.
No duplicate Kernel check, new holder/helper/encoder/hash implementation, I/O, legacy/lower-stage change or later-authority credit. Exclude other roles, FILE transport, effective configuration/policy binding, retained-currentness lifecycle enforcement, complete cache collectors/compatibility binding, all-member promotion group acceptance and durable transport authenticated aggregate production. Snapshot metadata grants no currentness or publication authority. Owner-gated scope stays out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: three compact families using genuine native snapshot capture and existing caller fixtures/oracles in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs). Establish one native-capture success before expanding cases; no new shared fixture/helper.
1. Genuine caller: independently derive original identity/full slice, legacy projection and metadata/wire; compare every Draft field, provenance/schema, canonical payload hash inputs, exact bytes, original fingerprint and path. Preserve repeatability, inputs/prior products, raw Open/incomplete/cache-miss and publication gap.
2. Rename/trivia/optional-terminating variants and accepted/denied policies: current-policy products and exact upstream errors; snapshot/dependency-only changes affect provenance without asserting currentness or altering checked wire/projection. No fabricated unreachable result/metadata.
3. Existing request/Core/source/typed/environment and malformed/unsupported/no-clause/direct-return controls: exact upstream error before denied policy/invalid path; genuine valid input with invalid path uses existing constructor error. Preserve prior products and legacy behavior.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Run changed draft/provenance/policy/error obligations; defer unaffected heavy participant/name-byte/snapshot-policy, cache/currentness and resolver matrices to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed first; same-call unpublished Draft preserves exact checked wire, original identity, legacy behavior and authority boundaries.
