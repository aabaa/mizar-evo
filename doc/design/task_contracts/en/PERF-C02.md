# Task PERF-C02: Captured-task lifetimes and blob memory budgets
Canonical language: English; [Japanese pointer](../ja/PERF-C02.md).

Status: frozen bounded first slice. Primary owner: [mizar-ir](../../mizar-ir/en/00.crate_plan.md); consumer: [mizar-driver](../../mizar-driver/en/00.crate_plan.md).
Purpose: connect captured workers to explicit storage lifetimes and bound storage-owned blob working memory without making live outputs unreadable.
Dependencies: PERF-B02 and the landed [PERF-C01 lifecycle](PERF-C01.md); both exist. Gate tier: full, new storage policy seam and scheduler lifetime behavior.

## Authority and boundaries

- [Roadmap](../../performance_optimization_roadmap.md), PERF-C02 and dependency rules; [language §23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility); [IR architecture](../../architecture/en/01.ir_layers.md).
- Preserve [storage placement](../../mizar-ir/en/storage.md#placement-policy), [retain/collect](../../mizar-ir/en/storage.md#retain-and-collect), [publisher hashing](../../mizar-ir/en/publisher.md#canonical-hashing), [dispatch ownership](../../mizar-build/en/phase_dispatch.md#ownership-boundary) and [captured workers](../../mizar-driver/en/driver.md).
- `source_drift`: collect scans all snapshots and rescans slots for each blob; hashing and sealed-value destruction extend global locks. Encoded blobs are memory-only and the decoded cache has only an entry bound. `test_gap`: captured workers have no explicit task lifetime/collection integration.
- Scope: canonical blob storage and the existing C01 captured native route. Index physical slots by snapshot and count blob references across snapshots and sibling slots. Hash immutable candidates outside Storage/Publisher locks; keep authoritative validation and publication freshness serialized. Drop collected payloads/decoders outside the Storage lock.
- Add opt-in encoded-byte and decoded canonical-byte budgets without breaking existing StoragePolicy construction. Preserve the existing decoded entry cap. Spill encoded bytes exceeding the configured memory budget to private temporary files; validate disk bytes against the existing storage fingerprint before decoding. Clean files after the last storage/read owner; fail closed on I/O/corruption. Defaults preserve the existing route.
- Budget charges cover storage-owned encoded buffers and canonical-byte weights of cached decoded blobs, not arbitrary resident `seal<T>` values, producer decoder captures, transient hashing/read buffers or caller-held Arcs. Total process RSS and broader producer residency are deferred.
- Captured task owners retain exact dependency outputs through completion, then release on success/failure/cancellation. Collect only with every returned/in-flight output protected; unknown LSP/cache/commit readers retain existing owners. Result handles remain readable. No Build-to-IR dependency or new scheduler semantics.
- No language/spec intent, proof acceptance, diagnostics/recovery, canonical bytes/identity, cache/reuse validation, receipt inventory, full-test policy, owner-gated, AGENTS/protocol, PERF-C03 or PERF-D05 changes. Audit/trace coverage stays unchanged.

## Artifacts and test matrix

Source: `mizar-ir/src/{storage,publisher}.rs`, `mizar-driver/src/driver/scheduler.rs`; crate paths are under `crates/`. Owner EN/JA storage, publisher and Driver documents change only for these boundaries. No `.miz` or expectation changes.
Reuse existing genuine captured SourceLoad/Frontend fixture and existing IR allocation/lineage fixtures; establish the captured lifetime setup before expanding it. Cap: six test families:

1. Tiny/zero versus ample encoded/decoded budgets: identical handles, payloads and storage fingerprints; encoded resident and decoded charged bytes stay within budget; oversized values remain readable from disk.
2. Shared blobs across snapshots and physical siblings: collecting one snapshot preserves the others, retained/protected outputs survive, and the last reference removes the backing file; repeated collection is idempotent.
3. Corrupt/unreadable disk backing refuses decoding; failed spill leaves no published output or leaked temporary file. Existing schema/type/cache validation and stale/reseal outcomes remain intact.
4. Decoder and collected payload/decoder destructors reenter Storage without deadlock; decode versus collect cannot resurrect a removed slot; caller-held reads survive collection.
5. Genuine captured workers: dependency task owners exist while active and drain after success/failure/cancellation; collection preserves all returned results and canonical worker-one/two equivalence, obsolete publication refusal and external retain owners.
6. Publisher hash preparation races snapshot replacement/parent collection: final authoritative checks still refuse invalid publication; existing identity/hash and legacy/deferred/cache owner regressions remain unchanged.

## Gates and exit

Independent specification/test-intent review before freeze; then sufficiency, precision/trust, removable-only volume/scope, consistency and final quality reviews. Full-tier hard gates apply.
Freeze: both required `lint_policy` suites including links/fragments. Implementation: fmt; all-target/all-feature Clippy with warnings denied; both lint suites; `cargo test -p mizar-ir`; `cargo test -p mizar-build`; `cargo test -p mizar-driver`; proof-verification E2E. Build jobs four.
Run changed snapshot/lifetime/cache obligations in the owner suites; unchanged participant/name-byte, evidence snapshot-policy and complete-cache matrices defer to sealed integration. Full `cargo test` follows existing cadence only; this lane has no push/full trigger.
Exit: budget/readback and lifetime cases pass, canonical/freshness/trust boundaries survive reviews, freeze and implementation committed locally as one changed task.
