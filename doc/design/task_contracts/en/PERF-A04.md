# Task PERF-A04: Shared test fixtures, plans and mutations
Canonical language: English; [Japanese pointer](../ja/PERF-A04.md).
Status: frozen. Tier: full (test execution and failure preservation).
Owner: [mizar-test plan](../../mizar-test/en/00.crate_plan.md), [TODO](../../mizar-test/en/todo.md); consumers: existing corpus commands and Rust tests.
Dependencies: PERF-A01 baseline method; PERF-A03 common execution seam is pending on another lane.
Readiness: existing owner stages suffice; implement against this lane without importing A03 admission changes.

## Authority and boundary
The [roadmap](../../performance_optimization_roadmap.md) PERF-A04 and TEST-05/06/07/09 rows own this infrastructure change.
Preserve [runner modes](../../mizar-test/en/harness.md#runner-modes), [determinism](../../mizar-test/en/harness.md#determinism-requirements), and [test strategy](../../architecture/en/20.test_strategy.md).
Existing `.miz` inputs, sidecars, snapshots and language authorities remain unchanged.
Relevant tests: existing runner corpus, mutation and metadata determinism tests; both `lint_policy` suites.
Gap: `design_drift`: repeated immutable discovery/fixture construction, repeated Markdown heading scans and serial independent case execution.

## Frozen scope
Reuse immutable repository plans and recurring frontend fixture bases in existing Rust tests; clone owned inputs before mutation. Mutable filesystem discovery always remains fresh.
Index canonical Markdown targets and heading sets within each validation invocation; preserve missing-target/fragment errors and existing slug/fence rules. Do not cache across filesystem mutations.
Share bounded admitted-case execution for parse-only, declaration-symbol, type-elaboration, formula-statement and proof-verification runners. Keep admission checks, early returns, selection, original ordinals, failure diagnostics and sorted reports unchanged.
Use at most four scoped workers, capped by available parallelism and case count; gather results in plan order. Panics remain failures. Caller-thread metamorphic source overrides execute serially.
Use the same common execution seam as pending A03 where practical; lane integration must retain its admission changes. Syntax-smoke and advanced-semantics execution stay outside this bounded scheduling change.
Policy checks retain their existing targets and assertions; accelerate heading work without splitting targets or changing check frequency.
No public test-only API, new compilation target, language intent, diagnostic contract, selection/coverage credit, receipt inventory, full-test policy, AGENTS/protocol or owner-gated changes.
No product Driver concurrency claim follows. Audit/trace ownership, status and deferrals are unchanged.
Artifacts: existing runner/shared and runner entrypoints, existing runner/metadata Rust tests and fixture support, lint-policy heading validation, paired harness boundary and this contract.

## Test matrix
Cap: six groups, extending existing test functions to preserve receipt inventory.
1. Shared repository plan identity and case equality; mutable temporary plans observe each edit and do not contaminate repository plans.
2. Recurring immutable fixture base equals fresh construction; independent clones retain corruption isolation and original positive/negative assertions.
3. Sequential versus bounded parallel cases preserve complete results, ordinals and diagnostics, including expected failures and empty/single-case inputs.
4. Actual overlap and worker bounds; worker panic fails the caller; caller-thread source override remains effective.
5. Heading index preserves duplicate headings, fenced headings, relative aliases, missing targets/fragments, and fresh validation after target mutation.
6. Existing selected corpus IDs, outcomes, snapshots and metadata errors remain unchanged across the five affected runners.
Establish one existing fixture's cached/fresh equivalence before expanding mutation checks.

## Review, verification and exit
Independent specification/test-intent review precedes freeze; sufficiency, precision, removable volume, source/docs and final quality reviews follow implementation.
Freeze: both `lint_policy` suites, including tracked links/fragments and volume checks.
Implementation: fmt, all-target/all-feature Clippy with warnings denied, both lint suites, complete mizar-test owner tests and affected executable corpus commands.
Run affected long harness obligations immediately; full workspace regression remains on existing cadence, with no lane cadence trigger or push.
Exit: shared immutable setup, isolated mutations, bounded real corpus workers and stable reports pass the matrix and required reviews/checks; freeze and implementation commit locally as one changed task.
