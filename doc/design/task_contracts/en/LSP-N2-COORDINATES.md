# Task LSP-N2-COORDINATES: Reuse raw OpenBuffer projection within one read

Canonical language: English. [Japanese pointer](../ja/LSP-N2-COORDINATES.md).
Full tier, static candidate on #361. [mizar-lsp](../../mizar-lsp/en/00.crate_plan.md#task-index)
owns the range mapper and its consumers. This crosses consumer modules
beyond the original single-range contract. Runtime verification is on hold.

## Evidence and scope

Apply EN §§2.1–2, 22.1.2 and 23.6.1,
[request sources](../../architecture/en/12.diagnostics_and_lsp.md#request-sources),
[conversion](../../internal/en/03.diagnostics_model_and_lsp_bridge.md#range-conversion),
[raw maps](../../mizar-lsp/en/range.md#raw-openbuffer-coordinates) and
[source association](../../mizar-lsp/en/snapshot.md#source-association).
In range_mapper.rs each single conversion calls Session normalize_source_text
and reconstructs the expected map. This repeats whole-text work per diagnostic
anchor, outline range and selection, artifact expression and citation.
The gap is repeated allocation and validation, with no claimed wrong result.

Factor that existing check into a crate-private projection bound to one
immutable LineMap, optional LoadingMap and OpenBuffer. Reuse it per source in
[diagnostics](../../mizar-lsp/en/diagnostics.md#range-conversion) including EOF,
per recursive outline in server.rs and per artifact hover and definition
scan in metadata.rs under [navigation](../../mizar-lsp/en/navigation.md#feature-sources).
Validate each range, preserve single-range error precedence, native mapping,
raw UTF-16 arithmetic, whole-batch refusal, freshness and invalidation.
Locked references already receive raw spans from Driver. Leave them and
imported navigation, cursor handling and all lower producers unchanged.
No cache, guessed offset, public API, protocol, trace or audit credit.

## Matrix and exit

Use diagnostics.rs CapturedFixture and loaded_range as in
retains_secondary_anchor_order_multiplicity_and_note_text. Cap at one new
case, n2_coordinates_distinguish_equal_loaded_sources. Two captured documents
have equal loaded text but different BOM and newline encodings. Check exact
primary and related URI and UTF-16 ranges across supplementary and combining
scalars, CRLF and lone CR. Reject cross-source spans and mismatched maps.

Require independent contract and final static reviews, scoped formatting,
line and API inventories, paired links and plan backlinks. After separate
release only, the new filter is
`cargo test -p mizar-lsp --lib n2_coordinates_distinguish_equal_loaded_sources`.
No execution or regression credit during HOLD.
