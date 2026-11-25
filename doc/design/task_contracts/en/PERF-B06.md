# Task PERF-B06: Share Core tables and index lowering lookups

Canonical language: English; [Japanese pointer](../ja/PERF-B06.md).
Status: frozen contract. Gate: full; Core storage and lowering implementation.
Owner: [Core plan](../../mizar-core/en/00.crate_plan.md); consumers: existing Core, VC and Driver routes.
Dependencies: [roadmap](../../performance_optimization_roadmap.md#work-packages), PERF-A01 measurement method; PERF-B05 sharing is compatible but no new Checker API is required.

## Authority and scope

- Preserve [term encoding](../../../spec/en/13.term_expression.md#138-logic-encoding-details), [formula encoding](../../../spec/en/14.formulas.md#147-logic-encoding-details), [elaboration ownership](../../architecture/en/06.elaboration_and_core_ir.md), [Core invariants](../../mizar-core/en/core_ir.md), and [seed lowering](../../mizar-core/en/elaborator.md#step-3-term-and-formula-lowering).
- `source_drift`: dense Core tables clone owned rows; theorem lowering repeatedly scans TypedNodeId, primary TermId, atomic FormulaId and reference associations; term/formula lowering rebuilds generated-origin indexes already held by its context.
- Use private immutable reference-counted backing with copy-on-write for existing macro-generated Core tables. Keep public row shapes, IDs, equality, debug text, order, mutation isolation and all reference validation.
- Build call-local reverse indexes for existing theorem lowering lookups, retaining first-match semantics and stable edge ordering. Keep complete owner/source/module/content checks and failure precedence; indexes confer no authority.
- Reuse the context's generated-origin index during term/formula lowering; preserve initial-versus-new origin classification, delta ordering, seed memoization, cycle errors, provenance and obligations.
- Measure repeated validation and remove only demonstrably redundant checks within one authenticated call. Public/untrusted entry validation and CoreIr validation remain mandatory; retain checks when no safe scoped reuse is established.
- Evaluate Term/Formula hash-consing against binder/owner/environment identity, generated-origin effects and occurrence provenance. Do not merge occurrence rows or IDs: current source maps and diagnostics are occurrence-owned. Sharing existing immutable rows is the selected bounded design; semantic hash-consing requires a separate representation contract and measurement justification.
- Affected source: Core table macro and theorem/term-formula lowering in `core_ir.rs` and `elaborator.rs`; tests in existing owner modules. Add paired owner-plan references only; this contract owns the storage decision.
- Forbidden: language/spec/test-intent or expectation changes, diagnostics, acceptance/soundness policy, canonical output, audit/trace credit, owner-gated scope, other crates' production code, receipt/full-test policy, AGENTS/protocol edits. No lower-stage ownership or coverage/deferral change.

## Test matrix and measurements

Case cap six regression groups; existing Core validation and lowering matrices remain active.
1. Geometric term/formula tables: clones retain exact ordered contents and share immutable backing; insert, get_mut and iter_mut isolate retained snapshots, including invalid-ID reads.
2. Other macro-generated tables retain the same shared-storage mutation contract; CoreIr validation still rejects malformed references and preserves canonical debug output.
3. Existing genuine theorem lowering fixtures exercise indexed TypedNodeId/TermId/FormulaId/reference joins; independent scan oracles agree on first match, missing keys and stable edge order. Existing malformed/replayed owner, source, module and content controls retain exact refusal precedence.
4. Reused term/formula seeds lower once; distinct equal-looking occurrences keep separate source/provenance and IDs; cycles and invalid seeds retain their errors.
5. Existing/new generated origins retain registry/delta classification, reuse, mismatched functor/parameter refusals and deterministic output.
6. Before/after geometric table-clone and genuine lowering runs record workload, revision/diff, commands, concurrency, wall/CPU/peak RSS and limitations outside doc, following A01 conventions. Keep compile/run separate; unsupported allocation counters and routes remain explicit gaps, with no speed threshold or semantic credit.

Use existing valid fixtures first; establish one passing setup before extending dependent cases. Relevant tests: Core `core_ir` and `elaborator` units, Core determinism/lint suites, type-elaboration corpus and Driver native theorem artifact route.

## Reviews, verification and exit

Independent specification/test-intent review before freeze; sufficiency, precision/trust, removable-volume, source/document consistency and final quality reviews afterward.
Freeze: both Checker/Test lint_policy suites including links/fragments/volume. Implementation: fmt, all-target/all-feature Clippy with warnings denied, both lint suites, complete Core tests, affected type-elaboration corpus and short genuine Driver source-to-artifact check.
Unchanged heavy evidence/policy/cache/snapshot and resolver edit-versus-clean obligations defer to sealed integration; all changed Core association/reference obligations run now. Full cargo test only on an existing named cadence trigger; this bounded lane has no push trigger.
Exit: exact output/refusal preservation, measured clone/lookup effects with bounded conclusions, all required reviews/checks and task-only local commits. Freeze plus implementation count as one changed task.
