# Stress Corpus

Reserved for stress and integration articles, including oversized generated
`.miz` cases. Stress sidecars use `profiles = ["stress"]` and stay outside the
default fast profile.

## D9 input graph profile

On the [D8 shared-block workload](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7828115323),
**extracting signatures from `laws` took 651 ms of a 1,121 ms initial load at D = 1,000**.
Each functor caused another walk of its enclosing block. The two passes over the producer's
declarations together made over a billion range comparisons. At D = 100, locked
Cargo workspace discovery was the largest interval.

### Where load time went

The [resolver](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/imports/interface.rs#L284-L816)
loads `client` and its single disk dependency `laws`. D counts producer
declarations. Discovery reads the client first.
The frontend and symbol collector process the dependency first. Load builds lookup
tables and scopes. Later use-site resolution (`references_in`), Checker, Proof and
Kernel are outside this measurement.

| Wall time in ms per load | D = 100 | D = 1,000 |
|---|---:|---:|
| Uninstrumented load, median (range) | 84.80 (81.69–89.00) | 1,131.16 (1,120.72–1,159.24) |
| Load with stage timers, median (range) | 78.67 (76.99–82.12) | 1,120.86 (1,106.34–1,128.92) |
| Locked workspace including Cargo metadata | 44.15 | 48.74 |
| Disk intake and two rereads per module, including source checks | 0.19 | 0.63 |
| Arguments, index, import paths and graph | 0.14 | 0.31 |
| Import prescan, frontend and lowering preprocessing | 0.68 | 7.26 |
| Lexical environment and plan | 0.50 | 4.88 |
| Raw scan, local declarations, disambiguation and tokens | 1.42 | 25.84 |
| Parser inputs, parse and cache keys | 0.56 | 4.62 |
| Witness creation, binding and canonical checks | 5.44 | 51.74 |
| Edition-bound arena lowering after checks | 0.23 | 2.15 |
| Publish import views | 0.24 | 5.30 |
| Shells, signature collection and lexical reauthentication | 5.67 | 751.17 |
| Notation pairing, owners and shapes | 0.59 | 13.27 |
| Declaration lookup and headers | 1.11 | 15.32 |
| Summary hashing and composition | 12.31 | 168.82 |
| Validate variable scopes and build edges | 0.52 | 5.93 |
| Retain sources, views and cleanup | 0.20 | 1.23 |
| Unassigned time including marker output | 4.89 | 5.42 |

For comparison, the initial load rows in the saved D8 A1 unchanged runs had
medians of 84.50 and 1,225.09 ms. These are separate samples.
The stage rows are medians of disjoint intervals summed within each timed load.
Rounding and independent medians preclude exact addition. Within those rows,
the two import path processing steps took 0.04 and 0.19 ms at the two sizes,
and the two [parser calls](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-frontend/src/orchestration.rs#L488-L558)
took 0.53 and 4.33 ms. Each module went through three frontend disk encodings
and three structural lowerings, including collector checks.

### Why the shared block matters

[Collection](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/symbols.rs#L4622-L4660)
runs twice per module. [Export authentication](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/symbols.rs#L3502-L3557)
reconstructs the declarations and checks equality. Across both producer extractions
(1.18 ms at D = 100 and 650.52 ms at D = 1,000), each [functor key](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/symbols.rs#L5195-L5210)
[rebuilds exclusions](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/symbols.rs#L5379-L5413).
The [token walk](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/symbols.rs#L6718-L6743)
tests ranges from the start until one contains the node or the list ends.
In a separate run at D = 1,000, normalization took 659.68 ms of the 673.48 ms
spent extracting producer signatures.

| Runtime counts per load | D = 100 | D = 1,000 |
|---|---:|---:|
| Producer context keys | 198 | 1,998 |
| Candidate shells examined to build exclusions | 20,196 | 2,001,996 |
| Exclusion entries collected | 18,826 | 1,988,026 |
| Recursive token-walk calls including pruned nodes | 21,408 | 2,014,008 |
| Range containment tests in that walk | 1,166,848 | 1,017,865,348 |
| Nodes tested for recovery in `bound_pattern_key` | 390,258 | 38,103,858 |
| Lexical owner candidates examined | 9,900 | 999,000 |
| Shell / lexical row comparisons for headers | 5,250 / 4,950 | 502,500 / 499,500 |
| Block children tested for header parameters | 9,814 | 998,014 |
| Arena nodes / child edges visited for scope links | 2,070 / 3,354 | 19,170 / 31,254 |

For the large block alone, let n = D − 3. Its n disjoint functor ranges occur
once each among the excluded roots. Matching those roots takes 1 + … + n
tests per key, repeated for n keys on both passes. This gives **n²(n + 1)**
tests just for those matches (992,020,982 at D = 1,000, derived).
Other nodes and the two-functor block account for the rest. This cubic term
depends on block shape and says nothing about general Formal or MML throughput.

### Allocation and copying

| Request volume per load | D = 100 | D = 1,000 |
|---|---:|---:|
| Allocation calls including zeroed / reallocation calls | 596,925 / 20,104 | 7,386,873 / 194,722 |
| Requested MiB including full new sizes on reallocation | 52.48 | 611.65 |
| Collection and reauthentication (MiB) | 10.08 | 177.03 |
| Summary hashing and composition (MiB) | 20.63 | 225.44 |
| Witness and binding checks (MiB) | 11.28 | 111.85 |
| Peak RSS in KiB, maximum uninstrumented run | 35,148 | 64,072 |

A separate Rust `System` allocator wrapper counted requests on the loading thread
between markers. These are cumulative sizes. Live heap, allocator overhead, bytes
moved by reallocations and child allocations were unavailable. GNU time RSS
covers the process including setup and the high-water mark of waited-for children.

The import view callback cloned one dependency summary with D exported symbols
and D − 1 lexical contributions (229,625 and 2,327,869 requested bytes for
that clone). More copying occurs inside [summary composition](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/imports.rs#L1124-L1146).
During producer hashing and composition, five [sort-key builders](https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-artifact/src/module_summary.rs#L1429-L1506)
ran 20,730 and 251,358 times. Summing lengths of their directly cloned string
fields gave 12.38 and 117.89 MiB of logical payload, excluding namespace vectors,
formatted hashes and other clones. This overlaps allocation traffic. Cargo
package identities contain paths, so exact sizes can change with the fixture root.

### Largest input and reproduction

The single D = 10,000 run reached the **first producer extraction**. With a
120 s process timeout and 2 GiB address-space limit, the parser had returned
in 62.19 ms. Twenty progress records, one per 250 completed context keys,
accounted for 5,000 keys and 113.41 s in that extraction, including 112.90 s
in normalization. The process timed out before the next record (exit 124,
119.65 s user CPU, 314,624 KiB peak RSS). These are partial observations.
Full load time, total counts, allocation, copying and downstream costs are
unavailable at this size. The earlier D8 trial with overlapping work is excluded.

Use [processor 555ad256](https://github.com/aabaa/mizar-evo/commit/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4)
and the [D8 generator](https://github.com/aabaa/mizar-evo/blob/a10c72ffae2dd1e460c5b7819d080b2566529b54/crates/mizar-driver/benches/definition_scaling.rs#L16-L88)
with one unchanged assertion. Keep First and Last in one block, D − 3 identity functors
in a second block and the theorem Same after both. Use fresh processes and the
same locked files. Start before the initial `load` expression including its
arguments, after fixture creation and setup metadata. Stop on return. Use an
empty supplied map. Check the import view count (two), each module's arena
and symbol counts and the entry interface hash. All completed variants agreed
on these checks at each size.

On dev-linux1 (Ryzen 9 5900X, CPUs 0–23, Linux 6.8, Rust 1.99.1, locked
release, four build jobs), run three ordinary and three stage-timed processes
per smaller size with 30 s limits. Use isolated source copies, monotonic
timestamps at phase transitions and separate single runs for nested timing,
visits, allocation and sort-key counters. Use the same host locks as D10 and
D11 and inspect processes before, during and after runs. One D = 100 timing
had a D11 launcher at the post-check and was replaced individually.
OS cache, frequency and unrelated
host activity were uncontrolled. The D9 handoff in [issue #30](https://github.com/aabaa/mizar-evo/issues/30)
links to the probe source and run instructions in the accompanying draft PR.

### Candidates for a separate decision

- Evaluate deriving one argument context per authenticated block. Preserve exact
  source, block and declaration identities, nesting, order, recovery, visibility,
  excluded ranges and overload conflicts. Compare keys and refusals on mixed
  and malformed blocks before assuming contexts are interchangeable.
- Evaluate comparing borrowed sort fields under the same total ordering.
  Require identical canonical bytes, fingerprints and dependency hashes.
  Keep independent collection checks, disk and witness validation, full
  dependency freshness and proof replay. A resolved graph grants no proof credit.

[Scope and limits](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7828875754)
leave optimization and caching pending. No speedup was measured.
