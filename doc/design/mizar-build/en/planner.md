# Module: planner

> Canonical language: English. Japanese companion: [../ja/planner.md](../ja/planner.md).

## Cargo package identity

Explicit Cargo Mizar editions `2025` and `2026` are supported; omission retains
the historical `2025` default. A language edition supplies no TG or Foundation
authority; those bindings are checked separately.

`read_cargo_workspace` indexes packages with Mizar metadata or `src/**/*.miz`.
Use `CargoPackageKey` (manifest name, exact version, Cargo source including
any resolved revision). For path packages with null source use the opaque
Cargo package ID, scoped to that checkout. Join by that ID throughout the
graph and preserve it for Session. Matching keys alone cannot establish
unchanged content or context across snapshots.

For each Mizar importer, associate active normal declarations with Cargo
edges by target condition, package, version requirement and source before
excluding Rust-only libraries. A path must match the manifest directory.
Account for direct sources before accepting a uniquely determined Cargo
redirect. Rust library names and normalized aliases only narrow candidates.
Require an unambiguous match in both directions, then validate the original
Mizar dependency spellings and map them to resolved keys. Renames, Rust
library names, features and API comparison pairs never enter a key.
Defer module visibility to Resolve. Reject invalid or ambiguous source
roots including collisions with the implicit `core` binding.
For local default Rust exports, `default_runtime_hash` binds the package manifest, workspace manifest and lock. Explicit representation, binding or export entries require separate admission.

`CargoPackage::dependency_policy` retains active §23.1 rules. Validate even
disabled tables, including pattern components and renamed dependency roots.
`DependencyPolicy::violations` takes distinct resolved targets in caller order.
Apply deny precedence, the matching allow union and every applicable bound.
Return the rule and target index for witness lookup, or the exceeded limit.
These rules have no effect on name resolution or proof requirements.

For source documentation, `CargoPackage::documentation_directory` reads `package.metadata.mizar.doc_dir` (default `docs/`). Only a sibling of `src` with an ASCII alphanumeric, underscore or hyphen name and optional trailing slash is supported. Reserve `src` and `target`.

## Effective verification settings

`read_active_workspace_config` returns the active hash and the same typed Cargo
packages used to compute it; absence of Cargo returns the legacy hash and no map.

Cargo package and workspace metadata retain separate base/profile evidence
minima and optional return-check settings. Workspace settings apply only to
members. OR applicable base/profile/package/workspace/consumer minima; strict
publish/release force independent evidence. For optional_checks, an explicit
consumer overrides package, workspace and default false; within each scope,
the selected profile overrides base. Cargo optimization profiles are unrelated.
Validate assumptions.allow identity/fingerprint pairs and reject duplicates.
Driver refuses nonempty approvals until admitted claim identities exist.
Reject obsolete exact-profile and public replay settings at Cargo intake.
Bind current Cargo package identities, membership and settings alongside legacy
configuration content in the active capture digest. Only absent Cargo.toml retains
legacy behavior; other missing, invalid or unreadable Cargo inputs refuse.
Driver owns current target resolution and revalidation; Proof owns evidence
decisions. S-CLAIM separately owns actual guarantee-specific closure admission.

The sections below describe the legacy `BuildPlan` path.

## Context

- [doc/spec/en/23.package_management_and_build_system.md](../../../spec/en/23.package_management_and_build_system.md)
- [doc/design/architecture/en/00.pipeline_overview.md](../../architecture/en/00.pipeline_overview.md)
- [doc/design/architecture/en/03.module_and_symbol_resolution.md](../../architecture/en/03.module_and_symbol_resolution.md)
- [doc/design/architecture/en/14.parallel_verification_and_scheduling.md](../../architecture/en/14.parallel_verification_and_scheduling.md)
- [doc/design/internal/en/01.compiler_driver_and_pipeline_scheduler.md](../../internal/en/01.compiler_driver_and_pipeline_scheduler.md)
- [doc/design/mizar-session/en/source.md](../../mizar-session/en/source.md)
- [doc/design/mizar-session/en/snapshot.md](../../mizar-session/en/snapshot.md)

