# Task EXEC-05: Execution performance benchmark

Canonical language: English; [Japanese companion](../ja/EXEC-05.md).
Status: frozen; full documentation tier; design/measurement planning only.
Owner: [mizar-test](../../mizar-test/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Design: [R8 owner matrix and execution comparison plan](../../mizar-test/en/mvm_corpus_matrix.md).
Readiness: P0 planning; reuse PERF-A01/A06 measurement method and MVM-R8. Design now; measurements only on real supported routes.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Long-term research target: competitive with Lean 4 native performance for equivalent algorithms/data structures, and Rust-class performance for selected compute-heavy kernels. Staged comparison goals: basic MVM vs Rocq/Coq vm_compute; optimized MVM vs Lean interpreted execution; native vs Lean native (initial <=2x elapsed, then parity or better on agreed workloads). These are aspirational targets, not measured forecasts, universal guarantees or release gates. Also compare Rocq native_compute/extraction separately where applicable.
- Design reproducible matched workloads: exact integer arithmetic/precision, finite sequence/set/map, graph/closure, AST/FOL transformations, Reference Tracer and evidence checker slices when genuine implementations exist. Match algorithm, data representation where possible, semantics, input/result, tool versions and optimization modes; disclose differences rather than compare unlike workloads. Use correctness oracles and scaling input families.
- Separate frontend/verification, compile/extraction/link, artifact validation/load, cold/warm execution, proof-time admission/replay, and end-to-end; report wall time, RSS/peak memory, allocations/bytes, throughput and variation. Record machine/compiler/flags/cache, repetitions and raw results. Compare MVM budgets/limits fairly; failed/unsupported routes are not timings for successes.
- Reuse PERF-A06/E04 and R8 rather than build a duplicate harness. Provide a small baseline suite and rank actual bottlenecks before optimization; use staged authentic Tracer helpers before whole Tracer. No synthetic execution credit, automatic tuning or hard speed gate.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.

Gap: `test_gap` in matched execution measurements; no runtime or coverage activation. Dependencies: genuine R2–R7 producers and R8 stage/oracle gates. Affected artifacts: this contract pair and the existing EN/JA R8 owner matrix. Consumers: existing MVM, extraction and performance owners; audit/traceability status is unchanged.

Design-review matrix, cap six: (1) exact-integer/precision matching; (2) finite collections; (3) graph/closure; (4) AST/FOL; (5) staged genuine Tracer/evidence checking; (6) phase/resource/provenance reporting with failure and unavailable controls. Each row must name an input/scaling family, independent result oracle and eligibility boundary; these are review cases, not executable tests. Future executable cases retain R8 producer gates and need separately frozen owner contracts.

Reviews: independent specification/test intent before freeze; sufficiency, precision/trust/ownership, removable volume and final EN/JA consistency after design. Verification: both `lint_policy` suites including documentation/link/fragment checks; no fmt/Clippy or semantic tests for this documentation-only unit. Full regression follows protocol cadence only. Exit: owner-local reproducible comparison design and bounded handoff; status closes only the design.
