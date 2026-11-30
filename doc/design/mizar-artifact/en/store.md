# mizar-artifact Store And Canonical Form

> Canonical language: English. Japanese companion:
> [../ja/store.md](../ja/store.md).

## Purpose

This document specifies the store-level rules shared by published
`mizar-artifact` schemas before the source implementation lands.

It refines phase 15 artifact storage from
[architecture 11](../../architecture/en/11.artifact_and_incremental_build.md)
and [internal 02](../../internal/en/02.artifact_store_cache_key_and_manifest.md):
published artifacts are stable logical projections, published as canonical binary,
indexed by a manifest, and semantically hashed from canonical JSON bytes.

## Scope

The store spec owns:

- package artifact root layout and path policy;
- canonical binary publication and UTF-8 JSON projection requirements;
- top-level `schema_version` compatibility checks;
- semantic, implementation, diagnostic, and local-metadata hash separation;
- atomic write and validating read requirements for published files.

The store spec does not own:

- manifest transaction semantics beyond the store requirements that make
  manifest publication safe;
- internal cache records, cache-key lookup, cluster-db storage, or proof reuse;
- raw compiler IR dumps or scheduler state;
- proof authority, kernel acceptance, proof search, or policy decisions.

## Store Layout

Each package has one artifact root, normally the package `artifact_dir`
(`build/` by default). Portable published paths are package-relative or
workspace-relative. Absolute paths may appear only in explicitly local
diagnostic or debug payloads, and those fields are excluded from semantic and
publication-equivalence hashes.

The standard package manifest file is:

```text
artifact-manifest.json
```

The manifest is the only publication index. Readers must not discover
published artifacts by scanning arbitrary files in the artifact root.

The store recognizes the following root-level areas from internal 02:

```text
build/
  artifact-manifest.json
  <module>.mizir.json
  proof-witnesses/
    <module>/
      <witness-file>
  logs/
    <module>.atp-log
  missing_facts.json
  explanations/
    <module>/
      <diagnostic-id>.json
```

Schema-specific specs may refine file names for module summaries,
registration summaries, witness references, and verified artifacts, but every
published artifact path must be manifest-reachable and must remain under the
package artifact root after path normalization. `..` traversal, symlink escape,
and drive-root changes are rejected for portable published paths.

Content-addressed blobs under internal cache directories such as
`.mizar-cache/blobs/` belong to `mizar-cache`, not `mizar-artifact`.
`mizar-artifact` may write hash-named published files only when a
schema-specific artifact or witness spec requires that published path shape.

Unreferenced files in the artifact root are not published artifacts. They may
be left by failed writes or interrupted sessions, but readers ignore them.

## Canonical Binary Publication

PERF-E03 adopts this physical format under owner decision G-PERF-E03-SPEC-MIGRATION. New published files, including manifests and witnesses, use binary at their existing manifest-selected paths, including `.json` suffixes. JSON examples describe logical projections; explicit JSON export remains deterministic. An explicitly mandated exact canonical JSON transport, such as a signed Proof descriptor, retains that encoding.
The v1 envelope is exactly 72 header bytes followed by one value payload: magic (8 octets) `MIZBIN\0\0`; little-endian u32 version=1 and section count=1; one directory entry of u32 kind=1, u32 required=1, u64 absolute offset=72, u64 payload length; and a BLAKE3 digest (32 octets). Using Session `domain_hasher` with domain `mizar-artifact/binary-integrity/v1`, hash the first 40 header bytes followed by the entire payload. Reject unsupported versions, kinds or flags, overflow, padding and trailing bytes.
Payload tags are 0=null, 1=false, 2=true, 3=i64 little-endian, 4=UTF-8 string, 5=array, 6=object. String byte lengths and collection counts are u64 little-endian. Objects contain sorted unique keys in Unicode scalar order, each encoded as an untagged string (length then bytes) followed by its value; arrays preserve order. Encode exactly one value. Bound arithmetic, lengths and counts by remaining input and depth before allocation or recursion: root depth=0, increment for each nested value, and reject depth>128; verify integrity before typed decoding.
Physical versioning and integrity are separate from logical `schema_version`, existing canonical JSON semantic hash frames/exclusions, and manifest/witness/currentness validation, all of which remain unchanged. Integrity confers neither authenticated partial reads nor proof authority.
A format-dispatch reader accepts v1 binary and canonical legacy JSON at the same selected path; recognized corrupt binary never retries JSON. The strict JSON parser remains JSON-only. No dual-write, alternate publication index or path probing is permitted.

