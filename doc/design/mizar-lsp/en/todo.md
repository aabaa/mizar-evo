# mizar-lsp TODO

> Canonical language: English. Japanese companion: [../ja/todo.md](../ja/todo.md).

## Status Legend

- [ ] not started
- [~] in progress
- [x] done

## Module Implementation

Module specs precede implementation in paired English/Japanese documents;
task 2 retrofits `range`, where code predates its spec. The crate follows
[its plan](00.crate_plan.md) and refines architecture 12/19 and internal 03 per
[internal 07](../../internal/en/07.crate_module_layout.md).

| Module | Spec | Source | Status |
|---|---|---|---|
| range | [range.md](range.md) (task 2) | `src/range_mapper.rs` | [x] |
| server | [server.md](server.md) (task 4) | `src/server.rs` | [x] |
| snapshot | [snapshot.md](snapshot.md) (task 6) | `src/server.rs` | [x] |
| diagnostics | `diagnostics.md` (task 8) | `src/diagnostics.rs` | [x] |
| build_bridge | `build_bridge.md` (task 10) | `src/build_bridge.rs` | [x] |
| metadata | `metadata.md` (task 12) | `src/metadata.rs` | [x] |
| navigation | `navigation.md` (task 14) | `src/server.rs`, `src/metadata.rs` (syntax tokens, document symbols, bounded definitions and locked references) | [ ] |
| code_action | `code_action.md` (task 16) | `src/diagnostics.rs` (local fixes) | [x] |
| explain | `explain.md` (task 18) | `src/explain.rs` | [x] |

`mizar-lsp` owns the editor-facing protocol bridge: open-buffer source
snapshots and document versions, `SourceRange` → LSP UTF-16 conversion,
diagnostic publication from the current `LspSnapshot`, hover/navigation/
semantic features served from published artifacts and snapshot metadata,
code actions from structured fix suggestions, explanation queries, and
build scheduling through the compiler driver. It owns no proof acceptance,
no type checking, no ATP reasoning, and no artifact mutation. It is built in
three waves: **wave A** (range spec retrofit) is independent; **wave B**
(server, snapshots, diagnostics, build bridge) lands with
`mizar-diagnostics`, `mizar-ir`, and `mizar-driver`; **wave C** (metadata
features) grows with the semantic layers that produce the metadata.

Each task below is deliberately small — one module spec, or one behavior
slice of one module — so that a single task can be implemented, tested, and
committed autonomously without holding the rest of the crate in flight.

## Crate Prerequisites

The crate uses serde_json for protocol decoding, `mizar-session` and `mizar-lexer` (range
conversion), and Driver CLI parsing for the executable host. Wave B adds
`mizar-diagnostics` (records and indexes), `mizar-ir` (snapshot handles) and
Driver build requests/events; wave C adds `mizar-artifact` (metadata readers). Architecture:
[12.diagnostics_and_lsp.md](../../architecture/en/12.diagnostics_and_lsp.md),
[19.failure_semantics.md](../../architecture/en/19.failure_semantics.md);
internal: [03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md).

## Resolved And Open Decisions

- **Transport: resolved by [server.md](server.md).** Minimal JSON-RPC over existing serde_json; compiler authority stays upstream.
- **Overlay diagnostics: resolved by internal 03.** Open-buffer diagnostics
  for unsaved text reuse the shared record shape but are never published to
  CLI output or `VerifiedArtifact`; `diagnostics.md` restates this.
- **Metadata source: resolved by internal 03.** Hover/navigation features
  read published artifacts and `LspSnapshot` metadata, never raw compiler
  IR; freshness is tracked per snapshot and stale data is marked, not
  hidden.

## Ordered Task List

