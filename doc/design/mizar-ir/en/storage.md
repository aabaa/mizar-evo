# mizar-ir Storage

> Canonical language: English. Japanese companion:
> [../ja/storage.md](../ja/storage.md).

## Purpose

This document specifies the storage boundary for `mizar-ir`.

`mizar-ir` owns compiler-internal storage slots for sealed phase outputs and
typed `PhaseOutputRef<T>` handles. It consumes snapshot and IR-local identity
from `mizar-session` and `mizar-ir::identity`. It does not own artifact
publication, cache-key construction, dependency fingerprints, proof acceptance,
trusted status, verifier policy selection, or kernel acceptance.

Storage is an optimization and lifetime boundary. Moving an output between
resident memory and a content-addressed blob must not change source semantics,
artifact schemas, cache authority, or proof status.

## Storage Model

The storage service stores one record per phase output:

- identity metadata: `PhaseOutputId`, `BuildSnapshotId`, `PipelinePhase`,
  `WorkUnit`, `OutputKind`, content hash, side-table hash, and lineage;
- a runtime kind tag and schema version for the stored payload;
- a typed payload location: resident memory or an internal blob;
- side-table records for source-map, diagnostic, explanation, and
  documentation-attachment references;
- storage-visible lifetime state: sealed/unsealed, retain owners, protected
  roots, and collection status.

Current/obsolete publication eligibility is not owned by storage. Later
publisher and snapshot-replacement logic supplies currentness checks and
explicit protection roots; storage records owning `BuildSnapshotId` values and
retention state but does not decide which snapshot is current.

The handle returned to consumers is `PhaseOutputRef<T>`. The type parameter is
a compile-time expectation for the output payload. Runtime storage still checks
the kind tag before returning `Arc<T>` so that a handle cannot reinterpret bytes
as another IR kind.

Slot numbers, arena ids, memory addresses, worker ids, temporary filenames, and
retain counters are storage implementation details. They are not stable
identity inputs and must not appear in published artifacts.

## Slot Lifecycle And Sealing

Storage uses a two-step lifecycle:

1. A producer allocates a private pending slot for one snapshot, phase, work
   unit, and output kind.
2. The producer seals the slot exactly once with the complete payload,
   side tables, and lineage, after the publisher has validated the producer
   context.

Only sealing returns a `PhaseOutputRef<T>`. Pending slots are invisible to
other tasks, artifact projection, cache writing, and current publication.
Reading a pending slot by id is rejected as `UnsealedOutput`. Sealing a slot
twice is rejected as `AlreadySealed`. Mutating a sealed output is not supported.
Before storing the payload, storage validates that the supplied lineage still
matches the canonical `PhaseOutputId` assigned by the identity module. A cloned
or mutated lineage whose content hash, side-table hash, parents, named inputs,
or producer metadata no longer match its output id is rejected as
`InvalidLineage` and the pending slot is abandoned.

A sealed handle is immutable:

- the payload location may be resident or blob-backed, but the logical payload
  is fixed;
- side-table records are fixed and identified by their hash;
- content and side-table hashes are fixed;
- lineage is fixed;
- retain and collect state may change only the storage lifetime, not the
  output value.

If sealing fails after allocation, the pending slot is abandoned and eligible
for collection. Abandoned pending slots never become current outputs.

## Typed Handles

`PhaseOutputRef<T>` must contain enough metadata to validate reads without
consulting a producer:

- `PhaseOutputId`;
- owning `BuildSnapshotId`;
- phase, work unit, and output kind;
- content hash and side-table hash;
- storage generation or equivalent stale-handle guard;
- the runtime kind tag expected for `T`.

`get<T>(&PhaseOutputRef<T>)` succeeds only when the slot exists, is sealed, has
not been collected, belongs to the same generation recorded in the handle, and
has the expected runtime kind tag. A type mismatch is an internal API error and
must fail closed; storage must not downcast or deserialize into an unrelated IR
kind.

For blob-backed payloads, the typed read path first validates the handle
generation, runtime kind tag and schema version. The schema-bound blob content
hash is established when storage takes ownership of immutable bytes at sealing;
immutable memory-backed reads reuse that identity without rehashing. External/cache bytes still undergo
their existing authentication. A cold read decodes only through the schema
binding registered for that exact output kind and `T`. Schema mismatch, kind
mismatch, corrupt bytes, or missing codec data
fail closed as storage errors; the read path must not infer another kind,
reinterpret bytes, or synthesize cache validation.
Producer-provided decoders run outside the storage mutex. Decoder errors or
panics fail closed as `CorruptBlob` and must not poison storage or turn a cache
record into authority.

