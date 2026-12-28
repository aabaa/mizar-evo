# Task LSP-UNOPENED: Unopened imported declaration locations
Canonical language: English. [Japanese pointer](../ja/LSP-UNOPENED.md).
Full-tier extension of #322–324 for [mizar-lsp](../../mizar-lsp/en/00.crate_plan.md#task-index).
[Navigation](../../mizar-lsp/en/navigation.md#implementation-boundary) consumes a changed [Driver request](../../mizar-driver/en/request.md#ownership-boundary) result using [Resolver](../../mizar-resolve/en/imports.md#locked-source-interfaces) and [range conversion](../../mizar-lsp/en/range.md).

## Scope
[Module identity and forwarding](../../../spec/en/12.modules_and_namespaces.md#121-module-concept-and-logic-encoding), [package resolution](../../../spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution) and §23.6 govern the existing source-only path.
Driver drops resolved targets outside open buffers and the bridge skips single callers (source drift).
Retain Resolver's exact disk input, owner, canonical path and mapped declaration bytes for never-opened targets. Require a unique current hit, matching locked identity and byte-identical saved closure. Preserve refusals for changed, unknown, normalized or unsaved inputs and the closed target in imported_definition_requires_current_forwarding_and_open_target.
No independent resolution, inferred ranges, artifact, proof, cache, citation, ordinary acceptance or coverage changes.

## Matrix and exit
Close the [stdio](../../../../crates/mizar-lsp/tests/stdio.rs) test gap with one new locked fixture. Open only the caller, check exact file URIs and UTF-16 ranges after Unicode through aliased re-exports of two versions, then change saved bytes and require null.
Require independent contract and final audit including authority isolation. Run only the new exact stdio test in a fresh bounded target, scoped formatting and link checks. Leave full regression to integration.
