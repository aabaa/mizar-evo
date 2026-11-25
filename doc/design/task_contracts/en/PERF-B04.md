# Task PERF-B04: DAG-preserving type canonicalization

Canonical language: English; [Japanese pointer](../ja/PERF-B04.md).
Status: frozen contract. Gate: full, new canonicalization implementation family.
Owner: [Checker plan](../../mizar-checker/en/00.crate_plan.md); consumers: existing normalized-ID consumers, unchanged.
Dependencies: [roadmap PERF-B04](../../performance_optimization_roadmap.md#work-packages), PERF-A01 measurement method and PERF-A06 available baselines; shared-type component baseline is collected before replacement.

## Authority and scope

- [Type system](../../../spec/en/03.type_system.md#32-core-concepts) and [attributes](../../../spec/en/06.attributes.md), with [normalized model](../../mizar-checker/en/type_checker.md#normalized-type-model) and [normalization rules](../../mizar-checker/en/type_checker.md#task-7-type-expression-normalization), govern identity, order and provenance.
- `source_drift`: private `StructuralTypeKey` memoization clones recursively owned children, expanding shared subtypes as trees. Replace only this mechanism in `crates/mizar-checker/src/type_checker.rs`.
- Intern immutable child nodes by exact structural comparison. Canonical child identity permits an equality shortcut; distinct identities still use exact structural comparison. Addresses never define order; hashes never establish equality.
- Retain existing recursive lexicographic ordering, dense final IDs and all reference remaps. Preserve head, ordered arguments, positive/negative attributes, deterministic type/attribute source selection and worst-status merge.
- Internal keys are transaction-local; public tables, signatures, diagnostics, serialization and proof/acceptance authority do not change. Valid acyclic normalized tables remain the input domain; no new cycle semantics or resource limit.
- Resolver, Core, Kernel, source producers, owner-gated features, receipt inventory and verification policy are outside scope. No spec, `.miz`, expectation, trace or coverage-audit change.
- Tests extend `crates/mizar-checker/src/type_checker/tests.rs`; owner plan links this contract. No module boundary changes.

## Test matrix and measurement

Case cap: six new tests; existing normalization, mode, attribute, inference and deterministic-output tests remain active.
1. Small acyclic tables: a test-only recursively expanded reference oracle yields identical grouping, exact final order/remap and canonical records; include empty table and forward physical references.
2. Permuted physical IDs and duplicate equivalent subgraphs: complete canonical tables agree and old references map to corresponding canonical identities; canonicalizing again is idempotent.
3. Equal and distinct heads, argument order/length, attribute symbols/arguments/polarities and error kinds: only identical structures merge; include equal prefixes and independently allocated equal keys.
4. Equivalent groups with different type/attribute sources and Known/Degraded/Error status: deterministic source and attribute provenance plus worst status survive remapping.
5. Geometric shared type-argument DAGs: retained nodes/edges scale with the DAG, exact child references and final ordering remain valid at depths infeasible for tree expansion.
6. Shared positive/negative attribute-argument DAGs: same scaling and identity guarantees across both polarity lists.

Establish the shared private-table fixture and one passing setup before expanding the matrix. Reuse A01/A06 build/run separation, geometric fixed inputs and process wall/RSS measurement, with logs outside doc. Compare old/new on identical bounded workloads; report unavailable allocation counters and avoid noisy timing thresholds. Larger new-only DAGs establish retained sharing, not general end-to-end speedup.

## Reviews, verification and exit

Independent specification/test-intent, sufficiency, precision/trust, removable-volume, source/document consistency and final quality reviews apply.
Freeze: both Checker/Test `lint_policy` suites, including links/fragments/volume. Implementation: fmt; all-target/all-feature Clippy with warnings denied; both lint suites; complete Checker tests; type-elaboration corpus and short genuine source-to-artifact Driver check. Existing deterministic and remapping tests run with their owner group.
Unchanged evidence/policy/cache/snapshot and resolver edit-versus-clean heavy matrices defer to sealed integration. Full `cargo test` follows existing cadence only; this bounded lane has no push or cadence trigger.
Exit: exact semantic/output preservation, shared-DAG scaling evidence, required checks and reviews pass, then a task-only local implementation commit following the freeze commit.
