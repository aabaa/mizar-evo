# Task PERF-A08: Statement-level declarative inference benchmark
Canonical language: English; [Japanese pointer](../ja/PERF-A08.md).
Status: frozen; full tier (new statement measurement family). Dependencies: sealed VC53-E1, landed [A01](PERF-A01.md) and [A06](PERF-A06.md), satisfied by dispatch. No new inference engine prerequisite.
Owner: [Test plan](../../mizar-test/en/00.crate_plan.md).
Consumers: VC, Proof, ATP, Kernel, Core, Cache, Driver, Build.
Authority: [statements §15.8](../../../spec/en/15.statements.md#158-justification-forms), [evidence §21.7](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration), [timeouts §22.4.5](../../../spec/en/22.error_handling_and_diagnostics.md#2245-atp-timeout-and-computation-limit-handling), [test strategy](../../architecture/en/20.test_strategy.md#performance-and-memory-evaluation), [roadmap](../../performance_optimization_roadmap.md#declarative-inference-performance).
Gap: `test_gap`; statement distribution and relative inference costs unmeasured. No audit/traceability or semantic coverage change.

## Scope

Add an opt-in private benchmark test beside existing `mizar-test` source-proof fixtures and a dependency-free collector under `tests/`. Reuse genuine source lowering, VC generation/discharge, ATP translation/encoding, backend-free finder and existing Proof/Kernel APIs. Establish one accepted native theorem fixture before expanding the matrix. No public API or production instrumentation is needed.

Attribute each selected source statement to every generated VC using retained anchors/ids; report native theorem and algorithm distributions separately. Record original allowed premises, context/target identity, policy, finder budgets and outcomes. Compare direct checking and finder only where both operate on the same genuine obligation; count candidates separately from independently accepted proofs. Record open, rejected, unsupported and resource-exhausted attempts distinctly; no backend report implies acceptance.

Measure observable preparation, checking/lowering, VC/discharge, handoff/translation/encoding, search and independent checking/recheck intervals. Label inclusive or overlapping intervals; unobservable process/IPC, solve, extraction and replay splits remain unavailable. Fresh processes, repeated fresh application state and source edits are distinct from OS-cache coldness, retained solver state and true parallel execution. Produce p50/p95/p99, accepted throughput including failed attempts, wall/CPU/RSS, raw rows and ranked bounded conclusions outside `doc/`; no numeric performance gate.

Collector records revision/dirty source identity, toolchain, commands, workload hashes, host/load, concurrency and build/runtime separately, propagates failures and rejects source drift. Compare available pinned Vampire through its existing guarded isolated adapter on the same theorem inputs; distinguish report, extracted candidate and independent acceptance, including open attempts under explicit limits. Inventory other backend/prototype availability and MML context fidelity without fabricating comparators. ATPK-BENCHMARK remains a blocked theorem re-proving design, not an existing harness. Initial stratification covers supported equality/typed facts and native algorithm state; logic/rewriting/arithmetic/difficult and MML contexts lacking faithful producers are explicit unavailable classes. No download or new backend integration.

Affected artifacts: existing `mizar-test` private proof-test module registration, one benchmark module, collector, this contract pair. Existing [finder boundary](../../mizar-atp/en/instance_finder.md#api-and-boundary) and lower-stage owners retain authority.

## Verification and exit

Forbidden: production inference/policy, language intent, diagnostics, existing corpus/expectations, coverage/receipt/test-selection, owner gates, default strategy, AGENTS/protocol changes or invented acceptance. No new persistent state, inference engine or parallel scheduler.

Matrix cap four families: (1) native quantified reflexivity plus distinct-variable equality and unsupported controls: genuine accepted/open/rejected outcomes and all-VC attribution; (2) existing native algorithm state corpus: real preparation/generation and supported checked route, with unsupported obligations labelled; (3) matched theorem direct/finder paths: sufficient/absent/exhausted limits, identical context and independent acceptance, source edit and fresh-repeat output invariance; (4) collector: deterministic selection, raw/provenance/resources and distributions, availability/fidelity limits, nonzero failure and source-drift propagation. Ordinary tests run bounded assertions; repetition is opt-in. No mock timeout is a measured solver timeout.

Relevant fixtures: `source_theorem_{reflexivity,discharge,candidate,equality}.rs` and `source_algorithm_state.rs` beside the benchmark; original `.miz` algorithm state fixture remains unchanged.

Reviews: independent specification/test intent before freeze; sufficiency, implementation precision, removable volume, source/documentation consistency and final quality after implementation.

Verification: freeze runs both `lint_policy` suites (including links/fragments); implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint suites, complete `mizar-test` library proof group, benchmark preflight/measured runs and genuine Driver publication. Unchanged heavy evidence/cache/currentness/resolver matrices defer to integration; full tests only on a named cadence trigger. Exit: reproducible initial measurements with bounded ranking, success/latency distributions and unavailable routes; D08 recommendation stays in evidence. Freeze plus implementation counts once.
