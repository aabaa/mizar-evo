# Navigation features
Canonical language: English; [Japanese companion](../ja/navigation.md).

## Responsibility

Navigation serves definitions, references, document symbols and semantic tokens using the [architecture12 feature sources](../../architecture/en/12.diagnostics_and_lsp.md#request-sources). Under [internal03's LSP Bridge](../../internal/en/03.diagnostics_model_and_lsp_bridge.md#lsp-bridge), LSP owns editor-facing conversion, not resolution, type checking, proof acceptance or artifact mutation.

## Feature sources

Definitions read resolved symbol metadata and export summaries through the [published metadata reader](metadata.md#published-inputs). Preserve producer-owned identities and source ranges; optional or absent metadata does not authorize resolving a missing symbol.

References read the symbol index built from artifacts and source snapshots in the selected [LspSnapshot](../../internal/en/03.diagnostics_model_and_lsp_bridge.md#lsp-snapshot). This specification assigns the read source only; it defines no symbol-index structure or new artifact projection.

Document symbols read the parsed outline for the current buffer. Enrich that outline with artifact metadata only when fresh for that buffer; stale artifacts do not supply current outline enrichment.

Semantic tokens read lexer/parser output for the current buffer, adding resolved symbol classes only when fresh. Syntax-only tokens remain available without fresh semantic artifacts; do not apply stale semantic classes to current-buffer tokens.

## Snapshot association and freshness

Apply [source association](snapshot.md#source-association) and [freshness](snapshot.md#freshness-and-replacement) unchanged. Each request retains one immutable source/metadata association; replacement does not mix old and new inputs within an in-flight read. Convert native ranges through [range conversion](range.md) using their associated original source.

Retained semantic reads may be `stale_artifact`: mark them explicitly rather than hiding data solely because it is stale. Preserve their original source association, never relabel their ranges as current-buffer ranges, and suppress current delivery whose target cannot be validated. Current-buffer outline/token enrichment still requires fresh metadata.

Missing semantic inputs degrade gracefully to syntax-only features where available, without fabricating semantic facts, an empty successful snapshot or scheduled work. `pending` requires actually scheduled/running verification. A syntax-only overlay supplies no semantic metadata or coherent full snapshot; equal build ids or retained handles do not establish currentness. Keep existing [retention](snapshot.md#currentness-and-retention) rules.

## Projection boundary

Read existing published `VerifiedArtifact` expression metadata and module summaries under the metadata reader's [projection boundary](metadata.md#projection-boundary), together with snapshot data and current-buffer syntax inputs above. Never read raw compiler IR or reconstruct missing semantic metadata through compiler phases.

Artifact retains schema, summary shape, format and validating-reader ownership; navigation adds no metadata field, index representation, public diagnostic code/name/alias, or producer/reader/snapshot behavior.

## Implementation boundary

Task14 fixes the read boundary; task15 implements navigation incrementally as metadata producers land. Registry/atomic activation, diagnostic publication and hover retain their separate owners.

Task15's syntax-only token increment serves `textDocument/semanticTokens/full` from the exact current open-buffer text through existing lexer preprocessing and shell classification. Its legend is `keyword`, `operator`, `number`, `comment`, with no modifiers; unknown identifier roles are omitted. Raw LF, CRLF and lone CR delimit single-line UTF-16 tokens. No artifact class enrichment is applied, so retained stale metadata cannot affect current syntax tokens. Resolved token enrichment remains deferred. Task15 remains open.

`textDocument/documentSymbol` reads the [Driver outline](../../mizar-driver/en/frontend_adapter.md#editor-syntax) synchronously from one live document. Return null for unavailable input and an empty array for a parsed buffer without supported names. Convert both ranges against the captured raw OpenBuffer, including after normalization-equivalent edits. Use standard SymbolKind with the source role in detail. Omit unrecognized kinds. No semantic enrichment is applied.

The definition increment serves `textDocument/definition` from compiler-bound theorem `by` occurrences in the selected publication. It authenticates full endpoint/module/publication/export identity against ModuleSummary and, for foreign targets, the exact PublishedImportView visible summary. Artifact targets require an associated captured OpenBuffer and mapped original export range. Missing, ambiguous, unsupported or stale inputs yield null; standard Location responses cannot mark retained stale provenance. The local producer supplies public theorem citations. For locked Cargo sources, Driver may also publish source-only imported theorem and lemma `by` targets. Require Resolver's unique resolved occurrence, visible access through the authenticated import and re-export closure, and the original public declaration identity and byte range including its resolved package version. Bind the caller and every open source to exact saved OpenBuffers in one capture. For every module, retain the exact saved bytes and path, validating the loaded text and map in the same capture. Project each citation and declaration through its own map under [LSP-UNOPENED](../../task_contracts/en/LSP-UNOPENED.md). Recheck manifests and all saved inputs before delivery. Convert the validated declaration range to UTF-16 and require the file URI to round-trip to the captured path. Closing a target suppresses disk jumps to it while other documents remain open. Invalidate on accepted document changes, including forwarding sources, and suppress delivery on missing or stale evidence. This publication grants no proof or artifact authority. Arbitrary expression resolution remains deferred.

Navigation consumes published inputs and existing snapshot associations without presuming deferred OpenBuffer artifact provenance/storage or Session SourceId encoding. Neither is decided here.

For locked workspaces, `textDocument/references` reads only the selected [Driver publication](../../mizar-driver/en/request.md#ownership-boundary). A cursor inside a half-open theorem or lemma label or citation selects the original owner. Require boolean `context.includeDeclaration`. Convert raw locations to UTF-16 and apply the same closed-file and URI checks as definitions. Return null for missing, unsupported, ambiguous or stale results, including incomplete callers. Only a known unused label with its declaration excluded yields an empty array. Artifact-only references remain deferred.

## Test design

This design unit changes no code or tests. Task15 retains implementation and feature verification ownership; module completion and §23.6/SCA-003 credit do not change.