## Inputs

### Package Manifest: `mizar.pkg`

Every package has one TOML package manifest at its package root.

```toml
[package]
name = "algebra"
version = "1.2.3"
authors = ["Alice <alice@example.com>"]
license = "MIT"
description = "Algebraic structures"
edition = "2025"

[dependencies]
mml_core = "^1.0.0"
topology = { version = "^0.9.0", features = ["metric"] }

[dev-dependencies]
test_utils = "^0.2.0"

[verifier]
max_axioms = 128
atp_timeout = 30
default_solver = "auto"
require_kernel_certificates = true

[build]
incremental = true
cache_dir = ".mizar-cache"
artifact_dir = "build"
```

Required fields:

| Field | Rule |
|---|---|
| `package.name` | lowercase `snake_case`, matching `[a-z][a-z0-9]*(?:_[a-z0-9]+)*`; hyphenated spellings are rejected and never normalized |
| `package.version` | SemVer 2.0.0 version |

Optional package fields default as specified in chapter 23. Omitted
`package.edition` defaults to the current stable Mizar edition for the
toolchain; the initial supported stable edition is `2025`.

Dependency entries are keyed by package id and use either a version-constraint
string or an inline table with required `version` and optional `features`.
Dependency package ids use the same package-id spelling rule as
`package.name`. Feature strings are preserved as manifest data; feature
semantics belong to the future registry/feature resolver, not to phase 0.

`dev-dependencies` are parsed and validated like `dependencies`, but they are
marked with dependency kind `dev`. The `BuildPlan` always preserves both normal
and dev dependency records. The planner API takes a dependency selection from
the driver request (`normal` for ordinary verification, `normal + dev` for test
or development targets) and uses that selection to decide which edges are active
in the dependency graph for this plan.

Unknown top-level tables, unknown fields inside known tables, duplicate package
ids in dependency tables, absolute build paths, paths escaping the package
root, malformed SemVer versions, malformed version constraints, and invalid
solver names are manifest errors.

### Workspace Manifest: `mizar.workspace`

A multi-package workspace contains a TOML workspace manifest at the workspace
root.

```toml
[workspace]
members = ["algebra", "topology"]
```

`workspace.members` is required for a workspace manifest. Each member path is a
relative directory path from the workspace root. The special member path `.`
means the workspace root package. Other member paths must not be empty,
absolute, contain `.` or `..` components, escape the workspace root, or use
host-specific non-canonical spelling. Each member directory must contain a
`mizar.pkg`.

If `mizar.workspace` is absent, the workspace is a single-package workspace
whose root is the directory containing `mizar.pkg`. If both files are present
at the same root, the workspace manifest is authoritative for member discovery
and the root `mizar.pkg` is valid only when listed as a member by `members`.

Member packages share the workspace lockfile and cache root. Duplicate member
paths, duplicate package ids, and a member package whose manifest name differs
from the dependency key used for it are manifest errors.

### Lockfile: `mizar.lock`

The lockfile is TOML at the workspace root and records the exact dependency
assignment used for reproducible builds.

```toml
schema_version = 1

[[package]]
name = "algebra"
version = "1.2.3"
source = { kind = "workspace", path = "algebra" }
dependencies = [
  { name = "mml_core", version = "1.0.0" },
]

[[package]]
name = "mml_core"
version = "1.0.0"
source = { kind = "registry", registry = "default", checksum = "sha256:..." }
dependencies = []
```

`schema_version = 1` is the only supported lockfile schema for this planner.
Each package entry has:

| Field | Rule |
|---|---|
| `name` | package id spelling rule |
| `version` | exact SemVer version |
| `source.kind` | `workspace` or `registry` |
| `source.path` | required for workspace packages, relative to workspace root |
| `source.registry` | required for registry packages |
| `source.checksum` | required for registry packages |
| `dependencies` | array of exact `{ name, version }` entries |

