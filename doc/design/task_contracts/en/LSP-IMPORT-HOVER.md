# Task LSP-IMPORT-HOVER: Hover on imported citations
Canonical language: English. [Japanese pointer](../ja/LSP-IMPORT-HOVER.md).
Specified for [mizar-lsp](../../mizar-lsp/en/00.crate_plan.md#task-index), [S-LSP](../../todo.md#ready-order). Full tier for a new consumer and changed cross-crate projection after [LSP-UNOPENED](LSP-UNOPENED.md).

## Scope
[Aliases and visibility](../../../spec/en/12.modules_and_namespaces.md#1233-aliasing), [versioning](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution), [hover](../../../spec/en/23.package_management_and_build_system.md#2361-hover-code-actions-and-diagnostics) and [request sources](../../architecture/en/12.diagnostics_and_lsp.md#request-sources) govern this symbol read.
The [metadata reader](../../mizar-lsp/en/metadata.md#implementation-boundary) lacks a hover for [source-only definition](../../mizar-lsp/en/navigation.md#implementation-boundary) hits. Carry the matched public signature and citation path from [Resolver](../../mizar-resolve/en/imports.md#locked-source-interfaces) through [Driver](../../mizar-driver/en/request.md#ownership-boundary) with the locked declaring package, version and module. Serve plaintext over the caller's half-open UTF-16 citation range. Use the same unique hit, target validation, saved closure, close and invalidation rules as definition. Otherwise return null.
Update the paired metadata implementation boundary. No other lookup, proof text, verification claim, inferred elaboration, artifact, TCB, acceptance, native hover or coverage change.

## Matrix and exit
One new [stdio](../../../../crates/mizar-lsp/tests/stdio.rs) interaction, `imported_citation_hover_tracks_owner_and_access`, fills the test gap. Two locked versions forward a shared label through two alias stages. Check distinct public headers and owners, caller paths and Unicode ranges, a definition control, half-open miss, changed forwarding bytes, a private citation and an ambiguous unqualified citation.
Require independent contract and final review, scoped formatting and link checks and only the new exact test in an isolated target. Integration owns regression and landing.
