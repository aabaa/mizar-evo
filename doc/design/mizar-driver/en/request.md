# Module: request

> Canonical language: English. Japanese companion:
> [../ja/request.md](../ja/request.md).

## Purpose

This module defines the driver-owned build request and build session boundary.

`mizar-driver` accepts batch, watch, and LSP-originated build requests, captures
one validated `mizar-session` snapshot for each submitted session, and exposes a
current-session publication guard that prevents obsolete watch/LSP sessions
from publishing as current. It does not own source loading semantics, phase
semantics, diagnostic identity, artifact serialization, or LSP protocol
conversion.

## Ownership Boundary

For locked editor sources, `ImportedDefinitions` retains an optional [Resolver index](../../mizar-resolve/en/imports.md#locked-source-interfaces) alongside individual jumps. Capture open and unopened sources in one Session snapshot. Bind loaded spans to saved raw bytes using the loading maps. `references` selects one group at a raw cursor, validates all its destinations and returns unique locations in path and source order. Check open versions and bytes, source membership, saved bytes, manifest and lock hashes on delivery. Missing coverage disables references independently of individual jumps.

`request` owns:

- request shapes for batch, watch, and LSP-originated builds;
- the driver-level currentness lane used to replace sessions for superseding
  watch/LSP generations without redefining `mizar-session::BuildRequestId`;
- `BuildSession` records that bind one `BuildSessionId`, one request lane, one
  `BuildSnapshot`, and the active snapshot lease returned by
  `SnapshotRegistry::create_snapshot`;
- lifecycle state transitions used by scheduler submission, cancellation, and
  event publication gates;
- the publication guard that checks both the driver-owned lane-current session
  and the `mizar-session` request-generation current snapshot before exposing
  diagnostics, build events, or artifact-boundary handoff as current.

`request` does not own:

- parsing source text, resolving imports, type checking, VC generation, proof
  acceptance, trusted status, or kernel acceptance;
- cache compatibility, cache-key validation, or proof-reuse validation;
- artifact manifest transactions, artifact serialization, or publication-token
  issuance;
- LSP document-version protocol conversion, range conversion, code actions, or
  editor commands.

## Public Enum Compatibility

All public enums in this module are downstream-facing driver envelopes and are
marked `#[non_exhaustive]`. D-017 records no exhaustive exceptions for:

- `BuildRequestOrigin`;
- `LspPriority`;
- `BuildSessionState`;
- `BuildSessionOutcome`;
- `PublicationDecision`.

Downstream crates must use wildcard arms when matching these enums. Crate-local
code may still match the known variants internally when a new variant should be
reviewed with the request/session lifecycle.

## Data Model

### Request Identity And Currentness Lane

`mizar-session::BuildRequestId` identifies one batch/watch/LSP request
generation. The driver must allocate a fresh `BuildRequestId` for each
submitted generation and pass it to `SnapshotRegistry::create_snapshot` and
`SnapshotRegistry::is_current_for_request`.

Supersession is driver-owned and uses a distinct `BuildLaneId`. For batch
builds, a lane normally has exactly one generation. For watch and LSP builds,
multiple edit generations may share one lane so a newer session can supersede
older sessions atomically even when two generations produce the same
`BuildSnapshotId`. The lane and generation are driver-owned metadata on
`BuildRequest`; neither is part of `BuildSnapshotId`, and neither may be used as
cache or artifact compatibility authority.

### BuildRequest

```rust
struct BuildRequest {
    id: BuildRequestId,
    lane: BuildLaneId,
    origin: BuildRequestOrigin,
    generation: BuildRequestGeneration,
    workspace_root: WorkspaceRoot,
    profile: BuildProfile,
    targets: BuildTargets,
    source_inputs: SourceInputSet,
    dependency_inputs: DependencyInputSet,
    verifier_config: VerifierConfigInput,
}

enum BuildRequestOrigin {
    Batch(BatchRequest),
    Watch(WatchRequest),
    Lsp(LspRequest),
}
```

`BuildRequest` is a driver input envelope. It names what should be built and
which source/dependency state should be captured into a snapshot. It must not
contain mutable phase outputs, cache decisions, artifact handles, LSP protocol
payloads, or pre-rendered diagnostic text.

Batch requests are produced from CLI arguments plus package defaults. Watch
requests are produced by a watch-facing orchestrator after an owner-provided
file-change/coalescing layer has normalized changed paths and source snapshot
inputs. The driver does not own OS file watching, debouncing, source loading,
or file-to-module discovery rules. LSP requests are produced by the
`mizar-lsp` bridge after protocol conversion; the driver receives
protocol-agnostic open-buffer source inputs and priority hints only.

### Request Origins

```rust
struct BatchRequest {
    invocation: BatchInvocation,
}

struct WatchRequest {
    watch_root: WorkspaceRoot,
    changed_paths: Vec<NormalizedPath>,
}

struct LspRequest {
    focus: Option<LspFocus>,
    priority: LspPriority,
}
```

Batch requests may run to a terminal status without superseding another
session. Watch requests supersede previous sessions in the same watch lane when
the next coalesced generation is accepted, including when that generation
captures the same `BuildSnapshotId`; same-snapshot replacement is an IR
publisher no-op, not a reason to keep the older session current. LSP requests
supersede previous sessions in the same LSP lane when newer open-buffer inputs
should replace older diagnostics for that lane.

`LspRequest` must stay protocol-agnostic. It may refer to source inputs already
normalized by `mizar-session` and priority information selected by `mizar-lsp`,
but it must not contain LSP ranges, document URIs as protocol payloads, JSON-RPC
ids, code-action edits, or rendered diagnostic objects.

### BuildSession

```rust
struct BuildSession {
    id: BuildSessionId,
    request: BuildRequest,
    captured: CapturedSnapshot,
    state: BuildSessionState,
}

struct PendingBuildRequest {
    session_id: BuildSessionId,
    request: BuildRequest,
}

struct CapturedSnapshot {
    snapshot: BuildSnapshot,
    active_snapshot_lease: SnapshotLease,
}

enum BuildSessionState {
    SnapshotCaptured,
    Submitted,
    Running,
    Cancelling,
    Finished(BuildSessionOutcome),
}

enum BuildSessionOutcome {
    Succeeded,
    Failed,
    Blocked,
    Cancelled,
    Superseded,
}
```

A session represents one scheduler run over one immutable snapshot. The session
id is allocator-issued and local to driver/scheduler bookkeeping. The snapshot
id is content-derived and identifies the source/dependency/toolchain/verifier
input state. Task results belong to the session snapshot, not to the session id,
and may be reused in another session only through owner-provided cache
validation against the target snapshot.

`PendingBuildRequest` is the pre-snapshot record for an accepted request. A full
`BuildSession` exists only after snapshot capture. `SnapshotCaptured` means
`SnapshotRegistry::create_snapshot` returned a `BuildSnapshot` and an
`ActiveBuild` lease. `Submitted` means the driver has handed the planned graph
to the scheduler. `Running` means at least one scheduler-owned task may still
produce events for the session. `Cancelling` means cancellation has been
requested and in-flight tasks are expected to stop at safe checkpoints.
`Finished` is terminal.

`Superseded` is terminal for a watch/LSP session whose lane now points at a
newer current session. A superseded session may still have stale diagnostic
data or retained explanation handles, but it must not publish those outputs as
current.

## Native runtime-context definition

G14 selects Q1–Q3 below for the bounded producer; native LSP host activation remains later. `BuildSession::capture_native_lsp` acquires runtime identity and workspace metadata internally and returns an existing captured session plus native `DriverSubmitInput`. It accepts root and request lifecycle inputs, never supplied plans, hashes or source lists; acquisition/validation/capture errors remain `Result<_, String>` without new diagnostics. Existing explicit callers and approved active-run cache binding retain their contracts.

### Identity and same-request association

Driver obtains runtime identity inside the producer, using the existing [running-image acquisition](frontend_adapter.md#native-disk-cache-preparation): Linux executed-image bytes plus participating-code mapping evidence and the existing BLAKE3 derive-key domain. For the bounded native profile, use `ToolchainInfo` containing `mizar-driver/running-native-image/v1:` followed by that producer's lowercase hex digest. Use the same value in the produced plan and captured dependency inputs; never derive it from package version, lock metadata, environment claims or a caller label. Unsupported platform/linkage or missing evidence leaves this profile unavailable.
This identifies the running workspace rlib closure only. Recorded release SemVer, package constraints, selected pin, external backend builds and release authentication remain distinct under Build's [toolchain boundary](../../mizar-build/en/planner.md#toolchain-constraint-boundary). Equal runtime identities prove none of those facts and cannot satisfy a pin or select W0306 behavior. The existing cache compatibility operands remain unchanged; no new cross-image equivalence is defined.

The producer uses the actual validated plan's verifier/build aggregates with [workspace_config_content_hash](../../mizar-build/en/planner.md#current-package-configuration-content-fingerprint) for `VerifierConfigInput.hash`. This explicitly selects the package-content profile, not a universal effective-verifier digest. Preserve the existing encoding and package-local defaults/computation_replay; do not substitute a Proof fingerprint or hash raw TOML. Runtime policy, invocation overrides, backend selection, seeds and budgets remain separate owner inputs. A later profile consuming them needs their complete association before admission; no config-to-policy mapping is introduced here.
Acquire inputs once for one immutable request: explicit native root acquisition, validated plan, its produced lock/config identities, actual runtime identity and original captured source tuples must correspond. The planner owns the [workspace-only projection](../../mizar-build/en/planner.md#native-workspace-only-context-inputs). Reconstruct after configuration/runtime/dependency selection changes; reject foreign plan/capture association under existing guards. Digests do not prove fresh files, atomic acquisition, live session/publication permission or complete later footprints.

### Default LSP profile

Use `BuildProfile.name = "lsp"`, normal dependency selection and the existing `StageConfig::frontend` composition through Frontend only, with no external artifact roots. Use all discovered workspace members and their genuine source inputs; OpenBuffer overlays retain existing capture/version/currentness rules. The profile name is routing metadata, never authority to synthesize phase inputs.
This default observes source/frontend diagnostics; it does not claim a fully verified build or enable Proof/replay, artifact emission, persistent cache preparation or external backends. Existing explicit richer profiles remain separate. No new diagnostic or fallback success is defined: unavailable runtime/workspace input must stay unavailable to this profile and must not be replaced by placeholders or an empty context. The producer captures all indexed Disk sources once; OpenBuffer association and host lifecycle integration remain later. Returned submit inputs use normal dependencies and existing unavailable cache defaults; callers compose `StageConfig::frontend(vec![])` separately.

### G14 decisions and staged handoff

- **Q1 — snapshot runtime identity:** select the existing image producer's versioned string above over waiting for authenticated distribution/release identity. This authenticates no release and changes no Cache compatibility.
- **Q2 — LSP default:** select frontend-only `lsp`, normal dependencies and optional cache disabled over waiting for broader effective-policy/dependency inputs. Full verification remains separate.
- **Q3 — initial dependency scope:** select the strict Build-owned workspace-only projection over waiting for authenticated registry manifests/artifacts. Unknown metadata cannot stand in for producers.

It runs no stages. The native executable host, overlays and stdio/lifecycle activation remain separate; this input profile grants no policy integration, semantic coverage or build-completion credit.

## Snapshot Capture

The driver builds a `mizar-session::SnapshotInput` from already-loaded source
versions, dependency artifact references, lockfile identity, toolchain identity,
and verifier configuration identity. Snapshot identity and validation remain
owned by `mizar-session`.

Legacy summary capture calls:

```rust
SnapshotRegistry::create_snapshot(request.id, snapshot_input)
```

The returned `BuildSnapshot` and `SnapshotLease` become the `CapturedSnapshot`
part of `BuildSession`. The lease reason must be
`RetentionReason::ActiveBuild`. The driver may bridge the lease into
`RetentionManager` when the later retention handoff is needed, but retaining a
snapshot must not make it current. Request-generation currentness is still
checked through `SnapshotRegistry::is_current_for_request`, while watch/LSP
supersession currentness is checked through the driver-owned lane table.

Identical canonical snapshot inputs must produce identical `BuildSnapshotId`
values even when they appear in different sessions. Reusing a
`BuildSnapshotId` does not imply that allocator-issued session, request, source,
source-map, or lease ids are reusable.

## Commented draft capture and retention
`BuildSession::capture_commented_module` binds genuine metadata and the sealed Frontend payload to protected native capture, invokes the [IR handoff](../../mizar-ir/en/projection.md#commented-draft-handoff) once, and retains its immutable unpublished draft with required handles across session clones. Failed capture leaves retention unchanged.
`commented_module` borrows a retained draft only after Session/request and publisher currentness, publication-root, physical-handle and typed Frontend readability checks; cancelled sessions refuse reads. Missing entries remain distinct from available-empty comments. Session values retain drafts without pinning IR storage. No automatic acquisition, source reload/reconstruction, scheduler activation, publication eligibility upgrade or Doc attachment is supplied here.

## Commented artifact emission
`BuildSession::emit_commented_module` explicitly emits the retained envelope into an existing artifact root strictly below its captured loader's package root, atomically reserving a fresh `.mizir.json` path after safe parent checks so concurrent Driver emissions cannot overwrite it. It reuses retained-read checks and requires every original handle's CurrentPackage authorization before writing, during transaction freshness checks and after readback; OpenBuffer/InternalOnly refuses. These remain point checks, without a new currentness lease.
The Artifact-owned commented codec/domain supplies complete readback and outer hashes. The existing manifest transaction receives derived package/source/provenance and witness references, validates referenced files and returns its actual commit. Precommit failures preserve the previous manifest and its main; late failures can leave orphan files or an already committed manifest. Retention stays unchanged. Doc validated-publication consumption remains open.

## Native source capture

`BuildSession::capture_source_load_failures` supplements an unchanged successful native capture with real, once-only Disk loading failures, retaining request/error pairs privately. It requires original captured package/loader binding and rejects unsupported, duplicate or unexpectedly successful requests atomically. Failed requests acquire no SourceVersion or text; initial all-or-fail capture and its nonempty native currentness requirement remain unchanged. [Diagnostic-only submission](driver.md#captured-source-load-failures) consumes these retained errors without reopening them.


`BuildRequestDraft::capture_sources(allocator, registry, sources)` returns protected `BuildSession` or `DriverSubmitError`. Native `(DiskSourceLoader, SourceInput)` descriptors are authoritative; populated summaries fail before IDs with `NativeSourceVersionsProvided { request }`, preserving the draft. Distinct allocator instances of the existing same generic type remain legal.
After normal request/session allocation, call real `load_snapshot` once. Failure retains original pending context through the capture error; caller retains descriptor clones for retry. Success fills actual summaries and retains original loaders plus returned LoadedSource/SourceInput triples in CapturedSnapshot. Native source IDs/maps use the registry allocator.
Session identity/request/capture/state and captured snapshot/lease are crate-visible only. Public `id()`, `request()`, `captured()`, `state()`, `snapshot()` and `active_snapshot_lease()` are read-only; native_sources() publicly borrows original (DiskSourceLoader, LoadedSource, SourceInput) tuples or None; storage remains private. Internal lifecycle and forced watch supersession stay unchanged. Clones retain raw resources; terminal states do not automatically release leases/buffers.
CapturedSnapshot privately stores native tuples in a shared Arc slice, so capture, Driver/result/error clones and LSP readers retain the original tuple/map objects; native tuple value equality and public borrowed accessor signatures stay unchanged.
The publisher owner authorizes actual snapshot/work units before [prepared submission](driver.md#captured-native-submission). Capture grants no publication permission. Registry lookup or equal canonical IDs cannot recover a particular raw/version capture.

The borrowed original tuples carry no live session/editor/publication authority; external consumers use the stored Driver session, live guard and their own current-document checks. No mutable access, new IDs, reload or retention operation is introduced.

## Current effective theorem policy

Cargo policy resolution uses the protected native capture and freshly checked
public/exported owner identities. Empty explicit selection expands the current
module's exports; package selection refuses incomplete expansion. Unsupported
software targets and unavailable nonempty assumption approvals refuse.
Compare Cargo settings and membership against the active configuration before
and after resolution, proof checking and reuse. Share the starting typed read
within each operation; always reread on exit, including lower-stage refusal. A caller policy cannot replace
scoped minima. Source/session currentness remains independently required.
The resulting Proof policy binds exact targets and settings; it grants no
claim-closure or publication authority. See Build's
[effective settings](../../mizar-build/en/planner.md#effective-verification-settings).

## Current captured caller ensures check

`BuildSession::check_current_source_unary_caller_ensures(snapshots, source, policy)` selects a unique protected native source and requires complete registered/retained snapshot, request-input and selected SourceVersion association plus registry request currentness. Cancelled/superseded sessions refuse. It parses retained bytes without reload using an imports-free local lexical profile, authenticates the original resolved/typed unary pair, lowers through Core, and calls the unchanged [Proof conjunction](../../mizar-proof/en/status.md#bounded-caller-ensures-conjunction) on the same-call products and supplied policy.
The complete guard repeats before returning the pipeline's boolean or error; current lower errors remain unchanged. This adds no stored receipt, generic status, cache, symbol, promotion or publication authority. Driver lane and editor currentness remain separate.

`BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status(snapshots, source, policy, read, expected)` uses the same complete capture guards and genuine reconstruction, then invokes the unchanged [Proof status facade](../../mizar-proof/en/status.md#caller-ensures-e4-witness-draft) once with the retained snapshot. It retains the actual whole projection/slice/staged tuple through the final guard, including before returning a lower error; stale capture errors take precedence. The staged-only `consume_current_source_unary_caller_ensures_e4_witness_file` delegates to it. This associates the point-current request/capture with FILE under the supplied policy and grants local E4 publication eligibility. Configuration-to-policy binding, retained currentness receipts, complete cache collectors/compatibility binding, whole-algorithm promotion, durable transport authenticated aggregate production and later authority remain deferred.

`BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status(snapshots, source, policy, read, expected)` follows the same complete pre/post guards and retained reconstruction, calling the unchanged [Proof E1 typing status facade](../../mizar-proof/en/status.md#caller-ensures-e1-typing-witness-draft) once. It returns the whole tuple only after final validation, with stale capture precedence over lower errors. It grants point-current capture association and local E1 typing publication eligibility under the supplied policy; the same deferred authority boundaries apply.

`BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status(snapshots, source, policy, read, expected)` follows the same complete pre/post capture guards and retained reconstruction, invoking the unchanged [Proof E1 single-valuedness status facade](../../mizar-proof/en/status.md#caller-ensures-e1-single-valuedness-witness-draft) once. It retains the actual whole tuple or error through final validation, with stale capture precedence. It grants point-current capture association and local E1 single-valuedness publication eligibility under the supplied policy; the same deferred authority boundaries apply.

`BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status(snapshots, source, policy, read, expected)` follows the same complete pre/post capture guards and retained reconstruction, invoking the unchanged [Proof E1 inhabitation status facade](../../mizar-proof/en/status.md#caller-ensures-e1-inhabitation-witness-draft) once. It retains the actual whole tuple or error through final validation, with stale capture precedence. It grants point-current capture association and local E1 inhabitation publication eligibility under the supplied policy; the same deferred authority boundaries apply.

`BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status(snapshots, source, policy, read, expected)` follows the same complete pre/post capture guards and retained reconstruction, invoking the unchanged [Proof E2 status facade](../../mizar-proof/en/status.md#caller-ensures-e2-witness-draft) once. It retains the actual whole tuple or error through final validation, with stale capture precedence. It grants point-current capture association and local E2 publication eligibility under the supplied policy; the same deferred authority boundaries apply, including all five broader closures and owner-gated scope. VC53-E1 remains open.

## Current-Session Publication Boundary

Before the driver publishes any session output as current, it must check:

```rust
driver_lanes.is_current_session(
    session.request.lane,
    session.request.generation,
    session.id,
    session.captured.snapshot.id,
) &&
snapshot_registry.is_current_for_request(session.captured.snapshot.id, session.request.id)
```

Both checks are required. The driver-owned lane check rejects obsolete
watch/LSP sessions, including the case where an older and newer generation have
the same `BuildSnapshotId`. The `mizar-session` registry check confirms that
the captured snapshot is still the current snapshot for the request generation
that created it.

The combined check is required for:

- current diagnostics readiness;
- current build-event stream publication;
- final session status reported to a watch/LSP consumer;
- artifact-boundary handoff events when a real artifact owner seam reports a
  committed result;
- any later driver API that exposes "latest" build state.

If either check fails, the request layer must return a suppressed publication
decision. The later event layer may turn that decision into a protocol-agnostic
stale/suppressed event for observers that are still subscribed to the old
session. The driver must not relabel stale diagnostics, phase outputs, cache
decisions, or artifact records as current.

Batch sessions normally have no superseding generation, but they still use the
same guard so all driver publication paths share one freshness rule.

## Supersession

Watch and LSP orchestration supersede a session by creating a newer request
generation with a fresh `BuildRequestId` in the same driver `BuildLaneId`, then
marking the newer session current in the driver-owned lane table.
`SnapshotRegistry::create_snapshot` updates only the current snapshot for the
new request generation; it is not the watch/LSP lane supersession authority.
The lane table must be monotonic by `BuildRequestGeneration`: an older
generation must not become current again after a newer generation is marked
current, and repeating the same generation is valid only for the same
session/snapshot tuple. After the driver lane table is updated:

- older sessions in the lane are obsolete for current publication, even if they
  have the same `BuildSnapshotId` as the newer generation;
- older in-flight tasks are cancelled through scheduler/cancellation seams;
- completed older results are discarded unless an owner-provided cache
  validation path proves they apply to the newer snapshot;
- diagnostic, explanation, or IR retention leases may keep old snapshot
  resources alive without changing currentness.

The driver must treat supersession as a freshness boundary, not as proof that
the newer build succeeded. A failed newer session may still be the current
session for the lane and must publish its own diagnostics/status rather than
falling back to older successful outputs.

## Error Handling

Snapshot creation errors are reported as driver request/session failures without
inventing phase diagnostics. The request layer must preserve the pending
request/session context when returning a snapshot creation error so callers can
report the failure against the submitted request. The driver may wrap owner
errors for event delivery, but structured identity must remain the
owner-provided error or diagnostic record. Message text is presentation and
must not be used as diagnostic identity.

Cancellation is idempotent at the driver boundary. Cancelling a session that is
already terminal does not revive it, release unrelated snapshots, or publish
stale outputs.

## Tests

Task D-003 implementation must add Rust tests that cover:

- batch, watch, and LSP request construction without protocol payload leakage;
- snapshot capture through `SnapshotRegistry::create_snapshot`;
- identical canonical snapshot inputs yielding identical `BuildSnapshotId`
  values across sessions;
- fresh `BuildRequestId` allocation per submitted generation while multiple
  watch/LSP generations share one driver `BuildLaneId`;
- watch/LSP supersession replacing the lane-current session, not only the
  lane-current snapshot;
- rejection of stale lane-current updates that try to restore an older
  generation, and rejection of same-generation replacement by a different
  session;
- obsolete publication rejection for superseded watch/LSP sessions, including
  an older session whose snapshot id equals the newer lane-current session's
  snapshot id;
- the combined lane-current-session and `SnapshotRegistry::is_current_for_request`
  publication guard;
- stale/suppressed publication decisions without current diagnostics/artifact
  publication;
- snapshot creation errors returning the pending request/session context;
- idempotent cancellation of current and already-superseded sessions.

No `.miz` tests are required because this module defines orchestration state,
not language behavior.
