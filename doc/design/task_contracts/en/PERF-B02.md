# Task PERF-B02: Share resident and decoded immutable IR

Canonical language: English; [Japanese pointer](../ja/PERF-B02.md).
Status: frozen for implementation. Full tier: changes internal typed storage behavior.
Owner: [IR plan](../../mizar-ir/en/00.crate_plan.md). Consumers: existing Driver publishers and IR readers.
Dependencies: PERF-A01 resource/provenance method and PERF-A06 genuine pipeline baseline; PERF-B01 uses the unchanged IR interface. Reuse pending-lane evidence without importing their changes.

## Authority and scope

Preserve [immutable snapshots](../../architecture/en/01.ir_layers.md#irs-are-immutable-snapshots), [module memory rules](../../../spec/en/12.modules_and_namespaces.md#1263-memory-model), [proof checking](../../../spec/en/16.theorems_and_proofs.md), and [reproducible builds](../../../spec/en/23.package_management_and_build_system.md).
The [storage owner](../../mizar-ir/en/storage.md#typed-handles) retains handle/schema/type validation, decoder isolation and lifetime authority; [cache validation](../../mizar-ir/en/cache_adapter.md) remains unchanged.
Gap: performance `source_drift`: resident reads already share an Arc, but blob reads hash immutable process-owned bytes and decode on every get. PERF-B01 retained decoders still clone on each call.
Reuse the schema-bound content hash established when immutable owned bytes enter blob storage. External/cache bytes still require existing authentication; no persisted validation bypass.
Memoize successful typed blob reads only for the exact sealed slot inside one service, after ordinary validation. This conservatively isolates schema, Rust type, snapshot/lineage/context and decoder instance even when bytes coincide. Resident reads retain existing Arc sharing.
Keep a private least-recently-used working set of at most sixteen decoded slots per service. Eviction drops only storage's decoded Arc; callers and producer captures retain their existing lifetimes. This bounds entry count, not arbitrary payload size or producer-owned retention; scheduler residency belongs to PERF-C02.
Run decoders outside the storage mutex. Do not wait for in-flight decoding: arbitrary reentrant decoders make cross-slot waiting unsafe. Concurrent cold reads may duplicate work; publish one successful Arc while still resident. Errors/panics are not memoized. Collection during decoding must not repopulate removed slots.
Affected artifacts: storage.rs and its existing tests, the existing Driver request.rs unreadability fixture, paired storage documentation and owner links, this contract pair. No public API/type/field, artifact/schema/identity bytes, language behavior, diagnostics, proof/acceptance authority, receipt inventory, full-test policy, owner-gated scope or audit/trace credit changes.

## Test matrix and measurement

Reuse existing storage fixtures. Case cap: six groups; extra cases require an authority-based sufficiency finding.
1. Resident and forced-blob repeated reads preserve values and Arc identity; repeated warm blob reads make no decoder or content-hash calls.
2. Equal bytes in distinct slots with distinct decoder captures, schema, type and snapshot/context remain isolated; existing sibling-slot validation remains intact.
3. Concurrent cold reads and reentrant decoders terminate without storage-lock deadlock; warm reads share the published Arc. Existing panic/error controls fail closed and retry rather than becoming cached successes.
Driver's [unreadable Frontend control](../../mizar-driver/en/request.md#commented-draft-capture-and-retention) starts cold after working-set eviction; retain its expected errors, no-write and prior-artifact assertions.
4. Exceed the working-set bound, refresh a recent slot and evict an older one; eviction releases storage ownership, subsequent reads decode again, and caller-held Arcs remain valid.
5. Warm-cache collect/retain/protected-root/reseal and a decode-versus-collect race preserve existing stale/collected errors without resurrecting slots; cache adapter rejection and deterministic lifetime suites retain their outcomes.
6. Compare identical geometric storage reads before/after using A01 provenance/wall/CPU/RSS conventions and explicit decode counts; reuse A06/B01 source-to-artifact baselines as context, run genuine success/rejection/readback, and mark integrated B01 performance or allocation/clone metrics unavailable when unmeasured. No numeric speed gate or semantic coverage claim.

## Reviews, verification and exit

Independent specification/test-intent/trust review precedes freeze; sufficiency, implementation precision, removable-volume, source/EN-JA consistency and final quality reviews cover the whole unit.
Freeze runs both lint_policy suites including link/fragment checks. Implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint suites, all IR tests, affected Driver source_load snapshot/replay/refusal tests and representative source-to-artifact/corpus checks. Heavy unchanged evidence-participant obligations remain for sealed integration.
Full cargo test only on a named protocol trigger; this push:no lane counts once when landed. Exit: bounded exact-slot sharing, fail-closed controls and reproducible measurements, task-only local freeze and implementation commits. Language-intent or unavoidable receipt/full-test-policy changes stop for Muse.
