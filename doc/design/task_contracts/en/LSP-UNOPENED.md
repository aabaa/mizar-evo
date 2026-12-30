# Task LSP-UNOPENED: Unopened imported declaration locations
Canonical language: English. [Japanese pointer](../ja/LSP-UNOPENED.md).
Full-tier extension of #322–324 for [mizar-lsp](../../mizar-lsp/en/00.crate_plan.md#task-index).
[Navigation](../../mizar-lsp/en/navigation.md#implementation-boundary) consumes a changed [Driver request](../../mizar-driver/en/request.md#ownership-boundary) result using [Resolver](../../mizar-resolve/en/imports.md#locked-source-interfaces) and [range conversion](../../mizar-lsp/en/range.md).

## Scope
[Module identity and forwarding](../../../spec/en/12.modules_and_namespaces.md#121-module-concept-and-logic-encoding), [package resolution](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution) and §23.6 govern the existing source-only path.
Draft CRLF repair, full tier for a changed refusal boundary. The original saved-file tests remain binding, including unopened_prism_definitions_use_saved_owner_bytes and imported_definition_requires_current_forwarding_and_open_target.
Fresh saved CRLF loses imported definition, hover and completion because navigation checks loaded bytes against disk and treats loaded spans as raw (source drift).
Use Resolver's documentation_leaf_imports replay and original-source currentness only for editor browsing. Preserve source_leaf_imports, current_interface, normal admission, proof, citation, cache, artifact and coverage boundaries.

Bind each original to its exact Session text, loading map, SourceId, canonical path and document lifetime in one capture. Preserve the full locked package, module and SymbolId through re-exports. Extend only to saved CRLF, excluding BOM and lone CR. Check the whole closure, manifests, lock, versions and original bytes at use. Reject changed raw bytes even with identical loaded text, unsaved, unknown, ambiguous or mismapped inputs and closed targets. Permit never-opened targets.
Project the unique caller site and declaration once each through their own map. Match a half-open raw cursor, return caller hover and target definition in UTF-16 and keep the original declaration identity for completion. Preserve independent reference coverage.

## Matrix and exit
One new locked [stdio](../../../../crates/mizar-lsp/tests/stdio.rs) test covers caller-only, target-only and both CRLF with two versions, aliases, forwarding and supplementary characters. Check exact results against references, newline-only invalidation, republication and stale originals/maps.
Audit authority isolation, links, formatting and N15 statically. Run only the new exact case once in a fresh target. Preserve prior failures. Independent review is required before integration. No Watch, full run or landing here.
