# Task EXEC-01: Runtime value representation

Canonical language: English; [Japanese companion](../ja/EXEC-01.md).
Status: planned, design/measurement planning only.
Owner: [mizar-core](../../mizar-core/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Sole design coordinator: [mizar-core](../../mizar-core/en/00.crate_plan.md); existing implementation owners retain authority.
Readiness: P0 design; before the relevant R3 value-format freeze. Checker, VC, Artifact and Doc are consumers.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Define a representation relation between mathematical values and executable finite values, including exact domains, abstraction/equality, definedness, conversion and operations. Inventory actual LIB-01/Tracer and MML needs with [TRACER-COMPUTABILITY-REQUIREMENTS](TRACER-COMPUTABILITY-REQUIREMENTS.md); use resolved definition identities, not spelling or arbitrary trusted bindings.
- Compare tagged small integers with exact arbitrary-precision fallback, Boolean, tuple/record, contiguous sequence, finite set (hash/tree/bitset), map, tagged syntax and shared DAG representations. These are candidates, not new language types or mandatory primitives. Preserve mathematical integer semantics, indexing, extensional equality, duplicate handling, immutable observable values and unsupported/infinite-set refusal. Never enumerate arbitrary sets or silently use bounded arithmetic.
- Specify primitive correspondence obligations, typing/computability and representation invariants, and cost/space tradeoffs. Test overflow boundaries, representation transitions, equality across representations, aliasing, empty/large collections and missing computability. Distinguish runtime failure from mathematical undefinedness and proof acceptance.
- Deliver an EN/JA value/operation matrix, minimal R3/R4 profile and extension hooks; identify remaining library gaps without requiring a wholesale MML port. Coordinate EXEC-02/03 and existing R2/R3 owners.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.