Lockfile entries are unique by package id. A workspace member must appear in the
lockfile with matching exact version and `source.kind = "workspace"`. A
manifest dependency must appear in the lockfile with exactly one package entry
whose version satisfies the manifest constraint. A lockfile dependency edge must
refer to an existing locked package.

For produce_build_plan, each collected member's existing relative coordinate (including root '.') must equal its named/exact-version workspace lock source.path. A package name need not equal its directory name. Missing/version/kind errors keep their existing meanings; each otherwise matching workspace entry with a different path adds internal InvalidLockSource at '<lockfile>', '<package>.source.path', '<locked> != <member>', using existing diagnostic ordering. Raw acquisition and the manifest-only validator remain unchanged; no alias normalization or metadata/currentness attestation is implied.

The planner validates an existing lockfile. It does not update or rewrite
`mizar.lock`; lockfile generation and registry solving are future work above
the same data model.

## Version Constraint Bound Arithmetic
Caret/tilde upper-bound increments must not panic or wrap for parsed u64-max components. Keep the existing lower bound and Version comparisons when the upper Version is representable; private upper_bound_caret may return Option<Version> using checked addition. If no upper Version is representable, tilde retains the candidate's base major; caret retains base major and, for zero base major, base minor. Overflow never makes higher prefixes globally admissible.
Preserve exact/range handling, prerelease/build comparisons, parser grammar, validation errors and public APIs. Append one literal table-driven public parse/lock-validation test covering all four overflow branches, satisfying/lower-bound/higher-prefix controls and nearby representable bounds; run it in debug and release. No new helper/type/dependency or toolchain satisfaction, selection, W0306/runtime authority is added.

## Lock content fingerprint

`lockfile_content_hash(&Lockfile) -> mizar_session::Hash` fingerprints every current typed lock field, including arbitrary directly constructed values; it validates neither schema, assignment, provenance nor current files. It reads no files and changes no parser/planner policy. Raw TOML comments/whitespace/order, workspace root/member manifests, source text, running ToolchainInfo, effective configuration and dependency artifacts are separate inputs.
Use existing Artifact `CanonicalJson` arrays/strings and `canonical_json_string`: root `[schema, packages]` when toolchain_version is None and `[schema, packages, version]` when Some, with the exact recorded SemVer display string last; package `[name, version, source, dependencies]`, dependency `[name, version]`; source is `["workspace", path]` or `["registry", registry, checksum]`. Schema is the full u64 decimal string; versions are exact SemVer display strings including prerelease/build. Sort dependency and package arrays by their complete canonical JSON tuple text; preserve duplicate multiplicity. All current fields participate, even when arbitrary typed values would be rejected by a parser/validator.
The preimage uses exact UTF-8 prefix `mizar-build/parsed-lock-content/v1` for None (unchanged legacy bytes), or `mizar-build/parsed-lock-content/v2` for Some, followed by one LF and the canonical root JSON string (which ends in one LF). Pass that framed text to existing Session `hash_text`, including its source-text-domain/length/BLAKE3 construction; this defines a Build content profile, not a new raw hashing primitive, Artifact hash class or Cache key domain. Future typed lock fields require a reviewed profile extension. No schema integer is truncated and no Debug/raw-TOML encoding is used.
An independent literal golden pins that frame and field order. Tests retain all scalar/variant/edge fields, full u64 and SemVer content, order independence and duplicates, then use actual native files and produced hashes through genuine snapshot and SourceLoad cache carriers. Those carriers prove transport only; the old unknown root `toolchain` key remains rejected, other supplied fixture context earns no authenticity, services retain actual NoKey, and currentness/configuration/toolchain/pin/registry/runtime/Proof/cache acceptance/bootstrap remain deferred.

## Native workspace input acquisition