Keep `cargo test -p mizar-lsp` green after each task (see
[Recommended Verification](#recommended-verification)).

Tasks 1–5: [LSP-LIFECYCLE-FOUNDATION](../../task_contracts/en/LSP-LIFECYCLE-FOUNDATION.md).

### Wave A: range foundation

1. **Lint-policy guard.** [x]
   - Add `tests/lint_policy.rs` mirroring the `mizar-frontend` guard.
   - Tests: lint-policy guard passes.
   - Deps: none. Spec: repository conventions.

2. **Spec: `range.md` (retrofit).** [x]
   - Write the range-conversion spec for the existing `range_mapper`
     (English and Japanese): UTF-16 code-unit rules, surrogate pairs, line
     endings, line-map interaction, and error cases; record any
     code-versus-spec gaps as follow-ups.
   - Deps: 1. Spec: [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md)
     "Range Conversion".

3. **Range-conversion hardening.** [x]
   - Close the gaps task 2 found and add property tests (round-trips where
     defined, surrogate-pair boundaries, CRLF/LF).
   - Tests: property suite; conversion totality over fixture corpora.
   - Deps: 2. Spec: `range.md`.

### Wave B: server, snapshots, diagnostics, build bridge

4. **Spec: `server.md`.** [x]
   - Write the server-lifecycle spec (English and Japanese, no code):
     initialize/shutdown, capability negotiation, document
     synchronization, request routing, and the transport-library decision
     with its rationale.
   - Deps: 2. Spec: [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md)
     "LSP Bridge".

5. **Server lifecycle.** [x]
   - Implement initialize/shutdown, capability negotiation, and document
     synchronization over the chosen transport.
   - Tests: lifecycle fixtures over an in-memory transport; malformed
     requests answered per protocol, never crashing.
   - Deps: 4. Spec: `server.md`.

6. **Spec: `snapshot.md`.** [x]
   - [LSP-SNAPSHOT-FRESHNESS-DESIGN](../../task_contracts/en/LSP-SNAPSHOT-FRESHNESS-DESIGN.md).
   - Write the snapshot/freshness spec (English and Japanese, no code):
     open-buffer snapshots, document versions, the current/stale
     `LspSnapshot` model over `mizar-ir` handles, and staleness marking
     rules.
   - Deps: 4. Spec: [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md)
     "LSP Snapshot".

7. **Open-buffer snapshots and versions.** [x]
   - Completed: retained original sources, current/stale full registry, independent Session/IR retention and atomic activation; see [snapshot](snapshot.md#implementation-boundary).
   - Implement buffer snapshots with version tracking and the
     current/stale snapshot registry.
   - Tests: edit sequences keep versions monotonic; stale snapshots are
     marked, never silently served as current.
   - Deps: 5, 6, `mizar-ir` task 13. Spec: `snapshot.md`.

8. **Spec: `diagnostics.md`.** [x]
   - Completed: [LSP-DIAGNOSTIC-PUBLICATION-DESIGN](../../task_contracts/en/LSP-DIAGNOSTIC-PUBLICATION-DESIGN.md); [English specification](diagnostics.md), [Japanese specification](../ja/diagnostics.md).
   - Write the diagnostic-publication spec (English and Japanese, no
     code): publication from `BuildDiagnosticIndex`, range conversion,
     overlay diagnostics for unsaved text (restating the
     never-to-CLI/artifact rule), and ordering guarantees.
   - Deps: 6. Spec: [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md)
     "Diagnostic Aggregator"/"Lightweight Open-Buffer Diagnostics".

9. **Diagnostic publication.** [x]
   - Publish diagnostics from the current snapshot's index with converted
     ranges; obsolete-snapshot diagnostics are never published as current.
   - Tests: publication fixtures; stale-index suppression; deterministic
     order.
   - Deps: 7, 8, `mizar-diagnostics` task 9. Spec: `diagnostics.md`.

10. **Spec: `build_bridge.md`.** [x]
    - Completed: [LSP-BUILD-BRIDGE-DESIGN](../../task_contracts/en/LSP-BUILD-BRIDGE-DESIGN.md); [English specification](build_bridge.md), [Japanese specification](../ja/build_bridge.md).
    - Write the build-bridge spec (English and Japanese, no code):
      scheduling builds through the `CompilerDriver` API, consuming build
      events, debouncing/superseding on edits, and watch-mode interplay.
    - Deps: 6. Spec: [internal 01](../../internal/en/01.compiler_driver_and_pipeline_scheduler.md)
      "Watch and LSP Build".

11. **Build bridge.** [x]
    - Implement build scheduling and event consumption through
      `mizar-driver`; superseded sessions cancel cleanly.
    - Tests: edit-burst fixtures debounce; events map to the right
      snapshot; cancellation on supersede.
    - Deps: 9, 10, `mizar-driver` tasks 8 and 11. Spec: `build_bridge.md`.

### Wave C: metadata features

12. **Spec: `metadata.md`.** [x]
    - Completed: [LSP-METADATA-READER-DESIGN](../../task_contracts/en/LSP-METADATA-READER-DESIGN.md); [English specification](metadata.md), [Japanese specification](../ja/metadata.md).
    - Write the metadata-reader spec (English and Japanese, no code):
      reading `VerifiedArtifact` expression metadata and module summaries
      for IDE features, freshness rules, and the no-raw-IR boundary.
    - Deps: 6. Spec: [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md),
      [internal 06](../../internal/en/06.ir_storage_and_snapshot_handles.md)
      "Artifact Projection Boundary".

13. **Hover and type metadata.** [x]
    - Serve hover (inferred types and resolved symbols) from expression metadata;
      annotation-specific producers remain [deferred](annotation_projection_audit.md#deferred-follow-ups-and-ownership).
    - Tests: hover fixtures over fixture artifacts; stale data marked.
    - Deps: 12, `mizar-artifact` task 11. Spec: `metadata.md`.

14. **Spec: `navigation.md`.** [x]
    - Write the navigation spec (English and Japanese, no code):
      definitions, references, document symbols, and semantic tokens over
      artifact metadata and snapshot data.
    - Deps: 12. Spec: architecture 12,
      [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md).
    - Completion: [design contract](../../task_contracts/en/LSP-NAVIGATION-DESIGN.md),
      [English specification](navigation.md), [Japanese specification](../ja/navigation.md).

15. **Navigation features.** [ ] — paced by metadata producers.
    - Landed increment: [syntax-only semantic tokens](../../task_contracts/en/LSP-NAVIGATION-TOKENS.md); published theorem definitions and [parsed document symbols](../../task_contracts/en/LSP-BUFFER-OUTLINE.md). The [N1 reference candidate](../../task_contracts/en/LSP-N1-REFERENCES.md) covers locked theorem and lemma citations. Other references and resolved token enrichment remain.
    - Implement definitions, references, document symbols, and semantic
      tokens incrementally as the producing layers land (resolver
      metadata, checker expression metadata); one feature increment per
      change. Checked off when the last increment lands.
    - Deps: 13, 14. Spec: `navigation.md`.

16. **Spec: `code_action.md`.** [x]
    - Write the code-action spec (English and Japanese, no code):
      conversion of structured fix suggestions into LSP code actions,
      applicability filtering, and the no-auto-apply rule.
    - Deps: 8. Spec: architecture 12 "Fix Suggestion",
      [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md)
      "Code Actions".
    - Completion: [design contract](../../task_contracts/en/LSP-CODE-ACTION-DESIGN.md),
      [English specification](code_action.md), [Japanese specification](../ja/code_action.md).

17. **Code actions.** [x]
    - Implement code actions from `mizar-diagnostics` fix payloads.
    - Tests: action fixtures per fix kind; edits round-trip through range
      conversion.
    - Deps: 9, 16, `mizar-diagnostics` task 13. Spec: `code_action.md`.
    - Completion: [conversion contract](../../task_contracts/en/LSP-CODE-ACTIONS.md); unvalidated artifact/command suggestions remain filtered.

18. **Spec: `explain.md`.** [x]
    - Write the explanation-query spec (English and Japanese, no code):
      resolving explanation handles to bounded payloads on demand, and
      latency/size limits.
    - Deps: 8. Spec: [internal 03](../../internal/en/03.diagnostics_model_and_lsp_bridge.md)
      "Explanation Queries".
    - Completion: [design contract](../../task_contracts/en/LSP-EXPLAIN-DESIGN.md),
      [English specification](explain.md), [Japanese specification](../ja/explain.md).

19. **Explanation queries.** [x]
    - Implement explanation requests over the `mizar-diagnostics`
      explanation store.
    - Tests: query fixtures; bounded payloads; missing backing data
      degrades cleanly.
    - Deps: 17, 18, `mizar-diagnostics` task 15. Spec: `explain.md`.
    - Contract: [LSP-EXPLANATION-QUERIES](../../task_contracts/en/LSP-EXPLANATION-QUERIES.md); absent producer/backing data remains unavailable.

### Hardening and cross-cutting follow-ups

20. **Determinism and freshness suite.** [x]
    - Contract: [LSP-DETERMINISM-FRESHNESS](../../task_contracts/en/LSP-DETERMINISM-FRESHNESS.md).
    - Property coverage that identical snapshots produce identical
      published diagnostics and feature responses, and that stale data is
      always marked.
    - Deps: 11, 13. Spec: [20.test_strategy.md](../../architecture/en/20.test_strategy.md).

21. **Public-enum forward-compatibility policy.** [x]
    - Contract: [LSP-PUBLIC-ENUM-POLICY](../../task_contracts/en/LSP-PUBLIC-ENUM-POLICY.md).
    - Apply the `mizar-frontend` task-25 procedure to each public enum.
    - Deps: 11. Spec: all module specs.

22. **Source/spec correspondence audit.** [x]
    - Contract: [LSP-SOURCE-SPEC-AUDIT](../../task_contracts/en/LSP-SOURCE-SPEC-AUDIT.md).
    - [Correspondence and owned gaps](source_spec_correspondence.md); deferred consumers remain open.
    - Trace every public API and promised behavior in the module specs to
      implementation and tests; record gaps as follow-up tasks.
    - Deps: 21. Spec: all module specs and this TODO.

23. **Bilingual documentation sync audit.** [x]
    - Contract: [LSP-BILINGUAL-SYNC-AUDIT](../../task_contracts/en/LSP-BILINGUAL-SYNC-AUDIT.md).
    - Compare each English canonical document under
      `doc/design/mizar-lsp/en/` with its Japanese companion and
      synchronize content.
    - Parity owner: [bilingual sync audit](bilingual_sync_audit.md).
    - Deps: 22. Spec: repository documentation policy.

24. **Annotation display and evaluation projection audit.** [x]
    - Contract: [LSP-ANNOTATION-PROJECTION-AUDIT](../../task_contracts/en/LSP-ANNOTATION-PROJECTION-AUDIT.md).
    - Owner: [annotation projection audit](annotation_projection_audit.md).
    - Before claiming chapter-21 display/evaluation coverage, audit how
      `@show_type`, `@show_resolution`, `@show_thesis`, and `@eval` flow from
      parser/syntax nodes through diagnostics, metadata artifacts, and LSP
      presentation. Record whether each output is a diagnostic, inline hint,
      explicit information response, or unavailable/deferred result; preserve
      snapshot freshness and never evaluate terms inside the LSP server.
    - Deps: 13, 18, 23. Spec:
      [21.source_code_annotation_and_atp.md](../../../spec/en/21.source_code_annotation_and_atp.md),
      [12.diagnostics_and_lsp.md](../../architecture/en/12.diagnostics_and_lsp.md),
      [spec_coverage_audit.md](../../spec_coverage_audit.md).
25. **Code completion.** [x]
    - Deps: 6-7 and 12-15. Contract: [EDITOR-LSP-COMPLETION](../../task_contracts/en/EDITOR-LSP-COMPLETION.md).
    - [Approved producer publication](producer_metadata_publication.md) and [snapshot-backed completion](completion.md) are implemented for bounded syntax and retained published symbol/notation/namespace/citation candidates.
    - Unsupported products and unpublished private/proof-local labels remain unavailable; native eligibility, tasks 39–41 and general SCA-003 coverage are unchanged.
26. **`mizar lsp` stdio entry (with mizar-driver).** [ ]
    - Deps: 4-5. Contract: [EDITOR-LSP-ENTRY](../../task_contracts/en/EDITOR-LSP-ENTRY.md).
27. **Statement review aids (consumer).** [ ]
    - Elaborated-statement hover and make-binders-explicit action ([AIREV-ELABORATED-STATEMENTS](../../task_contracts/en/AIREV-ELABORATED-STATEMENTS.md)); counterexample search action ([AIREV-OPEN-STATEMENT-COUNTEREXAMPLE](../../task_contracts/en/AIREV-OPEN-STATEMENT-COUNTEREXAMPLE.md)).
28. **VS Code extension.** [ ]
    - Marketplace package in `editors/vscode/`. Contract: [EDITOR-VSCODE-EXTENSION](../../task_contracts/en/EDITOR-VSCODE-EXTENSION.md).
29. **Web playground (with mizar-driver).** [ ]
    - Contract: [WEB-PLAYGROUND](../../task_contracts/en/WEB-PLAYGROUND.md).

30. **Raw OpenBuffer range arithmetic prerequisite.** [x]
    - [LSP-RAW-OPEN-BUFFER-RANGE](../../task_contracts/en/LSP-RAW-OPEN-BUFFER-RANGE.md) maps genuine loaded ranges through native maps to raw UTF-16 coordinates.
    - Snapshot binding, current diagnostics and tasks 6–11 remain separate.

31. **Executable stdio lifecycle prerequisite (with Driver28).** [x]
    - [EDITOR-LSP-STDIO-LIFECYCLE](../../task_contracts/en/EDITOR-LSP-STDIO-LIFECYCLE.md); full task26 waits for current-build diagnostics.

32. **[Raw initialize input handoff](../../task_contracts/en/LSP-RAW-INITIALIZE-HANDOFF.md).** [x]

- [ ] [EDITOR-COMPUTED-RESULTS](../../task_contracts/en/EDITOR-COMPUTED-RESULTS.md).

33. **[Native initialize workspace inputs](../../task_contracts/en/LSP-NATIVE-WORKSPACE-INPUTS.md).** [x]

34. **[Native frontend notification data](../../task_contracts/en/LSP-NATIVE-FRONTEND-DIAGNOSTIC-NOTIFICATIONS.md).** [x]

35. **[Explicit native diagnostic wire](../../task_contracts/en/LSP-NATIVE-FRONTEND-DIAGNOSTIC-WIRE.md).** [x]

36. **[Open document lifetime handles](../../task_contracts/en/LSP-OPEN-DOCUMENT-LIFETIME.md).** [x]

37. **[Originating native OpenBuffer capture](../../task_contracts/en/LSP-NATIVE-OPEN-BUFFER-CAPTURE.md).** [x]

38. **[Deferred code-action consumers](../../task_contracts/en/LSP-DEFERRED-CODE-ACTIONS.md).** [x]

39. **[Native feature payload delivery evidence](../../task_contracts/en/LSP-NATIVE-PAYLOAD-DELIVERY.md).** [x]
    - Producer prerequisite: [LSP-NATIVE-PAYLOAD-PRODUCERS-DESIGN](../../task_contracts/en/LSP-NATIVE-PAYLOAD-PRODUCERS-DESIGN.md), [approved package](native_payload_producers.md) and ranged-host implementation.
    - Audit G4: after genuine diagnostic producers attach fixes/explanation handles and backing content, test positive host delivery and stale original-source locations together; keep typed conversion fixtures distinct. Producer work stays upstream.
    - Deps: 17, 19, native payload producers. Spec: [action tests](code_action.md#test-design), [explanation tests](explain.md#test-design).

40. **[Running-session bridge cancellation evidence](../../task_contracts/en/LSP-RUNNING-BRIDGE-CANCELLATION.md).** [x]
    - Audit G5: test supersede and Shutdown cancellation through genuine nonterminal sessions when Driver supports that execution seam; preserve failure/no-cancel and lane isolation controls. No synthetic acceptance or scheduler policy change.
    - Deps: 11, owner-supported nonterminal Driver execution. Spec: [bridge cancellation](build_bridge.md#supersede-and-terminal-lifecycle).

41. **[Non-range diagnostic delivery evidence](../../task_contracts/en/LSP-NON-RANGE-DIAGNOSTIC-DELIVERY.md).** [x]
    - Definition prerequisite: [LSP-NON-RANGE-DIAGNOSTIC-PRESENTATION-DESIGN](../../task_contracts/en/LSP-NON-RANGE-DIAGNOSTIC-PRESENTATION-DESIGN.md), [paired presentation proposal](non_range_diagnostics.md); approved Q1–Q5 A [implementation contract](../../task_contracts/en/LSP-NON-RANGE-DIAGNOSTIC-PRESENTATION.md) follows genuine host retention and precedes Task41 delivery evidence.
    - Audit G6: genuine native host delivery covers the approved non-range presentation; typed conversion/anchor fixtures remain distinct from native producer evidence. Any new semantic choice returns to the owner.
    - Deps: 9, owner presentation decision. Spec: [diagnostic ranges](diagnostics.md#range-conversion).

42. **[Lightweight diagnostic overlay storage and isolation](../../task_contracts/en/LSP-DIAGNOSTIC-OVERLAY.md).** [x]
    - Audit G8: implement the specified version-keyed diagnostic overlay store/replacement and retained reads under existing source/retention rules; test semantic-build-index, CLI and VerifiedArtifact isolation. Import-discovery overlays are separate. Host/producer integration stays with task26/DRIVER-G-012.
    - Deps: 9, native frontend/overlay producer support. Spec: [unsaved-text overlays](diagnostics.md#unsaved-text-overlays).

## Recommended Verification

Run after each task:

```text
cargo test -p mizar-lsp
cargo clippy -p mizar-lsp --all-targets -- -D warnings
```

For wave B/C tasks, also run the integrated crates:

```text
cargo test -p mizar-diagnostics
cargo test -p mizar-driver
cargo test -p mizar-artifact
```

Check the task off here once tests pass.

## Notes

- The bridge owns protocol conversion and freshness, never semantics: no
  proof acceptance, no type checking, no ATP reasoning, no artifact
  mutation.
- Overlay diagnostics for unsaved text never reach CLI output or
  `VerifiedArtifact`.
- Features read published artifacts and snapshot metadata, never raw
  compiler IR; stale data is marked, not hidden.
- LSP workflows may prioritize latency, but batch verification remains the
  semantic baseline.


## Performance follow-up

- [Performance roadmap](../../performance_optimization_roadmap.md): PERF-C06 (published prefix/label/source queries; no raw IR or proof authority).
