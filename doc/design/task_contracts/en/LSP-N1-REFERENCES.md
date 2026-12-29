# Task LSP-N1-REFERENCES: Locked theorem and lemma references

Canonical language: English. [Japanese pointer](../ja/LSP-N1-REFERENCES.md).
Full tier, isolated #360 candidate, [Task 15](../../mizar-lsp/en/todo.md).
[Resolver](../../mizar-resolve/en/00.crate_plan.md) owns identity,
[Driver](../../mizar-driver/en/00.crate_plan.md) owns publication and
[LSP](../../mizar-lsp/en/00.crate_plan.md) owns delivery.
The imported definition projection omits local declarations and incomplete
callers. Using its inverse would leave a source drift and test gap.

## Scope

Apply EN §§12.1–5, 16.2, 16.4–5, 23.1 and 23.6,
[request sources](../../architecture/en/12.diagnostics_and_lsp.md#request-sources),
[locked interfaces](../../mizar-resolve/en/imports.md#locked-source-interfaces),
[navigation](../../mizar-lsp/en/navigation.md#feature-sources) and
[range conversion](../../mizar-lsp/en/range.md). See
`tests/miz/pass/parser/pass_parser_theorems_proofs_001.miz` for citation syntax
and `mizar-lsp/tests/stdio.rs::navigation_workspace` for locked input precedent.

Extend Resolver imports/interface.rs with one read-only locked projection.
Use original declaration label tokens and uniquely resolved simple or qualified
theorem/lemma citations. Join by full SymbolId across aliases and explicit
forwarding. Check complete coverage of the selected locked source inventory,
including unopened callers. Withhold the index on unsupported citation forms,
ambiguity, failed resolution, unmatched declarations, source or map mismatch.
Never infer a target from spelling. No proof, admission or language change.

Extend Driver request.rs's existing ImportedDefinitions publication with an
optional immutable reverse index and one read method. Bind every location to
the same Session capture and exact saved input, including loading maps.
Revalidate open versions and bytes, inventory, paths, manifests and saved
sources for delivery. Preserve the independent definition and hover behavior.
No new protocol, cache, artifact, dependency, build lane or request-time resolution.

LSP server.rs and metadata.rs expose standard textDocument/references with
required boolean context.includeDeclaration. Select a half-open label or
citation. Return stable unique UTF-16 Locations, [] only for known no uses
when excluding the declaration, null for unavailable, stale or closed targets.
Keep lifecycle and invalid params handling. Native artifact-only, arbitrary
expression and resolved token coverage stay deferred. No trace or audit credit.
Update paired owner docs and plan links, navigation correspondence and Task 15.

## Frozen limited verification

Independent static contract and final diff reviews. Six groups in new Linux
stdio cases under the exact prefix `n1_references_` using the existing Process
harness. After a separate release of HOLD only, use
`CARGO_BUILD_JOBS=4 cargo test -p mizar-lsp --test stdio n1_references_ -- --test-threads=1`.
No old tests, retry, Cargo, build, solver or full run in this candidate.
Static formatting, lint inventory, API, line and bilingual link checks only.

1. Declaration and repeated local citations select the same set. Include or omit the label, distinguish unused from unknown and test half-open ends.
2. Renamed versioned dependencies, alias and explicit re-export preserve one owner across open and unopened callers. Separate the other version and check order.
3. BOM, mixed newlines and supplementary characters yield exact raw UTF-16 locations. Normalization-equivalent disk edits invalidate.
4. Unsupported bulk or unresolved sibling withholds all answers, even for a valid caller. No partial lists.
5. Invalidate on forwarding, inventory or open input changes and close. Check fresh replacement.
6. Check advertised capability, invalid context, notification silence and unavailable publication.