`read_native_workspace_inputs(&WorkspaceRoot) -> Result<(Vec<WorkspacePackage>, Lockfile), String>` reads plain existing inputs from the explicit actual root; it never searches parent directories or chooses toolchain/policy/context. Use standard path components for the root metadata query before canonicalization so trailing separators/dot do not bypass final-symlink rejection. Require an ordinary root directory.
Inspect root/mizar.workspace without following symlinks. Only a NotFound absence selects the single root package member `.`; every other acquisition failure or malformed workspace returns Err without fallback. If present, read the actual ordinary UTF-8 file and delegate parse_workspace_manifest; only its listed members are acquired, even if root/mizar.pkg exists unlisted. Existing parser owns member normalization/order/duplicates and default semantics.
Resolve each validated member under the canonical root, requiring ordinary directory components and canonical containment. Acquire its ordinary mizar.pkg only at that location and delegate parse_package_manifest. Symlink/dangling/special files, unsupported path/text encoding, missing members/files and any metadata/read/parse failure return acquisition/parser String Err. Source text is not read. Reject duplicate package names via the existing planner validation later, rather than synthesizing a merged package.
Acquire the mandatory ordinary root/mizar.lock as UTF-8 and delegate parse_lockfile; do not create a missing lock, choose a dependency version, fetch a registry or rewrite a file. Return the existing WorkspacePackage member associations and Lockfile only after all acquisitions/parses succeed. A failure after earlier members returns no partial tuple. String errors are input acquisition failures, not a new public diagnostic code or a replacement parser/CLI diagnostic policy.
The tuple is parsed data, not a validated BuildPlan or authenticated manifest/lock/current snapshot. produce_build_plan retains cross-package/lock assignment responsibility. Actual running toolchain, lock/config digests, policy and dependency/capture/currentness association remain caller/producer-owned; no placeholder identities or accepted outputs are supplied. Package toolchain constraint metadata follows the boundary below; locked-workspace-path correspondence is checked only by produce_build_plan, and replay metadata follows the computation policy boundary below.
Genuine single-package and listed multi-member files feed existing plan/layout and protected native SourceLoad/Frontend/import discovery, compared to explicit clean parser inputs and actual NoKey. Error controls cover absence versus malformed workspace, missing/late member/lock, invalid input, root/member/file links and no partial success. Existing parsers/planner/layout/capture/diagnostics/tests remain unchanged.
Filesystem reads are not an atomic metadata snapshot or fresh hash attestation; caller must bind actual canonical context before native submission. Source IDs/hashes, registry artifacts, native CLI/LSP mapping/settings, digest/toolchain/pin producers, proof/cache/publication and full Steps 6–8 remain deferred.

## BuildPlan Model

```rust
struct PlanRequest {
    workspace_root: WorkspaceRoot,
    dependency_selection: DependencySelection,
    toolchain: ToolchainInfo,
}

enum DependencySelection {
    Normal,
    NormalAndDev,
}

struct BuildPlan {
    workspace_root: WorkspaceRoot,
    packages: Vec<PackagePlan>,
    dependency_graph: DependencyGraph,
    lockfile: Lockfile,
    toolchain: ToolchainInfo,
    verifier_config: WorkspaceVerifierConfig,
    build_config: WorkspaceBuildConfig,
}

struct PackagePlan {
    package_id: PackageId,
    toolchain_constraint: Option<VersionConstraint>,
    version: Version,
    source: PackagePlanSource,
    edition: Edition,
    dependencies: Vec<ResolvedPackageDependency>,
    verifier_config: VerifierConfig,
    build_config: BuildConfig,
}

enum PackagePlanSource {
    Workspace {
        root: String,
        source_root: String,
        manifest_path: String,
    },
    Registry {
        registry: String,
        checksum: String,
    },
}

struct ResolvedPackageDependency {
    package_id: String,
    requested: VersionConstraint,
    resolved: Version,
    kind: DependencyKind,
    features: Vec<String>,
}

enum DependencyKind {
    Normal,
    Dev,
}
```

`PackageId`, `Edition`, `WorkspaceRoot`, `ToolchainInfo`, and snapshot-facing
source identity wrappers come from `mizar-session`. The planner must provide
already validated package ids, editions, roots, and normalized paths to those
APIs. It must not manufacture `SourceId`, `BuildSnapshotId`, or source hashes.

