# Task EXEC-03: Memory model and optimization

Canonical language: English; [Japanese companion](../ja/EXEC-03.md).
Status: planned, design/measurement planning only.
Owner: [mizar-core](../../mizar-core/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Sole design coordinator: [mizar-core](../../mizar-core/en/00.crate_plan.md); existing implementation owners retain authority.
Readiness: P1 design; relevant EXEC-01/02 inputs. May develop design in parallel; implementation only after genuine execution routes and measured bottlenecks.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Compare immutable/persistent structures, copying, copy-on-write, reference counting and uniqueness/liveness/ownership analysis, arena allocation and structural sharing. Assess typed specialization, unboxing, in-place updates, allocation/copy elimination and call/loop optimizations; do not select a GC/RC/ownership scheme without evidence.
- Specify when an optimization preserves observable mathematical values, aliases, equality, captured old values, evaluation order where specified, and exact normal-return/failure semantics. Ghost/snapshot erasure must not alter runtime behavior. Prove or validate optimization/refinement at the selected trust boundary; a faster result is not evidence.
- Preserve existing MVM resource semantics: logical step/nest accounting, cumulative budgets, deadline/cancellation and bounded primitive interruption; no silent gas changes, arbitrary resource cap or unvalidated proof status. Separate physical stack/allocations from logical frames.
- Prioritize Reference Tracer collections, FOL trees and support graphs, and future evidence checker workloads with EXEC-05. Avoid exponential-support optimization that drops admissible derivations. Deliver a ranked design, invariants and small before/after test plan. Initial R4 need not implement these optimizations.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.
