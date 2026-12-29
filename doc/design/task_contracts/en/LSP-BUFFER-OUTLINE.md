# Task LSP-BUFFER-OUTLINE: Parsed editor declarations

Canonical language: English. [Japanese pointer](../ja/LSP-BUFFER-OUTLINE.md).
Full review tier, ready under Owner #718, [Task 15](../../mizar-lsp/en/todo.md).
[Driver](../../mizar-driver/en/00.crate_plan.md) produces the outline for
[LSP](../../mizar-lsp/en/00.crate_plan.md). The missing producer and delivery
are source drift and a test gap under [navigation](../../mizar-lsp/en/navigation.md#feature-sources)
and [architecture 12](../../architecture/en/12.diagnostics_and_lsp.md#request-sources).
No language, trace or coverage credit changes.

## Boundary

Follow English spec chapters 2, 5–7, 9–10, 15–16, 20 and 22. Input precedents in
`tests/miz/` include `pass/parser/pass_parser_algorithms_claims_001.miz`,
`pass/attributes/pass_type_elaboration_attr_struct_qualified_reference_001.miz`
and `fail/parser/fail_parser_formula_missing_quantifier_type_001.miz`.

A request borrows one live document incarnation. Session provides isolated
OpenBuffer maps without filesystem lookup or build registration. Frontend
preprocesses loaded text through its existing bridge. Driver runs real local
lexing and parsing and binds its immutable outline to that source snapshot
(URI, version, raw input, source id and maps). No raw IR crosses to LSP.
Use only explicit parser name slots in compilation items and definition content.
Include theorem/lemma labels, aliases, structures and their direct fields/properties,
algorithms, modes, attributes, labelled predicates/functors and top-level inline
definitions. Keep declaration wrappers in full spans. Omit unsupported patterns,
recovered/incomplete declarations, placeholders, references and proof locals.
Do not infer nesting from indentation or add containers for anonymous blocks.

Serve only standard documentSymbol and its capability using
[raw conversion](../../mizar-lsp/en/range.md#raw-openbuffer-coordinates) on both spans.
No artifact enrichment, resolution, scheduling, proof status, diagnostic,
parser recovery or build authority changes. References and fresh enrichment remain open.

## New verification

Cap six cases using genuine buffers and the existing stdio harness.

1. Driver accepts unsaved declarations in order with exact names, kinds, ranges and structure members.
2. Refuse wrong origin/version, preserve source association across distinct captures.
3. Retain valid neighbors of malformed syntax, omit truncated items and comment/reference lookalikes.
4. Framed editor requests advertise and return hierarchy, full and selection UTF-16 ranges including supplementary text.
5. Equal normalized edits changing BOM/CRLF reproject both spans. A later unsaved rename replaces the outline.
6. Invalid params fail, missing/closed documents return null, stale change cannot overwrite current text.

Independent contract and final diff review cover these obligations and exclusions.
Run focused formatting, affected Clippy, new tests including framed delivery and
local link checks. Preserve HOLD/STOP/NO-RETEST. No prior test replay, solver,
full regression, staging or publication in this draft.
