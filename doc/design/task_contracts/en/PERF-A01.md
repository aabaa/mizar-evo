# Task PERF-A01: Measure development and product performance baseline
Canonical language: English; [Japanese pointer](../ja/PERF-A01.md).
Status: frozen; full tier. Baseline: current sealed dispatch revision. Owner decisions `G-PERF-A01-EARLY-START` and `G-MIZAR-LANE3-PERF` (2026-11-25) authorize the dedicated PERF lane now; re-measure key points after the VC53-E1 chain is sealed.
Owner: [test plan](../../mizar-test/en/00.crate_plan.md).
Authority: [test strategy](../../architecture/en/20.test_strategy.md), [development protocol](../../autonomous_crate_development.md), [local verification](../../ci_receipt_model.md).
Gap: `test_gap` / development velocity.

## Scope

Measure clean, unchanged, isolated test edit and representative owner edit Cargo builds (timings, compile/link/run, Clippy, RSS); use disposable checkout for edits. Inventory targets and test durations. Add lightweight opt-in phase counters and geometric microbenchmarks only where genuine routes exist; no missing-semantics implementation. Report raw logs and method outside doc. Rank measured bottlenecks and recommend the next package; A02 is a candidate only if the ranking supports it. Supply the measurement method to PERF-A06 (component/end-to-end baselines) and PERF-C05 (actual incremental/parallel benchmarks); neither requires A02 completion. Do not wait for full feature coverage or large workloads.

## Boundaries and test matrix

Affected artifacts: opt-in measurement tooling under `tests/`, existing frontend/lexer benchmarks and genuine frontend orchestration phases. Consumers: PERF-A06 and PERF-C05. No language, canonical output, diagnostic, coverage, policy, receipt, or test-selection change; unsupported product routes remain unavailable. No audit/traceability credit changes. Use an isolated disposable source copy and dedicated target; never modify another lane.

Matrix (six cases): (1) clean workspace test compilation emits Cargo timing and resource logs; (2) unchanged repetition identifies fresh targets; (3) isolated test-only edit identifies rebuilt targets; (4) representative owner edit identifies rebuilt targets; (5) fixed supported frontend input with instrumentation off/on has identical canonical outputs and expected phase call counts; (6) geometric supported workloads execute the existing real frontend/lexer route. Record executable inventory and per-target test execution separately from compilation; Clippy is separately timed. Validate tooling on a bounded fixed case before the expensive baseline. Compiler codegen and linker time are separated only when directly observable; otherwise label the combined interval and unavailable split explicitly. Record host/toolchain, revision/dirty identity, commands, workload, concurrency, wall/CPU/RSS, raw logs and ranking outside `doc/`.

Independent reviews: specification/test intent before freeze; sufficiency, precision, removable volume, source/documentation consistency and final quality after implementation.

## Verification and exit

Existing test obligations unchanged; no proof, expectation, coverage, policy or receipt change. Verify measurement tooling on a small fixed case and counters do not change canonical output. Run task-appropriate local checks per AGENTS.md. Exit: reproducible baseline and ranked bottlenecks, unavailable measurements marked.
