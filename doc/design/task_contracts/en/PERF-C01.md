# Task PERF-C01: Captured SourceLoad/Frontend workers
Canonical language: English; [Japanese pointer](../ja/PERF-C01.md).

Status: frozen bounded first slice. Primary owner: [mizar-build](../../mizar-build/en/00.crate_plan.md); consumer/co-owner: [mizar-driver](../../mizar-driver/en/00.crate_plan.md).
Purpose: execute independent captured module services concurrently and release a completed module's Frontend without waiting for an unrelated SourceLoad.
Dependencies: PERF-A01, PERF-B02 and genuine Step 6 SourceLoad/Frontend producers; these exist. Broader semantic/VC workers and PERF-C03 remain deferred.
Gate tier: full; actual execution and a public scheduling seam change behavior.

## Authority and boundaries

- [Roadmap](../../performance_optimization_roadmap.md), PERF-C01 and dependency rules; [language §23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility); [architecture](../../architecture/en/14.parallel_verification_and_scheduling.md#scheduling-is-separate-from-semantics).
- Preserve [scheduler invariants](../../mizar-build/en/scheduler.md#readiness-and-state-transitions), [dispatch ownership](../../mizar-build/en/phase_dispatch.md#ownership-boundary), [resource](../../mizar-build/en/resource.md), [cancellation](../../mizar-build/en/cancel.md) and [driver](../../mizar-driver/en/driver.md) authority.
- `source_drift`: admitted batches invoke services synchronously and defer new readiness until the batch drains (`scheduler.rs`, `advance_inner`/`admit_next_batch`). `test_gap`: modeled worker equivalence does not prove service overlap.
- Scope: synchronous captured native SourceLoad/Frontend execution with cache disabled, no explicit input provider or checkpoint observation; two captured independent modules and two workers establish the slice. Worker-one execution remains equivalent. Unsupported compositions and deferred sessions retain their current route.
- The coordinator owns task states, result integration, resource admission/release and canonical collation. Workers receive immutable dependency inputs and return owned results. Bound active service calls by worker count and resource budgets; integrate completions individually and reconsider newly eligible dependents immediately.
- Preserve every graph correctness edge, cancellation checkpoint, publication freshness guard, failure/block propagation and canonical commit ordering. No first-arrival proof selection or acceptance credit.
- No language intent, spec, `.miz`/expectation, diagnostics/recovery, receipt-inventory, full-test policy, AGENTS/protocol, cache/reuse policy or owner-gated changes. Proof/Kernel/Artifact ownership remains unchanged. Audit/trace coverage is unchanged.

## Artifacts and test matrix

Source: `crates/mizar-build/src/scheduler.rs`, `crates/mizar-driver/src/driver.rs` and `driver/scheduler.rs`. Tests: existing Build scheduler and Driver SourceLoad groups; derived owner documentation changes only for the new seam/boundary.
Use the existing captured fixture and genuine registered services. Establish one two-module setup case before expanding it. Cap: six test families:

1. Two captured independent modules, workers one/two: genuine SourceLoad/Frontend payloads, statuses, diagnostics and canonical result/event order agree; retained inputs work after disk removal.
2. Hold one SourceLoad while the other completes: both services enter, its Frontend runs before the held task returns; synchronization has bounded failure timeouts, not speed assertions.
3. Worker/resource limits: active calls never exceed configured slots or CPU/resource admission; a released slot admits newly eligible work while another task runs.
4. Failed/blocked predecessor: only correctness dependents block, independent work completes and all reservations drain.
5. Cancellation before dispatch and during active work: prevent later dispatch/current publication, drain active workers and release reservations once.
6. Legacy/deferred/cache-enabled or explicit-provider paths: existing focused regressions retain their execution, validated-hit and canonical commit behavior.

## Gates and exit

Independent specification/test-intent review before freeze; then test sufficiency, implementation precision/trust, removable-only volume/scope and source/documentation consistency reviews; full-tier hard gates apply.
Freeze: both `lint_policy` suites including links/fragments. Implementation: `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; both `lint_policy` suites; `cargo test -p mizar-build`; `cargo test -p mizar-driver`; representative proof-verification E2E. Build jobs four.
Full `cargo test` only on the existing cadence trigger; this lane has no push/full trigger. Unchanged evidence/participant/snapshot-policy and complete-cache matrices defer to sealed integration. Exit: required focused checks and reviews pass, bounded actual overlap and completion release demonstrated, freeze then implementation committed locally.