For workspace packages, `source.source_root` is the normalized `src` directory
under the package root. This implementation slice exposes normalized plan paths
and registry metadata as `String` values; later source/snapshot APIs still
receive `mizar-session` identity wrappers at their own boundaries. The planner
records source-root paths but does not enumerate modules or require that the
directory already exists; source loading and module indexing report missing or
invalid source-tree diagnostics through their own error surfaces. Registry
packages use `PackagePlanSource::Registry` and are dependency-artifact inputs
rather than workspace source roots.

`packages` is sorted with dependencies before dependents. Ties are broken by
canonical package id. The root workspace members are preserved as package
plans; locked registry packages may appear as dependency package plans when
their artifacts are needed by module indexing or downstream phases.

`dependency_graph` records package-level correctness edges from dependent to
dependency. The `packages` vector is the reverse topological order of those
stored edges, so every dependency appears before every dependent. The graph
rejects cycles, duplicate package ids, duplicate dependency keys within a
package, missing lock entries, version constraints not satisfied by the
lockfile, and unsupported edition values. It never permits multiple
simultaneous versions of the same package id in one workspace. A lockfile
`source.kind = "workspace"` entry is valid only for a discovered workspace
member whose manifest was parsed and validated by this planner; non-member
dependencies must use registry source metadata in this implementation slice.

`WorkspaceVerifierConfig` and `WorkspaceBuildConfig` are deterministic
aggregates: they contain the package-plan-ordered list of each package's
effective config, while the adjacent `BuildPlan.toolchain` records the
toolchain identity used to interpret those configs. They are not cross-package
merges and do not erase package-specific settings. Snapshot/config hashes must
include these aggregate records or an equivalent canonical encoding of every
package's effective verifier and build config. Downstream code must use
package-local settings when a phase is package-scoped.

## Current package configuration content fingerprint

`workspace_config_content_hash(&WorkspaceVerifierConfig, &WorkspaceBuildConfig) -> mizar_session::Hash` fingerprints the two existing package-associated typed aggregates without validating their correspondence, metadata provenance, current files or runtime completeness. Keep the lists independent; do not zip, merge, overwrite duplicate IDs or infer missing records. Read no files and change no parser, planner or runtime policy. Raw manifest spelling/comments/default omission, package edition/version/path, dependency graph, lock, toolchain and runtime policy/backend/seed/budget/invocation settings remain separate inputs.
Use existing Artifact `CanonicalJson` and `canonical_json_string`: root `[verifier_records, build_records]`; verifier record `[package_id, max_axioms, atp_timeout, solver, computation_replay, require_kernel_certificates]`; build record `[package_id, incremental, cache_dir, artifact_dir]`. Encode both full u32 values as JSON integers, booleans as JSON booleans, and IDs/directories as exact strings. Solver strings are `auto`, `vampire`, `e`, `cvc5`, `z3` for the existing variants. Sort each independent list by complete canonical JSON record text and retain duplicate multiplicity, empty lists and arbitrary directly constructed values; neither list order nor cross-list positional pairing contributes identity.
The exact UTF-8 preimage is `mizar-build/package-config-content/v1` followed by one LF and canonical root JSON text ending in one LF, passed to existing Session `hash_text` with its source-text-domain/length/BLAKE3 construction. This is a Build content profile, not a raw hash primitive, Artifact hash class, Cache key domain, complete verifier_config_hash producer or Proof policy fingerprint. Every current field participates; future fields/solver variants require reviewed profile extension. Effective omitted versus explicit defaults produce equal content after existing parsing.
An independent literal golden fixes the format/frame; tests cover each scalar, solver, full u32, ambiguous strings, package association, independent list permutations, multiplicity and mismatched/empty lists. Actual native manifests and clean parsed plans yield produced metadata digests transported through genuine snapshot/config cache carriers, with config-only changes and actual protected outputs/NoKey. Supplied other fixture context earns no authenticity; registry default metadata is not authenticated dependency configuration. Full active configuration/context, full caller plan/capture provenance and currentness binding, policy/invocation/replay, toolchain/pin, runtime/cache/Proof acceptance and native editor bootstrap remain deferred.

## Native workspace-only context inputs

