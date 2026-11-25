# Task PERF-D01: Cluster and overload search
Canonical language: English; [Japanese pointer](../ja/PERF-D01.md).
Status: frozen; full tier. Owner: [Checker plan](../../mizar-checker/en/00.crate_plan.md).
Purpose: implement [roadmap PERF-D01](../../performance_optimization_roadmap.md#work-packages); consumers remain existing Checker/Core handoffs.
Dependencies: completed PERF-A01 measurement method/baselines, B03 resolver indexes and B04 type canonicalization; preserve their unchanged APIs and separate ownership. C04 owns import-view residency/invalidation.

## Authority and scope

Authority: specification [registrations](../../../spec/en/17.clusters_and_registrations.md), [overloads](../../../spec/en/19.overload_resolution.md), and [type system](../../../spec/en/03.type_system.md).
Owners: [registration database](../../mizar-checker/en/registration_resolution.md), [closure and termination](../../mizar-checker/en/cluster_trace.md#task-17-cluster-loop-and-bound-data-layer), [fact queries](../../mizar-checker/en/type_checker.md#task-11-type-facts-and-queries), [specificity](../../mizar-checker/en/overload_resolution.md), [Cache views](../../mizar-cache/en/cluster_db.md).
`source_drift`: activated registration lookup and fact queries scan whole tables; closure repeatedly scans all rules; source overload paths scan unrelated sites and repeat immutable type relations.
Index trigger/registration ID and subject/predicate facts without duplicating payloads. Replace full-rule saturation with antecedent-indexed scheduling that preserves canonical pass/position order, trace provenance, duplicate handling, first fatal failure, existing bounds and incomplete status.
Group viable overload candidates by site before pair generation/validation; reuse specificity only inside an immutable invocation under complete type-pair/context identity. Retain all explicit comparison records, ambiguity, malformed-input diagnostics, viability evidence checks and ordinary-root rules.
Internal design may use ordered entry IDs, canonical-key ranges and invocation-local memoization. No global or cross-context semantic cache; indexes confer no evidence or proof authority.
Measure genuine import-scoped Cache API construction/filtering/cloning and C04 reuse/invalidation where available. No production Checker consumer currently exists; do not fabricate one or move Cache ownership into Checker. Preserve C04's complete request/accepted-origin boundary and owned-return compatibility.
Forbidden: language/test-intent, diagnostics/recovery, proof/acceptance or resource-limit changes; owner-gated scope; receipt/inventory/full-test policy changes; spec/.miz/expectation/trace/audit or AGENTS/protocol edits; other-lane changes.
Affected source: Checker registration_resolution.rs, cluster_trace.rs, typed_ast.rs, type_checker.rs, source_overload.rs and existing private tests as needed. Owner documents change only for boundary changes. No coverage/owner/semantic-deferral change.

## Test matrix and measurement

Cap six groups; existing owner regressions remain active; extra cases require a cited authority requirement.
1. Registration lookups: shuffled insertion, duplicate triggers, sparse/missing IDs and rejected/pending records equal canonical linear-reference results.
2. Fact point queries: independent linear oracle across subjects/predicates/polarities/provenance/statuses and visible/hidden/missing contexts; duplicate insertion, cloning and subsequent insertion preserve order and contradictions.
3. Closure: independent scan-order oracle on geometric chains/branches, reverse dependencies, duplicate antecedents, zero-antecedent and unreachable rules; exact generated order/provenance and permutation stability remain.
4. Closure failures: existing direct/indirect loops, conflicts, duplicate outputs, depth/generated bounds, invalid activation/trigger/fingerprint and replay checks retain exact failure/traces, including first-fatal order.
5. Overloads: multiple sites and repeated parameter pairs, viable/rejected candidates, equivalent/incomparable/refined roots and malformed comparison payloads retain complete graph/selection and ambiguity outputs; differing type/context invocations cannot share results.
6. Views: existing Cache visibility/canonical-order/refusal tests and available C04 request/origin-change controls preserve filtering, reuse and invalidation; unsupported Checker consumption remains unavailable.
Existing tests: private suites in [registration](../../../../crates/mizar-checker/src/registration_resolution.rs), [closure](../../../../crates/mizar-checker/src/cluster_trace.rs), [typed tables](../../../../crates/mizar-checker/src/typed_ast.rs), [fact queries](../../../../crates/mizar-checker/src/type_checker/tests.rs), [overloads](../../../../crates/mizar-checker/src/overload_resolution.rs); [source integration](../../../../crates/mizar-checker/tests/source_overload.rs), [refusals](../../../../crates/mizar-checker/tests/source_overload_refusal.rs), [Cache views](../../../../crates/mizar-cache/src/cluster_db/tests.rs), and [type corpus runner](../../../../tests/check.sh). No rebaselining; establish an existing fixture and passing setup before expansion.
Follow A01's fixed-input geometric before/after method: separate build/run, wall/CPU/RSS, record revision/toolchain/concurrency and raw evidence outside doc. Measure lookup/closure/site work and owned-view clone/materialization costs; mark unavailable allocation/native-consumer measures, no numeric speed gate.

## Reviews, verification and exit

Independent specification/test-intent review before freeze; sufficiency, precision/trust, removable volume, source/docs and final quality reviews afterward.
Freeze: both lint_policy suites including links/fragments/volume. Implementation: fmt; all-target/all-feature Clippy -D warnings; both lint suites; complete Checker tests; Cache view tests for measured API; type-elaboration corpus and short genuine Driver source-to-artifact check.
Run affected termination/determinism/evidence checks with owner tests; unchanged receipt/proof/kernel/cache-admission/resolver-heavy obligations defer to sealed integration. Full cargo test only on existing cadence triggers; lane push:no counts on landing.
Exit: frozen contract committed, search mechanisms preserve matrix behavior, available measurements and required checks/reviews pass, then local implementation commit.
