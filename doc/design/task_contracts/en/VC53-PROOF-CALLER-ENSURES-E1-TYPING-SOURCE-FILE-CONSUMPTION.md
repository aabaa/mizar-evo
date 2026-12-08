# Task VC53-PROOF-CALLER-ENSURES-E1-TYPING-SOURCE-FILE-CONSUMPTION: fresh source FILE association

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-TYPING-SOURCE-FILE-CONSUMPTION.md).
Status: frozen bounded consumer. Tier: full; new public API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [Draft](VC53-PROOF-CALLER-ENSURES-E1-TYPING-WITNESS-DRAFT.md), [FILE staging](VC53-PROOF-CALLER-ENSURES-E1-TYPING-FILE-STAGING.md). Readiness: genuine producers and native fixture exist.
Authority: [§20.13.1 E1 and §20.13.3](../../../spec/en/20.algorithm_and_verification.md#20131-normal-return-relation-and-contracts), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [§23.5](../../../spec/en/23.package_management_and_build_system.md#235-verifier-artifacts-and-build-output).
Invariants: [Draft](../../mizar-proof/en/status.md#caller-ensures-e1-typing-witness-draft), [staging](../../mizar-proof/en/witness_store.md#caller-ensures-e1-typing-witness-file-staging), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; structural staging accepts supplied Drafts without enforcing fresh source association. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `consume_source_unary_caller_ensures_e1_typing_witness_file(source, typed, symbols, core, request, policy, snapshot, read, expected)` in Proof status.rs. Use the existing six source/policy input types plus `&BuildSnapshot`, `&PublishedArtifactRead`, `&ProofWitnessRef`; return existing `Result<ProofWitnessStagedRef, String>`.
Call unchanged `produce_source_unary_caller_ensures_e1_typing_witness_draft` exactly once with those inputs and `read.path.as_str()`. Propagate all producer errors, including path validation, before FILE inspection. Discard only projection/slice; call the fresh Draft's unchanged `stage_source_unary_caller_ensures_e1_typing_file(read, expected)` exactly once and return its result unchanged. Thus producer authentication/policy/path errors precede reader errors, which precede staging mismatch.
No separate path input, parser, re-encoding, duplicate Kernel check, new holder/type/field/helper, lower-stage change or I/O. Inputs and prior products remain immutable.
Claim only fresh-source-to-FILE association; snapshot/dependency provenance is metadata. Preserve raw Open/incomplete/MISS, legacy projections and publication boundaries. Retained currentness/configuration binding, live validation, complete cache collectors, whole-algorithm promotion, durable transport authenticated association and status eligibility, Driver consumption and all later authority remain deferred; owner-gated scope stays out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: four compact families in the existing [native E1 typing caller fixture](../../../../crates/mizar-test/src/runner/tests/algorithm.rs); confirm one existing genuine success before expansion. Reuse Disk/SnapshotRegistry/Frontend/resolver/lowering, transport and independent oracles; no shared fixture/helper or fabricated trusted products.
1. Existing successful source/policy rows: consumer equals independent fresh Draft plus staging, retaining every staged field/whole provenance, complete Ref/FILE hash, repeatability and input/read/Ref/prior-product purity. Alternate safe read path succeeds without a separate path argument.
2. Reuse coherently rehashed arbitrary `00` wire: reader succeeds and a public supplied Draft can structurally stage it, but fresh consumer returns exact staging mismatch. Reuse genuine source/policy and identity/metadata mismatches; no duplicate codec matrix.
3. Existing source/typed/environment/Core/request and unsupported controls: exact Draft producer errors precede malformed FILE, denied policy and invalid path. Valid source with denied policy precedes malformed FILE/path; valid source/policy with invalid read path precedes malformed FILE. After producer success, malformed FILE/Ref returns exact staging/reader error; restoration succeeds.
4. Existing genuine snapshot/dependency variants retain fresh whole provenance while matching FILE/wire remains unchanged, without currentness claims. Preserve prior products and later-authority controls.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Freeze runs both lint_policy/link/fragment/volume suites. Implementation runs fmt, all-target/all-feature Clippy -D warnings, both lint suites, Proof/VC/Kernel/Artifact owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed source/FILE association, provenance, policy/path/error obligations run locally; unaffected heavy participant/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed first; minimal fresh consumer and bounded matrix pass checks without later-authority credit.
