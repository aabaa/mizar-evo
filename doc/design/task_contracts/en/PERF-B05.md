# Task PERF-B05: Share typed arena, contexts and handoffs

Canonical language: English; [Japanese pointer](../ja/PERF-B05.md).
Status: frozen contract. Gate: full; new checker storage and lookup implementation family.
Owner: [Checker plan](../../mizar-checker/en/00.crate_plan.md); consumers: existing Core and resolved-typed producers.
Dependencies: [roadmap](../../performance_optimization_roadmap.md#work-packages), PERF-A01 method and available PERF-A06 baselines; collect checker-specific measurements before replacement. PERF-B04 private canonicalization is independent of this storage change.

## Authority and scope

- [Binding](../../../spec/en/04.variables_and_constants.md), [type system](../../../spec/en/03.type_system.md), [binding lookup](../../mizar-checker/en/binding_env.md), [context ownership](../../mizar-checker/en/source_context.md#validation-recovery-and-atomicity), and [typed tables](../../mizar-checker/en/typed_ast.md#localtypecontexttable) retain their existing intent.
- `source_drift`: arena and side-table clones copy immutable rows; binding lookup scans unrelated spellings; authenticated overload construction repeats its source projection and normalization.
- Share private arena/table backing with immutable reference counting and copy-on-write builders. Keep row IDs, order, equality, debug output, validation and mutation isolation. Runtime table constructors/size accessors may cease to be const; no row field or language behavior changes.
- Index binding candidates by spelling. Retain visibility as persistent parent-relative added/removed binding-ID deltas for lookup, including arbitrary valid parent order. Preserve public cumulative context snapshots for compatibility; this package does not eliminate their construction/storage cost.
- Preserve all lookup precedence, shadowing, forward-reference, ambiguity, recovery and resolver-fallback results. Validate the entire input before indexing; immutable sharing never substitutes pointer identity for owner/source/module/content checks.
- Reuse authenticated overload input within one producer call; externally supplied payloads still undergo source reconstruction and exact evidence checks. Keep all installation validators and lower-stage ownership.
- Affected source: `typed_ast.rs`, `binding_env.rs`, `source_context.rs` private tables and `source_overload.rs`; tests extend existing owner modules. Add only necessary paired owner-plan references and storage-boundary documentation.
- Forbidden: language/spec/test-intent, diagnostics, acceptance/soundness policy, canonical output, public row shapes, existing corpus/expectations, audit/trace credit, owner-gated features, other optimizations, receipt inventory, full-test policy, AGENTS or protocol edits.

## Test matrix and measurements

Case cap six new regression groups; existing owner matrices remain active.
1. Geometric valid arenas and side tables: clone/read output equals original; repeated clones share backing; mutation of each mutable table leaves retained snapshots unchanged.
2. Indexed binding lookup agrees with the previous scan oracle over geometric contexts, repeated names, nested/sibling shadowing, forward references, ambiguity and resolver fallback.
3. Parent-relative visibility deltas cover additions/removals, empty sets and valid forward physical parent references; invalid owner/context/visibility inputs still reject before publication.
4. Shared binding/source-context snapshots retain exact content and identity checks; existing stale-context/arena/source/module controls still reject, and independent mutations cannot alter installed snapshots.
5. Genuine authenticated overload construction agrees with explicit-input construction and existing canonical output; forged source, candidate, normalization and evidence controls still reject.
6. On fixed geometric workloads, collect before/after clone and lookup timings separately from compilation with wall/CPU/peak RSS and provenance outside doc. Reuse A01/A06 conventions; absent internal allocation/call counters and unsupported routes remain explicit gaps, with no timing threshold or semantic credit.

Use existing valid fixtures first and confirm one shared setup before expanding cases. Relevant existing tests: `binding_env` and `typed_ast` unit modules, source-context and source-overload tests, type-elaboration source-context corpus, and Driver native theorem artifact publication.

## Reviews, verification and exit

Independent specification/test-intent review before freeze; sufficiency, precision/trust, removable-volume, source/document consistency and final quality reviews afterward.
Freeze: both Checker/Test `lint_policy` suites, including links/fragments/volume. Implementation: fmt, all-target/all-feature Clippy with warnings denied, both lint suites, complete Checker tests, type-elaboration corpus and short genuine Driver source-to-artifact check.
Unchanged evidence/policy/cache/snapshot and resolver edit-versus-clean heavy matrices defer to sealed integration; owner association and changed lookup obligations run now. Full `cargo test` only on an existing named cadence trigger; this bounded lane has no push trigger.
Exit: exact output/refusal preservation, clone/lookup measurements with bounded conclusions, all required reviews/checks and task-only local commits. Freeze plus implementation count as one changed task.
