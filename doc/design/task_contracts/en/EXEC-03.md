# Task EXEC-03: Memory model and optimization

Canonical language: English; [Japanese companion](../ja/EXEC-03.md).
Status: design/measurement planning complete; implementation remains deferred. Tier: full documentation gates.
Owner: [mizar-core](../../mizar-core/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Sole design coordinator: [mizar-core](../../mizar-core/en/00.crate_plan.md); existing implementation owners retain authority.
Readiness: P1 design; relevant EXEC-01/02 inputs. May develop design in parallel; implementation only after genuine execution routes and measured bottlenecks.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Compare immutable/persistent structures, copying, copy-on-write, reference counting and uniqueness/liveness/ownership analysis, arena allocation and structural sharing. Assess typed specialization, unboxing, in-place updates, allocation/copy elimination and call/loop optimizations; do not select a GC/RC/ownership scheme without evidence.
- Specify when an optimization preserves observable mathematical values, aliases, equality, captured old values, evaluation order where specified, and exact normal-return/failure semantics. Ghost/snapshot erasure must not alter runtime behavior. Prove or validate optimization/refinement at the selected trust boundary; a faster result is not evidence.
- Preserve existing MVM resource semantics: logical step/nest accounting, cumulative budgets, deadline/cancellation and bounded primitive interruption; no silent gas changes, arbitrary resource cap or unvalidated proof status. Separate physical stack/allocations from logical frames.
- Prioritize Reference Tracer collections, FOL trees and support graphs, and future evidence checker workloads with EXEC-05. Avoid exponential-support optimization that drops admissible derivations. Deliver a ranked design, invariants and small before/after test plan. Initial R4 need not implement these optimizations.

- SRC-07 VC-size follow-up ([formal PR #49 N3](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844)): compare immutable DAG/continuation sharing, FOL interning, context-sensitive substitution memoization and dependency-scoped reuse as candidates after EXEC-05 measurements. Bind memo keys to exact formula, substitution/domain, binder depth, free-ID and signature/stage/context assumptions as applicable; preserve fresh snapshot/result/Pick IDs, old-state semantics and capture avoidance. Keep all required occurrence and provenance records, complete VC/guard/support coverage and exact invalidation on input/environment/revision changes. If considering joins or formula simplification, require independently justified semantic correspondence or sufficiency with the original obligation bundle; never drop obligations on structural equality or an unchecked cache hit. Sharing addresses repeated identical substructure, not all distinct-path formula growth; no polynomial-size guarantee or required optimization before initial R4. Coordinate PERF-B06/C03/C04/D04 and the actual VC owners without duplicating their work.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.

## Frozen delivery boundary

Deliver paired [memory design](../../mizar-core/en/memory_optimization.md) / [Japanese design](../../mizar-core/ja/memory_optimization.md); Core owns the comparison, preservation invariants, ranked experiments and existing-owner handoff. EXEC-01/05 branch inputs inform planning; their pending landing grants no implementation readiness. EXEC-02 format choices remain deferred to their existing owners.
Classify missing runtime/measurement support as deferred gaps, not implemented coverage. No source, fixtures, schemas, traceability or coverage status changes; no owner-gated work. Existing R2 correspondence, R3 loader and R4/R5 accounting owners remain authoritative.
Future before/after matrix (six groups; no executable tests here; additions require a cited specification clause):
- Shared collection plus retained pre-update value: unchanged aliases/old observations and extensional equality.
- Typed small/big boundary and boxed/unboxed values: identical exact results; refuse unsupported domains/overflow shortcuts.
- Eliminated copy/allocation around failing operands: identical required evaluation order and failure; no new normal return.
- Inlined/tail/loop calls at exact and insufficient limits: same logical steps/nest/cumulative accounting, bounded interruption and outcome class.
- Shared FOL children/binders and alternative/cyclic supports: unchanged identities/capture rules and every admissible derivation; no address equality or pruning.
- Optimized executable with altered body/version/input or ghost dependency: authenticate refinement, erase ghost/snapshot effects and refuse invalid provenance/leaks; normal return alone grants no proof status.
Exit: specification/trust/ownership, test-sufficiency, precision, removable-only volume and EN/JA consistency reviews; compact ranked design, unresolved questions and bounded later freezes. Audit/coverage status remains unchanged.
Verification: both `cargo test -p mizar-checker --test lint_policy` and `cargo test -p mizar-test --test lint_policy`, including documentation volume and local links/fragments. No executable change: fmt, Clippy and runtime checks are inapplicable; full regression follows existing cadence.