`canonical_binary_bytes` returns an encoding error beyond the depth bound before publication or retention; `parse_artifact_bytes` dispatches physical formats without changing the strict JSON adapter.

### Compact binary v2

New encodings use physical v2, retaining v1/legacy JSON reading. The header retains its v1 layout except version=2, flags=1 (plain) or 3 (raw DEFLATE), and integrity domain `mizar-artifact/binary-integrity/v2`. Integrity covers the stored payload before decompression. Compressed payloads start with a little-endian u64 plain length followed by exactly one complete raw DEFLATE stream; require exact length and full input consumption. Only published paths whose first component is `proof-witnesses` are compression candidates; use the store-owned miniz_oxide dependency at level 6 only when the length-prefixed result is smaller. Manifests, interfaces, retained blobs and Cache headers stay plain. Existing cold files are independent blocks; no new sidecars or publication index.
Plain payload: u64 little-endian expanded v1 payload byte count, unsigned LEB128 text count and text records, then unsigned LEB128 node count and postorder node records. LEB128 is minimal, at most ten bytes, with no u64 overflow. Text record tag 0 carries a LEB128 UTF-8 byte length and exact bytes; tag 1 carries 32 raw bytes restoring exactly 64 lowercase hexadecimal characters. Keys and string values share this file-local table. Assign text IDs by first depth-first encounter and node IDs by first postorder encounter, deduplicating exact text and complete node tuples; the last node is the root.
Node tags remain 0=null, 1=false, 2=true, 3=zigzag i64 LEB128, 4=text ID, 5=array, 6=object. Collections carry LEB128 counts; arrays carry ordered child IDs, objects carry sorted unique decoded key-text IDs paired with child IDs. IDs are zero-based; every child must precede its parent. References share physical tuples only: reconstruct every original occurrence and all source, dependency, typed identity and evidence fields. No semantic normalization or cross-file ordinal reuse.
Before tree allocation, validate descriptors, UTF-8, references, keys, exact input consumption and checked expanded byte/count/height accounting. Each node's expanded v1 byte cost is its original tag/length/data cost plus its children's expanded costs; occurrence count is one plus child counts and height is zero for leaves. Require the root cost to equal the prefix, depth at most 128, at most one million entries per physical table and expanded occurrences (check counts before descriptor allocation), and at most 64 MiB plain and expanded v1 payload bytes. Inflate cannot exceed the advertised bounded plain size. Materialize only the validated root, rather than retaining a decoded tree per node. Valid inputs exceeding v2 size/count limits use v1 encoding; the shared depth limit remains an error. File-local tables do not persist the Core semantic bank or alter semantic hashes, logical schemas or independent validation.

## Canonical UTF-8 JSON

Canonical JSON is the logical projection, semantic hash input and explicit export format.

Canonical JSON bytes obey these rules:

- the byte stream is UTF-8 without a byte order mark;
- each JSON export is one JSON value followed by one `\n`;
- object member names are unique and sorted by Unicode scalar value;
- schema fields are emitted in canonical field order, which is the same order
  as object-member sorting unless the schema defines a stricter stable order;
- maps and sets are serialized as arrays sorted by their schema-defined
  canonical keys;
- arrays that represent source order, proof order, diagnostic order, or other
  semantically ordered sequences preserve that sequence;
- optional fields are omitted when absent unless the schema explicitly requires
  a `null`;
- strings preserve source text exactly except for required JSON escaping;
- string escaping uses `\"` for quotation mark, `\\` for reverse solidus, `\b`,
  `\t`, `\n`, `\f`, and `\r` for those control characters, and lowercase
  `\u00xx` escapes for the remaining U+0000 through U+001F control characters;
  non-control Unicode scalar values remain UTF-8, not `\u`-escaped;
- paths are normalized before serialization and use `/` separators in portable
  fields;
