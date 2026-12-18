# Phase 5b remaining estimate and historical Phase 4 plan

## Remaining work at 2026-12-18 · E1

**The standard scenario is 12.9 remaining service days to processor feature completion and 147.3 to a possible release decision.** M1c is still open, at 9.0 days. This is the [Owner's R6 reassessment](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7840053674), through D3 integration at main [`cfa83548dc72d28801ecbad4877794fb18fc4a76`](https://github.com/aabaa/mizar-evo/commit/cfa83548dc72d28801ecbad4877794fb18fc4a76). It changes estimates only. The existing [release criteria](doc/design/release_criteria.md), development priorities and acceptance conditions remain in force. All three gates remain open.

The comparison starts at the [December 16 estimate's](#remaining-work-at-2026-12-16) actual cutoff, `f7a80a20383157adfab49adbe1665c40d281dfaa`, December 16 07:45:27 JST, rather than PR #116's later publication. The endpoint is December 18 21:14:17 JST: **61 h 28 min 50 s** of calendar time. Later work, including integration of #173, is outside this snapshot. PR counts supply provenance, never a completion fraction or production rate.

### Delivered scope and unfinished paths

| Repository at the cutoff | Achieved scope since the previous cutoff | Limits retained in the estimate |
|---|---|---|
| Processor, `cfa83548` | Indexed local and plain imported Structures; guarded imported predicates and definition interfaces; scoped witnesses, membership transport and graph facts; dependency and semantic-version tools on supported inputs; exact Nat sequence operations and public set transfers; same-package Algorithm imports, copy-loop obligations, static and individual assertions. [D1 #166](https://github.com/aabaa/mizar-evo/pull/166) checks staged dependencies in original modules, [D6 #165](https://github.com/aabaa/mizar-evo/pull/165) partially specializes quantified laws, and [D3 #167](https://github.com/aabaa/mizar-evo/pull/167) checks both `means` obligations before introduction. | These are bounded paths, not completion of their whole families. General registration/overload closure, inheritance and views, structured proof reuse, wider control flow and native representations, full services and all feature exits remain. D2 #173, D5 #174 and performance implementations #175/#178 had not landed. |
| Formal, [`45532d0b`](https://github.com/aabaa/mizar-evo-formal/commit/45532d0bb79f4c220402fb2a7cc690cdb42e73d3) | Expanded genuine mathematical comparison proofs, including natural addition, sequence length, coordinates, lookup, last index and concatenation; local/linked controls and six launcher modes. R6 receives D3 comparison-copy admission and downstream use for PcAddDef, PcLengthDef and PcConcatDef. | The other four definitions stop at their own existence obligation, before uniqueness. Fixed original `32207` still stops at PcAddDef. Original assertions **1/4**, loops **0/3**, normal returns **0/2**; strict execution, independent R and integrated P ⇒ R remain **0**. Comparison proofs do not establish Tracer/Checker refinement, original-source admission, M1c or G3. |
| Base, [`e3bc7873`](https://github.com/aabaa/mizar-evo-base/commit/e3bc78738486e466692723a21f01f5665e406cab) | [Five public relation constructors](https://github.com/aabaa/mizar-evo-base/pull/5) support the actual prefix client with 66 collected items, Kernel success and release policy. The previous Base failed module loading; missing-citation controls now reach Kernel rejection. | No release repin or independent certification. Whole-package `cargo mizar check/build` still refused the multiple-source closure in that report. General executable library and correspondence work remain with their existing owners. |
| MML, [`c615e256`](https://github.com/aabaa/mizar-evo-mml/commit/c615e2568aae51a94d2beec0d4caf5cc8743f7cf) | [Local X-ORDER handoff and pilot](https://github.com/aabaa/mizar-evo-mml/pull/5): fixed archive/order, 103 source/abstract pairs and 11,630 indexed rows checked. TARSKI, XBOOLE_0 and XBOOLE_1 have partial native work; T1 has strict imported LRAT evidence and a genuine missing-premise countermodel. | **Zero complete articles.** The two-citation three-link client and its negative both stop before proof; the negative is inconclusive. Local laws and hand correspondence arguments are distinct from strict article verification. No later article-completion sample was found. |

The [fixed MML pilot report](https://github.com/aabaa/mizar-evo-mml/blob/817e661c0478ba2f7213c3c38c155d8c092fe233/reports/inclusion.md) identifies each item and refusal. The [Formal status at this snapshot](https://github.com/aabaa/mizar-evo-formal/blob/45532d0bb79f4c220402fb2a7cc690cdb42e73d3/README.md#current-status) separates drafting, mechanical checking, execution and assurance. R6's seven-definition results use fixed Formal inputs `ee847da5`, with launcher revision recorded separately. None changes a production or release pin.

### Time, rework and shared capacity

The following measurements have different coverage. They are nested observations and **must not be added together**. Logs and calculation scripts are retained outside the repository under `~/orchestration/runs/mizar-e1estimate-20261218/ev/` (`run-wall.json`, `command-times.json`, `timing-inventory.md`, `scenarios.json`). These are unsigned local records, not release evidence.

| Observation | Recorded time or count | Interpretation |
|---|---:|---|
| Outer run-log lifetime proxy, 84 intersecting runs | 155.67 summed h; 34.20 distinct h | File creation to last write, whole seconds, clipped to the cutoff interval; seven started before the baseline. Same proxy as December 16, including reasoning, reviews, tests, locks, queues and unidentified waits. Exclude the duplicate Formal-integration coordination record. |
| Explicit orchestration start/end subset, seven runs | 7 h 37 min 12 s summed; 4 h 17 min 40 s distinct | Dec 17 next61–66 and PR158 integration; an independent check on a smaller, differently bounded sample. Not a correction to the lifetime proxy. |
| Timestamped command ledgers | 916 distinct records; 15.64 summed h; 11.45 distinct h | 53 available ledgers, 40 duplicate records removed; 17 undated records excluded. Include failures and repeated trees. This is not a complete command history for all four repositories. |
| Unfiltered full-suite attempts in those ledgers | 29 attempts, 7.47 h; nine nonzero exits | Includes failed runs, not nine distinct defects. Completion/recovery runs are separate: six partial-regression commands, 1.34 h. Neither partial checks nor failures receive full-run credit. |
| Other checks in those ledgers | Focused tests 2.80 h; listing 1.33 h; Clippy 1.64 h; fmt 0.17 h | Command wall time includes startup/build and any lock wait. Compile-only records add 0.03 h; other commands, including preflight and document checks, 0.87 h. |
| Integration and repeated checking | Final D3 full 15.69 min; preceding D3 full 15.96 min | D1 full 16.89 min, final D6 integration 15.81 min and ATP recovery full 15.72 min are additional distinct runs already counted above. D6's earlier failed full took 6.02 min. Rechecks after changed parents are real work. |
| MML article-specific pilot | Draft/diagnose 9 / 32 / 33 s; item notes 9 / 7 / 8 s | TARSKI / XBOOLE_0 / XBOOLE_1, approximate lower bounds. Fresh replay waits 70 / 90 / 273 ms exclude compilation. Shared setup was at least 5 min 30 s, starting before the baseline; clean scripted build/check 59.25 s. Do not add overlapping setup/build/test intervals. |
| Implementation, freeze, audit and decision waits | Separate totals unknown | Outer lifetimes contain them. Independent reviews and corrective passes are recorded, but pure coding, specialist review, owner wait, quota stalls and idle time cannot be reliably separated. Base and Formal lack comparable complete labor/wait ledgers in this inventory. |

For the lifetime proxy, summed time minus union is 121.47 h, and at least two wrappers coexist during 26.04 h. Mean occupied wrappers are 4.55 during covered time, with a peak of 11. These are **occupied processes, not useful throughput**. Long-lived runs include queued verification and publication waits. The seven explicit intervals overlap by 3 h 19 min 32 s. Neither sample justifies four or eleven productive lanes. Cargo/package-cache and exclusive full-test locks occur in the logs; their total blocked time is unknown. Keep one build at a time, `CARGO_BUILD_JOBS=4`, and the conservative two-lane capacity assumptions below. Separate target directories do not remove CPU, memory, solver or model-capacity competition.

The [D8 boundary repair #176](https://github.com/aabaa/mizar-evo/pull/176) and [ATP investigation #180](https://github.com/aabaa/mizar-evo/pull/180) were additional work. A delayed/killed CVC5 version probe and a started batch require separate controls and complete child reaping; the host delay behind the earlier failure remains unknown. [D9–D11 measurements and D12 designs](doc/design/performance_optimization_roadmap.md#library-dependency-scaling) identify repeated graph, reference and declaration preparation. Designs and isolated measurements earn no optimization speedup in this forecast. The D11 data below predate D1 and are not an end-to-end Formal/MML benchmark.

### Recalculation and comparison

Retain December 16's independently testable pieces, rounding, rates, two lanes, serial integration reserves and external scenarios. Do not apply another internal audit/repair charge to repriced processor pieces: their 12/33, 9/30 and 15/45 optimistic/standard minutes for mathematics, Algorithms and shared infrastructure already contain it. Stress keeps historical costs. Current model routing and frequent parallel dispatches do not establish a productivity multiplier. The selective deductions below reflect delivered scope, not PR totals; all other counts stay unchanged.

| Remaining allowance | Dec 16 → E1 standard pieces | Basis and retained work |
|---|---:|---|
| M-DEF, M-VIEW, M-PROOF | 6→4, 3→2, 13→11 | Credit explicit guarded proof replay, bounded Structures and scoped proof steps. Retain general formation, inheritance/views and full structured proof consumers. Mathematics total 87→82. |
| A-MAP, A-DATA, A-LOOP, A-CALL | 8→7, 12→10, 10→9, 2→1 | Credit supported set/Nat sequences, linked calls and copy loops. Broader representations, collections, termination and Algorithm correctness remain. Algorithm total 101→96. |
| S-DEPS, S-IMPORT, S-CLI | 5→3, 2→1, 3→2 | Credit supported graph/API tools and import/dispatch paths. Mixed interfaces, general services and complete workspace/execution exits remain. Shared total 83→79. |
| Additional cross-project correction cycles | 6 / 10 / 18, optimistic / standard / stress | Reserve 2/4/8 for definition-proof connection and bridges, 2/4/6 for correctness/native and D2×D5/D5×D6 interactions, 2/2/4 for performance integration and controlled remeasurement. These are estimated extra repair cycles exposed by dogfood, beyond the old capability budgets, not completed features or a new queue. |

Price the additional cycles once at historical dedicated-review L costs: 2,882 / 4,252.754 / 8,221 seconds each, including review and repair. This adds 4.8 / 11.8 / 41.1 worker hours. Charge their serial integration reserve once in a separate accounting window immediately after the old window 11; placing it there is a readiness allowance, not a new dependency or priority. Retain the old direct M1c budget (4.8 / 9.5 / 27.4 h) and its post-window-17 placement. The new cycles cover upstream repairs and interactions, not the independent source/R/P ⇒ R/validity checks already priced in M1c.

Five recent successful full runs (D1, D3, final D6 integration, ATP recovery and final D3 integration) took 941.664–1,013.342 s, median 948.687 s. Replace only the optimistic/standard additional-full reserves 678.59/897.5 with 941.664/948.687 s. Retain stress 1,795 s and integration 1,323/1,660/2,001 s per point. Listing and other integration work remain inside the integration allowance, not another added full. Older, slower runs remain in measured costs; the five-run sample is a conditional forward reserve, not a guarantee against another cold build or failed regression.

For each window, multiply pieces by their rates, take `max(lane1, lane2, (lane1 + lane2) / overlap)`, and add `ceil(pieces / group_size) × (integration + extra_full)` serial hours. Use overlap 1.30/1.15/1 through features and 1 thereafter; group sizes 10/8/5. Divide scheduled hours by 20/16/8 available hours per service day. Retain 9/39/81.5 minutes of decision wait at G1 and again after G3. These are conditional workload scenarios, not confidence bounds or calendar promises; unpriced blocking decisions, unknown proof scope and capacity interruptions can extend them indefinitely.

| Cumulative from the E1 cutoff | Worker h, optimistic / standard / stress | Serial integration h, optimistic / standard / stress | Service days, optimistic / standard / stress |
|---|---:|---:|---:|
| M1c | 44.6 / 136.3 / 730.4 | 14.5 / 22.5 / 75.9 | 2.6 / 9.0 / 100.8 |
| Processor feature completion | 68.1 / 200.8 / 973.0 | 18.9 / 29.7 / 100.2 | 3.7 / 12.9 / 134.2 |
| G1 | 356.2 / 1,340.0 / 6,148.9 | 46.6 / 129.0 / 617.9 | 19.5 / 90.4 / 845.9 |
| G2 | 362.8 / 1,366.1 / 6,275.5 | 47.2 / 131.9 / 630.6 | 19.9 / 92.2 / 863.3 |
| G3 checks complete | 587.7 / 2,175.8 / 9,980.6 | 68.6 / 202.9 / 1,001.7 | 32.19 / 147.23 / 1,372.85 |
| Final Owner release judgment | 587.7 / 2,175.8 / 9,980.6 | 68.6 / 202.9 / 1,001.7 | 32.20 / 147.26 / 1,372.91 |

Worker hours use the same definition as December 16: implementation, reviews, worker tests and repair, before the separate serial reserve. **Total work is worker plus serial integration hours**: standard 158.8 h to M1c, 230.5 h to features, 1,469.0 h to G1, 1,498.0 h to G2 and 2,378.7 h to G3/judgment. Wait is not work. Each row includes companion-lane work up to that milestone; never sum cumulative rows. Rounding the two displayed hour columns can differ by 0.1 h from the unrounded total.

| Standard comparison with Dec 16 | Worker h, old → E1 | Service days, old → E1 | Reason |
|---|---:|---:|---|
| M1c | 131.2→136.3 | 8.6→9.0 | Partial capability credit is outweighed by newly exposed correction cycles and updated verification reserve. |
| Features | 197.3→200.8 | 12.6→12.9 | Delivered deductions save 8.25 worker h; additional cycles add 11.81 h. Net worker increase 3.56 h before rounding. |
| G1 | 1,336.4→1,340.0 | 89.9→90.4 | Same feature delta plus accumulated verification reserves; no MML rate change. |
| G2 | 1,362.6→1,366.1 | 91.7→92.2 | Separate whole-corpus validation retained. |
| G3 and judgment | 2,172.2→2,175.8 | 146.7→147.3 | Independent assurance scope and rates retained; integration grows from 198.9 to 202.9 h. |

The stress worker estimate falls slightly because historical stress costs attach to the delivered deductions, while the new cycles have explicit scenario counts. Optimistic service days rise partly because the former full-run reserve was below the recent sample. Neither change asserts faster article porting or independent proof production. At standard effort, serial workers would need 14.4 service days to features. Halving service availability to eight hours raises features to 25.9 days and the final judgment to about 294.5 days, retaining the same fixed decision reserves.

### Remaining dependencies and critical paths

R6 fixes the current processor integration sequence as **#173 → #174 → #175 → #178**. Correctness obligations, whole versus individual checks and execution limits must remain distinct across those integrations. R3/R4 retain Formal's separate existence/uniqueness lemmas for PcLeft/PcRight/PcGet and the actual `pc_length` bridge for PcGetLastIndex. The three admitted comparison copies are reusable evidence, not completion of that original-source path. Repeated fixed-input comparisons, negative controls and exact-parent regression/audit remain costs on this near-term path.

For **M1c**, the strict export must meet an executable independent parser/AST correspondence, reference semantics and R generator, complete P ⇒ R checking and separate production validity on the actual imported theorem. Representation, traversal, runtime and codec gaps still precede that demonstration. The direct pilot allowance is not a measured proof rate. Original-source definition and Algorithm progress do not yet remove this dependency chain.

For **feature completion and G1**, broad mathematical, Algorithm and service families above remain, followed by complete traceability, performance and installation/equivalence evidence. X-MML supplies the representative release corpus and closure to S-SCALE. G1's corpus/performance path and G2's whole-library validation stay distinct. The MML pilot's local X-ORDER handoff removes uncertainty about the inventory evidence, but supplies no completed-article speed. Retain the full 320/840/1,900-piece X-MML scenarios, eight-piece pilot allocation and prior prerequisite/supplement allowances; do not subtract partial articles or Base work twice. Tools, representations and accepted source handoffs still constrain final corpus checks.

For **G3 and release**, retain X-FORMAL's 424/952/2,128 pieces and the separate M1c allocation from the historical scope proxy. New comparison mathematics does not discharge source fidelity, reference soundness, Tracer/Checker refinement, codec/runtime and complete-corpus assurance. There is no newly measured independent-validation throughput or reconciled bottom-up assurance proof budget to justify shortening this tail. Under the retained allocation, roughly 747 standard worker hours of Formal work remain after the G1/G2 window, before 62.8 h of G3 validation. Formal dominates the standard tail; slower complete-article porting can move the bottleneck to MML and delay both G1 and G3. All four candidates and imported prerequisites must agree at final verification, with affected rechecks after repairs or repins. Only the Owner makes the final release judgment after G1–G3 pass.

## D12-D · Declaration lookup during linked assertion checking (2026-12-18)

**Defer both indexes.** On these graphs the largest median paired saving inside the range lookup was 0.61% of baseline Proof time. For local IDs it was 1.85% on an input deliberately exposing that search. The original D8 graph made **zero** such queries. Whole-call results varied in both directions. Reassess only if representative workloads after A, B and C show a material residual cost. Neither the differential tests nor the measurement harness is part of the product.

### What remains in one selected assertion

[D8](crates/mizar-driver/benches/definition_scaling.rs) puts the D − 1 functors and the theorem in `laws`. The caller selects one of A assertions. [Checker](crates/mizar-checker/src/source_sequent.rs) reconstructs the declaration sequence starting at the original law and its dependencies. With no imports in `laws`, the caller's visible rows never enter that replay. To exercise the local-ID join we moved the same functors into `data`, imported it from `laws` and the caller, and retained the same assertion and D linked items. Compare each candidate only to its own scan control.

Milliseconds at D = 1,000, unchanged inputs, scan controls. Each column is a median. Caller references and rebuild are disjoint parts of Checker. Rebuild includes `source_items` (full symbol validation and recovery checks), range and ID searches. Split Checker and Kernel calls are separate from the whole release Proof call.

| Graph | A | Load | First Proof | References | Rebuild | source_items | Range | Local ID | Checker | Kernel | Repeat Proof |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| D8 | 1 | 1,109.137 | 400.587 | 7.846 | 389.170 | 382.725 | 2.061 | 0 | 396.820 | 0.240 | 399.884 |
| D8 | 100 | 1,124.756 | 1,176.648 | 750.915 | 397.551 | 391.200 | 2.071 | 0 | 1,149.896 | 0.256 | 1,148.874 |
| Split | 1 | 1,088.135 | 402.909 | 5.021 | 386.486 | 370.102 | 1.989 | 6.657 | 391.897 | 0.226 | 395.164 |
| Split | 100 | 1,067.643 | 915.086 | 475.942 | 385.427 | 369.142 | 1.921 | 7.011 | 865.840 | 0.243 | 873.068 |

At A = 1, source validation dominates. At A = 100 the caller dominates. For D8 and split respectively, the local edit, stale check and reload together took 1,094.426 and 1,075.904 ms at A = 1. A dependency edit took 1,085.336 and 1,069.424 ms. Each edit discarded all positions.

### Two separate lookup experiments

The external harness built a hash table on first demand in each original symbol environment. It walked (symbol ID, storage offset) order, retaining the first offset for an exact (source, start, end) or every offset for an exact local ID. It varied only how it found the original entries for `Definitions::item` or the visible-row join in `definitions`. Every successful whole call repeated all three freshness checks, dependency replay, independent Kernel checking and release policy. The single-thread probe resets its offset tables before graph replacement. It does not establish a concurrent publication or lifetime design.

Unchanged A = 1. Visits are entries examined in one linked collection. Times are ms, median (min–max) across three processes. Build is inside first Proof. Repeat lookup excludes construction. Requested and retained bytes come from a separate allocation-counting build.

| Lookup | D | Scan visits | Scan | Build | Repeat lookup | Requested / retained bytes |
|---|---:|---:|---:|---:|---:|---:|
| Range, D8 | 100 | 5,050 | 0.019 (0.019–0.025) | 0.017 | 0.009 (0.009–0.009) | 8,592 / 4,420 |
| | 250 | 31,375 | 0.108 (0.104–0.115) | 0.033 | 0.023 (0.023–0.026) | 33,968 / 17,092 |
| | 500 | 125,250 | 0.401 (0.386–0.432) | 0.101 | 0.067 (0.058–0.078) | 67,776 / 33,988 |
| | 1,000 | 500,500 | 2.061 (1.993–2.529) | 0.273 | 0.149 (0.148–0.165) | 135,376 / 67,780 |
| Local ID, split | 100 | 9,801 | 0.053 (0.053–0.054) | 0.018 | 0.014 (0.013–0.014) | 39,548 / 33,392 |
| | 250 | 62,001 | 0.268 (0.264–0.272) | 0.054 | 0.042 (0.036–0.069) | 118,453 / 93,449 |
| | 500 | 249,001 | 1.167 (1.156–1.286) | 0.105 | 0.156 (0.123–0.206) | 237,395 / 187,287 |
| | 1,000 | 998,001 | 6.657 (6.479–7.139) | 0.224 | 0.406 (0.349–0.414) | 475,263 / 374,963 |

At D = 100 the 0.017 ms range build alone exceeded the 0.010 ms repeat saving. At D = 1,000, range construction visited 1,000 symbols with 11 allocation requests. Local-ID construction visited 999, copying 242,447 key bytes with 2,009 requests. Neither copied symbol payloads. Requested bytes include reallocations at full new size. Retained bytes measure the net change in live requested bytes during construction. Maximum whole-process RSS over completed timing profiles was 116,688 / 116,772 KiB (D8 scan / range) and 119,312 / 119,388 KiB (split scan / local ID).

Across 45 completed profiles per experiment, all paired median lookup times improved. Whole repeat Proof improved in 25/45 (range) and 29/45 (local ID). For each profile divide the median paired difference (scan minus candidate) by median scan Proof. Across profiles this gave +0.16% (−5.50% to +5.48%) and +0.89% (−3.50% to +5.96%) respectively. The opening figures use the same denominator with just the paired lookup difference. At D = 1,000 and A = 100, unchanged, local-ID lookup saved 6.566 ms while paired Proof was 14.834 ms slower (differences −32.454 to +24.552 ms). For A = 1 at that D, first Proof medians were 400.587 / 423.367 ms (D8) and 402.909 / 388.809 ms (split), scan then candidate. Scheduling, cache state, instrumentation and unrelated work within a call limit attribution.

### D12-B overlap

Both joins touch the original local ID. [B](https://github.com/aabaa/mizar-evo/pull/178) builds visible name/label candidates for `references_and_selectors`. D needs ordered matches including private and duplicate entries in the original environment, before visibility, kind, alias and conflict checks. In a separate count-only comparison adding B's `interface.rs` alone (blob `3943e971f902441760942c11441036b22481a19d`), D8 at D = 1,000 and A = 1 went from 2,996,003 public-row tests to reading 1,000 labels and 1,000 symbol rows to build B's index. Range visits remained 500,500 and local visits zero. On split, B left 499,501 range and 998,001 local visits intact. Conversely each D candidate left the caller's public-row counts intact. No B saving enters D, and the two graphs' savings cannot be added.

### Boundary and controls

The [Owner authorized a differential test and measurement](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7830883815) under [D12-D](doc/design/performance_optimization_roadmap.md#d12-d-sharing-declaration-preparation-in-one-locked-graph). No production lookup, cache, pin, trust rule or acceptance criterion changed.

At 14:15 JST on 18 December, main was `6adff41977e0313acd9534448d2142009d4f861d`, tree `cd8c93d529107874ef4f234bff0922521af05bcb`. It includes D1, D8 and the C and D designs. The D8 Driver boundary repair and D2 were absent. No implementation branch below had a remote head or merged PR. All three were excluded throughout the primary comparison. At completion main still matched the pin. The implementation PRs below were open.

| Later PR and head | Local branch and starting HEAD | Work excluded |
|---|---|---|
| [A #175](https://github.com/aabaa/mizar-evo/pull/175) `eb8d961e` | `work/d12a-defctx-20261218`, `cf811790`, staged | normalizing definition contexts inside symbol collection |
| [B #178](https://github.com/aabaa/mizar-evo/pull/178) `29675a18` | `work/d12b-import-index-20261218`, `cf811790`, staged | indexing public rows during caller resolution |
| [C #177](https://github.com/aabaa/mizar-evo/pull/177) `02f0b454` | `work/d12c-trial-20261218`, `6adff419`, clean | sharing caller references and selectors across sites |

- The [offset control](crates/mizar-resolve/src/env/tests.rs) puts the first matching symbol at storage offset 1 and preserves equal-ID offsets 1 and 2 in order. Foreign sources, wrong endpoints and missing IDs cannot match. The [linked control](crates/mizar-test/tests/module_imports.rs) alternates guarded and unguarded goals through a facade, with two equal dependency assertions. It checks cold and supplied summaries, policy mismatch after success, stale inputs and a changed private body with the same client interface. A false second obligation still fails before either goal.
- The isolated harness checked queried positions against scans, then passed the matches through collection. It compared sequences structurally, including items, registrations, proofs, views and goals. It also compared hidden positions, environments, signature keys, canonical AST and summary bytes including source, interface and dependency hashes. Twelve assertion tests gave identical records for 197 collection results and 123 Proof results. Six injected faults agreed on the first error in both Checker and Proof. Missing ranges and IDs gave `subset.source.unsupported_or_inconsistent`. Duplicate, private, wrong-kind and conflicting origins gave `checker.registration.origin`. These APIs return text only. No extra owner or span is inferred.
- We reused the [D1](https://github.com/aabaa/mizar-evo/pull/166) baseline for Formal `91f2a662c0acda67df98604ed5f97f21b7889d83`. D1 and starting main have identical production sources. The comparison kept the same probe lock and fixtures. The instrumented comparison preserved each input, selected offset, status and both output streams. Groups 106–108 accepted 16/38, 19/66 and 20/72. All 121 refusals were unchanged. The 11 historical shifts precede this comparison.

### Reproduction and limits

The Draft PR linked from [#30](https://github.com/aabaa/mizar-evo/issues/30) supplies the external probe. Start from a disposable archive of the pinned main. Run the [D8 fixture](crates/mizar-driver/benches/definition_scaling.rs) with unchanged, local and dependency inputs at identical paths. Use dev-linux1, Ryzen 9 5900X, affinity 0–23, Linux 6.8.0-155, Rust/Cargo 1.99.1, locked offline release and four build jobs. Hold the performance and full-test locks. Check tmux, run status and processes before and after, sampling competing processes during execution. Sampling can miss brief activity.

The runs on 18 December between 15:37 and 16:09 JST recorded no competing job across 7,901 in-process samples. The primary arms used the same instrumented binary per graph with just one lookup switched. The standalone producer check remained a scan. Cross D = 100, 250, 500, 1,000 with A = 1, 10, 100, 1,000. After timing the first Proof, rotate first, middle and last positions across three fresh-process repetitions (one site at A = 1), alternating arm order. Pair matching repetition and position. These are sampled selections, not all-sites totals. Positive, false-goal and false-dependency controls passed separately.

Of 552 timing processes, 540 completed with 1,332 sampled sites (666 matched pairs), each with split Checker/Kernel and whole Proof calls. All 12 D = A = 1,000 profiles hit the 30 s limit on the first attempt. Keep their partial output separate (two sampled positions on split unchanged, one elsewhere). The two lookup counts were already resolved, so we stopped at D = 1,000. There is no product speedup claim.

## D11 · Preparing one Algorithm assertion (2026-12-18)

**The selected position explains little of the cost on this input.** At 100 producer declarations (D), increasing the number of caller assertions (A) from 1 to 1,000 raised median Checker time per selected assertion from 2.804 to 103.760 ms. Checking caller references rose from 0.117 to 98.749 ms. Rebuilding the shared declaration sequence took 2.674 and 2.959 ms respectively. With 1,000 declarations, rebuilding dominated at A = 1 and 10, while checking references dominated at A = 100.

### What one call does

[Site selection][d11-site] tests containment and searches the statement list. At A = 1,000, selecting statement 1, 500 or 1,000 took exactly that many list comparisons. Even the first selection still visited 45,049 arena nodes looking for the body and 45,048 looking for the list. Only the list comparison count varied with position among the work counters below.

1. [The Checker][d11-call] passes the selected span to [check_references][d11-check], but passes no Algorithm restriction to the resolver. The span constrains operand checks. It does not prune occurrence collection. Each selection made one call to check_references, including one [references_and_selectors][d11-resolve] call and three further full caller arena passes for binders, bodies and clauses. Each pass visited 45,054 nodes at A = 1,000. The resolver processed 7,001 occurrences, including bound reads. The Checker inspected 3,000 reference heads and 4,000 operands.
2. [Import lookup][d11-import] loops over imported entries for each of the two applications and the citation in **every** assertion. For each eligible public entry, an inner search tests exported rows for matching origin and name. At D = 100 and A = 1,000, 3,000 lookups visited 300,000 entries, of which 298,000 passed the kind filter. The inner searches tested 10,000,000 label rows and 19,603,000 symbol rows. Most candidates cannot match, so their searches exhaust the table. The import timer includes filtering, matching, row comparisons and insertion.
3. [Three uniqueness checks][d11-call] for the citation and both heads each traversed all 3A references to exclude a second match. [Sequence construction][d11-defs] called `definitions` and `read_definitions` once each, even for the last position. It rebuilt D items. [Origin lookup][d11-origin] visited 5,050 / 500,500 entries and [duplicate label checks][d11-item] visited 4,950 / 499,500 prior roots at D = 100 / 1,000. Three subsequent slot searches visited D + 3 items in total.

### Per-site wall time in milliseconds

Each timed column reports its own median. The three position values each use three runs. Pooled values use nine calls, or three for A = 1. **Imports is inside Resolver, which is inside References.** Rebuild is a disjoint interval. Other covers site preparation, citation selection, goal assembly and cleanup. Medians need not add up. Bare reports the median across sampled sites in a separate build with only the outer Checker timer.

| D | A | First / middle / last | Pooled Checker (range) | References | Resolver | Imports | Rebuild | Other | Bare |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | 1 | 2.804 | 2.804 (2.653–2.921) | 0.117 | 0.097 | 0.081 | 2.674 | 0.005 | 2.723 |
| 100 | 10 | 3.512 / 3.424 / 3.501 | 3.501 (3.410–3.649) | 0.962 | 0.830 | 0.774 | 2.525 | 0.011 | 3.426 |
| 100 | 100 | 13.073 / 11.976 / 12.152 | 12.152 (11.846–14.568) | 9.510 | 8.174 | 7.648 | 2.551 | 0.068 | 12.159 |
| 100 | 1,000 | 104.480 / 105.162 / 101.460 | 103.760 (98.251–113.200) | 98.749 | 83.027 | 76.727 | 2.959 | 1.111 | 103.642 |
| 1,000 | 1 | 387.919 | 387.919 (381.430–396.601) | 7.715 | 7.601 | 7.576 | 379.329 | 0.030 | 407.680 |
| 1,000 | 10 | 464.425 / 462.445 / 460.827 | 461.279 (458.616–473.066) | 75.802 | 75.520 | 75.355 | 385.328 | 0.054 | 459.876 |
| 1,000 | 100 | 1139.312 / 1147.804 / 1132.487 | 1135.821 (1111.822–1157.974) | 753.428 | 751.615 | 750.078 | 382.343 | 0.273 | 1110.930 |

### Work and allocation per selected assertion

These are direct counters from a separate build. Each allocation cell gives **allocations / reallocations / requested bytes** on the calling thread. Successful System allocations include zeroed requests. Reallocations contribute their full new size. The totals measure traffic, including temporary objects, without subtracting frees. They cannot establish live memory, peak RSS or bytes physically moved.

| D | A | Export rows tested | References | Rebuild | Whole Checker |
|---:|---:|---:|---:|---:|---:|
| 100 | 1 | 29,603 | 376 / 86 / 38,542 | 35,248 / 2,621 / 5,923,556 | 35,652 / 2,707 / 5,963,866 |
| 100 | 10 | 296,030 | 3,547 / 829 / 383,974 | 35,248 / 2,621 / 5,923,556 | 38,823 / 3,450 / 6,309,298 |
| 100 | 100 | 2,960,300 | 35,257 / 8,132 / 3,959,574 | 35,248 / 2,621 / 5,923,556 | 70,533 / 10,753 / 9,884,898 |
| 100 | 1,000 | 29,603,000 | 352,358 / 81,044 / 38,415,102 | 35,248 / 2,621 / 5,923,556 | 387,634 / 83,665 / 44,340,426 |
| 1,000 | 1 | 2,996,003 | 376 / 86 / 38,542 | 345,087 / 28,161 / 102,394,456 | 345,491 / 28,247 / 102,434,766 |
| 1,000 | 10 | 29,960,030 | 3,547 / 829 / 383,974 | 345,087 / 28,161 / 102,394,456 | 348,662 / 28,990 / 102,780,198 |
| 1,000 | 100 | 299,600,300 | 35,257 / 8,132 / 3,959,574 | 345,087 / 28,161 / 102,394,456 | 380,372 / 36,293 / 106,355,798 |

At fixed A, increasing D tenfold left reference allocation counts and bytes unchanged in the overlapping cases, despite roughly 100 times as many export row tests. At D = 1,000 and A = 100 the import loop took 750.078 ms while rebuilding accounted for 102,394,456 of 106,355,798 requested bytes. Time and allocation point to different work.

Copy counters cover specific sites. At D = 100 and A = 1,000, [token extraction][d11-token] materialized 17,001 strings (46,001 UTF-8 bytes). [Projection and insertion][d11-clone] cloned 3,000 imported symbol IDs, 3,000 candidate origins and 3,000 reference entries. [Item construction][d11-item] cloned 100 symbol IDs and copied 897 child IDs and 101 parameter expressions, unchanged across A. Deep clone volume and total copy time were not measured.

**Derived for this fixture.** The row counts fit 29,603A and 2,996,003A per selection at the two D values. Checking all 1,000 positions at D = 100 by the same route would test 29,603,000,000 export rows if the observed counts hold throughout. Only three positions were sampled. No all-sites time or general complexity bound follows.

### Reproduction and limits

Use the [approved baseline][d11-scope] `555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4` with the [D8 bench][d11-input] at `a10c72ff`. The D11 pull request linked from [issue #30](https://github.com/aabaa/mizar-evo/issues/30) supplies the isolated probe and commands. Match [D8 unchanged][d11-d8] inputs byte for byte. The producer defines First, Last, Same and D − 3 identity functors. The caller repeats `assert first(x,x) = last_of(x,x) by L.Same;` A times. No edits, other assertion shapes, external solvers or Formal/MML workloads were sampled.

Run serially on dev-linux1 (Ryzen 9 5900X, Linux 6.8.0-155, affinity 0–23, Rust/Cargo 1.99.1, locked release, four build jobs). Start a fresh process per build, D, A and repetition. After graph load, one positive Proof call and producer checks, keep the graph and select positions 1, ⌈A/2⌉ and A in source order, collapsing duplicates. Rotate left by 0, 1 and 2 for the timed runs. Use one unrotated run each for bare and counters. Require D imported items and successful Kernel replay after each Checker call. All three builds also accepted the positive control and rejected a false goal and a false dependency with `kernel.theorem.unproved`.

Use monotonic marks around the direct Checker call, check_references, references_and_selectors, the visible surfaces loop (summed) and definitions. The outermost marks around the Checker timer differed from it by at most 0.771 µs. No load, Kernel or separate Proof time enters the breakdown. D8's partial runs and separate split and whole calls cannot supply internal times. Process checks and shared locks guarded the runs. One D = 1,000, A = 100 counter run overlapped an unrelated Cargo build. It was excluded and replaced alone with identical counts. Sampling can miss brief activity. Clocks, OS caches, scheduling and probe overhead were uncontrolled.

### Candidates and soundness constraints

- First investigate indexing exported rows by origin and name within the original import view. Preserve aliases, re-exports, private names, signature shadowing, ambiguity and error order. A single match by spelling cannot establish identity.
- Evaluate preparing caller references once per locked graph and module. Keep whole-caller refusals, span-specific operand checks, lexical versions, path, justification and earlier obligations per site. Identical text does not establish the same fact. Invalidate on source or dependency changes.
- Assess sharing immutable declaration preparation separately. Retain the [D1 dependency checks](https://github.com/aabaa/mizar-evo/pull/166), original views, hidden dependencies, ordered obligations and independent Kernel replay before the goal. Preserve [all freshness checks][d11-proof] and policy checks. D1 landed after the measured baseline. Its performance is unmeasured here. Declaration reuse design awaits the combined D1 and D9–D11 findings.

These are proposals for review under [§1.4](doc/spec/en/01.introduction.md#14-performance-and-scalability) and [§20.4.2](doc/spec/en/20.algorithm_and_verification.md#2042-inline-assertions). No optimization, cache, acceptance rule, inference rule, trust boundary or processor pin changed.

[d11-scope]: https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7828875754
[d11-d8]: https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7828115323
[d11-input]: https://github.com/aabaa/mizar-evo/blob/a10c72ffae2dd1e460c5b7819d080b2566529b54/crates/mizar-driver/benches/definition_scaling.rs#L41-L76
[d11-site]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L3984-L4033
[d11-call]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L4175-L4240
[d11-check]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L487-L815
[d11-resolve]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/imports/interface.rs#L917-L1050
[d11-import]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/imports/interface.rs#L1145-L1188
[d11-defs]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L4458-L4631
[d11-origin]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L2352-L2357
[d11-item]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-checker/src/source_sequent.rs#L3512-L3560
[d11-token]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/imports/interface.rs#L1689-L1699
[d11-clone]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-resolve/src/imports/interface.rs#L1235-L1266
[d11-proof]: https://github.com/aabaa/mizar-evo/blob/555ad25653fbd1ee039b1020b8c5c0fbda5bb5c4/crates/mizar-proof/src/status.rs#L91-L127

## Remaining work at 2026-12-16

At [PR #111](https://github.com/aabaa/mizar-evo/pull/111) all four initial paths had landed within their bounded scopes. **The base estimate is 12.6 service days to processor features and 146.7 to a possible release decision.** The estimate for independent validation of the first theorem rose from 5.9 to 8.6 service days. The strict export is available, but running the independent checker on it still requires capabilities beyond the Boolean examples.

This [Issue #30 update](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7752254095) covers first-parent landings in `9123d0d0f..f7a80a203`, from December 14 03:49:57 to December 16 07:45:27 JST (51.93 calendar hours). The [ready order](doc/design/todo.md#ready-order), [completion gates](doc/design/todo.md#completion-gates) and [release criteria](doc/design/release_criteria.md) still govern. All three release gates are open.

| Cumulative from cutoff | Worker hours, optimistic / base / stress | Service days, optimistic / base / stress | Change from [December 14](#remaining-work-at-2026-12-14), base days |
|---|---:|---:|---:|
| M1c | 41.6 / 131.2 / 725.2 | 2.3 / 8.6 / 100.0 | +2.7 |
| Processor features | 65.3 / 197.3 / 974.1 | 3.4 / 12.6 / 134.3 | −9.9 |
| G1 | 353.4 / 1,336.4 / 6,150.0 | 19.0 / 89.9 / 846.0 | −11.6 including the split below |
| G2 | 360.0 / 1,362.6 / 6,276.6 | 19.4 / 91.7 / 863.4 | −9.8 against the previous joint G1/G2 window |
| G3 and final Owner decision | 584.9 / 2,172.2 / 9,981.7 | 31.6 / 146.7 / 1,373.0 | −9.8 |

Each row includes work sharing capacity up to that point. Do not sum rows. Changes compare displayed remaining budgets at different cutoffs. The previous G1 figure included G2 with no separate finish estimate. Service days allow 20 / 16 / 8 available hours, overlap, serial integration and specified decision reserves. Calendar dates remain unbounded by these scenarios if capabilities, approvals, proof scope or capacity change.

### First paths against plan

Calendar hours run from the December 14 baseline to each merge commit on December 15. Planned service days are cumulative. Planned worker hours use the individual [item estimates](#item-estimates). A1b and M1a shared one forecast window.

| Verified scope | Planned service days | Calendar hours | Planned base worker h | Observed gross min | Of which listing + full min | Other min after known lock waits |
|---|---:|---:|---:|---:|---:|---:|
| [A1a #66](https://github.com/aabaa/mizar-evo/pull/66) Boolean Rust host and isolated runner | 0.9 / 2.0 / 13.2 | 21.20 | 11.8 | 71.9 | 3.0 + 12.6 | 56.4 |
| [A1b #68](https://github.com/aabaa/mizar-evo/pull/68) exact Boolean E5, guarded clause use and publication | 1.3 / 3.2 / 21.4 | 23.25 | 11.8 | 75.0 | 3.2 + 13.9 | 57.8 |
| [M1a #69](https://github.com/aabaa/mizar-evo/pull/69) quantified local theorem with development provenance | 1.3 / 3.2 / 21.4 | 24.12 | 8.3 | 130.8 | 8.9 + 38.4 | 69.7 |
| [M1b #74](https://github.com/aabaa/mizar-evo/pull/74) strict two-module SubsetTrans citation | 1.8 / 4.1 / 29.9 | 27.55 | 7.1 | 66.8 | 3.7 + 14.2 | 48.9 |

- Local `~/orchestration/runs/2026-12-{14,15}-mizar-*/run.log` creation to last write, whole seconds, for day 14 `a1a2`, `m1a2` and day 15 `a1b`, `m1a-land`, `m1a-final`, `m1b`. The six runs span 452.5 minutes. Their 344.4 summed minutes cover 262.8 distinct minutes with 81.7 overlapping (1.31×). Exclude earlier readiness attempts, prerequisite jobs and gaps from these worker totals. They cannot measure total project labor.
- Command records on the checked trees give 18.8 minutes listing and 79.1 full across six runs. M1a alone spent 84.3 gross minutes in landing and final review, included above. Its three trees `243e7b954`, `32934b2ff`, `327811266` include the retest after #68. Deduct 13.7 recorded lock minutes there. The remaining 232.8 minutes include implementation, review, fixes, focused checks, other integration and any unidentified waits. Pure coding time is unknown.
- The old forecast left TG work and waits unpriced. [Initial approval](https://github.com/aabaa/mizar-evo/issues/32#issuecomment-7681362312) came 3 h 19 min after the December 14 baseline. [Replacement approval](https://github.com/aabaa/mizar-evo/pull/59#issuecomment-7694594562) and [final Base approval](https://github.com/aabaa/mizar-evo/pull/58#issuecomment-7697083630) followed. The [exact Base request](https://github.com/aabaa/mizar-evo/pull/58#issuecomment-7696165985) took 28 min 48 s to decision. Concurrent work continued, so the net delay is unknown.

### Remaining processor work

Use the [coverage audit](doc/design/spec_coverage_audit.md#coverage-matrix) and landed contracts to size residual work. The following allowances are estimates in historical large pieces. They confer no coverage credit.

| Area through feature completion | Landed scope and remaining constraints | Base pieces | Worker h, optimistic / base / stress |
|---|---|---:|---:|
| Mathematics | Local sequents, bounded actuals and imported aliases feed the vertical paths. Keep M-DEF 6, M-REG 4 and M-VIEW 3 for broader admission, dependent producers and views. [#109](https://github.com/aabaa/mizar-evo/pull/109) tested the local declaration limit. #111 replays supported imported rules. Templates and registration meet at root selection before implementation resolution and proof replay. | 87 | 14.0 / 47.9 / 285.3 |
| Algorithm/Rust | Boolean state, calls, checked clauses and erasure work within their profiles. Reserve two each for A-STATE, A-CALL, A-CHECK and A-GHOST integration beyond them. Mapping, native bindings, numbers, data, loops and termination feed exports, composite evidence and packaging. | 101 | 12.2 / 50.5 / 330.8 |
| Shared infrastructure | Edition-bound local intake, locked imports and [strict LRAT migration](https://github.com/aabaa/mizar-evo/pull/81) landed. Reserve S-IMPORT 2 and S-CLI 3 for broader imports and dispatch. Workspace checks and watch work on bounded inputs. [Command registration](https://github.com/aabaa/mizar-evo/pull/108) still needs S-DEPS and S-REFINE services. Cache, scheduling, editor, installation, trace and performance exits remain. | 83 | 21.7 / 67.0 / 270.1 |

After the deductions above, M1a/b used 9.1 minutes per planned piece and A1a/b 5.7. [S-IMPORT #72](https://github.com/aabaa/mizar-evo/pull/72) used 9.5 (December 15 `s-import`, 87.6 gross less 7.2 listing and 13.9 full, seven pieces). The optimistic case rounds up these small samples. For scale, the S-CLI runs for #87, #96, #101, #103 and #108 used 12.2 gross hours including integration and waits (day 15 `s-cli`, `s-cli-int`, `next3` and day 16 `next10`, `next15`, `next17`), already beyond the old discounted allowance. Allow 12 / 33, 9 / 30 and 15 / 45 minutes per piece respectively for optimistic / base work including review and repair. The base assumption allows roughly three to five times the observed minutes per piece for new consumers, repeated reviews and repairs. Preserve historical stress costs and all original rates for S-TRACE, S-PERF, S-SCALE, external work and gates.

### Independent work and bottlenecks

- **M1c.** [#88](https://github.com/aabaa/mizar-evo/pull/88) binds the strict production obligations P and separate validity evidence. [Formal #73](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7751771449) passed 17 Python checks and rejected 400 + 968 substitutions on two saved inputs. Its Algorithms remain drafts. [The pinned tool](https://github.com/aabaa/mizar-evo/pull/105) cannot parse the pair. Budget the full 4.8 / 9.5 / 27.4 direct hours once. Allow for [actual representation, traversal, runtime and codec needs](https://github.com/aabaa/mizar-evo/pull/98) before the pilot. Require independent source fidelity, authentic imports, resolution, typing, obligations R, complete P ⇒ R coverage, refusals and separate production validity. Pin decisions and additional missing capabilities are unpriced.
- **G1 and G2.** [MML #4](https://github.com/aabaa/mizar-evo-mml/pull/4) supplies an inventory design. Retain X-ORDER acceptance for order, scope, Base overlap and `core.in` alignment. Under [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7752247766), allow the two-citation client, missing-premise control and early ports alongside processor work after acceptance. Keep all 100 ordered articles plus prerequisites and supplements budgeted. No partial article counts. X-MML needs X-STD and working dependency and refinement tools for final checks. Its corpus drives S-SCALE, measured budgets, install and equivalence at G1 and separate full-library validation at G2.
- **G3.** After G2 and X-FORMAL, validate the compatible corpus and its dependencies with the proved Tracer and Translation Checker. At base the remaining Formal work after the joint corpus window alone costs 747 worker hours before 62.8 for G3. This dominates the tail. Only the Owner can release. Keep the [external assumptions](#estimation-method-and-limits) until MML reports article-specific work and waits apart from shared setup, and Formal reports mechanically accepted independent proofs and actual execution. Reprice each separately as samples arrive.

### Reproducing the scenarios

Use the [historical windows](#two-lane-schedule-and-critical-path) as capacity accounting only. Apply the [membership changes](doc/design/todo.md#membership-amendment-proposal) once and retain eight S-TRACE pieces. Override partial counts above before historical rounding. Replace windows 4–12 with S-IMPORT and S-CLI opposite X-ORDER and eight X-MML pilot pieces. Keep 13–19 without the delivered X-DATA pin. Charge M1c alone just after window 17 as a conservative proxy for executable readiness through A-PACK. The [pilot](doc/design/todo.md#first-source-pairs-to-freeze) still depends on demonstrated capabilities. This allocation sets no new dependency or dispatch order. Earlier capability evidence can bring it forward.

Through features use the larger lane or the sum divided by 1.30 / 1.15 / 1, whichever is greater. Discount overlap for shared writers and serialized builds. Keep [integration reserves](#resource-and-calendar-calculation) per window, including separate listing and regression capacity. At base, 197.3 hours including 31.9 for X-ORDER, pilot ports, M1c and X-STD become 172.8 scheduled plus 29.1 integration. Serial workers would need 14.1 days. At one hour per repriced piece with base overlap the estimate rises to 18.4 days.

Keep 20–23 serial, splitting 21 into S-SCALE plus G1, then G2 for accounting only. Keep one decision reserve at G1 and one at final judgment. Subtract the pilot ports from X-MML and retain the quarter split of X-FORMAL excluding M1c. The shorter feature estimate reflects landed work and revised processor rates. Base release work still includes 198.9 serial integration hours on top of 2,147.7 scheduled hours. Neither article nor independent proof throughput has been measured here.

## Remaining work at 2026-12-14

Cutoff: main `9123d0d0f`, after [TG-PIN proposal #41](https://github.com/aabaa/mizar-evo/pull/41). This updates the first-four-task forecast recorded in `ada52aefa`, which is absent from the current report. Omit recovery and the landed S-PKG, SAT-EVAL, S-FRONT, SAT-CHECK, S-POL, X-BASE, X-NUM, X-REL, X-DATA and S-CLAIM work. Source handoffs discharge only their own pin scope; mathematical admission and executable consumers retain their budgets. Give no completion credit to unlanded work or the TG proposal.

Use the [historical windows](#two-lane-schedule-and-critical-path) as a capacity allocation, with the [membership adjustments](doc/design/todo.md#membership-amendment-proposal) once and the two deferred S-TRACE tooling pieces removed. Retain S-PERF experiments. The [current order](doc/design/todo.md#ready-order) controls dependencies and dispatches; this calculation neither reorders work nor authorizes it.

| Milestone | Faster / base / stress, remaining service days |
|---|---:|
| A1a | 0.9 / 2.0 / 13.2 |
| M1a and A1b | 1.3 / 3.2 / 21.4 |
| M1b | 1.8 / 4.1 / 29.9 |
| M1c | 2.5 / 5.9 / 43.6 |
| Processor features | 8.1 / 22.5 / 185.3 |
| G1 | 24.1 / 101.5 / 914.5 |
| G1–G3 decision | 36.3 / 156.5 / 1,424.1 |

**Conditions.** Add unpriced remaining TG-PIN work, its exact-authority decision wait and any resulting repairs to every figure. S-LOCAL final acceptance still needs that approval and applicable X-BASE correspondence; interface approval and #41 supply no final authority. Ordinary local implementation may continue under the existing authorization. M1a–c, processor completion and release remain unachieved. Unknown proof scope, missing solvers, unavailable service capacity or an unresolved decision can extend every scenario indefinitely. These are conditional workload scenarios, not calendar deadlines or confidence bounds.

### Measured calibration and limits

The first ordinary processor runs, excluding Phase 5a recovery, are recorded in the `ada52aefa` checkpoint and the existing `2026-12-13-mizar-{phase5b-start,sat-eval,s-front,sat-check}/run.log` records. Their elapsed worker times include internal reviews, repairs and tests:

| Task | Worker minutes | Original base hours |
|---|---:|---:|
| S-PKG | 22.4 | 5.23 |
| SAT-EVAL | 25.3 | 4.18 |
| S-FRONT | 78.6 | 7.32 |
| SAT-CHECK | 67.2 | 10.63 |

The first three used 126.3 summed minutes over a 102.7-minute span (1.23×); all four used 193.4 over 121.5 (1.59×). Spans include dispatch gaps and exclude integration. Peak overlap was two workers; three-way throughput was not measured. Review intervals overlap other work: intent and rechecks took 58/71/206/59 seconds respectively, specialist work 0/134/215/239 and final review 168/150/322/122. S-FRONT and SAT-CHECK needed full-run repairs. Separate sufficiency, pure implementation, quota stalls and later-task phase timings are unknown. Four-task integration took 52.2 minutes, including 21.6 focused/listing and 24.2 full. Count those components within integration once, separately from worker time. No Cargo lock wait was observed in this sample; that does not establish spare build capacity.

As in the earlier forecast, reprice only remaining S tasks through window 19, excluding S-TRACE and S-PERF. Faster uses 12.5734% and base 17.8940% of their unrounded historical base effort, the first three tasks' pooled and largest observed planned-hour fractions. These small, mixed samples are scenario assumptions for unmeasured S tasks, not established productivity rates. Keep original rates for mathematics, algorithms and external work, and all historical stress rates. Review, repair and worker tests are included once; do not add another per-task audit allowance.

In windows 4–19 except shared VC window 6, scheduled time is the maximum of each lane and their sum divided by 1.59138/1.22917/1. All other windows and integration are serial. Keep one Cargo build at a time with four jobs. Use the [original integration reserves](#resource-and-calendar-calculation): ceil(remaining pieces per window / 10, 8 or 5) points, each costing 2,001.59/2,557.5/3,796 seconds including its extra full-run reserve. Actual verification triggers still apply immediately. Divide by 20/16/8 service hours per day; retain owner-decision reserves at windows 21 and 23. Earlier decisions are sunk; unbounded new waits remain additional.

The base feature scenario contains 374.0 active hours, 316.8 scheduled hours after overlap and 42.6 serial integration hours at 60 estimated points. With identical discounted effort but serial workers it takes 26.0 days; keeping historical base S rates as well takes 30.4 days. No faster mathematics, algorithm, MML article or Formal proof rate is inferred. The external budgets and Formal-dominated release path remain conditional on actual inventory and accepted proofs. Recalibrate after the first accepted vertical paths and measured article and independent Formal proof samples.

## Historical Phase 4 projection

**Historical projection.** The [current order](doc/design/todo.md#ready-order) supersedes the recovery, custody and dispatch instructions below.

**Draft PR #28 is for independent Phase 4 review only.** Do not merge the unverified planning branch. The previous diagnostic regression failed. [Issue 30](https://github.com/aabaa/mizar-evo/issues/30) subsequently authorized bounded recovery only. Signed admission and feature permission remain outstanding. Round 2 revises the [delivery plan](doc/design/todo.md#ready-order) reviewed at `f1a4b1eedcd408ebc5d8034ca68e9f2b4830a6f0` on `docs/phase4-batch19-final`. The migration baseline remains `092f6fc3c688420c1fa8e80d789cb806d91ab37f`.

The estimates, windows and verification log below describe the reviewed #28 projection. For the stacked design see the [conditional delta](doc/design/todo.md#membership-amendment-proposal). Exclude R-ATP, renewal waits and any separately approved M1c rescheduling from these historical numbers.

## What the estimates mean

The base case reaches processor features in **34.6 days**, G1 in **113.7 days**, and the three-gate release decision in **168.7 days** from the start of AUTH review, conditional on a successful recovery. Low, base and high describe capacity scenarios without statistical confidence bounds. No calendar start or approval date is assumed. Unavailable solvers, unbounded proof work, a refused decision or exhausted credits can extend any scenario indefinitely. The large release range reflects the absence of measured article throughput and formal proof completion rates.

| Outcome | Required observation | Cumulative active hours, low / base / high | Elapsed days, low / base / high |
|---|---|---:|---:|
| R0 | Sealed green recovery and authorization | 7 / 11 / 35 | 0.4 / 0.8 / 5.2 |
| A1a | Real Rust runs on both Booleans, no proof credit | 36 / 64 / 199 | 1.9 / 4.6 / 27.8 |
| M1a | Real quantified subset theorem, explicit dev provenance | 47 / 84 / 258 | 2.4 / 5.9 / 36.0 |
| A1b | Independent Boolean E5 and actual clause use | 47 / 84 / 258 | 2.4 / 5.9 / 36.0 |
| M1b | Strict export and citation, SAT variant independently checked | 65 / 119 / 363 | 3.3 / 8.4 / 50.7 |
| M1c | Independent Formal check of the first theorem after M-EXPORT | 92 / 166 / 500 | 4.6 / 11.6 / 69.6 |
| Processor features | S-TRACE, including S-UX and all required consumers | 265 / 504 / 1,534 | 13.0 / 34.6 / 212.0 |
| G1 | Candidate install, corpus measurements, approved budgets and regression | 560 / 1,669 / 6,837 | 27.2 / 113.7 / 941.1 |
| G1–G3 | Whole G2 corpus, G3 assurance and owner decision | 785 / 2,479 / 10,542 | 39.4 / 168.7 / 1,450.7 |

Times are conservative end-of-window observations including the companion lane's progress. M1a and A1b share a window but have different costs and acceptance tests. Active hours include review and repair. Elapsed days also charge integration, exhaustive runs, resource limits and owner decisions. The [item estimates](#item-estimates) give marginal effort.

## Recovery and first dispatches

1. After independent review, AUTH requires explicit owner permission limited to Phase 5a reproduction, repair and containment. Pin the exact reviewed planning HEAD and tree, trusted prior-main comparison base, known failures and permitted R-ENV, R-WORD, R-DIAG, R-TRUST and [R-ATP](doc/design/task_contracts/en/R-ATP.md) scope. Only then prepare a separate recovery candidate from that reviewed HEAD. Reopen review for any changed baseline or scope. R-ENV reproduces the unmodified planning baseline in the approved locked environment. Check [solver pins and genuine jobs](doc/design/ci_receipt_model.md#solver-preflight) for Vampire 4.9 and CVC5 1.1.2, run unfiltered `cargo test` and use `--no-fail-fast` separately for diagnosis. Distinguish ignored, self-skipped and actually exercised jobs. Never learn pins or inventory from the candidate.
2. R-WORD reconciles 18A-004 across §2, Appendix A, lexer, parser corpus and deferred words. Compare missing `draft false impl sorry true unsafe` and stale `claim conditional snapshot transitivity` in context. R-DIAG compares §22 E0104 against the descriptor and the six per-code assertions in `crates/mizar-diagnostics/tests/registry.rs`. Keep independent intent review for corrections. Check `crates/mizar-test/tests/metadata.rs` against the actual lexer. No widening skips or editing expectations merely to go green.
3. Issue 30 adds R-ATP after reproduction. Unresolved backend reliability failures block R0. The Phase 4 estimates below predate this repair. R-TRUST prevents false strict upgrades through import, publication and cache (C18C-013, 18E-SAT-01). S-POL later composes the policy minima (18E-POLICY-01). BatSat re-search stays solver-trusted. Reject over-budget complete premises before ATP with E0321 (C18C-008). Preserve genuinely independent non-SAT paths. Include negative mutations. Account for every failure.
4. Muse integrates only the reviewed planning and authorized repair changes locally. Independently review the entire prior-main delta, including trust controls and failure dispositions. Run applicable focused tests, fmt, all-feature Clippy, both lints, dependency and corpus-plan checks. Under [trusted prior-main controls](doc/design/ci_receipt_model.md#ci-routing-and-trust-exceptions), seal the exact combined integration commit and tree. Require a clean exclusive custody run of unfiltered `cargo test`, both real solver executions, approved inventory and unchanged inputs. The prior-main verifier must accept a fresh signed manifest and complete log bound to that commit, tree and base. Only custody may publish the admitted source and evidence tag atomically under the exact-base lease and required approvals. Review and AUTH alone never authorize a main update. Moved refs, a different merge tree or missing evidence require renewed checks. Neither PR diagnostics nor review permission transfers. No reset before a covering full success.
5. R0 additionally requires separate explicit owner authorization for ordinary Phase 5b work. Only after R0, freeze S-PKG with Base and start S-LOCAL against that interface. Base supplies X-BASE. S-POL can use the same frozen package key. The first mathematical and Rust contracts are M-SEQ and A-BOOL after both local resolution and the actual Foundation pin. Use the [source pairs and controls](doc/design/todo.md#first-source-pairs-to-freeze). Supply S-CLAIM for M1a and A1b. SAT-EVAL and SAT-CHECK are a separate selection and independent replay path (18E-SAT-02, G18G-008). They do not hold up A1a or M1a.

Read the original recovery steps with [#30](https://github.com/aabaa/mizar-evo/issues/30). R-WORD includes Session and Build name decisions and the affected Claim/Snapshot parser and VC controls. R-ATP follows R-ENV and must resolve backend reliability before R0.

**Regression evidence.** The external 19X-1 report lines 3–120 measured **`dbcb7ff8fce313740668c96f56c88e326e6ff804`**, before the planning baseline. Normal testing stopped at 313 passed, 11 failed and 2 ignored. Its separate diagnostic run had 110 summaries, 6,064 passed, **16 failed**, 3 ignored. Missing Vampire accounted for 14 failures, E0104 and reserved words one each. Corrected [#30 accounting](https://github.com/aabaa/mizar-evo/issues/30) identifies seven CVC5 and five Vampire early returns plus one partial CVC5 check per historical run. All 13 were reported as passes without exercising the full intended checks. Never add the two runs. The 19B-1 §1 “exact baseline” description is superseded. The 19C report §3 records 5,885 expected names and zero ignored in the policy at the planning baseline. Reconcile identities and configuration before inferring drift from counts.

## Integration decisions

- **Q1.** [The verifier](doc/design/phase4/verify.py) reads the current table and [audit routes](doc/design/phase4/successor-index.tsv). It checks historical IDs for accidental dispatch and dangling review owners. Only migration mode reads the old Git tree and archive. [Historical redirects](doc/design/phase4/contract-index.tsv) preserve original link provenance. Future pair and link validation stays in the normal documentation lints. The [DAG](doc/design/phase4/dag.tsv) is a projection. No second scheduler or contract registry was installed.
- **Q2.** Base supplies X-BASE to both early paths. The [same pin checks](doc/design/todo.md#first-source-pairs-to-freeze) apply to X-REL → M-DEF, X-NUM → A-NUM and X-DATA → A-DATA. X-STD verifies later reuse and executable contracts on the combined source. MML counts each definition once.
- **Q6-1.** M-EXPORT supplies the processor interface to Formal and the actual strict theorem export to M1c. Only the independent [SubsetTrans pilot](doc/design/todo.md#first-source-pairs-to-freeze) closes M1c. Its checked correspondence and separate production validity feed final X-FORMAL verification. Processor closeout needs the export. Full assurance remains a G3 obligation.
- **Q3 and Q4.** [Workflow](doc/design/autonomous_crate_development.md#task-workflow) keeps independent specification and implementation review of ordinary semantic soundness. Important Kernel, evidence, trust or acceptance changes and hard judgments require dedicated review. Routine contracts, generated pointers and ordinary test files alone do not trigger a separate [volume review](doc/design/autonomous_crate_development.md#volume-and-scope-review). Budgets, independent sufficiency, sampling and escalation still apply.
- **Q5.** Use the simpler documentation, review, freeze and integration procedures first. Until each [assigned tool](doc/design/autonomous_crate_development.md#deferred-tooling) is implemented and independently verified, keep paired files and manual checks, assemble the checkpoint and response manually, verify solver execution explicitly, and run both standalone lints. No signed-log substitution, generator, performance improvement or new receipt format is assumed. The [custody policy](doc/design/ci_receipt_model.md) retains prior-main verification, exact commit/tree/base, trusted signing, freshness, atomic evidence publication and separate weekly reconciliation. Only the planning verifier was added. Receipt tooling and pins are unchanged.

### Coverage and migration

The original audit has 143 IDs. Of these, 137 have a successor and six retain an exclusion guard. The 102 distinct responsibilities include those six. For example, 18A-008 and B18B-STRUCT-001 share M-VIEW. 18D-005 and 18E-PICK-01 share A-BOOL. 18E-ARTIFACT-01 and 18F-006 share S-CLAIM. The exclusions are B18B-STRUCT-005, C18C-018, 18E-NUM-DEFER-01, 18F-013 (only `semver-check --rdeps`), G18G-012 and H-15. Required finite trees, basic Reflection semantics and quantified syntax, exact Nat/Integer, ordinary API checks, real scaling and mandatory representations stay in scope.

The baseline has 1,056 paired contracts, 192 linked from the top TODO, 545 from crate TODOs and 578 in the union. A missing link conveys no completion status. The 50 additional labels are old plans. Review owning APIs, remaining negatives and holds at successor freeze. The mechanical check establishes coverage and provenance, not semantic equivalence of 1,056 contracts. Paired Core, VC, Kernel, Proof and Cache ledgers and Parser, Checker and Doc TODOs redirect the old blockers. VC53, general E1, MVM/EXEC and extraction queues have no scheduling priority. 18A-020 retains the diagnostics at `crates/mizar-parser/src/module.rs:8642,8721` and cache test in `crates/mizar-frontend/src/parsing.rs:1800`. M-DEF still owes guard and agreement checks.

Static inventory via Python `tomllib` over [spec_trace.toml](tests/coverage/spec_trace.toml) and `tests/**/*.expect.toml` found 547 required rows (520 covered, seven partial, 20 deferred with empty tests), 648 sidecars and 644 distinct referenced sidecars. Among 556 `.miz` cases, 521 carry the matching `active_<stage>` tag and 35 do not. The 67 lexical and 25 other non-Mizar inputs are separate. Tags and coverage labels do not prove execution. The unlinked sidecars are the two active overload cases `ordinary_root` and `redefinition_pending`, and the untagged direct and mutual functor-cycle failures. S-TRACE reconciles these with M-ROOT and M-DEF. Review legacy positives such as `tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz` (old steps) and the void/claim snapshot under 18D-013. The empty `spec.en.algorithm.vc.assignment_loop_exits` row needs real coverage. None of these trace deferrals confers an audit exclusion. No spec, test, trace or historical credit changed.

## Estimation method and limits

**Observed calibration.** 19X-2 §§2–11 covers 1,589 runs from November 13 to December 7, 2026, with 1,578 wall times and 1,303 known volumes. The 463 completions over 21 complete days mix documents, readiness and small implementations. Dividing 76 by 22/day would miss most of the work. Full/Pattern/Light run medians were 1,043/1,107/457 seconds (n = 635/24/22), with different mixes. No blanket Pattern discount.

| Historical size by total additions | Implementation n, P50/P75 seconds | Independent audit n, P50/P75 | Fix n, P50/P75 | Audited units n, finding / fix rates |
|---|---:|---:|---:|---:|
| M, 101–400 | 199, 1,032/1,235 | 138, 533/763 | 18, 1,034/1,316 | 127, 19.7% / 5.5% |
| L, 401+ | 195, 1,908/2,542 | 104, 487/625 | 5, 2,411/3,804 | 93, 47.3% / 33.3% |

**Estimated scale.** Each item is priced as independently testable pieces of work. M fits a bounded reconciliation or decision. L fits one substantial producer, integration boundary, proof family or fault matrix. As an example, A1a budgets one piece for the crate boundary, two for Boolean projection and emission, two for Cargo and sidecars, three for isolation and failures, and two for real host and runner consumers. These are workload equivalents, neither file limits nor extra contracts. PLAN is this migration, so its remaining cost after review is zero. Actual elapsed planning time is recorded below.

- Low uses ceil(0.75 × base pieces) per item, median implementation and audit, clean first pass. Base uses the stated pieces and median times plus finding probability × (fix + one re-audit). For L this gives 1,908 + 487 + 0.473 × (2,411 + 487) = 3,766 seconds rounded. Using findings instead of observed fixes allows for precautionary rechecks. High uses ceil(1.5 × pieces), P75 costs and a full fix/re-audit per piece. Explicit three-count entries override those multipliers. L fix P75 has only five samples. A second repair at P90 would add 4,550 + 946 seconds per affected large piece.
- The run proxy includes internal review, focused tests and freezes. Add one independent audit proxy per piece. For likely dedicated scrutiny, reserve a second audit per piece of R-TRUST, S-POL, S-CLAIM, A1a, A1b, M1a, SAT-CHECK, M1b, M1c, A-CHECK, M-MEAN, A-NATIVE, A-EVID, A-PACK and S-CACHE. This is a cost assumption. The workflow decides actual triggers. An audit is a proxy for independent work, with no measured breakdown by review phase. Underestimated proof difficulty or separately metered reviews would increase cost.
- External estimates are deliberately conditional. 19X-3 §§2–4 found 0/100 complete at MML `0bcef984`, 11 pilot statements and no authentic ordered inventory. X-MML allows 3/8/18 L equivalents per article for definitions, proofs, integration and repair plus 20/40/100 for prerequisites and supplements beyond Base. X-ORDER pins the actual `mml.lar` order first. Of the former 20 L pieces for expanded Base, move eight to Foundation source and allow one extra per handoff for pin compatibility. X-REL, X-NUM and X-DATA take 3, 3 and 5 respectively. The remaining 12 cover X-STD acceptance, lemmas, bindings and example Algorithms. No duplicate Base article credit.
- Formal `0b4ec809` had 111 draft files, 109 Algorithms and 751 open theorems including 542 example expectations. Production had 70 Algorithms, 730 open theorems and six proof bodies with open dependencies. The 7/103 exercised cases were transport checks. As a scale proxy use 188 non-example production statements (730 − 542, assuming the examples are in that set) × 1/3/7 pieces, 70 Algorithms × 2/4/8 and 102/116/264 for remaining semantic coverage, interfaces and assurance. Of 430/960/2,140 pieces allocate 6/8/12 to M1c, including source correspondence, independent R generation, implication and coverage checks, validity and refusal cases. X-FORMAL retains 424/952/2,128. The separate five-piece processor export stays with M-EXPORT. The split is judgmental, with no proof-rate observations. G2 and G3 allow 10/25/60 and 20/60/160 validation and repair equivalents respectively for the 100 articles and their closures. Re-estimate using the actual inventory, one accepted imported theorem, a measured article sample and a proved Tracer/Checker path. A one-piece increase per article alone adds about 105 base active hours. Doubling the Formal scope including the pilot adds about 1,005 before integration.

**Early recalibration.** After the first three Phase 5b processor tasks, Muse will use the existing run logs, commit checkpoints and integration records, separating recovery from ordinary work. Extract elapsed costs for freeze and specification review, sufficiency, implementation and its review, conditional, dedicated and final reviews, repairs and rechecks, integration, builds and tests, quota stalls and other waits. Record missing timings as unknown and distinguish parallel intervals from serial elapsed time. Compare actual size, review incidence, repair rate and shared capacity with these proxies. Replace overlapping allowances only once, retain ranges where samples are thin and recalculate the remaining windows here. No Phase 5 sample exists yet. No new reporting form is required.

### Resource and calendar calculation

For each window take the maximum of both lane workloads individually and their sum divided by 1.139/1/1 for low/base/high. Use one shared Cargo build at a time, four jobs, isolated worktrees, serial writers on shared files or schemas and exclusive sealed testing. The observed 1.139 is 1,546,004 run-seconds over 1,357,013 busy seconds. Only 12.3% of busy time overlapped and 62/1,589 runs showed lock contention. The optimistic case uses this overlap only where work can coexist. Time blocked on a particular writer is unknown. In window 6 serialize the shared VC changes and overlap disjoint checks. No gain from two simultaneous builds.

Add serial integration and exhaustive-test reserves per window. Estimate the number of integration points by rounding total pieces in the window up in groups of 10/8/5. This is a cost proxy across repositories. Actual custody counts changed tasks per applicable repository and triggers immediately for policy, conflicts, exits, unbounded effects or publication. Never delay a required run for grouping. Integration P25/P50/P75 = 1,323/1,660/2,001 seconds (n = 187). Reserve 678.59/897.5/1,795 seconds for an additional full run per point. The first is one warm failed diagnostic at dbcb7ff, the second a historical sealed example (19X-2 §6, n = 1), the third a stress assumption. Existing integration runs may already include some tests. The reserve covers a distinct final execution and can overstate cost where evidence coincides. Never sum cold and warm observations as a single run.

Divide capacity hours by 20/16/8 available hours per day, then add 9/39/81.5 minutes per owner decision (P25/P50/P75, n = 31) in windows 1, 3, 9, 21 and 23. Availability is an assumption around 15.7 busy days in roughly 24 observed days, including shared model limits, scheduling and idle time. No reliable rate-limit series exists. At eight instead of sixteen service hours per day with base effort, feature completion takes about 69 days and release about 337. Add actual reset or credit stalls beyond that allowance day for day. Never use quota pressure to drop an independent reviewer. Historical client counters (n = 1,573, median 90,298) and rollout accounting (240 slots, 96.5% cached input) have incompatible definitions. No token-to-quota conversion or Astra 6.3 performance benefit is assumed.

| Cumulative base costs, hours | Implementation | Audit | Repair and recheck | Integration points | Integration | Extra full | Owner wait |
|---|---:|---:|---:|---:|---:|---:|---:|
| Features | 247.2 | 80.6 | 176.2 | 69 | 31.8 | 17.2 | 2.0 |
| G1 window | 837.7 | 231.3 | 600.4 | 209 | 96.4 | 52.1 | 2.6 |
| Release | 1,247.9 | 336.0 | 895.1 | 307 | 141.6 | 76.5 | 3.2 |

**19C effects.** Budget two additional L pieces each in S-TRACE for the renderer and lint and S-PERF for test-cost experiments. Optional Muse automation is external to these estimates. Manual operation remains the baseline with no speed multiplier. After the earlier process cutover, readiness runs per implementation fell from 138/190 to 8/129, while the large share rose from 30/179 to 60/97. Causation is unresolved. Grouping genuinely independent landings can save two median integrations per three-to-one consolidation (3,320 seconds). Parallel independent reviews could save the shorter review, roughly 191–296 seconds using proxy medians. Neither is subtracted from the base. In 19X-1's single warm diagnostic, lib and lint in mizar-test took 433.48 and 82.30 of 674.07 harness seconds. A hypothetical 25% lib reduction would save 108 seconds. Signed-log equivalence could avoid 83.21 seconds of standalone lint runtime on a matching tree after activation. PERF-A02 reduced one edit rebuild from 43.520 to 18.419 seconds (n = 1) with execution only 48.448 to 47.082. Do not compound these sensitivities. Use the [matched experiment procedure](doc/design/performance_optimization_roadmap.md#development-test-costs) after recovery.

## Two-lane schedule and critical path

This is one feasible capacity allocation for the [plan](doc/design/todo.md#ready-order), not another dispatch queue. Each lane reads left to right. F is contract-only, I needs a working producer, V joins at final verification. Freeze S-PKG first within window 4. At each Foundation handoff the reviewed pin precedes consumer freeze and the matching source precedes implementation. M1b can prepare the non-SAT variant while SAT-CHECK proceeds. Finish the strict M1b check and M-EXPORT verification in window 10 before the M1c pilot in window 12. X-REL and X-NUM finish before X-DATA combines their pins. The X-MML pilot takes eight pieces in each scenario. Window 20 uses floor(one quarter of the remaining X-FORMAL item) after excluding M1c. “Rest” excludes prior work. X-ORDER may start earlier on independent capacity. Assume no free third lane. S-TRACE and S-PERF collect evidence as producers land, with remaining costs charged at closeout.

| Window | Lane 1 | Lane 2 | Base lane hours | Cumulative days, low / base / high |
|---:|---|---|---:|---:|
| 1 | PLAN AUTH R-ENV | — | 1.6 + 0.0 | 0.1 / 0.2 / 0.9 |
| 2 | R-WORD | R-DIAG | 1.6 + 1.0 | 0.2 / 0.4 / 2.3 |
| 3 | R-TRUST R0 | — | 6.4 + 0.0 | 0.4 / 0.8 / 5.2 |
| 4 | S-PKG | S-LOCAL X-BASE | 5.2 + 7.3 | 0.8 / 1.7 / 10.7 |
| 5 | S-POL | X-ORDER | 4.7 + 1.6 | 0.9 / 2.2 / 13.5 |
| 6 | M-SEQ | A-BOOL | 7.3 + 6.3 | 1.3 / 3.1 / 19.3 |
| 7 | S-CLAIM | A1a | 9.5 + 11.8 | 1.9 / 4.6 / 27.8 |
| 8 | M1a | A1b | 8.3 + 11.8 | 2.4 / 5.9 / 36.0 |
| 9 | S-IMPORT | SAT-EVAL | 7.3 + 4.2 | 2.7 / 6.8 / 41.1 |
| 10 | M1b M-EXPORT | SAT-CHECK | 12.3 + 10.6 | 3.3 / 8.4 / 50.7 |
| 11 | S-FRONT S-CLI X-REL | M-ACT M-ALIAS | 15.7 + 10.5 | 4.0 / 10.2 / 62.1 |
| 12 | X-NUM X-MML pilot | M1c | 11.5 + 9.5 | 4.6 / 11.6 / 69.6 |
| 13 | X-DATA M-DEF M-REG M-REDUCE | A-STATE A-CALL A-CHECK | 31.4 + 26.2 | 6.0 / 15.5 / 94.2 |
| 14 | M-VIEW M-PROP M-TREE | A-MAP A-NATIVE A-NUM | 20.9 + 25.3 | 7.2 / 18.7 / 113.8 |
| 15 | M-TPL M-ROOT M-RAW M-MEAN | A-DATA A-LOOP A-SCC A-GHOST | 34.8 + 37.7 | 9.0 / 23.6 / 144.0 |
| 16 | M-IMPL M-PROOF | A-RAW A-VIEW | 19.9 + 12.6 | 9.8 / 25.8 / 157.8 |
| 17 | S-INDEX S-DIAG | A-EXPORT A-EVID A-PACK | 13.6 + 32.1 | 11.0 / 28.9 / 176.8 |
| 18 | S-LSP S-DOC S-DEPS S-REFINE | S-CACHE S-SCHED X-STD | 27.2 + 30.4 | 12.4 / 32.8 / 200.9 |
| 19 | S-UX S-TRACE | S-PERF | 17.8 + 8.4 | 13.0 / 34.6 / 212.0 |
| 20 | X-MML rest | X-FORMAL/4 | 870.3 + 249.0 | 26.4 / 110.6 / 915.2 |
| 21 | S-SCALE G1 | G2 | 19.9 + 26.2 | 27.2 / 113.7 / 941.1 |
| 22 | — | X-FORMAL rest | 0.0 + 746.9 | 38.7 / 164.4 / 1,404.3 |
| 23 | G3 | — | 62.8 + 0.0 | 39.4 / 168.7 / 1,450.7 |

The recovery bottleneck is AUTH → R-ENV → repairs and containment → R0. S-LOCAL and X-BASE feed both vertical paths. S-POL → S-CLAIM joins M-SEQ for M1a and joins A1a for A1b. S-IMPORT and SAT-EVAL → SAT-CHECK constrain M1b. Broader completion runs through M-DEF → M-REG → M-ROOT → M-IMPL and the A-CALL, mapping and termination branches, converging at A-EXPORT → A-EVID → A-PACK → S-CACHE → S-SCHED → S-TRACE. S-UX also waits for X-STD. Shared capacity makes both lanes' work count even when it is off this dependency chain.

For G1, X-MML supplies the representative corpus for S-SCALE independently of G2's pass. For release, G3 joins the G2 corpus and X-FORMAL. In this allocation the remaining Formal proofs dominate after the G1 window. A slower port moves the bottleneck to MML and delays both G1 and G3. Re-pin all four candidates and repeat affected checks if tuning or discrepancy repairs change them. Only the owner can release after all three gates.

## Item estimates

M and L use the calibration above. One count gives base pieces, three give low/base/high. Hours are active effort before shared integration and waits. All 76 IDs appear once. Summing before rounding gives 784.6 / 2,479.0 / 10,541.8 hours to one decimal. Rounding individual rows before summing gives 784.9 / 2,479.2 / 10,542.4.

| ID | Work | Hours, low / base / high | Sizing basis |
|---|---:|---:|---|
| PLAN | sunk | 0.0 / 0.0 / 0.0 | historical migration in this change |
| AUTH | M1 | 0.4 / 0.5 / 2.3 | scope and repair decision |
| R-ENV | M2 | 0.9 / 1.0 / 3.4 | deployment, probes and failure inventory |
| R-WORD | M3 | 1.3 / 1.6 / 5.7 | keyword sets, context tests and affected corpus |
| R-DIAG | M2 | 0.9 / 1.0 / 3.4 | descriptor and six assertion intents |
| R-TRUST | L5 | 3.2 / 5.9 / 18.3 | strict refusal, premise cap, readers and cache |
| R0 | M1 | 0.4 / 0.5 / 2.3 | sealed evidence review and restart decision |
| S-PKG | L5 | 2.7 / 5.2 / 16.9 | metadata, offline roots, lock and identity |
| X-BASE | L3 | 2.0 / 3.1 / 10.6 | primitive alignment, source and pin |
| S-LOCAL | L4 | 2.0 / 4.2 / 12.7 | symbol composition, scopes and reload |
| S-POL | L4 | 2.4 / 4.7 / 13.7 | minima, optional checks and inheritance |
| M-SEQ | L7 | 4.0 / 7.3 / 23.2 | quantified lowering, premises and real ATP |
| A-BOOL | L6 | 3.3 / 6.3 / 19.0 | typing, CFG, E2/E4 and guards |
| S-CLAIM | L8 | 4.8 / 9.5 / 27.4 | closure, provenance, wire and atomic reader |
| A1a | L10 | 6.4 / 11.8 / 34.3 | crate, projection, emitter, Cargo, isolation and two calls |
| A1b | L10 | 6.4 / 11.8 / 34.3 | E5 rules, occurrence binding, clause use and publication |
| M1a | L7 | 4.8 / 8.3 / 25.1 | instantiation, freshness, candidate and dev artifact |
| S-IMPORT | L7 | 4.0 / 7.3 / 23.2 | visibility, summaries, versions and re-export |
| SAT-EVAL | L4 | 2.0 / 4.2 / 12.7 | three producers, isolation and selection |
| SAT-CHECK | L9 | 5.6 / 10.6 / 32.0 | proof parsing, preprocessing, independent replay and faults |
| M1b | L6 | 4.0 / 7.1 / 20.6 | cross-module citation, strict closure and mutations |
| M-EXPORT | L5 | 2.7 / 5.2 / 16.9 | source, unresolved AST, P export and receipts |
| M1c | L8 | 4.8 / 9.5 / 27.4 | independent source check, R, P ⇒ R, validity and mutations |
| S-FRONT | L5 | 2.7 / 5.2 / 16.9 | lexical boundaries, recovery, old forms and wire |
| S-CLI | L7 | 4.0 / 7.3 / 23.2 | workspace commands, watch, clean and error paths |
| A-STATE | L9 | 4.7 / 9.4 / 29.5 | storage, frames, joins, old and failure |
| A-CALL | L7 | 4.0 / 7.3 / 23.2 | evaluation order, imported calls and bounds |
| A-CHECK | L8 | 4.8 / 9.5 / 27.4 | recipes, guards, mixed references and nested checks |
| M-ACT | L6 | 3.3 / 6.3 / 19.0 | dependent roles, canonical keys and round trips |
| M-ALIAS | L4 | 2.0 / 4.2 / 12.7 | capture-free expansion and reimport |
| X-REL | L3 | 2.0 / 3.1 / 10.6 | elementary relations, set and function source, compatible pin |
| M-DEF | L11 | 6.0 / 11.5 / 35.9 | formation, guards, branches, Modes and Attributes |
| M-REG | L9 | 4.7 / 9.4 / 29.5 | signed fixed point, activation and conflicts |
| M-REDUCE | L5 | 2.7 / 5.2 / 16.9 | termination, winner and replay |
| M-VIEW | L7 | 4.0 / 7.3 / 23.2 | diamonds, forgetting, storage and casts |
| M-PROP | L7 | 4.0 / 7.3 / 23.2 | guarded construction and imported correspondence |
| M-TREE | L6 | 3.3 / 6.3 / 19.0 | well-founded construction, descent and rejection |
| M-TPL | L9 | 4.7 / 9.4 / 29.5 | role substitution, deduction and proof reuse |
| M-ROOT | L7 | 4.0 / 7.3 / 23.2 | viability, independent filtering and reference tests |
| M-RAW | L6 | 3.3 / 6.3 / 19.0 | UID, scope, captures and structural matching |
| M-MEAN | L10 | 6.4 / 11.8 / 34.3 | guarded semantics, valuation and publication |
| A-MAP | L8 | 4.0 / 8.4 / 25.3 | standard, automatic and explicit representation |
| A-NATIVE | L9 | 5.6 / 10.6 / 32.0 | binding, conformance, effects and unsafe cases |
| X-NUM | L3 | 2.0 / 3.1 / 10.6 | Nat, Integer, operations and representation pin |
| A-NUM | L6 | 3.3 / 6.3 / 19.0 | exact integer bridges and operator checks |
| X-DATA | L5 | 2.7 / 5.2 / 16.9 | finite types, index and map dependencies, combined pin |
| A-DATA | L12 | 6.0 / 12.6 / 38.0 | sequences, composites, collections and laws |
| A-LOOP | L10 | 5.3 / 10.5 / 31.6 | frames, variants, exits and traversal |
| A-SCC | L8 | 4.0 / 8.4 / 25.3 | direct and mutual descent with mixed refusal |
| A-GHOST | L6 | 3.3 / 6.3 / 19.0 | erasure and effect simulation |
| A-RAW | L6 | 3.3 / 6.3 / 19.0 | compiled pattern and capture semantics |
| A-VIEW | L6 | 3.3 / 6.3 / 19.0 | structure mapping, storage and access |
| M-IMPL | L8 | 4.0 / 8.4 / 25.3 | resolution, bijections, proof and recursion |
| A-EXPORT | L7 | 4.0 / 7.3 / 23.2 | concrete and generic Rust consumers |
| A-EVID | L12 | 7.2 / 14.2 / 41.1 | child proofs, composites and tamper matrix |
| A-PACK | L9 | 5.6 / 10.6 / 32.0 | codec, manifests, staging and distribution |
| M-PROOF | L11 | 6.0 / 11.5 / 35.9 | structured contexts, citations and evidence |
| S-INDEX | L7 | 4.0 / 7.3 / 23.2 | durable segments, lazy import and rebuild |
| S-CACHE | L8 | 4.8 / 9.5 / 27.4 | policy, semantic and native dependency cones |
| S-SCHED | L8 | 4.0 / 8.4 / 25.3 | parallel graph, cancellation and equivalence |
| S-DIAG | L6 | 3.3 / 6.3 / 19.0 | registry, display, structured output and explain |
| S-LSP | L8 | 4.0 / 8.4 / 25.3 | snapshot services, editor actions and stale replies |
| S-DOC | L6 | 3.3 / 6.3 / 19.0 | rendering, search, links and publication |
| S-DEPS | L5 | 2.7 / 5.2 / 16.9 | compatibility and dependency footprints |
| S-REFINE | L7 | 4.0 / 7.3 / 23.2 | refinement, minimization and import variants |
| X-STD | L12 | 6.0 / 12.6 / 38.0 | verified reuse, supporting lemmas, bindings and executable library |
| S-UX | L7 | 4.0 / 7.3 / 23.2 | installation, clients and full UX integration |
| S-TRACE | L10 | 5.3 / 10.5 / 31.6 | coverage audit, residual migrations, JA renderer and lint |
| S-PERF | L8 | 4.0 / 8.4 / 25.3 | benchmark harness and matched library and lint experiments |
| X-ORDER | M3 | 1.3 / 1.6 / 5.7 | archive, ordered inventory and overlap |
| X-MML | L320/840/1900 | 212.9 / 878.7 / 4,009.0 | article ports, dependencies and supplements |
| X-FORMAL | L424/952/2128 | 282.1 / 995.8 / 4,490.1 | remaining proofs, language coverage, Tracer and Checker |
| S-SCALE | L15 | 8.0 / 15.7 / 48.5 | budget experiments, tuning cycles and reruns |
| G1 | L4 | 2.0 / 4.2 / 12.7 | install, equivalence, budgets and acceptance |
| G2 | L10/25/60 | 6.7 / 26.2 / 126.6 | candidate validation and article reconciliation |
| G3 | L20/60/160 | 13.3 / 62.8 / 337.6 | full independent validation and discrepancy cycles |

## Evidence and open items

From the repository root, run `python3 doc/design/phase4/verify.py` for normal updates. For this migration the following command additionally checked the original audit, 19B-1 line references and old Git tree. Output below is reproduced from that run.

```sh
python3 doc/design/phase4/verify.py --migration "$HOME/orchestration/phase4-refs" --self-test
```

```text
PASS migration: archive SHA256 + audit + 19B-1 + approved redirects at 092f6fc3c688420c1fa8e80d789cb806d91ab37f
PASS contract pairs=1056 top=192 crate=545 union=578 todo labels=50
PASS gaps=143 unique subjects=102 unmapped=0 duplicate owners=0
{'ADD': 50, 'DEFER': 6, 'KEEP': 21, 'REMOVE': 11, 'REPLACE': 13, 'REVISE': 42}
{'merge': 55, 'new': 8, 'retire': 18, 'reuse': 22, 'revise': 40}
{'asset': 20, 'backlog': 23, 'changed': 47, 'deferred': 6, 'new': 22, 'performance': 8, 'process': 8, 'quality': 4, 'safety': 5}
PASS tasks with lead, authority, unique output and both conditions 76 {'A': 18, 'G': 5, 'M': 18, 'R': 4, 'S': 22, 'X': 9}
PASS direct edges F/I/V=[9, 124, 57] cycles=0 missing endpoints=0 redundant I/V=0
PASS required producers, recovery hold, final verification, release boundaries
M-SEQ I ancestors after R0: S-LOCAL X-BASE
A-BOOL I ancestors after R0: S-LOCAL X-BASE
M1a I ancestors after R0: M-SEQ S-CLAIM S-LOCAL S-PKG S-POL X-BASE
A1a I ancestors after R0: A-BOOL S-LOCAL S-PKG S-POL X-BASE
A1b I ancestors after R0: A-BOOL A1a S-CLAIM S-LOCAL S-PKG S-POL X-BASE
M1b I ancestors after R0: M-SEQ M1a S-CLAIM S-IMPORT S-LOCAL S-PKG S-POL X-BASE
PASS todo.md -> dag.tsv byte match 3a9f851da6d1f7014db657f1e188bde1cb8ea9b3fbf7a50227f8024843ea3966
PASS accepted plan extension
PASS rejected cycle
PASS rejected missing endpoint
PASS rejected missing identity contract
PASS rejected missing local or Base source
PASS rejected missing local or Base source
PASS rejected missing Base freeze pin: M-SEQ
PASS rejected missing Base freeze pin: A-BOOL
PASS rejected missing Base freeze pin: M-DEF
PASS rejected missing Base freeze pin: A-NUM
PASS rejected missing Base freeze pin: A-DATA
PASS rejected missing export contract
PASS rejected missing producer for M1c
PASS rejected cycle
PASS rejected Formal barrier
PASS rejected missing producer for M-DEF
PASS rejected missing producer for A-NUM
PASS rejected unconsumed task: X-DATA
PASS rejected missing owner
PASS rejected outside G1 verification
PASS rejected duplicate output
PASS rejected missing producer
PASS rejected recovery bypass
PASS rejected audit coverage
PASS rejected duplicate gap
PASS rejected split responsibility
PASS rejected contract coverage
```

In a disposable copy, adding a new M-SEQ pair, a new TODO backlink and a 77th row between R0 and S-TRACE passed regeneration and subsequent live validation without Git history or the archive. This tests extensibility only. Structural checks verify named prerequisites, reachability and populated fields. They cannot establish that a test is sufficient, an implementation works or an assumption is true.

| Check | Observation on this planning worktree |
|---|---|
| `git diff --check`, local Markdown links and fragments, inbound anchors | Passed |
| `cargo test -p mizar-checker --test lint_policy` | 16 passed |
| `cargo test -p mizar-test --test lint_policy` | 27 passed |
| Full regression | **FAIL retained.** The earlier unfiltered diagnostic exited 101 after about 174 seconds, 313 passed, 11 failed, 2 ignored through mizar-atp. Later targets were unobserved. Round 2 preflight found both pinned executables absent, so no new full run. |
| Signed admission, authorization and release | Open. The draft review exception allows only the branch update and review comment. No main publication, test repair or Phase 5a work. |

The earlier diagnostic ran on a modified checkout based on 092f6fc3 before final edits. It cannot establish a pristine baseline or supply [sealed evidence](doc/design/ci_receipt_model.md#verification-stages) for recovery. Keep the inherited full-success revision and outstanding count unknown. The review-only update leaves the failure hold in place. No fmt or Clippy obligation for these planning changes. Logs outside the repository are under `/tmp/phase4-19-final/` for the earlier run and `/tmp/phase4-19-r2/` for Round 2.

**Outstanding decisions and evidence.** Keep recovery within the approved scope and obtain exact-environment evidence. Confirm compatible Base source, solver selection at SAT-EVAL, real performance budgets and hardware at S-SCALE, authentic article order at X-ORDER and the Formal repin. G2 and G3 lack accepted pilot measurements. No new semantic decision is proposed. Earlier architecture reports remain inputs to [19A decisions](doc/design/spec_phase4_19a_decisions.md), including the codegen ownership correction to 19A-3. See [release criteria](doc/design/release_criteria.md) and the [handoff](doc/design/spec_phase4_handoff.md).

**External references.** Paths below are relative to `~/orchestration/phase4-refs/`. Measurements are from the named reports unless explicitly marked as this run.

- `mizar-phase4-20261211/gaps-all.tsv`, SHA-256 `6cb8b72a8225ffe0c17bf329e8589985d377a76c65d06db8a8cd64d320b7e9b4`, and the [frozen index](doc/design/spec_phase4_gap_index.tsv).
- `mizar-phase4-19a-20261212/` with `19a-1-report.md` through `19a-4-report.md` (conclusions, boundaries), `19x-1-report.md` lines 3–120, `19x-2-report.md` §§2–12 and `19x-3-report.md` §§1–7.
- `mizar-phase4-19b-20261212/19b-1-report.md` §§1–5 and `19c-report.md` §§3–7. The later reviewed plan and Q1–Q5 take precedence.
- `mizar-phase4-19b2-19c-20261212/19b-2/` report §§2–6 and `plan/` table, DAG, indices, verifier and original output. Under sibling `19c/`, report §§1–5 and `plan/01-workflow.patch`, `02-local-verification.patch`, `03-test-costs.patch`.

Round 1 started 2026-12-12 04:10:48 UTC. At 04:31:48 UTC the elapsed planning and verification time was 21 minutes, excluding final checks and delivery. No reliable per-run token or rate-limit counter was exposed.