The Driver native producer uses this G14-selected projection; Build acquisition/planning semantics and native host activation remain unchanged. Driver owns [runtime/profile selection](../../mizar-driver/en/request.md#native-runtime-context-definition); Build retains acquisition, validation and existing hash profiles.

Require an actual `read_native_workspace_inputs` result and successful `produce_build_plan` with normal dependency selection. Every package row in the consumed plan must correspond to an acquired, validated workspace member and its exact workspace-source lock assignment, including the existing relative-path check. Registry-derived rows make this initial profile unavailable, even if their edges are inactive: their synthesized default configuration is not authenticated manifest content. Extra unused registry lock entries alone do not supply plan rows or artifacts.
All active normal edges, including transitive edges, must resolve inside that validated member set. Preserve dev records and normal-selection inactivity; do not rewrite the plan, discard settings or enable dev edges for LSP. Workspace dev dependencies are allowed as metadata; a registry row still fails the preceding whole-plan requirement. Reuse existing validation failures and ordering; no registry fetch, lock rewrite, new package semantics or public diagnostic is introduced.

Produce `DependencyInputSet.lockfile_hash` with existing `lockfile_content_hash` over the actual full typed lock, including recorded toolchain metadata. Produce configuration content identity with existing `workspace_config_content_hash` over the plan's two independent aggregates, without filtering, merging or reordering their semantics. Driver supplies the authentic running identity separately to plan and snapshot. These hashes identify retained content, not current files, pin satisfaction or effective Proof policy.
For this closed source-workspace profile, `DependencyInputSet.artifacts` is genuinely empty: all admitted dependencies are represented by acquired workspace configuration/lock and captured sources, not external artifact references. This is a profile admission fact, not an inference from an empty list. Missing members, registry rows, required external artifacts or incomplete source capture leave the context unavailable; never drop a dependency to manufacture eligibility. Per-phase import indexes, summaries and dependency footprints still belong to their producers; empty snapshot artifacts grant no zero-import, cache, proof or acceptance authority.

Producer tests pair a real multi-member/transitive workspace positive with independent parsed-plan/hash oracles, configuration-only changes, dev-only metadata and valid unused lock records; viable registry/foreign/missing-input controls must refuse this profile without fabricating artifacts. Existing parser/planner diagnostics remain authoritative. Broader registry, release and runtime policy integration stays deferred; package-local computation_replay is transported unchanged and does not approve replay.

## Planning Algorithm

1. Discover workspace mode from `mizar.workspace` or `mizar.pkg`.
2. Parse TOML for the workspace manifest, every member package manifest, and
   the workspace lockfile.
3. Validate schema, package ids, SemVer versions, version constraints, enum
   values, config defaults, member paths, and build paths.
4. Build the package table keyed by package id and reject duplicates.
5. Validate that every workspace package has a matching lockfile entry and
   that every lockfile workspace-source entry corresponds to a discovered
   workspace package.
6. Validate each manifest dependency against the lockfile, collect exact
   resolved versions, and mark active edges according to the request's
   dependency selection.
7. Build the active package dependency graph and reject cycles.
8. Check supported editions and carry each package's effective verifier/build
   config into both the package plan and aggregate config records.
9. Produce `BuildPlan` with canonical ordering and deterministic diagnostics.

Phase 0 may stop after manifest/lockfile validation when errors are blocking.
It must still return diagnostics in canonical order so repeated runs report the
same error list.

## Determinism

All externally visible planner output is canonical:

- package ids use manifest spelling exactly, with no hyphen normalization;
- package plans are sorted dependencies-before-dependents, then by package id;
- dependencies are sorted by dependency kind, package id, resolved version, and
  feature list;
- duplicate features are manifest diagnostics, and accepted feature lists are
  sorted for the plan;
- diagnostics are sorted by normalized path, manifest key path, source range
  when available, diagnostic category, and rejected value;
- lockfile package entries are interpreted by package id, not by TOML order;
- path output uses normalized `/` separators and never host-specific absolute
  paths in published plan data.

No planner result may depend on hash-map iteration order, filesystem traversal
order, wall-clock time, session-local ids, task ids, or registry network
timing.

## Diagnostics

Planner diagnostics are build/manifest diagnostics. They include at least:

| Category | Examples |
|---|---|
| manifest syntax | invalid TOML, duplicate TOML keys |
| manifest schema | missing required tables or fields, unknown fields |
| package identity | invalid package id, duplicate package id |
| versioning | invalid SemVer, invalid constraint, lock version mismatch |
| workspace layout | missing member manifest, duplicate member, member outside root |
| lockfile | unsupported schema, missing package, unknown locked dependency |
| graph | dependency cycle, incompatible diamond dependency |
| config | unsupported edition, invalid solver, invalid build path |

Diagnostics should carry the manifest path, key path, offending value, and a
stable category. When TOML spans are available, they should be attached as
primary spans; when spans are unavailable, path and key path remain the stable
location.

The current external diagnostic-code specification does not reserve a dedicated
manifest range. Until that range is allocated, `mizar-build` keeps structured
planner diagnostics internally and maps them to user-facing build diagnostics
at the driver boundary.

## Tests

The planner test suite covers:

- valid single-package and multi-package workspace manifests;
- invalid package-id spellings, including hyphenated names;
- missing required package/workspace/lockfile fields;
- invalid TOML and deterministic multiple-error ordering;
- dependency entries in both string and inline-table forms;
- lockfile missing package and version mismatch diagnostics;
- dependency cycles and incompatible duplicate version assignments;
- deterministic `BuildPlan` equality for identical inputs and for inputs whose
  TOML table order differs.

## Constraints and Non-Goals

- The planner does not perform registry network resolution in this slice.
- The planner validates an existing lockfile but does not rewrite it.
- The planner does not discover `.miz` modules; module discovery is specified
  by `module_index.md`.
- The planner does not allocate source or snapshot identities; those remain
  owned by `mizar-session`.
- The planner does not depend on `mizar-driver`; the driver depends on
  `mizar-build`.
- Package dependency resolution is package-level only. Import graph resolution
  and symbol visibility are resolver responsibilities.

## Public Enum Policy

No exhaustive public enum exceptions are owned by this module.

| Enum | Decision |
|---|---|
| `LockSource` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `DependencyKind` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `VersionConstraint` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `VersionComparison` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `Solver` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `DependencySelection` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `PackagePlanSource` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `ManifestDiagnosticKind` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |
| `ManifestValidationError` | `#[non_exhaustive]`; downstream callers must include wildcard match arms. |

## Toolchain Constraint Boundary

The planner owns optional package toolchain constraints, their workspace/resolved-dependency intersection, exact released-version lock selection and W0306 mismatch policy (§23.1–23.2/§22.6.6).
Selection needs authenticated dependency manifests and release-version inputs; absent inputs never authorize a guessed version. Preserve a valid locked selection; installers consume it.
Development mismatch is a warning, release mismatch an error. The selected release fixes backend builds; installation and redistribution remain driver-owned.
Planner tests cover omission and existing constraint forms, malformed/conflicting constraints, missing dependency/release inputs, preserved pins and unavailable versions; CLI tests cover both mismatch modes and matching running/locked versions with no W0306 or error.
This deferred boundary introduces no lock schema/API shape or installed-runtime claim.

## Recorded toolchain constraint relations

`BuildPlan::recorded_toolchain_matches(&self) -> Option<impl Iterator<Item = (&PackagePlan, Option<bool>)>>` borrows existing rows without allocation or mutation. No recorded lock version returns outer None; otherwise every package appears in its existing order and multiplicity, with the original reference. Workspace rows return Some(existing VersionConstraint::matches result), or Some(true) for a genuinely omitted workspace constraint (§23.1). Registry rows always return None for unavailable manifest metadata, including manually populated constraints.
This is a raw relation over caller-owned plan data, never an aggregate pin-validity verdict or authentication. Publicly constructed/mutated plans acquire no provenance. Existing parsers, validators and produce_build_plan still accept metadata without establishing toolchain satisfaction; opaque supplied ToolchainInfo is untouched. Release/dependency authentication, selection, compiler/backend identity, W0306 and runtime binding stay under the preceding full boundary.
Append tests using actual parsed manifests/locks and produced plans: absent versus recorded version, unconstrained/matching/conflicting workspace rows, all existing constraint forms through the existing matcher, registry unknown even with a supplied constraint, exact borrowed row order/multiplicity, reordered workspace inputs, and unchanged whole plans. Existing metadata-acceptance tests remain verbatim.

## Locked toolchain version metadata

Add `toolchain_version: Option<Version>` to existing Lockfile. Root `toolchain_version` is optional in schema 1: omission is None; a string uses existing exact SemVer parsing, including prerelease/build, without trimming, constraints or partial-version aliases. Reuse read_optional_string and parse_version with existing InvalidType/InvalidVersion at '<lockfile>', 'toolchain_version', original rejected strings/type names, diagnostic ordering and final error barrier. Keep root `toolchain` unknown; no alias/default or public diagnostic is added.
Existing native reading, BuildPlan ownership/cloning and retained Driver inputs carry the actual metadata unchanged; supplied ToolchainInfo remains opaque and untouched. Existing package/lock validators do not establish toolchain constraint satisfaction, resolved-dependency authenticity or release availability. Neither Some nor None grants a resolved pin, running/backend identity, selection, mismatch/W0306, currentness or acceptance authority. Full selection and runtime/host integration remain separate.
Use the preceding fingerprint profile for every typed value; None keeps the old literal golden unchanged, and Some binds the whole exact version alongside every prior field. Append tests for omission/full versions, invalid types/strings and error locations, unchanged old unknown-key rejection, actual plan retention, independent framed goldens, every old field/order/multiplicity under Some, and actual native files versus independent clean parser/plan inputs. Carry produced hashes through genuine captured Driver SourceLoad/Frontend and cache request metadata, compare whole outputs/diagnostics/NoKey, and reject explicit old-capture/new-version lock association; other supplied context earns no runtime authenticity. Existing four Lockfile test literals only add None; no old expectation changes or new helper is required.

## Package toolchain constraint metadata

Add `toolchain_constraint: Option<VersionConstraint>` to existing PackageManifest and PackagePlan. Only existing package.toolchain is accepted: omission is None for an acquired workspace manifest, and a string delegates to existing parse_version_constraint with its exact/caret/tilde/range and partial-version rules. Reuse read_optional_string: wrong TOML types retain internal InvalidType, malformed strings retain InvalidVersionConstraint, at '<package manifest>', 'package.toolchain'; existing diagnostic collection/order and error barrier prevent a successful parsed manifest. No new public diagnostic, syntax/default, selection or running-version comparison is introduced.
Existing validated-manifest cloning and each workspace PackagePlan retain that package's typed constraint without merging/intersecting packages or replacing supplied BuildPlan.toolchain. Registry-only plans use None to record absent constraint metadata, never as evidence that an unauthenticated dependency is unconstrained. Direct typed values receive existing validation behavior only; no new constraint validator, dependency fetch, release producer, lock schema/hash profile or runtime context is added.
Tests cover omission, all existing forms/full SemVer, invalid strings/types and diagnostic locations, validated/native-parser/plan copies, opposite independent workspace constraints/order and registry metadata absence, then actual native inputs and genuine Driver-retained plans/protected outputs/NoKey. Existing PackagePlan test constructors add None without changing intent; the native reader's obsolete unknown package.toolchain fixture becomes toolchain_extra with the same value to retain its unknown-field/error-agreement control. Existing unknown lock-toolchain tests remain unchanged. Full intersection/selection, authenticated dependency/release data, locked pins/W0306/backend identity, caller context/currentness and cache/Proof/editor integration remain deferred under the preceding boundary.

## Computation Policy Boundary

The historical Build31 metadata slice retains computation_replay in legacy
VerifierConfig and its parser/transport tests. It grants no replay or evidence
authority. Current Cargo policy uses the [effective settings](#effective-verification-settings).