- hash strings include their algorithm or domain prefix when the schema
  exposes them to readers;
- no insertion order, map iteration order, filesystem directory order, wall
  clock order, or worker completion order may affect canonical bytes.

The implementation must reject duplicate JSON object keys in published
artifacts read from disk. A non-canonical but parseable artifact is not silently
rewritten by a reader; it is either rejected or treated as non-authoritative by
the consuming command.

## Schema Versions

Every published top-level logical schema has a required `schema_version` string.
The schema version is part of the canonical bytes and part of every hash domain
whose meaning changes when the schema changes.

Readers perform compatibility checks before trusting an artifact:

- missing `schema_version` is incompatible;
- an unknown schema name or schema family is incompatible;
- a newer major version is incompatible;
- an older major version is incompatible unless a schema-specific migration is
  explicitly implemented;
- a newer minor version is readable only when the schema declares forward
  compatibility for all added fields that the reader may ignore;
- malformed version strings are incompatible.

Compatibility errors report the schema family, actual version, supported
version range, and artifact path. They do not trigger cache fallback that would
turn an unsupported artifact into proof authority.

The shared task 3 compatibility helper carries the schema family and supported
range in every error. Artifact readers that have a path use the path-aware
check so reported diagnostics include the artifact path.

## Hash Separation

The store distinguishes four hash classes.

| Hash class | Covers | Excludes | Consumer |
|---|---|---|---|
| `interface_hash` | dependency-facing exported signatures, accepted exported proof status, schema versions that affect importers | implementation bodies, local diagnostics, local metadata | downstream semantic phases |
| `implementation_hash` | full stable published projection for the module | hash-excluded local metadata | local rebuilds, LSP, docs |
| `diagnostic_hash` | projected diagnostics and structured local explanation handles | semantic fields and proof authority | diagnostics, LSP refresh |
| `artifact_hash` | canonical bytes of the published file after applying declared hash exclusions | temporary names, session ids, wall-clock local fields | manifest validation and publication integrity |

Each hash class is domain-separated. A byte string valid for one hash class is
never reused directly as another class. The concrete hash algorithm and domain
tags are implementation constants introduced with the shared canonical hashing
implementation in task 3, but every exposed hash string records enough
algorithm/domain information for readers to reject mismatches.

Task 3 uses the construction label
`mizar-artifact/artifact-framed-hash-text/v1`: the artifact hash class,
schema family, schema version, and filtered canonical JSON bytes are framed as
UTF-8 text and passed through `mizar_session::hash_text`. This preserves the
`mizar-session`-only dependency boundary. It is not an artifact-owned raw
BLAKE3 API, and exposed hash strings must identify this construction label when
they are serialized by later schema tasks.

Diagnostic and development artifacts may have their own hashes, but those
hashes do not decide semantic dependency compatibility. Internal cache keys and
cache records belong to `mizar-cache`, not this crate.

## Hash-Excluded Local Fields

Fields that vary by local build session are allowed only when the schema marks
them as hash-excluded. The initial hash-excluded local fields are:

- `verified_at`;
- temporary file names;
- build session ids and task ids;
- absolute paths present only in local diagnostics or debug payloads;
- wall-clock timings and backend process metadata when the schema classifies
  them as local provenance rather than semantic input.

Hash-excluded fields are still parsed and validated when present. They are
excluded from `interface_hash`, `implementation_hash`, `artifact_hash`, and
publication equivalence unless a later schema explicitly moves a field into a
stable provenance hash domain. A reader must not use a hash-excluded field to
accept a proof result, validate dependency compatibility, or decide package
publication eligibility.

Hash-exclusion paths are object-key paths. An absent path has no effect. A path
to a parent field excludes the whole subtree, making any child exclusion below
that parent redundant. Paths do not address array elements; schemas that need
array-local local metadata must isolate that metadata in an object field whose
whole value can be excluded.

## Atomic Writes

Published files are written with a temp-and-rename protocol in the target
directory or in a store-owned temporary directory on the same filesystem:

1. Serialize canonical bytes to a temporary file whose name is not a published
   path.
2. Flush the file contents.
3. Re-read or hash the temporary file when required by the writer mode.
4. Atomically rename the temporary file to the final artifact path.
5. Flush the containing directory when the platform supports it.
6. Return the final path and hash to the manifest transaction.

