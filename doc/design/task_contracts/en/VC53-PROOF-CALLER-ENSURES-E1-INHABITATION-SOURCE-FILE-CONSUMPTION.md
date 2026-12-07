# Task VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-SOURCE-FILE-CONSUMPTION: fresh source FILE association

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-SOURCE-FILE-CONSUMPTION.md).
Status: frozen bounded consumer. Tier: full; new public API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [Draft](VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-WITNESS-DRAFT.md), [staging](VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-FILE-STAGING.md). Readiness: genuine producers and native fixture exist.
Authority: [§20.13.1 E1 and §20.13.3](../../../spec/en/20.algorithm_and_verification.md#20131-normal-return-relation-and-contracts), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [§23.5](../../../spec/en/23.package_management_and_build_system.md#235-verifier-artifacts-and-build-output).
Invariants: [Draft](../../mizar-proof/en/status.md#caller-ensures-e1-inhabitation-witness-draft), [staging](../../mizar-proof/en/witness_store.md#caller-ensures-e1-inhabitation-witness-file-staging), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; supplied-Draft staging does not enforce fresh source association. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `consume_source_unary_caller_ensures_e1_inhabitation_witness_file(source, typed, symbols, core, request, policy, snapshot, read, expected)` in Proof status.rs, using existing input types and returning existing `Result<ProofWitnessStagedRef, String>`.
Call unchanged `produce_source_unary_caller_ensures_e1_inhabitation_witness_draft` exactly once with `read.path.as_str()`. Discard only projection/slice; call that fresh Draft's unchanged `stage_source_unary_caller_ensures_e1_inhabitation_file(read, expected)` exactly once and return its result unchanged. Producer authentication/policy/path errors precede reader errors, which precede staging mismatch.
No separate path, parser, re-encoding, extra Kernel check, holder/type/field/helper, lower-stage change or I/O. Inputs and prior products remain immutable.
Claim fresh-source-to-FILE association only; snapshot/dependency provenance remains metadata. Preserve publication gap, raw Open/incomplete/MISS, legacy projections and existing committed reachability. Exclude status eligibility, Driver consumption, complete effective configuration/policy binding, retained-currentness lifecycle, complete collectors/compatibility binding, all-member group acceptance, durable authenticated aggregate transport and owner-gated scope.
Artifacts: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; never edit AGENTS/protocol.

## Test matrix and exit
Cap: four compact families in the [existing genuine native fixture](../../../../crates/mizar-test/src/runner/tests/algorithm.rs); confirm its success before expansion. Reuse real Disk/SnapshotRegistry/Frontend/resolver/lowering and independent oracles; no new fixture/helper or fabricated trusted product.
1. Existing successful source/policy rows: consumer equals independent fresh Draft plus staging, retaining every staged field, whole provenance, complete Ref/FILE hash, repeatability and input/read/Ref/prior-product purity. Alternate safe read path succeeds without a separate path argument.
2. Coherently rehashed arbitrary `00` wire: reader and public supplied-Draft staging succeed, fresh consumer returns exact staging mismatch. Reuse genuine source/policy and identity/metadata mismatch controls; no duplicate codec matrix.
3. Existing source/typed/environment/Core/request and unsupported controls: exact Draft errors precede malformed FILE, denied policy and invalid path. Valid source with denied policy precedes FILE/path; valid source/policy with invalid read path precedes malformed FILE. After producer success malformed FILE/Ref returns exact reader/staging error; restoration succeeds.
4. Genuine snapshot/dependency variants retain fresh whole provenance while matching FILE/wire stays unchanged, without currentness claims. Preserve prior products and later-authority controls.
Reviews: independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality.
Freeze: both lint_policy suites including links/fragments/volume. Implementation: fmt, all-target/all-feature Clippy -D warnings, both lints, Proof/VC/Kernel/Artifact owner groups, algorithm/source_algorithm and short proof-verification E2E. Changed source/FILE association, provenance, policy/path/error obligations run locally; unaffected heavy participant/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test follows cadence only; lane push:no has no full trigger.
Exit: freeze committed first; minimal fresh consumer and bounded matrix pass checks without later-authority credit.
