# Why a clean Formal module cannot save its AST

Investigation for [Issue #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7723658093)
after [PR #75](https://github.com/aabaa/mizar-evo/pull/75#issuecomment-7716496210), 2026-12-15.
The measurements use processor main `d9e607b60cfb1a651cde8212791266e44bed2d75`.

**Two independent estimates reject the full file.** Both treat the root's token
list as potential repeated output. The parser also places those same tokens inside
one compilation unit. Rowan emits that unit once, yet finding where to emit it
really does take quadratic time. I recommend checking for this exact shape and
using the result for both construction and accounting. The experiment below is
local only. The [storage contract](mizar-syntax/en/ast.md#publication-storage) is unchanged.

## First failure

The [original Formal draft](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz)
and its lines 8–10 alone both parse with zero diagnostics and zero recovered nodes.
On the full file the source, preprocessing, tokens and cache keys encode successfully.
[AST encoding](../../crates/mizar-syntax/src/ast.rs#L859-L867) returns `None`
during validation, before JSON generation. That prevents
[Frontend disk encoding and fingerprinting](../../crates/mizar-frontend/src/orchestration.rs#L153-L185).
The captured witness exists but cannot match. [Edition-bound lowering](../../crates/mizar-resolve/src/resolved_ast.rs#L676-L716)
returns `invalid edition-bound frontend` before collecting names or checking definitions.
The short control produces 1,337 AST bytes, reloads and resolves one symbol.

### What gets charged

[The resource check](../../crates/mizar-syntax/src/ast.rs#L1134-L1211) marks nodes
reachable from root children, then computes each subtree's size and UTF-8 token
bytes in backward-reference order. It adds a child's totals once **per edge**.
Let W count direct root entries, S sum their expanded node counts and M be their
largest expanded token byte count. An absent or childless root skips these estimates.

| Quantity | Full draft | Limit |
| --- | ---: | ---: |
| Estimated green node visits, `4 × (W + 1) × (S + W + 1)` | 102,361,644 | 67,108,864 |
| Estimated green token bytes, `W × M` | 19,072,860 | 16,777,216 |
| Actual green token bytes | 7,509 | |
| Maximum compatibility depth | 28 | 128 |

There are 4,992 arena nodes. [Parser root construction](../../crates/mizar-parser/src/grammar.rs#L116-L159)
lists 2,539 tokens and one compilation unit here. Thus W = 2,540,
S = 2,539 + 4,991 = 7,530 and M = 7,509. The implementation checks arithmetic
and intermediate subtree limits, computes both estimates, then tests text first.
Even eliminating the work check alone would leave this refusal. The separate
16 MiB **encoded** limit runs after serialization on save and before parsing JSON
on load. No encoded length was observed on this failed save.

## Measurements on unchanged main

Times are milliseconds. Front covers `Frontend::run_loaded`, including green construction.
Green is a separate timed replay of the same builder on the retained arena.
Do not add it to Front. Save times `canonical_bytes`, including refusal.
A dash means no bytes or reload. Peak is process high-water RSS in MiB through
reload, or through refusal when save fails. F rows are complete Formal prefixes
through the indicated definition. D rows contain short definitions, L lengthens
only their identifiers, and T rows contain quantified theorems with proofs.

| Input | Source bytes | W | Work | Text bound | Front | Green | Save | AST bytes | Reload | Peak |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Lines 8–10 | 62 | 14 | 3,060 | 714 | 0.16 | 0.005 | 0.028 | 1,337 | 0.06 | 4.1 |
| Boolean sets pilot | 3,753 | 486 | 3,839,508 | 647,352 | 1.21 | 0.118 | 0.732 | 59,703 | 1.78 | 6.6 |
| [Relations](../../tests/fixtures/x-rel/foundation/src/relations.miz) | 3,990 | 797 | 9,844,128 | 2,343,180 | 2.90 | 0.303 | 1.609 | 90,957 | 4.11 | 8.1 |
| F51 | 7,667 | 1,771 | 49,282,864 | 9,984,898 | 4.17 | 0.682 | 2.459 | 208,848 | 6.39 | 13.1 |
| F52 | 8,594 | 2,081 | 68,647,704 | 13,137,353 | 4.88 | 0.861 | 0.081 | — | — | 5.5 |
| F55 | 9,477 | 2,344 | 87,196,480 | 16,368,152 | 5.74 | 1.042 | 0.094 | — | — | 5.9 |
| F56 | 9,764 | 2,426 | 93,478,332 | 17,486,608 | 6.01 | 1.098 | 0.098 | — | — | 6.0 |
| Full F57 | 10,160 | 2,540 | 102,361,644 | 19,072,860 | 6.44 | 1.189 | 0.103 | — | — | 5.8 |
| D32 | 1,728 | 417 | 2,521,376 | 573,792 | 0.85 | 0.078 | 0.486 | 41,617 | 1.18 | 6.0 |
| D64 | 3,456 | 833 | 10,048,032 | 2,292,416 | 1.63 | 0.178 | 0.993 | 84,492 | 2.39 | 7.9 |
| D128 | 6,912 | 1,665 | 40,117,280 | 9,164,160 | 3.24 | 0.500 | 1.968 | 171,556 | 5.06 | 11.8 |
| L128 | 12,032 | 1,665 | 40,117,280 | 17,688,960 | 3.31 | 0.479 | 0.041 | — | — | 5.5 |
| D165 | 8,910 | 2,146 | 66,634,292 | 15,225,870 | 4.45 | 0.761 | 2.610 | 221,987 | 6.55 | 14.1 |
| D166 | 8,964 | 2,159 | 67,443,840 | 15,410,942 | 4.51 | 0.771 | 0.057 | — | — | 5.6 |
| D256 | 13,824 | 3,329 | 160,319,520 | 36,645,632 | 7.02 | 1.609 | 0.118 | — | — | 6.6 |
| D512 | 27,648 | 6,657 | 640,978,976 | 146,560,512 | 16.37 | 5.638 | 0.211 | — | — | 9.1 |
| D1024 | 55,296 | 13,313 | 2,563,317,792 | 586,198,016 | 42.97 | 21.117 | 0.435 | — | — | 14.2 |
| D2048 | 110,592 | 26,625 | 10,252,075,040 | 2,344,704,000 | 128.44 | 81.951 | 1.259 | — | — | 24.5 |
| T64 | 5,440 | 1,409 | 31,065,120 | 5,681,088 | 2.93 | 0.397 | 2.276 | 163,313 | 4.82 | 11.2 |
| T128 | 10,880 | 2,817 | 124,127,264 | 22,716,288 | 6.19 | 1.233 | 0.095 | — | — | 6.5 |
| T256 | 21,760 | 5,633 | 496,242,720 | 90,849,024 | 14.30 | 4.175 | 0.216 | — | — | 8.7 |
| T512 | 43,520 | 11,265 | 1,984,438,304 | 363,363,840 | 35.51 | 15.637 | 0.462 | — | — | 13.9 |
| T1024 | 87,040 | 22,529 | 7,936,688,160 | 1,453,390,848 | 98.85 | 59.044 | 1.144 | — | — | 23.3 |

**MML implications.** The pilot fits. Larger native modules can lose the
authenticated path well before the wire limit. F52 and D166 isolate work alone,
L128 isolates text alone. Since S ≥ W, even the smallest possible subtrees fail
the work test at W ≥ 2,896. Splitting by source bytes or declaration count gives
no reliable guarantee. The synthetic articles model width and proof structure,
without predicting the fraction of MML affected or establishing proof acceptance.

## Where the cost is

* Save validates topology, depth and resources in O(N + E) time for N arena nodes
  and E child references. Reachability marks and per-node arrays plus a pending
  stack take O(N + E) space. The work estimate is a checked product computed once.
  A successful save also builds [nested JSON values](../../crates/mizar-syntax/src/ast.rs#L943-L1023)
  and a separate byte vector. The estimate omits these allocations, escaping,
  trivia and disconnected storage.
* [Green construction](../../crates/mizar-syntax/src/ast/green.rs#L17-L114)
  happens **during parsing** and again on validated reload. It collects descendant
  tokens per structure, then linearly searches token, first-token, structural and
  already-appended lists. With T collected tokens and K structural entries the
  scans cost O(W × (T + K + W)) in the worst case. Collection also copies token
  IDs through ancestor vectors. Emission visits the projected subtrees and hashes
  token text. Repeated first-token entries can really emit a whole structure
  repeatedly. Neither the factor four nor the visit unit measures CPU instructions.
* On the measured shape K = 1 and T = W − 1. Token membership alone examines
  `T(T + 1)/2 + T` IDs, including the final miss. All four searches total
  3,229,610 comparisons on F57 and 354,485,250 on D2048. From D512 to D2048,
  4× as many definitions cost 14.5× as much green time. The quadratic scans
  need linear list storage. They explain the growing parse cost, while the
  much cheaper save refusal skips the expensive JSON work.
* [Reload](../../crates/mizar-syntax/src/ast.rs#L870-L940) parses and reserializes
  the input, rebuilds nodes, validates, sorts trivia, constructs green
  and calls the encoder again for exact byte comparison. Several representations
  coexist. The text estimate cannot bound peak process memory.

## Local prototype and recommendation

After topology validation, check for a single trailing `CompilationUnit` whose
depth-first token IDs match **every preceding root entry in order**, with no
recovery in that unit. The non-root parent rule precludes repeated descendants.
The first token therefore emits the unit once and all other listings add nothing.
An empty unit emits at its own position. Use this same check in the builder and
codec. Append the unit directly, charge its subtree's text once and use checked
`4 × (S + W + 1)` for the linear case (40,284 on F57). This covers matching,
traversal and emission with margin in node visits. Keep the original path for
every other layout. The experiment retained the old arithmetic overflow refusals,
intermediate checks, byte and depth limits, wire format, and exact re-encoding.
The old product still overflows 32-bit `usize` for D2048 and T1024, so these
prototype results apply to the measured 64-bit host.

| Prototype | Front ms | Green ms | Save ms | AST bytes | Reload ms | Peak MiB after Front / save / reload |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| F57 | 5.26 | 0.258 | 3.471 | 305,025 | 7.70 | 5.7 / 10.5 / 17.2 |
| D512 | 10.91 | 0.461 | 8.228 | 709,438 | 19.75 | 9.1 / 20.0 / 35.4 |
| D1024 | 22.13 | 0.916 | 18.450 | 1,442,862 | 43.51 | 14.2 / 36.0 / 66.8 |
| D2048 | 44.01 | 1.920 | 45.990 | 2,924,647 | 103.14 | 24.5 / 67.9 / 129.7 |
| T1024 | 40.04 | 1.557 | 39.440 | 2,781,954 | 94.20 | 23.3 / 62.1 / 118.6 |

A separate D2048 replay of the encoder's value construction, serialization and
value destruction took 23.4, 11.5 and 8.6 ms respectively. Process high-water
RSS reached 63.1 MiB before writing the vector. The bytes matched the prototype.
Budget for these costs and concurrent modules before considering higher limits.

All 23 inputs matched the original green tree, reloaded with a fresh source ID
and re-encoded identically. All nine admitted on main matched its bytes exactly.
On F57 the disk witness matched and lowering collected 61 symbols without
diagnostics. This stops short of M-DEF. [PR #75](https://github.com/aabaa/mizar-evo/pull/75#issuecomment-7716496210)
also identified unsupported nonempty enumeration in the two-definition prefix.

**Before production approval**, retain the [existing resource controls](../../crates/mizar-syntax/src/ast/tests.rs#L12049-L12184)
and [repeated-first-token semantics](../../crates/mizar-syntax/src/ast/tests.rs#L68-L122).
Duplicating the first listing, swapping two, omitting one or marking the unit
recovered kept the three oversized controls F52, F57 and L128 rejected on reload.
On the short control the duplicate still doubled emitted text. Add exact boundary,
checked-overflow (including 32-bit), malformed topology and mixed-root tests.
Review memory amplification and version compatibility since older readers reject
the newly storable inputs. An internal reason returned by validation could identify
work, text, depth, encoded size or overflow with measured operands, preserving
the public `Option` and witness refusal. A public diagnostic needs separate review.

A formula-only change could bound the existing scans more tightly but would keep
quadratic time. General indexing could cover more layouts at the cost of extra
tables and ordering checks. Raising either limit alone misses the other, and
raising both would expose more repeated expansion while retaining the scans.

## Reproduction

Use the [Formal launcher](https://github.com/aabaa/mizar-evo-formal/blob/eed24176f7a8509e8a330ac77f1d7dd8d44e67a5/tests/capabilities/parse.rs)
with edition 2026 and the foundation test's [witness](../../crates/mizar-test/tests/foundation_pin/m_seq.rs#L570-L609)
and [symbol collection](../../crates/mizar-test/tests/foundation_pin/m_seq.rs#L674-L707) calls.
Read the original using `git -C "$FORMAL" show cfb23d04134d42af10eafdcb9be5d31a91477a16:formal/fol/syntax.miz`.
Keep the final newline in `sed -n '8,10p'` and use `head -n` with 294, 314, 342 or
351 lines for F51, F52, F55 or F56. The optional Boolean sets input was the local
GPL sample `samples/gpl/mathematics/set_theory/boolean_sets/boolean_sets.miz`
in mizar-evo-mml `12d1ba7530ece07cf5bbda5fb75eca6cccb910fd`, blob
`539ebfb29c1743f81b9ea4ad4ef6ac19db023b7a`. It is absent from upstream
`e704dcf9`. No sample source is redistributed.

For D repeat the short control from index zero replacing `FolZeroDef` and
`fol_zero` with `D%04d` and `c%04d`. For L insert 40 lowercase x characters
after c. T repeats a theorem labelled `T%04d` asserting reflexivity for every
set, with a proof introducing x and concluding the thesis. The PR includes
the exact generation and probe commands.

Linux x86-64, Ryzen 9 5900X, Rust 1.99.1, locked release libraries and optimized
probe. Each number is the median of nine fresh processes pinned to CPU 5 on a
shared host. Use `Instant` per call and sample `/proc/self/status` VmHWM at each
boundary, before separate green replay and comparison counting. Peaks include
the retained frontend and input. Witness checks run separately. These are
local observations with scheduling and allocator variation.
