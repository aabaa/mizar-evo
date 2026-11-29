# Task PERF-E03-canonical-binary: Canonical binary publication migration
Canonical language: English; [Japanese pointer](../ja/PERF-E03-canonical-binary.md).
Status: frozen. Tier: full. Owner: [Artifact plan](../../mizar-artifact/en/00.crate_plan.md#responsibility); consumers: Build, Driver, IR, Cache, Resolve, Proof, Doc and LSP.
Dependencies: reviewed [PERF-B07](./PERF-B07.md), [PERF-A07](./PERF-A07.md), landed B08; [roadmap](../../performance_optimization_roadmap.md#work-packages). The original [PERF-E03](./PERF-E03.md) remains historical, with its completion unchanged.
Authority: [spec23.4/23.5](../../../spec/en/23.package_management_and_build_system.md#2351-mizirjson-artifact-format), [spec23.7.7](../../../spec/en/23.package_management_and_build_system.md#2377-storage-format-cluster-db-resolution-trace-diagnostic-explanation), [store](../../mizar-artifact/en/store.md#canonical-binary-publication), [manifest](../../mizar-artifact/en/manifest.md#scope). Owner decision G-PERF-E03-SPEC-MIGRATION authorizes the EN/JA specification and physical schema transition below.

## Scope and decisions

`design_drift`: B07 proposes binary publication but current store publishes JSON. `source_drift`: semantic IR producers still retain JSON bytes. Implement the store-owned envelope defined below, reuse CanonicalJson as the schema projection, and preserve its existing semantic hash frames/exclusions, schema versions, occurrence identities and all downstream validation.
Binary is the default physical publication, including manifests and witnesses; existing manifest-referenced paths (including legacy .json suffixes) remain stable. Explicit JSON serialization helpers remain compatibility/export APIs. A separate format-dispatch parser accepts canonical legacy JSON and binary; the strict JSON parser stays strict. Recognized corrupt binary never retries JSON. No dual-write, path probing or alternate publication index.
Migrate genuine Driver semantic blob producers/decoders to binary; preserve existing already-binary retained native frames, storage lineage and typed owner validation. Migrate Cache record headers to this codec with record envelope v2; read legacy v1 JSON headers explicitly, retaining cache keys, opaque payload bytes and validation/miss policy. Cluster-db has no on-disk implementation: migrate its specified format, without inventing a persistence service.
Change store.rs, cache_store.rs, genuine Driver consumers and existing tests, paired spec23 and store/architecture boundaries and necessary paired owner links. No parallel semantic arena, new crate/dependency, compression, mmap, selective authentication, DAG persistence or query index. No language intent, proof/acceptance, diagnostics policy, source replay, owner-gated work, audit/trace credit or verification policy change.

## Physical schema

Freeze the [store binary envelope](../../mizar-artifact/en/store.md#canonical-binary-publication): portable little-endian fixed-width framing, one required uncompressed value section, whole-envelope domain-separated integrity and bounded strict decoding. Reuse the canonical value tree; semantic JSON hashes and logical schema versions remain independent of physical encoding. No authenticated partial-read or proof-authority claim.
Compatibility window: v1 readers accept canonical legacy JSON at the same selected path; new store publications use binary except explicitly mandated exact JSON transports. JSON export remains explicit and deterministic. Logical schema_version checks and manifest/witness/currentness validation remain mandatory after decoding.

## Test matrix and measurement

Cap: six case families in existing fixtures; no new shared fixture needed.
1. Scalars, Unicode/control strings, nested arrays/objects and geometric payloads: exact independently assembled binary vector, deterministic round-trip, unchanged JSON projection and semantic hashes; compare bytes and encode/decode cost using A07 methodology outside doc.
2. Truncated/changed header, version/count/kind/flags/offset/length/digest/payload, trailing bytes: reject before exposing values; no legacy fallback.
3. Validly rehashed invalid tags, UTF-8, duplicate/out-of-order keys, impossible lengths/counts and excessive nesting: bounded refusal, no panic or oversized allocation.
4. Legacy canonical JSON plus explicit export: identical logical schemas/hashes; strict JSON still refuses binary; incompatible logical versions still refuse.
5. Existing store/manifest/witness/determinism and genuine source publication/readback: binary default, unchanged atomic/path/symlink/hash/currentness and independent evidence checks; negative corruption controls use physical-aware fixtures.
6. Cache v2 header/legacy v1 read and genuine retained semantic IR blob round-trip/spill and downstream Resolve/Doc/LSP: identical typed outputs, origin/lineage and import projections; already-binary frames unchanged.

## Reviews, verification and exit

Independent specification/test-intent review before freeze; sufficiency, precision/trust, removable-only volume, source/document consistency and final nine-gate quality reviews over the complete pair.
Freeze: both lint_policy suites including links/fragments/volume. Implementation: fmt; all-target/all-feature Clippy -D warnings; both lint_policy suites; complete Artifact, Build determinism, affected Driver/IR/Cache/Resolve/Proof/Doc/LSP owner groups and genuine Driver publication. Jobs four. Run affected canonical-bytes/schema, publication/witness/currentness/cache matrices immediately; full cargo test if their impact cannot be bounded, otherwise defer full to sealed integration (push:no lane).
Exit: approved EN/JA physical specification, deterministic validated binary publication and internal semantic storage, JSON compatibility, measured size/cost with limitations, all required reviews/checks passing, freeze then implementation commits counting as one changed task.