Successful decoded values share an `Arc` within the exact sealed physical slot,
isolating its type, schema, snapshot/context and decoder even for equal bytes.
A private LRU working set holds at most sixteen decoded slots per service;
eviction releases storage's Arc,
not caller-held values or producer captures. Errors and panics are not cached.
Concurrent cold reads may decode independently without waiting; a still-resident
winner is shared after decoding. Discarded decoded values are destroyed outside
the storage mutex. Collection removes cached values and prevents
an in-flight decode from repopulating a collected slot. These mechanisms grant
no cache, publication or proof authority.

Disk-backed reads authenticate the bytes against the schema-bound fingerprint
before decoding; immutable memory-backed reads retain the established identity.

The handle is not proof evidence. Possessing a handle, including a handle
rehydrated from cache by a later adapter, never upgrades proof status or trusted
status.

## Placement Policy

The resident-set rule is:

- handle metadata, identity indexes, lineage, and small side-table indexes stay
  resident;
- large payload bytes may spill to content-addressed internal blobs;
- collection removes unreferenced payload storage without changing published
  artifacts or source-level semantics.

The default spill threshold is **64 KiB of storage payload bytes**. Payloads
whose storage byte length is greater than 64 KiB are blob-backed by default;
payloads at or below 64 KiB remain resident by default. The threshold is a
performance and memory policy, not an identity rule. Changing it must not
change `PhaseOutputId`, content hash, proof status, or artifact projection.

Task 6 implements the policy with an explicit `StoragePolicy` so tests and
future build profiles can choose a lower or higher threshold. Producers that
already have storage bytes use the blob-aware sealing path; storage spills
those bytes when they exceed the threshold and decodes them only through the
registered runtime kind/schema binding. Producers that do not yet have
storage bytes use the resident sealing path until the later publisher
integration supplies storage encodings. The crate must not expose blob paths
as artifact data. Blob references are internal content-addressed references
keyed by payload hash and schema version.

Publisher `storage_payload` becomes `SealCanonicalOutputInput::canonical_bytes`;
spill threshold, blob encoding/decoding and fingerprinting use only this stream.
The fingerprint is exactly `content_blob_id(schema_version, storage_payload)`
with the existing `mizar-ir/content-blob/v1` domain and length framing. It is
internal integrity metadata, not semantic content hash, cache key or artifact id.
Canonical sealing retains this private fingerprint for both
resident and blob placement. The cache adapter authenticates supplied storage
bytes against that fingerprint after handle validation. A resident seal without
storage bytes has no fingerprint and cannot be encoded as a cache record.

`IrStorageService::with_memory_budgets` optionally bounds resident encoded blob
bytes and the canonical-byte charge of cached decoded blobs, alongside the
existing decoded entry cap. Defaults preserve memory-backed storage. Encoded
bytes beyond the budget use private temporary files whose lifetime follows the
last storage/read owner. Placement never changes logical identity. Arbitrary
resident values, decoder captures, transient read buffers and caller-held Arcs
are outside these budgets; they are not a total process-memory limit.

## Side Tables

Side tables are stored beside the sealed output, not inside published artifact
payloads. They may include stable references for:

- source maps and source ranges;
- diagnostic drafts or diagnostic identifiers;
- explanation request references;
- documentation attachment identifiers.

Real `mizar-diagnostics` integration is an `external_dependency_gap` until that
crate exists and exposes an integration seam. Until then, `mizar-ir` stores
stable side-table records without fabricating a diagnostics crate API.

Side-table changes are hashed separately from semantic payload bytes. The later
publisher spec defines when a side table is a semantic input. Storage preserves
the hashes it is given and does not decide cache compatibility.

## Retain And Collect

Storage lifetimes are explicit. A sealed output may be retained by owners such
as:

- dependent tasks that still need input handles;
- watch/LSP semantic snapshots;
- diagnostics or explanation requests;
- cache writers;
- artifact projection tasks that are reading sealed outputs.

`retain` creates a lifetime guard or registered owner for a `PhaseOutputId`.
`release` removes that owner. Current snapshot roots, active cache writers, and
artifact projection readers are represented to storage as explicit retain
owners or caller-provided protection roots, not as hidden driver or downstream
queries. `collect` may drop only outputs that are sealed or abandoned, have no
retain owners, are outside the caller-provided protection roots, and are not
covered by active in-crate guards.

