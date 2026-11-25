# Task PERF-A06: Component scaling and source-to-artifact baselines
Canonical language: English; [Japanese pointer](../ja/PERF-A06.md).
Status: frozen; full tier (new measurement family).
Owner: [test plan](../../mizar-test/en/00.crate_plan.md); consumers: performance work packages.
Authority: [roadmap](../../performance_optimization_roadmap.md#benchmark-and-exit-policy), [test strategy](../../architecture/en/20.test_strategy.md#performance-and-memory-evaluation).
Dependency: PERF-A01 measurement method, commit `48a644208cd458eeac23b2a91438315f6aa671c2`; reuse provenance/resource conventions without importing its pending production changes.

## Scope and decisions

Gap: `test_gap` in scaling and genuine end-to-end measurements. Extend existing Lexer/Frontend Criterion targets with geometric workloads; add an opt-in Driver benchmark using existing source-theorem composition and fresh sessions/storage through real artifact publication. Scale independent singleton-theorem modules, not unsupported multi-theorem lowering. Measure a rejected source separately. Validate one genuine artifact fixture before expanding it.

Affected artifacts: `crates/mizar-{lexer,frontend}/benches/`, a dependency-free Driver benchmark target, opt-in `tests/perf_scaling.py`, and this contract pair. Existing Lexer, Frontend and Driver APIs retain lower-stage ownership. Reuse existing owner APIs; no production instrumentation or semantic changes. Driver uses A01-style fresh-process samples; existing component targets use Criterion.

Measure component intervals separately from full fresh-pipeline timing and process-first invocation timing. Follow A01: revision/dirty identity, host/toolchain, commands, workload dimensions, jobs, wall/CPU/peak RSS and raw logs outside `doc/`. Record Criterion estimates and supported conclusions outside `doc/`; no timing thresholds or semantic coverage credit. Distinguish fresh application state from OS-cache coldness. Report exposed stage dispatch counts separately from unobservable internal replay, allocation, clone, ATP/Kernel/SAT calls; do not infer them from dispatch counts. Missing counters and unsupported routes remain explicit gaps. Algorithm-to-artifact, general proofs/imports, actual incremental reuse, parallelism and owner-gated work receive no fabricated coverage.

Forbidden: language/specification/test-intent, diagnostics, acceptance/trust boundaries, existing corpus/expectations, coverage/audit credit, receipt inventory, full-test policy, protocol or AGENTS changes. No compiler optimizations. Internal benchmark/collector design is autonomous within these boundaries.

## Test matrix and exit

Case cap six: (1) geometric lexer preprocessing/raw scanning/line indexing and symbol lookup workloads run real APIs; (2) geometric frontend source workloads run the real parser with explicitly checked accepted/rejected shape; (3) a singleton reflexivity theorem reaches genuine publication with readable manifest/main/witness files before scaling independent modules; (4) rejected source yields no successful publication; (5) repeated fresh runs preserve semantic output and expected stage dispatch cardinality without claiming internal call counts; (6) collector records separate build/runtime, component/fresh-pipeline/process-first intervals, provenance/resources, nonzero failure propagation and explicit gaps.

Relevant existing tests: `crates/mizar-driver/tests/source_load/native_theorem_artifact.rs` (genuine publication), `scheduled_theorem_vc.rs` (fail-closed source route), existing Lexer/Frontend benchmark fixtures and Frontend orchestration tests. Benchmark assertions validate workload shape and publication; no existing test is rebaselined.

Reviews: independent specification/test intent before freeze; sufficiency, implementation precision, removable volume, source/documentation consistency and final quality after implementation. Unchanged audit/trace ownership remains untouched.

Verification: both `lint_policy` suites and links/fragments for freeze; implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint suites, affected Lexer/Frontend/Driver checks and benchmark preflight plus measured runs. Full `cargo test` only on a named protocol cadence trigger; lane push is disabled. Exit: reproducible measured baseline with bounded conclusions and explicit gaps; freeze plus implementation is one changed task.
