# Task VC53-DRIVER-CURRENT-CALLER-ENSURES-E1-TYPING-FILE-STATUS-CONSUMPTION: current capture E1 typing FILE status
Canonical language: English; [Japanese pointer](../ja/VC53-DRIVER-CURRENT-CALLER-ENSURES-E1-TYPING-FILE-STATUS-CONSUMPTION.md).
Status: frozen bounded consumer. Tier: full; new public API fails pattern eligibility.
Owner: [Driver](../../mizar-driver/en/00.crate_plan.md). Consumer: BuildSession callers.
Dependencies: [E4 current status](VC53-DRIVER-CURRENT-CALLER-ENSURES-E4-FILE-STATUS-CONSUMPTION.md), [Proof E1 typing status](VC53-PROOF-CALLER-ENSURES-E1-TYPING-FILE-STATUS-CONSUMPTION.md). Genuine producers exist.
Authority: [§20.13.1 E1](../../../spec/en/20.algorithm_and_verification.md#20131-contract-axioms), [§20.13.3](../../../spec/en/20.algorithm_and_verification.md#20133-verification-condition-schema), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [§23.5](../../../spec/en/23.package_management_and_build_system.md#235-verifier-artifacts-and-build-output).
Invariants: [capture guards/reconstruction](../../mizar-driver/en/request.md#current-captured-caller-ensures-check), [Proof E1 status](../../mizar-proof/en/status.md#caller-ensures-e1-typing-witness-draft), [native fixture](../../../../crates/mizar-driver/tests/source_load/native_algorithm.rs).
Gap: source_drift/test_gap; Proof E1 typing FILE status lacks current Driver capture association. No language-intent gap or external prerequisite; audit coverage/owner/deferral unchanged.

## Frozen scope and design
Add only `BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status(snapshots, source, policy, read, expected)` with the existing E4 method's input types and allocator bound, returning existing `Result<(ProofStatusProjection, DependencySlice, ProofWitnessStagedRef), String>`.
Follow E4 inline: complete pre/post guards over lifecycle, registry/retained snapshot, request inputs, unique native source and SourceVersion; reconstruct resolved/typed/environment/Core/request from retained native bytes without reload. Call unchanged Proof E1 typing status exactly once on same-call products, supplied policy, retained snapshot, read and Ref. Retain its actual whole tuple or error until final validation; stale capture errors override lower errors.
No staged-only API, lane wrapper, helper, adapter, type, field, lower-stage change, extra Kernel check, codec, I/O or persistent state. One reconstruction and one Proof call per invocation.
Claim only point-current capture association and local E1 typing publication eligibility. Preserve supplied-policy semantics, exact reconstruction/lower errors, raw Open/unknown/IncompleteUncacheable/MISS and reuse metadata. Complete effective configuration/policy binding, retained-currentness lifecycle, complete collectors/compatibility binding, all-member group acceptance, durable transport authenticated aggregate production and later authority remain deferred. Owner-gated scope stays out.
Files: Driver request.rs, existing native_algorithm.rs tests, paired request/plan boundary documents and this contract pair. No spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits. Internal design follows E4 under existing authority; no language-intent change.

## Test matrix and exit
Cap: six compact families using existing native captures/products and transport; establish one genuine Disk E1 FILE/status success before expanding controls. Reuse independent fresh Draft/staging oracles; no fabricated trusted products or new fixture/helper.
1. Genuine Disk/OpenBuffer whole tuple equals independent Draft/staging except the two publication fields; repeatability, raw/MISS/reuse fields, session/input/read/Ref purity and retained bytes after disk edit.
2. Missing/foreign native capture and equal-canonical foreign raw/version replacement refuse before malformed FILE/denied policy; restoration succeeds.
3. Complete snapshot/request association, supersession and cancelled/superseded lifecycle refuse; exercise final guard during work if feasible without a production seam, otherwise review structurally.
4. Coherently rehashed arbitrary FILE is reader-valid and stageable with supplied Draft, but current status returns exact fresh mismatch; genuine restoration succeeds.
5. Denied Builtin/schema policy and malformed FILE/Ref/path preserve exact fresh error order; stale capture wins; restoration succeeds.
6. Malformed/unsupported/imported source preserves reconstruction/lower errors before FILE inspection; original capture remains reusable.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Freeze runs both lint_policy suites including links/fragments/volume. Implementation runs fmt, all-target/all-feature Clippy -D warnings, both lint suites, Driver owner tests, algorithm/source_algorithm regressions and short proof-verification E2E. Changed capture/currentness/status/FILE/policy obligations run locally; unchanged heavy participant/name-byte/snapshot-policy/cache/resolver and aggregate-status matrices defer to Muse sealed integration. Full cargo test only on cadence; bounded lane push:no has no full trigger.
Exit: freeze committed first; genuine Disk setup and minimal reviewed method plus bounded matrix pass required gates without later-authority credit.
