# Task VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-READER: caller E1 single-valuedness FILE reader

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English. Japanese companion: [../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-READER.md](../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-READER.md).

Status: frozen prerequisite for implementation. Primary owner: mizar-proof witness_store; consumer: existing algorithm tests. Dependency: [E1 single-valuedness FILE export](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-FILE-EXPORT.md). Ready from genuine native transport and existing Artifact codecs. Gate tier: full; a new public reader API fails pattern eligibility.
Owner plan: [Proof](../../mizar-proof/en/00.crate_plan.md).
Authority: [§20.13 E1](../../../spec/en/20.algorithm_and_verification.md#20131-normal-return-relation-and-contracts), [§23.5 artifacts](../../../spec/en/23.package_management_and_build_system.md#235-verifier-artifacts-and-build-output), [Artifact metadata](../../mizar-artifact/en/proof_witness.md#conceptual-shape), [Builtin codec](../../mizar-artifact/en/proof_witness.md#built-in-reference-profile), [canonical transport](../../mizar-artifact/en/store.md#canonical-utf-8-json), [caller FILE profile](../../mizar-proof/en/witness_store.md#caller-ensures-e1-single-valuedness-witness-file-reader).
Gap: bounded source_drift/test_gap; caller FILE export/transport exists but no structural reader. No language-intent gap, external prerequisite or audit coverage/owner change.

## Frozen scope and design
Add only `read_source_unary_caller_ensures_e1_single_valuedness_witness_file(&PublishedArtifactRead, &ProofWitnessRef) -> Result<Vec<u8>, String>` beside existing readers in witness_store.rs. The linked owner profile defines validation order and exact profiles. Inline the existing typing reader pattern; use existing Artifact hash and Builtin reference codecs, with no new helper, type, field, encoder, Ref-only wrapper or production I/O.
Return the entire decoded wire only. Structural success does not authenticate the original obligation or checked evidence and does not grant acceptance, replay, cache, staging or publication authority. Preserve exporter, theorem/state readers and generic reference-free staging.
Exclude staging/publication, other roles, complete effective configuration/policy binding, retained-currentness lifecycle, complete collectors/compatibility binding, all-member group acceptance, durable transport authenticated aggregate production and later authority. Owner-gated scope stays out; raw Open/incomplete/MISS and publication gaps remain.
Files: existing Proof witness_store.rs, native algorithm test, paired witness_store/plan documents and this contract. No spec, .miz, expectation, trace, protocol or AGENTS edits; lower codecs remain unchanged.

## Test matrix and exit
Reuse the single-valuedness block after confirming the unchanged `crates/mizar-test/src/runner/tests/algorithm.rs::unary_caller_ensures_e1_typing_witness_draft_retains_native_capture` succeeds. Extend that genuine Disk/SnapshotRegistry/Frontend/resolver/lowering fixture; preserve its independent FILE/full-metadata/wire, canonical bytes/LF/hash/domain, raw/publication and producer controls. No fabricated Accepted/snapshot or parallel fixture.
1. Each existing successful source/policy row: independently assemble full expected Builtin Ref3 from original identity, actual metadata/path and whole FILE hash; lower codec round-trip first, reader returns entire independently acquired wire. Repeat and input purity; alternate safe path retains bytes.
2. On one genuine row, real canonical transport of mutated FILE values: compatibility before malformed content; non-object, wrong family, missing/unknown/nonstring fields and nonobject metadata; wrong payload family/version; empty/odd/uppercase/nonhex/non-ASCII hex. Refuse safely.
3. Absent/wrong-domain read hash and post-read value mutation refuse. Complete expected Ref mismatch matrix covers schema/status/kind/id/whole fingerprint/path/whole metadata/hash; foreign safe and non-proof paths refuse. Representative malformed nested metadata propagates the exact lower codec String.
4. Coherently rehashed original fingerprint family/version and evidence-version mutations pass the lower structural codec but fail caller profile checks. Coherently transported payload `00`, with matching whole FILE hash and Ref, returns `[0]`; it earns no semantic credit. Existing lower malformed-codec/I/O matrices are inherited.
Cap: existing positive rows plus forty-two negative/recovery mutations on one genuine row (complete Ref metadata matrix, separate hash/value guards and coherent profile/wire controls); extra cases require a named authority clause or frozen criterion. One local transport-only closure is allowed at three or more call sites; it performs no reader/profile/hex/error-oracle logic.
Independent specification/test-intent/trust review precedes freeze; sufficiency, precision/trust, removable-only volume/scope, source/docs/EN-JA consistency and final quality reviews cover the pair.
Freeze: both lint_policy suites including link/fragment/volume checks. Implementation: fmt, all-target/all-feature Clippy with warnings denied, both lint suites, Proof/VC/Kernel/Artifact owner groups, algorithm/source_algorithm regressions and proof-verification E2E. Changed FILE bytes/hash/profile/reference obligations run locally; unchanged heavy participant/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to sealed integration. Full cargo test follows cadence only.
Exit: minimal reviewed reader, complete bounded matrix, passing checks and separate freeze/implementation commits; no later-authority credit.