For budgeted services, releasing the last owner also evicts the decoded working-set
entry; sealed slots, canonical backing and caller-held values remain readable.

If downstream ownership state is unknown, callers must keep the affected
outputs retained or protected. Collection is fail-closed: unknown protection is
treated as still live by omission from the collectable set, and storage must
not fabricate `mizar-driver`, `mizar-diagnostics`, publisher-token, cache-token,
or artifact-token APIs to discover liveness.

For batch builds, dependent tasks release their owners as soon as their
downstream output is sealed or the task fails. For watch and LSP, old snapshot
handles may remain readable while retained by stale diagnostics, explanation
requests, or semantic snapshot readers. After release, collection may remove
the old payload and subsequent reads fail as `CollectedOutput`.

Captured-execution publisher views may seal separate immutable physical slots for
one canonical output ID; ordinary `seal`, `seal_blob` and `seal_canonical` still
reject duplicates. Private slot identity routes each handle to its own payload and
decoder, even when canonical IDs and storage fingerprints match. `retain`,
`release` and protection roots apply to all live instances of an ID; new instances
inherit the union of existing retain owners, and `release` reports whether any
instance released the owner. Collection removes only its selected slot, preserving
live siblings, exact-handle generation checks and shared blob lifetime.

Collection is idempotent. Running it twice over the same snapshot and owner
state must not change the second summary except for zero additional drops.
Collection must not mutate sealed payload content, published artifacts,
dependency fingerprints, proof status, or cache validation results.

Collection visits a snapshot-local slot index and decrements per-physical-slot
blob references across snapshots and sibling slots. Collected payloads, decoder
captures and backing files are destroyed after releasing the storage mutex.

## Snapshot Replacement Boundary

Task 13 adds current/obsolete snapshot state. Storage prepares for that rule by
recording the owning `BuildSnapshotId` on every slot and by keeping lifetime
state separate from current-publication eligibility.

After replacement, old snapshot outputs may remain readable while retained or
may be used as validated cache input by later cache-adapter logic. They cannot
be published as current results. Storage does not infer currentness from
`BuildSnapshotId` ordering or hash comparisons.

## Error Handling

| Condition | Handling |
|---|---|
| read before seal | Reject as `UnsealedOutput`; no handle may be published. |
| double seal | Reject as `AlreadySealed`; preserve the first sealed value. |
| pending slot missing from this storage service | Reject as `UnknownSlot`. |
| unknown sealed output id | Reject as `UnknownOutput`. |
| collected slot read | Reject as `CollectedOutput`; do not recreate a handle implicitly. |
| runtime kind mismatch | Reject as `TypeMismatch`; never reinterpret bytes. |
| lineage no longer matches canonical output id | Reject as `InvalidLineage` and abandon the pending slot. |
| corrupt internal blob | Reject as `CorruptBlob` and let the caller rerun the producer or treat a cache-origin value as a miss. |
| private spill write failure | Reject as `BlobWrite` and abandon the pending slot; publish no handle. |
| stale generation | Reject as `StaleHandle`; do not reuse storage slots across incompatible handles. |

All storage errors fail closed. If an error originates from cache rehydration,
the later cache adapter treats it as a cache miss before exposing a handle.

## Public Enum Forward-Compatibility

`StoragePlacement` and `StorageError` are `#[non_exhaustive]` for downstream
crates. Future storage placements, blob policies, stale-handle guards, and
fail-closed validation errors may be added without breaking external
exhaustive matches. This module has no intentional exhaustive public-enum
exception; `mizar-ir` internal matches may remain exhaustive where they are
crate-local checks.

## Tests

- canonical resident/blob fingerprints bind cache bytes; noncanonical resident
  seals lack a fingerprint and remain uncached.

Tasks 5 and 6 must cover:

- pending outputs are invisible and cannot be read as sealed handles;
- double seal is rejected and the first sealed value remains unchanged;
- `PhaseOutputRef<T>` round-trips the expected type and rejects mismatches;
- payloads over the configured spill threshold round-trip through a
  content-addressed blob;
- collection drops exactly unretained eligible outputs;
- retained outputs survive session or snapshot replacement until release;
- collection is idempotent;
- handle possession does not imply proof authority or trusted status.
