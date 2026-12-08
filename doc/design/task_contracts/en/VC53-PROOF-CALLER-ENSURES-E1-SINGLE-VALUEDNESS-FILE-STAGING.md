# Task VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-STAGING: caller E1 single-valuedness FILE staging

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-STAGING.md).
Status: frozen prerequisite for implementation. Primary owner: mizar-proof witness_store; consumer: existing algorithm tests. Gate tier: full; a new public API fails pattern eligibility.
Owner plan: [Proof](../../mizar-proof/en/00.crate_plan.md). Dependencies: [Draft](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-WITNESS-DRAFT.md), [FILE export](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-EXPORT.md), [reader](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-READER.md).
Authority: [§20.13 E1](../../../spec/en/20.algorithm_and_verification.md#20131-normal-return-relation-and-contracts), [§23.5 artifacts](../../../spec/en/23.package_management_and_build_system.md#235-verifier-artifacts-and-build-output), [Artifact metadata](../../mizar-artifact/en/proof_witness.md#conceptual-shape), [Builtin codec](../../mizar-artifact/en/proof_witness.md#built-in-reference-profile), [staging owner](../../mizar-proof/en/witness_store.md#caller-ensures-e1-single-valuedness-witness-file-staging).
Gap: bounded source_drift/test_gap; genuine caller Draft, FILE read, whole hash and complete Ref exist without a consuming association. No language-intent gap or audit coverage/owner/deferral change.

## Frozen scope and design
Add only `ProofWitnessDraft::stage_source_unary_caller_ensures_e1_single_valuedness_file(self, read: &PublishedArtifactRead, expected: &ProofWitnessRef) -> Result<ProofWitnessStagedRef, String>`. Inline the existing state-staging pattern; the linked owner defines exact guards and updates. No new helper, type, field, constant or public error variant.
Call the caller reader FIRST and preserve its String. Match the supplied Draft against the validated whole reference and entire recovered wire; then call unchanged `stage(self)` exactly once. Change only staged schema/hash/reference and retain all other fields and whole provenance by move. This is an unpublished structural association, not authentication of arbitrary public Draft bytes.
Preserve generic reference-free stage, theorem/state routes, producer authority, raw Open/incomplete/MISS and caller publication refusal. No evidence parsing/replay, Kernel check, I/O, acceptance or language-intent change.
Exclude publication, other roles, complete effective configuration/policy binding, retained-currentness lifecycle, complete collectors/compatibility binding, all-member group acceptance, durable transport authenticated aggregate production and all later authority. Owner-gated scope stays out.
Files: existing Proof witness_store.rs, existing native algorithm test, paired witness_store/plan documents and this contract. No spec, .miz, expectations, trace, AGENTS, protocol or lower-codec edits.

## Test matrix and exit
First confirm unchanged `crates/mizar-test/src/runner/tests/algorithm.rs::unary_caller_ensures_e1_typing_witness_draft_retains_native_capture` passes. Extend that genuine Disk/SnapshotRegistry/Frontend/resolver/lowering fixture; no new fixture, fabricated Accepted/snapshot/token or helper.
1. Every existing successful source/policy row: reader success first, compare all retained staged getters/whole provenance with generic stage, exact FILE1.0 canonical schema/whole hash/complete Ref, repeatability and read/Ref/prior-product purity. Matching alternate safe-path Draft succeeds; crossed genuine path refuses after reader success.
2. Genuine differing policy/source associations and coherently transported identity, fingerprint, full metadata and wire edits: establish reader success before original Draft refuses with exact own mismatch. The existing `00` structural recovery must refuse staging against actual checked wire. Retain original producer/projection/raw/publication controls.
3. Reuse existing malformed FILE, compatibility, hash, complete Ref and nested metadata refusals: stage returns the exact reader String, including with a genuinely mismatching Draft to establish reader-first precedence. Inherit lower exhaustive codec/I/O matrices; do not duplicate them.
4. Snapshot/dependency-only variants preserve actual provenance on staging without currentness claims. Static review covers defensive class/profile/version/canonical/selected-hash guards unavailable through genuine caller producers and unchanged caller publication refusal; no fabricated trusted products to force them.
Cap: existing successful rows and reader cases plus twelve association mutations on one genuine row; extra cases require a named authority clause or frozen criterion. Reuse the existing transport-only closure without adding profile/hash/error-oracle logic.
Independent specification/test-intent/trust review precedes freeze; sufficiency, precision/trust, removable-only volume/scope, source/docs/EN-JA and final quality reviews cover the pair.
Freeze: both lint_policy suites, including link/fragment/volume checks. Implementation: fmt, all-target/all-feature Clippy -D warnings, both lint suites, Proof/VC/Kernel/Artifact owner groups, algorithm/source_algorithm regressions and proof-verification E2E. Changed FILE/hash/reference/association obligations run locally; unchanged heavy participant/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test follows cadence only.
Exit: minimal reviewed association, bounded matrix, passing checks and separate freeze/implementation commits; no acceptance, publication or later-authority credit.
