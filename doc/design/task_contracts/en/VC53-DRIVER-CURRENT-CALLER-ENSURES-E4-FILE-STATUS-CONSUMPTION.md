# Task VC53-DRIVER-CURRENT-CALLER-ENSURES-E4-FILE-STATUS-CONSUMPTION: current capture E4 status
Canonical language: English; [Japanese pointer](../ja/VC53-DRIVER-CURRENT-CALLER-ENSURES-E4-FILE-STATUS-CONSUMPTION.md).
Status: frozen bounded consumer. Tier: full; new semantic-authority public API fails pattern eligibility.
Owner: [Driver](../../mizar-driver/en/00.crate_plan.md). Consumer: BuildSession callers.
Dependencies: [current FILE consumer](VC53-DRIVER-CURRENT-CALLER-ENSURES-E4-FILE-CONSUMPTION.md), [Proof status facade](VC53-PROOF-CALLER-ENSURES-E4-FILE-STATUS-CONSUMPTION.md).
Authority: [§20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md#20131-normal-return-relation-and-contracts), [§20.13.3](../../../spec/en/20.algorithm_and_verification.md#20133-verification-condition-schema), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [§23.5](../../../spec/en/23.package_management_and_build_system.md#235-verifier-artifacts-and-build-output).
Invariants: [current capture guards](../../mizar-driver/en/request.md#current-captured-caller-ensures-check), [Proof status](../../mizar-proof/en/status.md#caller-ensures-e4-witness-draft); [genuine fixture](../../../../crates/mizar-driver/tests/source_load/native_algorithm.rs).
Gap: source_drift/test_gap; the current FILE consumer discards the actual projection and whole slice. No language-intent gap or external prerequisite.

## Frozen scope and design
Add `BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status` with the existing current FILE consumer's inputs and allocator bound, returning existing `Result<(ProofStatusProjection, DependencySlice, ProofWitnessStagedRef), String>`.
Move the existing reconstruction and complete pre/post capture guards into this method unchanged. Call the unchanged Proof status facade exactly once on same-call reconstructed resolved/typed/environment/Core/request inputs, supplied policy, retained snapshot, read and Ref. Retain its actual whole tuple through the final guard, including when the lower call failed; stale capture errors override lower errors. Never reload source or accept supplied trusted products.
Preserve the staged-only API by compatibility delegation to this method and selecting the staged reference. One reconstruction and one Proof facade call per API invocation; no duplicate lower check, holder, helper, adapter, type, field, codec, I/O or persistent state.
Claim only point-current capture association and local E4 publication eligibility. Preserve raw Open/unknown/IncompleteUncacheable/MISS and reuse metadata. Effective configuration-to-policy binding, retained currentness receipts, complete cache collectors/compatibility binding, whole-algorithm promotion, durable transport authenticated aggregate production and later authority remain deferred. Owner-gated scope stays out.
Files: Driver request.rs, existing Driver tests, paired request/plan boundary documentation and this contract pair. Spec/.miz/expectation/trace/audit ownership and deferrals remain unchanged; no AGENTS/protocol edits. Internal design is compatibility delegation under existing authority, not a language-intent change.

## Test matrix and exit
Cap: six compact families extending existing Driver controls; establish genuine Disk status success before writing further cases. Reuse native captures and independent fresh Draft/staging oracles, without fabricated trusted products or a new fixture/helper.
1. Genuine Disk/OpenBuffer whole-tuple equality to independent fresh Draft/staging, except the two specified publication fields; staged compatibility, boolean results, repeatability, input/read/Ref/session purity and retained bytes after disk edit.
2. Missing/foreign native capture and equal-canonical foreign raw/version replacement refuse before malformed FILE/denied policy; restoration succeeds.
3. Complete snapshot/request association, supersession and cancelled/superseded lifecycle refuse; reuse protected controls and exercise final guard during work if feasible without a production seam.
4. Coherently rehashed arbitrary FILE remains reader-valid and stageable with supplied Draft, but current status returns exact fresh mismatch; genuine restoration succeeds.
5. Denied Builtin/schema policy and malformed FILE/Ref/path retain exact fresh error order; stale capture wins over lower errors; restoration succeeds.
6. Malformed/unsupported/imported source preserves reconstruction/lower errors before FILE inspection; original capture remains reusable.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Freeze runs both lint_policy suites including links/fragments/volume. Implementation runs fmt, all-target/all-feature Clippy -D warnings, both lint suites, Driver owner tests, algorithm/source_algorithm regressions and short proof-verification E2E. Changed capture/currentness/status/FILE/policy obligations run locally; unchanged heavy participant/name-byte/snapshot-policy/cache/resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; bounded lane push:no has no full trigger.
Exit: freeze committed first; genuine Disk setup and minimal bounded consumer plus required gates pass without later-authority credit.