Readers either see the previous complete file or the new complete file. A
partially written file is a build error and must not be accepted as a
published artifact. If a write fails before the manifest commits, the previous
manifest remains authoritative; newly written unreferenced files are ignored by
readers and may be cleaned up later.

A platform that reports directory flush as unsupported may continue without a
directory-flush guarantee. A supported directory-flush failure is a path-aware
artifact I/O error; if it happens after rename but before manifest commit, the
final file remains unreferenced and the writer must not report durable
publication.

The manifest transaction protocol is specified by [manifest.md](./manifest.md).
This store spec requires that files referenced by a manifest entry have already
been written, flushed, and hash-validated before the manifest can publish them.

## Validating Reads

Published artifact readers:

- resolve paths through the manifest, not by scanning the artifact root;
- reject paths outside the package artifact root after normalization;
- reject final-path symlinks before reading published files;
- decode canonical binary or legacy canonical JSON and report failures with the
  artifact path and a useful byte, line, or column location when available;
- check `schema_version` before interpreting schema-specific fields;
- reject duplicate object keys;
- validate hashes requested by the manifest entry or consuming command;
- reject missing proof witness files when publication policy requires them.

The shared store read primitive returns canonical JSON plus path context and an
optional computed artifact hash. Schema-specific readers then perform
path-aware schema-version checks and semantic validation from that canonical
value.

Read failures are artifact diagnostics. They do not silently fall back to
internal cache records and do not establish proof authority.

## Public Enum Forward Compatibility

Task 19 applies the frontend task-25 public-enum procedure to store-owned
artifact APIs. Every public enum owned by this module is a forward-compatible
API surface and must remain `#[non_exhaustive]`; downstream consumers must keep
wildcard fallback arms when matching them.

This is an API compatibility decision, not a reader leniency rule. Artifact
schema readers still reject unknown serialized enum values unless a later schema
revision and version policy explicitly document how to accept them.

| Enum | Forward-compatibility decision |
|---|---|
| `CanonicalJson` | Non-exhaustive so future canonical value carriers can be added without downstream exhaustive matches. |
| `CanonicalJsonError` | Non-exhaustive so additional canonical construction failures can be reported. |
| `SchemaVersionParseError` | Non-exhaustive so version spelling diagnostics can grow. |
| `MinorVersionPolicy` | Non-exhaustive so schema-version compatibility modes can grow. |
| `SchemaVersionError` | Non-exhaustive so schema-version validation failures can grow. |
| `HashClass` | Non-exhaustive so artifact hash domains can add future classes under documented schema policy. |
| `FieldPathError` | Non-exhaustive so hash-exclusion path validation failures can grow. |
| `PublishedPathError` | Non-exhaustive so portable path safety checks can grow. |
| `StoreIoOperation` | Non-exhaustive so atomic publication can name new filesystem stages. |
| `StoreIoError` | Non-exhaustive so store I/O, corruption, and integrity diagnostics can grow. |

This module has no exhaustive public enum exceptions.

## Implementation Staging

Task 2 introduced this specification. Source implementation is staged across
later tasks:

- task 3 implements shared canonical serialization, hash domains, hash
  exclusions, and version checks;
- task 13 implements store writes, atomicity, root-safe published-path
  validation, and corruption-detecting reads;
- task 14 implements manifest transactions;
- schema-specific reader/writer behavior is implemented by each schema task.

## In-memory canonical JSON parsing
`parse_canonical_json_bytes(bytes: &[u8], artifact_path: &str) -> Result<CanonicalJson, StoreIoError>` applies the existing UTF-8 validation and unchanged private canonical parser. artifact_path is copied only into diagnostic context, without filesystem-path validation. Preserve existing InvalidUtf8, CorruptCanonicalJson and NonCanonicalJson classification, position and path; accept exactly the existing canonical value grammar.
The result is untrusted data only: no I/O, hash/schema validation, source currentness, acceptance or publication. read_published_artifact keeps early hash-domain option guards and root/path/read guards in their existing order, delegates after the file read, then preserves hash computation and expected-hash comparison; parser, serializer, schemas and all old error precedence stay intact.
Append focused tests in existing store/tests.rs: literal nested/Unicode canonical values and malformed UTF-8/JSON/duplicate/noncanonical bytes, exact class/location/path parity with genuine filesystem reads, and diagnostic-context-only path behavior. Reuse old read fixtures/matrices unchanged; future ModuleSummary/SignatureCollection integration remains separate.

