# Explain a policy-only edit without changing the dependency graph

This example records a new, isolated local-package capture. It is not an additional
formal Gate 8 result and does not authorize a build or edit of a user's workspace.

For each version, take one complete active v1 `cargo mizar deps --all --json`
report and its own `cargo mizar deps-check --all --json` report. Keep the raw reports
separate and use the existing `analysis_consumers.py --policy` validation on each
pair; a pair must share the emitted graph ID and all common fields. Do not pair
reports across versions or replace either emitted ID with an inferred digest.

The three modules in the example were `cairn71.ridge`, `cairn71.trail`, and
`cairn71.vale`. Ridge imports trail, trail imports vale, and all three import
core. The root, owner, lock, source files and selection were unchanged. Only the
first existing deny rule changed from `deny cairn71.ridge -> cairn71.vale` to
`deny cairn71.** -> cairn71.vale`. The separate
`deny cairn71.ridge -> cairn71.vale.**` rule remained as it was.

| Before row | After row | Rule | Witness |
| ---: | ---: | --- | --- |
| 1 | — | `deny cairn71.ridge -> cairn71.vale` | ridge → trail → vale |
| 2 | 2 | `deny cairn71.ridge -> cairn71.vale.**` | ridge → trail → vale |
| — | 1 | `deny cairn71.** -> cairn71.vale` | ridge → trail → vale |
| — | 3 | `deny cairn71.** -> cairn71.vale` | trail → vale |

Both deps commands exited 0, both deps-check commands exited 1 as expected for
the recorded violations, and both saved pair readers exited 0. Compare complete
rows using the rule, full source and target identities, and ordered full witness:
one retained, one removed, two added. Counts changed from two to three violations
and from one to two distinct witnesses. The newly reported direct edge was already
present in the graph. The edit did not create or alter an import route.

The independently checked emitted graph IDs were
`d72e93d2c500dde21e2e2314790e4e81746643eaef2ade989c5f2f9242b265cb`
and `0d22fe2122d9077644a65f64b55aa9869cb51b0934dbb01d9e03caeb438d587c`.
They differ because the manifest is part of the snapshot identity. Across the two
versions all four nodes, every source hash, five typed import edges, selection,
core, closures and footprint records agreed. The three module interface sizes
were 4961, 5779 and 3830 bytes; unavailable footprint metrics remained unavailable.
If the root, owner, lock, source, selection or graph structure also differs, this
is not a policy-only comparison.

Evidence boundary: one fresh capture per side, nine command records, and 137/137
saved hashes were independently checked. An additional author's inventory check
failed because it assumed the before reader ran with the before live manifest.
The failure remains preserved; both readers actually ran after the manifest
switch and consumed their own sealed inputs. Separate saved-input chronology
confirmed their association without replay. Local observation-point hashes do
not attest producer-time bytes between observations. No #374 resolution, formal
acceptance, merge or old-test credit is asserted.
