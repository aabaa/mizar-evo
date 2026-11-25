# Task PERF-C04: Precise dependency and session reuse
Canonical language: English; [Japanese pointer](../ja/PERF-C04.md).
Status: frozen; full tier (dependency/reuse boundaries and public cache APIs).
Owner: [Cache plan](../../mizar-cache/en/00.crate_plan.md).
Consumers: [Driver plan](../../mizar-driver/en/00.crate_plan.md), [VC plan](../../mizar-vc/en/00.crate_plan.md); C03 and D01.
Dependencies: A01, B03; shared C03/C04 design first.
Authority: spec [modules](../../../spec/en/12.modules_and_namespaces.md), [registrations](../../../spec/en/17.clusters_and_registrations.md), [build](../../../spec/en/23.package_management_and_build_system.md); architecture [dependencies](../../architecture/en/18.dependency_fingerprint.md), [reuse](../../architecture/en/22.incremental_verification_contract.md).

## Shared C03/C04 boundary

Cache owns comparison and key projection; producers own dependency values. C04 supplies inputs before C03 consumes them for module, declaration and VC reuse. Decisions confer no proof acceptance, publication, currentness or scheduler completion. C03 retains execution integration and witness replay; Build retains reverse task edges. No kernel skip is authorized.
Importer dependencies cover interfaces, accepted registration views and lookup search universes, including unsuccessful name/registration searches. A miss depends on the complete searched namespace/view, not an absent symbol alone. Until a producer supplies finer complete coverage, use its conservative whole visible interface/view; missing coverage remains uncacheable. Local implementation/proof-body changes alone do not invalidate importers; acceptance/activation changes are interface changes. Unknown targets, incompatible schemas, incomplete/contradictory footprints and missing validation force misses.
Use identical canonical fingerprints for rebuild comparison and key projection. Compare additions, removals and identity/domain/schema/value changes. Keep source, local proof, policy and toolchain dependencies for their owning phases. C04 supplies no semantic lookup traces or native semantic coverage without producers.

## Implementation scope

- Extend existing Cache fingerprint/evaluator APIs for lookup-universe dependencies, canonical fail-closed footprint comparison and cache-key projection. Preserve existing enum/hash encodings for existing inputs.
- Reuse import-scoped ClusterDb views under the complete canonical request and accepted-origin state, with reverse origin-to-view invalidation on replacement/removal and unchanged refusal order. Preserve owned-return compatibility; D01 owns subsequent checker consumption.
- Share successful immutable dependency-summary reads/verification within one captured snapshot, keyed by explicit root, module, artifact and expected hash. Current binding/authorization checks remain outside memoization; changed snapshots/roots/hashes revalidate; failures do not become successful empty summaries.
- Narrow only supported native Frontend cache keys to actual lexical/parse inputs and compatibility. Keep complete current source/dependency/raw-payload/lineage validation, runtime identity, and unsupported-profile refusals. SourceLoad and semantic phase keys retain their contracts.
- Index immutable VC slice lookup and share canonical VC/context fingerprint work without changing ordering, bytes, completeness, evidence authentication or proof-reuse eligibility.

Owners: [fingerprints](../../mizar-cache/en/dependency_fingerprint.md), [views](../../mizar-cache/en/cluster_db.md), [frontend adapter](../../mizar-driver/en/frontend_adapter.md), [VC slices](../../mizar-vc/en/dependency_slice.md).
Gaps: `source_drift` (unconnected deltas, repeated reads/views, linear lookup); `test_gap` (invalidation controls). No spec, diagnostics, recovery, acceptance, coverage/audit, receipt-inventory or full-test policy change; owner-gated routes remain excluded.

## Test matrix and exit

Extend existing named Rust tests; cap twelve families, split by owner files:
1. Cache: unchanged/permuted complete footprints reuse; local implementation edits rebuild locally and preserve importer dependencies.
2. Cache: interface/registration/search-universe additions, removals and changes invalidate visible consumers, including previously absent candidates.
3. Cache: incomplete/unknown/schema/conflicting or forged footprints fail closed; key projection agrees with rebuild decisions.
4. Views: canonical equivalent requests reuse materialization; visibility/policy/schema/toolchain/traversal differences do not alias.
5. Views: changed/deleted visible origins evict dependents; unrelated/unchanged origins preserve valid views; stale/missing/rejected inputs refuse.
6. Driver: repeated dependency imports share verified reads within a snapshot with unchanged canonical output and source provenance.
7. Driver: new snapshot/root/module/path/hash and corruption/missing artifacts cannot reuse incompatible memoized summaries.
8. Driver: verifier-only changes preserve Frontend keys; actual lexical/parser/source/edition/runtime changes invalidate; complete payload checks remain.
9. Driver: cold/warm/disabled/unsupported/stale/cancelled routes preserve clean outcomes and existing refusal/error precedence.
10. VC: indexed lookups equal linear lookup for every present/absent VC and preserve vector order/renumbering behavior.
11. VC: shared fingerprints equal independent canonical values, including unsupported/unknown inputs and changed context/goals.
12. Integration: dependency projection, Store miss/hit/deletion and existing Build reverse-edge scheduling preserve clean results and proof non-authority.
Reuse Cache unit/incremental-contract, Driver source-load/native-cache and VC tests. No new language fixtures or semantic coverage credit.
Review specification/test intent, sufficiency, precision/trust, volume, source/docs and final gates/score.
Run fmt, all-target/all-feature Clippy, both mandatory lint-policy suites, Cache/VC/Driver groups, cache standard and affected resolver edit-versus-clean checks, plus short E2E. Full test only on protocol triggers. Use A01 before/after methodology; evidence outside doc, no numeric speed gate.
Exit: seams/matrix pass, paired boundaries agree, local commit; unsupported producer/consumer coverage remains outside C04.