## Candidate persistent knowledge and retrieval design

Historical B07 proposal below; its physical-format adoption is superseded by [Canonical Binary Publication](#canonical-binary-publication).

This is an internal design proposal, not an additional accepted format. [Package §23.5 and §23.7](../../../spec/en/23.package_management_and_build_system.md), the publication rules above, and independent Kernel evidence remain authoritative. Published artifacts and the specified cluster-db files remain JSON; binary adoption needs separately reviewed owner contracts and approved EN/JA specification migration. No language normalization, source replay removal, proof policy or coverage change is selected here.

### Genuine paths and identities

| Owner and source anchor | Existing producer, reader or index; retained boundary |
|---|---|
| [Core](../../../../crates/mizar-core/src/core_ir.rs), [Checker](../../../../crates/mizar-checker/src/type_checker.rs) | CoreIr tables/source maps carry local occurrence IDs; NormalizedTypeTable/StructuralTypeKey carry structural type identity, distinct from contextual TypeFactTable facts. Neither pointer equality nor equal-looking syntax merges occurrences. |
| [IR](../../../../crates/mizar-ir/src/storage.rs), [identity registry](../../../../crates/mizar-ir/src/identity.rs) | IrStorageService seals resident/blob values and validates typed handles; slot/generation/schema/hash and snapshot/output lineage are not semantic node IDs. |
| [Resolve](../../../../crates/mizar-resolve/src/module_summary_reuse.rs), [Cache](../../../../crates/mizar-cache/src/cluster_db.rs) | read_and_project consumes validated exports; ClusterDbIndex already owns graph/subsumption and attr/type/reduction indexes, module updates and import-scoped views. Reuse their visibility/context keys and maps. |
| [Driver](../../../../crates/mizar-driver/src/frontend_adapter/publication.rs), [Build](../../../../crates/mizar-build/src/artifact_commit.rs) | publish_native_output/retained_native_decoder preserve genuine outputs and framing; commit_manifest_updates owns deterministic publication transactions. Retrieval cannot publish or authenticate outputs. |
| [VC](../../../../crates/mizar-vc/src/dependency_slice.rs), [Proof](../../../../crates/mizar-proof/src/witness_store.rs), [Kernel](../../../../crates/mizar-kernel/src/checker.rs) | Dependency slices/reuse keys, exact witness coverage and imported-fact/certificate/evidence checks remain independent of storage lookup. Persisted status or index membership supplies no acceptance. |
| [ATP](../../../../crates/mizar-atp/src/translator.rs) | translate_problem uses validated formula projections; structural candidate lookup and heuristic premise ranking do not replace Step 6/7 producer or MVM gates. |
| [LSP](../../../../crates/mizar-lsp/src/metadata.rs), [Doc](../../../../crates/mizar-doc/src/doc_build.rs) | artifact_hover/artifact_definition and read_published_export_index are genuine consumers; source/range, publication and OpenBuffer currentness remain owner checks. |
| [Driver fixtures](../../../../crates/mizar-driver/tests/source_load/native_theorem_artifact.rs), [Cache fixtures](../../../../crates/mizar-cache/src/cluster_db/tests.rs), [LSP fixtures](../../../../crates/mizar-lsp/src/metadata_tests.rs) | Genuine publication/readback/refusal, changed-origin/index cleanup, visibility/schema/toolchain and cross-source controls anchor successor tests; Test owns harnesses, not semantic identities. |

### Semantic bank and optional sharing

Prefer module-local immutable typed Type/Term/Formula DAG tables as the candidate bank, with separate occurrence-to-node, source/provenance and evidence associations. Core and Checker define each canonical tuple and exact equality; retain their binder, type, free-variable/environment, resolved symbol, template and dependency distinctions. Bound variables include owner-approved binder identity/depth and sort; free variables include declaration/scope identity, not spelling. Do not introduce alpha/beta/eta normalization, definitional equality or cross-occurrence merging through persistence.

Separate stable module/declaration origin, semantic node key, physical table ordinal, occurrence ID and snapshot/evidence identity. Candidate semantic keys domain-separate kind and canonicalization version and encode the complete canonical tuple with child keys and relevant environment. Digests accelerate lookup; exact tuples decide equality and collision ordering. Assign module-local ordinals by deterministic child-before-parent traversal and canonical tuple order, preserving semantically ordered sequences separately. Neither hash-map insertion, addresses nor worker completion enter bytes. This guarantees identical-input determinism, not unchanged ordinals after edits; external references use origin plus accepted publication identity and owner node key, never another module's row number.

Compare session interning of validated immutable nodes after module-local correctness; package/global sharing stays optional. Import context, lineage, visibility and evidence never become properties of a shared pointer. Keep origin/occurrence memberships separate, cap residency and account for retained owners. B02's exact-slot decoding and B06's immutable table sharing can proceed without this semantic DAG; no new crate or parallel arena is justified by this proposal.

### Candidate physical sections and integrity

Compare ordinary binary against an immutable sectioned envelope: hot interface/symbol/type/node tables, origin/occurrence/dependency tables and separately derived query indexes; cold witnesses, traces and diagnostics remain separately addressable. A candidate directory binds format/schema/producer versions, section kinds, lengths, offsets, codecs and content digests. Fixed-width versus variable integers, alignment, byte order, checksum/Merkle construction and codec are open E03 follow-on choices, not field definitions. E05 compares per-cold-section compression only after measuring uncompressed layout; mmap is an optional loader optimization, never a Rust heap dump or unchecked cast.

Before use, validate manifest/root/path/symlink rules and current schema/context; bound directory arithmetic, section overlap/ranges, decoded sizes and allocation before decoding; reject unknown required sections, malformed tags, dangling references, cycles and invalid type/binder/symbol associations. Authenticate directory and every consumed section plus its transitive semantic dependencies before exposing typed values. Mapped bytes need a stable immutable lifetime or checked owned copy; concurrent file changes cannot inherit a previous validation result. Authoritative errors retain existing refusal/diagnostic behavior.

Partial integrity is not whole-publication validation. With today's manifest artifact hashes, process the complete required file under its declared canonicalization and hash-exclusion rules before selective interpretation. A future authenticated section root could prove requested sections, but cannot satisfy an existing whole-artifact/witness/publication obligation without an explicitly approved migration. Missing/corrupt authoritative sections fail closed; optional derived indexes may rebuild only from authenticated owner data. Keep existing atomic writes and manifest transaction commit points; no unmanifested alternate file becomes publication input.

### Retrieval relations and local overlays

| Relation requested by an owner | Candidate relation to verify, with stored t and query q |
|---|---|
| Exact | Existing owner canonical equality t = q; no new logical equivalence. |
| Variant | Bijective renaming of owner-designated variables; binders, sorts and rigid symbols preserved. |
| Generalization | A substitution of eligible stored variables gives tσ = q. |
| Instance | A substitution of eligible query variables gives qσ = t. |
| Unification | Owner-permitted substitutions on disjoint variable namespaces make both terms equal, with occurs/type/binder checks. No unrestricted higher-order completeness claim. |
| Subterm | Enumerate owner-permitted positions and their binder environments, then apply the explicitly requested relation to each occurrence. |

B08 defines supported relation/direction and query domains with Core/Checker owners before an index is chosen. Compare exact maps, symbol/type inverted postings, discrimination, fingerprint and substitution/code-tree filters against exhaustive owner matching. For every supported complete relation, candidates must include every exhaustive match; owner rechecking removes false positives but cannot repair false negatives. Unsupported or unverifiable completeness uses the exhaustive path, not an incomplete negative answer. Ranking/text/vector search may be advisory only; existing ranking and selection policy stays unchanged.

Cache owns derived versioned persistent indexes over exact accepted origins, bound to publication identity, canonicalization/index versions, toolchain/schema and import/policy/profile context as applicable. Keep static immutable library segments plus a session-local generation-scoped overlay: updated origins replace their prior postings, tombstones hide removed origins, and owner visibility/shadow rules apply before results escape. Deduplicate candidates without losing occurrence memberships; order by stable origin/node/occurrence keys, never posting insertion. Rebuild a stale, incomplete or invalid index, or use exhaustive validated input; an index hit never bypasses owner guards or independent Kernel checking.

### Upstream alternatives

These are source/literature baselines, not comparable performance results. Code links on moving branches are exploratory snapshots, not implementation pins; successor contracts must pin revisions before reuse and review licenses. No upstream code is copied. Isolated index-byte sizes and portable persistent index formats are unestablished in these inspected sources; A07 must measure our candidates rather than infer savings from algorithm names.

| Baseline and code license | Applicable observation and limit |
|---|---|
| [LEO-II, 2015 §5](https://doi.org/10.1007/s10817-015-9348-y), author-reported BSD-style | Perfectly shared DAG, structural/road-sign occurrence retrieval, β-normal η-short de Bruijn terms; dynamic proof-search graph, not a published disk-index contract. |
| [Leo-III 1.1, 2017 §5.1](https://easychair.org/publications/paper/sl/open), [BSD-3-Clause](https://raw.githubusercontent.com/leoprover/Leo-III/master/LICENSE) | Shared polymorphic spines/explicit substitutions, head/subterm and subsumption filters; term/type de Bruijn binders, β-normal η-long. Its normalization differs from LEO-II and cannot be imported as Mizar equality. |
| [E technology](https://wwwlehre.dhbw-stuttgart.de/~sschulz/E/Technology.html), [2012 fingerprints](https://wwwlehre.dhbw-stuttgart.de/~sschulz/PAPERS/schulz_fp-index.pdf), [GPL/LGPL alternatives](https://raw.githubusercontent.com/eprover/eprover/master/COPYING) | Term bank, rewriting discrimination trees, subsumption feature vectors and imperfect fingerprints for generalization/instance/unification; dynamic occurrence postings and collection. Linear index scaling is not a measured byte budget. |
| [Vampire, 2021 ch.6](https://research.manchester.ac.uk/files/194688767/FULL_TEXT.PDF), [TermSubstitutionTree.hpp](https://raw.githubusercontent.com/vprover/vampire/master/Indexing/TermSubstitutionTree.hpp), [modified BSD-3-Clause](https://raw.githubusercontent.com/vprover/vampire/master/LICENCE) | Shared terms/types; insertion/removal and instance/unification retrieval. Current tree API checks types internally and separates HOL retrieval; do not infer current typing from an older thesis alone. |
| [Lean 4 DiscrTree/Main.lean](https://raw.githubusercontent.com/leanprover/lean4/master/src/Lean/Meta/DiscrTree/Main.lean), [CompactedRegion.lean](https://github.com/leanprover/lean4/blob/master/src/Lean/CompactedRegion.lean), [Environment.lean](https://raw.githubusercontent.com/leanprover/lean4/master/src/Lean/Environment.lean), [Apache-2.0](https://raw.githubusercontent.com/leanprover/lean4/master/LICENSE) | Imperfect discrimination candidates, name/arity/local-variable keys and context-sensitive reduction; compacted regions persist module data and exported extension entries, with region-level lifetimes. Extension import reconstructs state; functional tree persistence does not imply disk serialization of every runtime index. |
| [Isabelle nets, 2008 §3.4.2](https://isabelle.in.tum.de/website-Isabelle2008/dist/Isabelle/doc/ref.pdf), [2025 contexts](https://www.cl.cam.ac.uk/research/hvg/Isabelle/dist/Isabelle2025/doc/implementation.pdf), [BSD-style core](https://raw.githubusercontent.com/isabelle-prover/mirror-isabelle/master/COPYRIGHT) | Permissive matching/unification nets with insert/remove; pure theory/proof context ownership and session heaps differ from a portable section schema. These sources do not establish perfect interning. |
| [Agda 2.9.0 interfaces](https://agda.readthedocs.io/en/v2.9.0/tools/interface-files.html), [DiscrimTree source](https://agda.github.io/agda/src/Agda.TypeChecking.DiscrimTree.html), [MIT](https://raw.githubusercontent.com/agda/agda/master/LICENSE) | Shared interface serialization and imperfect dynamic discrimination trees are separate mechanisms; scope-dependent rigidity, blocked arguments and η-records require conservative candidates. No universal runtime hash-consing inference. |
| [Zipperposition, 2020 §5–6](https://matryoshka-project.github.io/pubs/hounif_paper.pdf), [1.0 API](https://sneeuwballen.github.io/zipperposition/1.0/libzipperposition.docdir/index.html), [BSD-2-Clause](https://raw.githubusercontent.com/sneeuwballen/zipperposition/master/LICENSE) | Higher-order fingerprints filter before matching/unification; type-sensitive de Bruijn encoding of β-reduced η-long terms. Multiple index/hash-consing facilities do not establish one common bank or persistence format. |

### Validation and benchmark plan

Candidate rechecking, partial-integrity negative controls and missing-key queries are mandatory; no new executable tests or acceptance claims are made here. Use the genuine fixtures above before scaling shared setups.

Coordinate with PERF-A07's pending branch measurement family: existing Driver source_pipeline benchmark plus tests/perf_scaling.py and tests/perf_storage.py, with genuine manifest/main/witness readback and Doc export-index import. Its alternate encodings and exact-key oracle are benchmark-local microbenchmarks; they establish neither production alternate-format import nor structural retrieval. First-process reads are not OS-cache-cold, replacement/rebuild is not compiler incremental update, and process resource peaks include setup. Unsupported cells stay explicit until genuine owner routes exist.

Use the same accepted semantic data, query workload and proof outcomes to isolate ordinary codec, DAG sharing, derived index and compression effects; include an unindexed/exhaustive control for each comparison and selected interaction pairs. Record total table/index/overlay bytes, encode/build/update time, cold/warm import, query latency distribution/throughput, wall/CPU and peak RSS/PSS with provenance and raw logs outside doc. Include repeated-subterm/binder-rich and negative/skewed queries as labelled synthetic controls, plus genuine module/import/edit workloads. Preserve §23.7.9's resident interfaces/indexes and lazy cold proof/trace memory model; measure working set, contention and retention rather than claiming a winner.

### Successor boundaries and open decisions

| Successor owner scope | Prerequisite and independently reviewable exit |
|---|---|
| B04/B06 → B08, Core/Checker semantic bank and retrieval primitives | Preserve already-frozen structural type equality and occurrence IDs; separately freeze canonical tuples, context keys and supported relation domains before semantic DAG persistence. Exit: deterministic collision-safe identity and exhaustive owner equivalence. |
| B01/B02, Driver/IR adapters and optional residency | Existing retained-output/slot contracts stay independent; consume reviewed bank/loader boundaries only in a later owner contract. Exit: same genuine outputs, validation, failure precedence and lifetime isolation without removing source replay here. |
| E03 follow-on, Artifact format/loader/migration (separate from its frozen borrowed-JSON serializer scope) | Approved specification migration precedes changing published JSON or §23.7.7 JSON files. Freeze exact section envelope, version policy, integrity and JSON compatibility. Exit: deterministic round-trip, corruption/refusal and unchanged manifest/witness/Kernel checks. |
| C06 with Cache/Resolve/Checker/VC/Proof owners, persistent indexes/overlays | After B08 identities/relations and accepted-publication binding; reuse cluster-db and existing dependency/reuse owners. Exit: exhaustive equivalence, clean-versus-edited currentness and safe derived rebuild; no new proof reuse authority. |
| E05 and A07 with LSP/Doc consumers, compression/selective-read evaluation | After E03 follow-on integrity and genuine owner readers; extend A07 rather than create a harness. Exit: isolated size/memory/query/update evidence including index bytes, same source/publication associations and proof outcomes. |

Open decisions: codec/width/alignment/endian and section granularity; authenticated-root scheme and migration compatibility window; relation-specific index selection and persistence versus rebuild; semantic-bank canonicalization details; session/package sharing and residency limits; compression thresholds. JSON remains readable/exportable through explicit format adapters in a future migration, with physical digests separated from existing semantic hash classes; never reinterpret JSON hashes as binary hashes or silently fall back after an authoritative error. Optional dual-write must be atomic and projection-checked under that later contract.
