# Task PERF-E05: Compact payloads and selective compression
Canonical language: English; [Japanese pointer](../ja/PERF-E05.md).
Status: frozen. Tier: full. Owner: [Artifact plan](../../mizar-artifact/en/00.crate_plan.md#responsibility); consumers: Driver, Cache, Build, Resolve, Proof, Doc and LSP.
Dependencies: [B07](PERF-B07.md), [E03 binary migration](PERF-E03-canonical-binary.md), [B08](PERF-B08.md), [A07](PERF-A07.md), [roadmap E05](../../performance_optimization_roadmap.md#work-packages).
Authority: [spec23.5.1](../../../spec/en/23.package_management_and_build_system.md#2351-mizirjson-artifact-format), [spec23.7.7](../../../spec/en/23.package_management_and_build_system.md#2377-storage-format-cluster-db-resolution-trace-diagnostic-explanation), [store binary format](../../mizar-artifact/en/store.md#canonical-binary-publication), [B07 identities](../../mizar-artifact/en/store.md#semantic-bank-and-optional-sharing).

## Scope and decisions

`source_drift`/`test_gap`: E03 repeats strings, fixed-width numbers and complete value subtrees; no production cold compression exists. Add store-owned physical v2 as defined in the owner format, preserving v1 and canonical legacy JSON reads, strict JSON export, logical schemas, semantic hash frames/exclusions, and every downstream validation.
Share exact strings/keys and complete value subtrees within each file using deterministic text and postorder node tables; pack lowercase hexadecimal hashes and zigzag integers. Source ranges, dependencies, typed references and interface payloads retain their complete logical values. Physical ordinals never replace semantic identities, occurrence IDs or provenance. No new semantic equality or B08 persistence API.
Use the existing single-section envelope: hot files remain uncompressed; only files under the root `proof-witnesses/` area are eligible for bounded raw DEFLATE, selected only when the complete compressed payload is smaller. Preserve manifest paths, atomic writes and whole-file integrity before decoding. No compressed hot index or partial-authentication claim.
Bound v2 expanded legacy payload bytes, occurrence count and depth before materializing its tree; larger valid values use v1 rather than acquiring a new publication rejection. Preserve the existing depth refusal. Use a maintained Rust DEFLATE dependency rather than another compression implementation.
Affected: store.rs and existing store tests, Artifact dependency/lockfile, paired store owner/plan documents, and existing A07 tooling only if needed for measurement. No public API expansion, new crate, parallel semantic arena, language/spec/test-intent/diagnostic/acceptance change, owner-gated work, audit/trace credit, AGENTS/protocol edits or verification-policy change.
Cross-file/package dictionaries and semantic DAG persistence remain future owner work: file-local tables need no new package transaction or lineage authority. Existing cold witness files are the compression blocks; traces/debug streams without an existing store route, mmap, persistent query indexes and authenticated selective reads remain out of scope.

## Test matrix and measurement

Cap six families in existing fixtures; no new shared fixture.
1. Independent v2 vectors for scalars, Unicode, integer extremes, packed hashes, shared keys/strings/subtrees: deterministic round-trip, exact JSON projection and unchanged semantic hashes; v1/JSON compatibility remains explicit.
2. Corrupt/truncated framing, versions, flags, lengths, digest and compressed bytes: fail closed before values escape; no JSON retry; reject compressed trailing input and length mismatch.
3. Rehashed varints, UTF-8, tags, excessive table counts, duplicate/unsorted keys, forward/dangling/cyclic references and trailing data: bounded refusal without panic.
4. Geometric shared trees, depth and expansion bombs, declared-size mismatch and oversized valid input: enforce v2 bounds before expansion; encoder fallback stays readable and depth refusal preserves prior publication.
5. Hot versus cold publication of compressible and incompressible values: only beneficial cold blocks compress; same manifest-selected paths, artifact hashes, provenance, typed readback and corruption refusals.
6. Existing store/manifest/witness, Cache legacy/current records and genuine Driver retained semantic/import fixtures: identical owner outputs and proof outcomes.
Reuse A07 genuine singleton publication/readback before scaling. Compare the sealed E03 baseline with compact and selectively compressed publication; report complete persisted bytes/file count, encode/decode/decompression and first/repeated import costs and setup-inclusive RSS/PSS outside doc. Include repeated shared payloads and existing synthetic package-wide sharing controls; distinguish them from production file-local results. No timing threshold, general speedup, true cold-cache or cross-module-sharing claim.

## Reviews, verification and exit

Independent specification/test-intent before freeze; sufficiency, precision/trust, removable-only volume, paired source/document consistency and final nine-gate quality review over the pair.
Freeze: both lint_policy suites including links/fragments/volume. Implementation: fmt, all-target/all-feature Clippy -D warnings, both lint suites; complete Artifact/Build/Cache/IR/Resolve/Proof/Doc/LSP and affected Driver tests, proof-verification corpus and genuine A07 publication/import smoke. Jobs four. Canonical/schema/publication/cache obligations run immediately; unchanged evidence/policy and unrelated heavy harness matrices defer to sealed integration. Full cargo test only on a named cadence trigger; no push on this lane.
Exit: versioned compact production storage and beneficial selective cold compression, preserved validation/compatibility/provenance, bounded negative controls, measured costs with limitations, required reviews/checks passing, freeze then implementation commits counting as one changed task on landing.
