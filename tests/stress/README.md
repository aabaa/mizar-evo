# Stress Corpus

Reserved for stress and integration articles, including oversized generated
`.miz` cases. Stress sidecars use `profiles = ["stress"]` and stay outside the
default fast profile.

## D10 · Building a producer definition sequence

On [D8’s shared blocks](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7828115323),
most of the cost at 1,000 declarations came from reconstructing the producer’s
symbol environment. Repeated block normalization accounted for **84%** of
instrumented time at that size (median of per-run shares). Building individual
items took **6.8 ms**.

### Where the time went

Each row gives median wall times in ms. Plain uses the original D8 bench.
Timed adds nested timers. Replay and items are disjoint parts of timed.
Replay includes normalization and bound-pattern checks. Columns have
independent medians and omit other work.

| Declarations D | Plain [min, max] | Timed | Replay | Normalize | Bound patterns | Items |
|---:|---:|---:|---:|---:|---:|---:|
| 100 | 2.530 [2.481, 2.942] | 2.559 | 2.368 | 0.437 | 0.209 | 0.172 |
| 250 | 11.681 [11.118, 11.776] | 12.184 | 11.621 | 5.642 | 1.274 | 0.522 |
| 500 | 60.429 [60.143, 61.438] | 59.268 | 57.627 | 41.962 | 5.170 | 1.549 |
| 1,000 | 381.304 [378.458, 389.026] | 389.044 | 381.712 | 325.269 | 19.858 | 6.784 |

The [Checker](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L1491-L1506)
calls `validate_source_symbol_env` once before reading the declarations.
[Resolve](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/symbols.rs#L1159-L1206)
rebuilds the AST, checks it against the resolved arena, collects signatures
and compares the complete environment. The following are measured counts per call.

| D | Shells scanned for exclusions | Ranges copied | Range tests | Bound-pattern node visits | Allocation calls | Reallocations | Cumulative requested bytes |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | 10,098 | 9,413 | 583,424 | 195,129 | 35,241 | 2,621 | 5,801,426 |
| 250 | 62,748 | 61,013 | 8,358,299 | 1,200,429 | 86,880 | 6,636 | 16,120,948 |
| 500 | 250,498 | 247,013 | 64,716,424 | 4,775,929 | 172,938 | 13,648 | 38,312,274 |
| 1,000 | 1,000,998 | 994,013 | 508,932,674 | 19,051,929 | 345,080 | 28,161 | 101,269,202 |

In `symbols.rs`, each of D−1 calls to `definition_context_key` (5379–5401)
scans all D+2 shells and copies its block’s exclusion ranges. The Normalize column measures
`normalized_token_shape_excluding_ranges` (5395), including the recursive
search in `collect_tokens_excluding_ranges` (6718–6738). For the block of
n = D−3 identity functors, each of n walks tests 1 through n ranges at
successive functor roots and all n ranges at 13 other nodes. The first block
adds two walks of 33 tests. This gives **n²(n+27)/2 + 66** tests, matching
all four counts. This cubic count applies to this layout. Separately,
`bound_pattern_key` (5223–5240) scans the AST for recovery D−1 times.

In `source_sequent.rs`, `Definitions::item` searches the symbol table by origin (2352–2357)
and checks the existing prefix for duplicate labels (3542–3555) and structure
collisions (3763–3770). At D = 1,000 each ran 1,000 times, visiting 500,500,
499,500 and 499,500 entries respectively (1.968, 1.465 and 0.375 ms).
All three scans use references and made zero allocation requests. The two
application lookups (2563) visited 1,998 roots in total. The two citation
uniqueness searches (3280) visited another 1,998. Local preference (3277)
took three more visits.

At D = 1,000 the range vectors held 994,013 × 24 = 23,856,312 bytes of elements cumulatively.
The enclosing context calls requested 49,228,481 bytes, including vector growth.
Items requested 2,830,416 bytes. They copied 8,997 child IDs, 1,001 parameter
expressions and 1,000 assumptions and cloned one symbol per item (3532–3560).
AST reconstruction cloned 12,036 token text handles (`Arc<str>`).
These are selected logical copies. Allocation totals include zeroed allocations
and the full new size of every reallocation on the calling thread. Physical
copy traffic, live memory and allocator overhead were unmeasured.

### Reproduction and implications

Use the [fixed D8 bench](https://github.com/aabaa/mizar-evo/blob/a10c72ffae2dd1e460c5b7819d080b2566529b54/crates/mizar-driver/benches/definition_scaling.rs#L45-L82)
at `a10c72ff` (processor `555ad256`). Hold A = 1 and mode `unchanged`. D includes First,
Last and theorem Same. After the initial positive proof, time only producer
`graph.source` and `check_source_definitions` (bench lines 170–173). Load,
Kernel replay and caller checks are outside this interval. All sequences had
D items and passed Kernel checking. False goal and false dependency controls
at D = 100 both failed with `kernel.theorem.unproved`.

On dev-linux1 (Ryzen 9 5900X, Rust 1.99.1, locked release), each D used three
fresh processes per timing build and one separate counter run. Inputs matched
D8 byte for byte at D = 100 and 1,000. The [D10 handoff in #30](https://github.com/aabaa/mizar-evo/issues/30)
links the probe and commands. Shared locks and process checks serialized
measurements. Two D = 1,000 trials flagged by D11 launcher activity were
excluded and replaced individually. OS caches and frequency were uncontrolled.
Timer overhead remains in the samples. D = 10,000, Formal and MML were unmeasured.

First investigate computing the exact exclusion context once per block within
one replay. Preserve ranges, visibility, recovery checks, signature conflicts
and full environment equality. Next evaluate indexing source anchors and
prefix labels while preserving order, masking and ambiguity. A later symbol
must never resolve an earlier use. Keep old-signature Kernel checks for every
declaration. Neither candidate has a measured speedup or implementation here.
