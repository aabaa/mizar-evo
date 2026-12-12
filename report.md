# Phase 4 final planning report · 19B-3, 19B-4 and 19C

**Decision requested from the owner.** Review the [delivery plan](doc/design/todo.md#ready-order) and the scope of Phase 5a. Keep implementation stopped. The unfiltered test run on this planning worktree failed. There is no signed full success, authorization to resume features, release credit or request to merge. Baseline `092f6fc3c688420c1fa8e80d789cb806d91ab37f`, branch `docs/phase4-batch19-final`.

## What the estimates mean

The base case reaches processor features in **34 days**, G1 in **113 days**, and the three-gate release decision in **168 days** from the start of AUTH review, conditional on a successful recovery. These are capacity scenarios. No calendar start or approval date is assumed. Unavailable solvers, unbounded proof work, a refused decision or exhausted credits can extend any scenario indefinitely. The large release range reflects the absence of measured article throughput and formal proof completion rates.

| Outcome | Required observation | Cumulative active hours, low / base / high | Elapsed days, low / base / high |
|---|---|---:|---:|
| R0 | Sealed green recovery and authorization | 7 / 11 / 35 | 0.4 / 0.8 / 5.2 |
| A1a | Real Rust runs on both Booleans, no proof credit | 36 / 64 / 199 | 1.9 / 4.6 / 27.8 |
| M1a | Real quantified subset theorem, explicit dev provenance | 47 / 84 / 258 | 2.4 / 5.9 / 36.0 |
| A1b | Independent Boolean E5 and actual clause use | 47 / 84 / 258 | 2.4 / 5.9 / 36.0 |
| M1b | Strict export and citation, SAT variant independently checked | 66 / 119 / 363 | 3.3 / 8.4 / 50.7 |
| Processor features | S-TRACE, including S-UX and all required consumers | 261 / 496 / 1,498 | 12.8 / 34.0 / 207.2 |
| G1 | Candidate install, corpus measurements, approved budgets and regression | 556 / 1,663 / 6,807 | 27.0 / 113.2 / 937.3 |
| G1–G3 | Whole G2 corpus, G3 assurance and owner decision | 779 / 2,471 / 10,514 | 39.1 / 168.0 / 1,447.2 |

Times are conservative end-of-window observations including the companion lane's progress. M1a and A1b share a window but have different costs and acceptance tests. Active hours include review and repair. Elapsed days also charge integration, exhaustive runs, resource limits and owner decisions. The [item estimates](#item-estimates) give marginal effort.

## Recovery and first dispatches

1. PLAN preserves the existing holds. AUTH needs independent Phase 4 review and explicit owner permission limited to recovery. The first authorized unit would be R-ENV. Pin the exact pre-repair commit and tree, locked toolchain, environment, Vampire 4.9 and CVC5 1.1.2. Check versions, hashes and known jobs. Run unfiltered `cargo test`, then use `--no-fail-fast` separately for diagnosis. Record ignored, self-skipped and actually exercised jobs separately. Reconcile the signed inventory under prior-main controls. Never learn new pins from the candidate.
2. R-WORD reconciles 18A-004 across §2, Appendix A, lexer, parser corpus and deferred words. Compare missing `draft false impl sorry true unsafe` and stale `claim conditional snapshot transitivity` in context. R-DIAG compares §22 E0104 against the descriptor and the six per-code assertions in `crates/mizar-diagnostics/tests/registry.rs`. Keep independent intent review for corrections. Check `crates/mizar-test/tests/metadata.rs` against the actual lexer. No widening skips or editing expectations merely to go green.
3. R-TRUST prevents false strict upgrades through import, publication and cache (C18C-013, 18E-SAT-01). S-POL later composes the policy minima (18E-POLICY-01). BatSat re-search stays solver-trusted. Reject over-budget complete premises before ATP with E0321 (C18C-008). Preserve genuinely independent non-SAT paths. Include negative mutations. R0 requires failure accounting, successful exhaustive regression with real solver execution on the repaired sealed tree, fresh signed evidence and separate owner permission. Any new unexplained failure or missing evidence keeps the hold.
4. Only after R0, freeze S-PKG with Base and start S-LOCAL against that interface. Base supplies X-BASE. S-POL can use the same frozen package key. The first mathematical and Rust contracts are M-SEQ and A-BOOL after both local resolution and the actual Foundation pin. Use the [source pairs and controls](doc/design/todo.md#first-source-pairs-to-freeze). Supply S-CLAIM for M1a and A1b. SAT-EVAL and SAT-CHECK are a separate selection and independent replay path (18E-SAT-02, G18G-008). They do not hold up A1a or M1a.

**Regression evidence.** The external 19X-1 report lines 3–120 measured **`dbcb7ff8fce313740668c96f56c88e326e6ff804`**, before the planning baseline. Normal testing stopped at 313 passed, 11 failed and 2 ignored. Its separate diagnostic run had 110 summaries, 6,064 passed, **16 failed**, 3 ignored. Missing Vampire accounted for 14 failures, E0104 and reserved words one each. Twelve early returns (eight CVC5, four Vampire) were counted as passes. Never add the two runs. The 19B-1 §1 “exact baseline” description is superseded. The 19C report §3 records 5,885 expected names and zero ignored in the policy at the planning baseline. Reconcile identities and configuration before inferring drift from counts.

## Integration decisions

- **Q1.** [The verifier](doc/design/phase4/verify.py) reads the current table and [audit routes](doc/design/phase4/successor-index.tsv). It checks historical IDs for accidental dispatch and dangling review owners. Only migration mode reads the old Git tree and archive. [Historical redirects](doc/design/phase4/contract-index.tsv) preserve original link provenance. Future pair and link validation stays in the normal documentation lints. The [DAG](doc/design/phase4/dag.tsv) is a projection. No second scheduler or contract registry was installed.
- **Q2.** X-BASE now delivers only the early, reviewed Foundation input. The original late M1b and M-DEF checks move to the consumers through X-STD, without a circular wait. Later Base extensions feed M-DEF, A-NUM and A-DATA. The Base source stays unique. MML counts it once and Formal independently checks correspondence. No Base implementation is claimed.
- **Q3 and Q4.** [Workflow](doc/design/autonomous_crate_development.md#task-workflow) keeps independent specification and implementation review of ordinary semantic soundness. Important Kernel, evidence, trust or acceptance changes and hard judgments require dedicated review. Routine contracts, generated pointers and ordinary test files alone do not trigger a separate [volume review](doc/design/autonomous_crate_development.md#volume-and-scope-review). Budgets, independent sufficiency, sampling and escalation still apply.
- **Q5.** Use the simpler documentation, review, freeze and integration procedures first. Until each corresponding tool is implemented and verified, keep paired files and manual checks, assemble the checkpoint and response manually, verify solver execution explicitly, and run both standalone lints. No signed-log substitution, generator, performance improvement or new receipt format is assumed. The [custody policy](doc/design/ci_receipt_model.md) retains prior-main verification, exact commit/tree/base, trusted signing, freshness, atomic evidence publication and separate weekly reconciliation. Only the planning verifier was added. Receipt tooling and pins are unchanged.

### Coverage and migration

The original audit has 143 IDs. Of these, 137 have a successor and six retain an exclusion guard. The 102 distinct responsibilities include those six. For example, 18A-008 and B18B-STRUCT-001 share M-VIEW. 18D-005 and 18E-PICK-01 share A-BOOL. 18E-ARTIFACT-01 and 18F-006 share S-CLAIM. The exclusions are B18B-STRUCT-005, C18C-018, 18E-NUM-DEFER-01, 18F-013 (only `semver-check --rdeps`), G18G-012 and H-15. Required finite trees, basic Reflection semantics and quantified syntax, exact Nat/Integer, ordinary API checks, real scaling and mandatory representations stay in scope.

The baseline has 1,056 paired contracts, 192 linked from the top TODO, 545 from crate TODOs and 578 in the union. A missing link conveys no completion status. The 50 additional labels are old plans. Review owning APIs, remaining negatives and holds at successor freeze. The mechanical check establishes coverage and provenance, not semantic equivalence of 1,056 contracts. Paired Core, VC, Kernel, Proof and Cache ledgers and Parser, Checker and Doc TODOs redirect the old blockers. VC53, general E1, MVM/EXEC and extraction queues have no scheduling priority. 18A-020 retains the diagnostics at `crates/mizar-parser/src/module.rs:8642,8721` and cache test in `crates/mizar-frontend/src/parsing.rs:1800`. M-DEF still owes guard and agreement checks.

Static inventory via Python `tomllib` over [spec_trace.toml](tests/coverage/spec_trace.toml) and `tests/**/*.expect.toml` found 547 required rows (520 covered, seven partial, 20 deferred with empty tests), 648 sidecars and 644 distinct referenced sidecars. Among 556 `.miz` cases, 521 carry the matching `active_<stage>` tag and 35 do not. The 67 lexical and 25 other non-Mizar inputs are separate. Tags and coverage labels do not prove execution. The unlinked sidecars are the two active overload cases `ordinary_root` and `redefinition_pending`, and the untagged direct and mutual functor-cycle failures. S-TRACE reconciles these with M-ROOT and M-DEF. Review legacy positives such as `tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz` (old steps) and the void/claim snapshot under 18D-013. The empty `spec.en.algorithm.vc.assignment_loop_exits` row needs real coverage. None of these trace deferrals confers an audit exclusion. No spec, test, trace or historical credit changed.

## Estimation method and limits

**Observed calibration.** 19X-2 §§2–11 covers 1,589 runs from November 13 to December 7, 2026, with 1,578 wall times and 1,303 known volumes. The 463 completions over 21 complete days mix documents, readiness and small implementations. Dividing 72 by 22/day would miss most of the work. Full/Pattern/Light run medians were 1,043/1,107/457 seconds (n = 635/24/22), with different mixes. No blanket Pattern discount.

| Historical size by total additions | Implementation n, P50/P75 seconds | Independent audit n, P50/P75 | Fix n, P50/P75 | Audited units n, finding / fix rates |
|---|---:|---:|---:|---:|
| M, 101–400 | 199, 1,032/1,235 | 138, 533/763 | 18, 1,034/1,316 | 127, 19.7% / 5.5% |
| L, 401+ | 195, 1,908/2,542 | 104, 487/625 | 5, 2,411/3,804 | 93, 47.3% / 33.3% |

**Estimated scale.** Each item is priced as independently testable pieces of work. M fits a bounded reconciliation or decision. L fits one substantial producer, integration boundary, proof family or fault matrix. As an example, A1a budgets one piece for the crate boundary, two for Boolean projection and emission, two for Cargo and sidecars, three for isolation and failures, and two for real host and runner consumers. These are workload equivalents, neither file limits nor extra contracts. PLAN is this migration, so its remaining cost after review is zero. Actual elapsed planning time is recorded below.

- Low uses ceil(0.75 × base pieces) per item, median implementation and audit, clean first pass. Base uses the stated pieces and median times plus finding probability × (fix + one re-audit). For L this gives 1,908 + 487 + 0.473 × (2,411 + 487) = 3,766 seconds rounded. Using findings instead of observed fixes allows for precautionary rechecks. High uses ceil(1.5 × pieces), P75 costs and a full fix/re-audit per piece. Explicit three-count entries override those multipliers. L fix P75 has only five samples. A second repair at P90 would add 4,550 + 946 seconds per affected large piece.
- The run proxy includes internal review, focused tests and freezes. Add one independent audit proxy per piece. For likely dedicated scrutiny, reserve a second audit per piece of R-TRUST, S-POL, S-CLAIM, A1a, A1b, M1a, SAT-CHECK, M1b, A-CHECK, M-MEAN, A-NATIVE, A-EVID, A-PACK and S-CACHE. This is a cost assumption. The workflow decides actual triggers. An audit is a proxy for independent work, with no measured breakdown by review phase. Underestimated proof difficulty or separately metered reviews would increase cost.
- External estimates are deliberately conditional. 19X-3 §§2–4 found 0/100 complete at MML `0bcef984`, 11 pilot statements and no authentic ordered inventory. X-MML allows 3/8/18 L equivalents per article for definitions, proofs, integration and repair plus 20/40/100 for prerequisites and supplements beyond Base. X-ORDER pins the actual `mml.lar` order first. X-STD includes further Base library work across arithmetic, collections, bindings and example Algorithms. No duplicate Base article credit.
- Formal `0b4ec809` had 111 draft files, 109 Algorithms and 751 open theorems including 542 example expectations. Production had 70 Algorithms, 730 open theorems and six proof bodies with open dependencies. The 7/103 exercised cases were transport checks. As a scale proxy use 188 non-example production statements (730 − 542, assuming the examples are in that set) × 1/3/7 pieces, 70 Algorithms × 2/4/8 and 102/116/264 for remaining semantic coverage, interfaces and assurance. This yields 430/960/2,140. The split is judgmental, with no proof-rate observations. G2 and G3 allow 10/25/60 and 20/60/160 validation and repair equivalents respectively for the 100 articles and their closures. Re-estimate using the actual inventory, one accepted imported theorem, a measured article sample and a proved Tracer/Checker path. A one-piece increase per article alone adds about 105 base active hours. Doubling the Formal scope adds about 1,004 before integration.

### Resource and calendar calculation

For each window take the maximum of both lane workloads individually and their sum divided by 1.139/1/1 for low/base/high. Use one shared Cargo build at a time, four jobs, isolated worktrees, serial writers on shared files or schemas and exclusive sealed testing. The observed 1.139 is 1,546,004 run-seconds over 1,357,013 busy seconds. Only 12.3% of busy time overlapped and 62/1,589 runs showed lock contention. The optimistic case uses this overlap only where work can coexist. Time blocked on a particular writer is unknown. In window 6 serialize the shared VC changes and overlap disjoint checks. No gain from two simultaneous builds.

Add serial integration and exhaustive-test reserves per window. Estimate the number of integration points by rounding total pieces in the window up in groups of 10/8/5. This is a cost proxy across repositories. Actual custody counts changed tasks per applicable repository and triggers immediately for policy, conflicts, exits, unbounded effects or publication. Never delay a required run for grouping. Integration P25/P50/P75 = 1,323/1,660/2,001 seconds (n = 187). Reserve 678.59/897.5/1,795 seconds for an additional full run per point. The first is one warm failed diagnostic at dbcb7ff, the second a historical sealed example (19X-2 §6, n = 1), the third a stress assumption. Existing integration runs may already include some tests. The reserve covers a distinct final execution and can overstate cost where evidence coincides. Never sum cold and warm observations as a single run.

Divide capacity hours by 20/16/8 available hours per day, then add 9/39/81.5 minutes per owner decision (P25/P50/P75, n = 31) in windows 1, 3, 9, 21 and 23. Availability is an assumption around 15.7 busy days in roughly 24 observed days, including shared model limits, scheduling and idle time. No reliable rate-limit series exists. At eight instead of sixteen service hours per day with base effort, feature completion takes about 68 days and release about 336. Add actual reset or credit stalls beyond that allowance day for day. Never use quota pressure to drop an independent reviewer. Historical client counters (n = 1,573, median 90,298) and rollout accounting (240 slots, 96.5% cached input) have incompatible definitions. No token-to-quota conversion or Astra 6.3 performance benefit is assumed.

| Cumulative base costs, hours | Implementation | Audit | Repair and recheck | Integration points | Integration | Extra full | Owner wait |
|---|---:|---:|---:|---:|---:|---:|---:|
| Features | 243.5 | 78.6 | 173.5 | 67 | 30.9 | 16.7 | 2.0 |
| G1 window | 835.0 | 229.6 | 598.4 | 207 | 95.5 | 51.6 | 2.6 |
| Release | 1,244.2 | 334.0 | 892.4 | 304 | 140.2 | 75.8 | 3.2 |

**19C effects.** Use the observed run mix without a speed multiplier. After the earlier process cutover, readiness runs per implementation fell from 138/190 to 8/129, while the large share rose from 30/179 to 60/97. Causation is unresolved. Grouping genuinely independent landings can save two median integrations per three-to-one consolidation (3,320 seconds). Parallel independent reviews could save the shorter review, roughly 191–296 seconds using proxy medians. Neither is subtracted from the base. In 19X-1's single warm diagnostic, lib and lint in mizar-test took 433.48 and 82.30 of 674.07 harness seconds. A hypothetical 25% lib reduction would save 108 seconds. Signed-log equivalence could avoid 83.21 seconds of standalone lint runtime on a matching tree after activation. PERF-A02 reduced one edit rebuild from 43.520 to 18.419 seconds (n = 1) with execution only 48.448 to 47.082. Do not compound these sensitivities. Use the [matched experiment procedure](doc/design/performance_optimization_roadmap.md#development-test-costs) after recovery.

## Two-lane schedule and critical path

This is one feasible capacity allocation for the [plan](doc/design/todo.md#ready-order), not another dispatch queue. Each lane reads left to right. F is contract-only, I needs a working producer, V joins at final verification. Freeze S-PKG first within window 4. M1b can prepare the non-SAT variant while SAT-CHECK proceeds. Complete its strict check before M1c closes. Reserve eight pieces each for MML and Formal pilots and floor(one quarter of total Formal pieces) in window 20. “Rest” excludes prior work. X-ORDER may start earlier on independent capacity. Assume no free third lane. S-TRACE and S-PERF collect evidence as producers land, with remaining costs charged at closeout.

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
| 10 | M1b M1c | SAT-CHECK | 12.3 + 10.6 | 3.3 / 8.4 / 50.7 |
| 11 | S-FRONT S-CLI | M-ACT M-ALIAS | 12.6 + 10.5 | 3.9 / 9.9 / 60.6 |
| 12 | X-MML pilot | X-FORMAL pilot | 8.4 + 8.4 | 4.4 / 11.1 / 65.3 |
| 13 | M-DEF M-REG M-REDUCE | A-STATE A-CALL A-CHECK | 26.2 + 26.2 | 5.7 / 14.6 / 87.8 |
| 14 | M-VIEW M-PROP M-TREE | A-MAP A-NATIVE A-NUM | 20.9 + 25.3 | 6.9 / 17.8 / 107.3 |
| 15 | M-TPL M-ROOT M-RAW M-MEAN | A-DATA A-LOOP A-SCC A-GHOST | 34.8 + 37.7 | 8.7 / 22.7 / 137.6 |
| 16 | M-IMPL M-PROOF | A-RAW A-VIEW | 19.9 + 12.6 | 9.5 / 24.9 / 151.3 |
| 17 | S-INDEX S-DIAG | A-EXPORT A-EVID A-PACK | 13.6 + 32.1 | 10.7 / 28.1 / 170.3 |
| 18 | S-LSP S-DOC S-DEPS S-REFINE | S-CACHE S-SCHED X-STD | 27.2 + 38.7 | 12.2 / 32.5 / 197.9 |
| 19 | S-UX S-TRACE | S-PERF | 15.7 + 6.3 | 12.8 / 34.0 / 207.2 |
| 20 | X-MML rest | X-FORMAL/4 | 870.3 + 251.1 | 26.2 / 110.1 / 911.4 |
| 21 | S-SCALE G1 | G2 | 19.9 + 26.2 | 27.0 / 113.2 / 937.3 |
| 22 | — | X-FORMAL rest | 0.0 + 744.8 | 38.4 / 163.7 / 1,400.7 |
| 23 | G3 | — | 62.8 + 0.0 | 39.1 / 168.0 / 1,447.2 |

The recovery bottleneck is AUTH → R-ENV → repairs and containment → R0. S-LOCAL and X-BASE feed both vertical paths. S-POL → S-CLAIM joins M-SEQ for M1a and joins A1a for A1b. S-IMPORT and SAT-EVAL → SAT-CHECK constrain M1b. Broader completion runs through M-DEF → M-REG → M-ROOT → M-IMPL and the A-CALL, mapping and termination branches, converging at A-EXPORT → A-EVID → A-PACK → S-CACHE → S-SCHED → S-TRACE. S-UX also waits for X-STD. Shared capacity makes both lanes' work count even when it is off this dependency chain.

For G1, X-MML supplies the representative corpus for S-SCALE independently of G2's pass. For release, G3 joins the G2 corpus and X-FORMAL. In this allocation the remaining Formal proofs dominate after the G1 window. A slower port moves the bottleneck to MML and delays both G1 and G3. Re-pin all four candidates and repeat affected checks if tuning or discrepancy repairs change them. Only the owner can release after all three gates.

## Item estimates

M and L use the calibration above. One count gives base pieces, three give low/base/high. Hours are active effort before shared integration and waits. The table covers each delivery ID once.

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
| M1c | L5 | 2.7 / 5.2 / 16.9 | source and AST correspondence, P export and receipts |
| S-FRONT | L5 | 2.7 / 5.2 / 16.9 | lexical boundaries, recovery, old forms and wire |
| S-CLI | L7 | 4.0 / 7.3 / 23.2 | workspace commands, watch, clean and error paths |
| A-STATE | L9 | 4.7 / 9.4 / 29.5 | storage, frames, joins, old and failure |
| A-CALL | L7 | 4.0 / 7.3 / 23.2 | evaluation order, imported calls and bounds |
| A-CHECK | L8 | 4.8 / 9.5 / 27.4 | recipes, guards, mixed references and nested checks |
| M-ACT | L6 | 3.3 / 6.3 / 19.0 | dependent roles, canonical keys and round trips |
| M-ALIAS | L4 | 2.0 / 4.2 / 12.7 | capture-free expansion and reimport |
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
| A-NUM | L6 | 3.3 / 6.3 / 19.0 | exact integer bridges and operator checks |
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
| X-STD | L20 | 10.0 / 20.9 / 63.3 | expanded Base lemmas, bindings and executable library |
| S-UX | L7 | 4.0 / 7.3 / 23.2 | installation, clients and full UX integration |
| S-TRACE | L8 | 4.0 / 8.4 / 25.3 | cross-family coverage audit and residual migrations |
| S-PERF | L6 | 3.3 / 6.3 / 19.0 | matched benchmark and measurement harness work |
| X-ORDER | M3 | 1.3 / 1.6 / 5.7 | archive, ordered inventory and overlap |
| X-MML | L320/840/1900 | 212.9 / 878.7 / 4,009.0 | article ports, dependencies and supplements |
| X-FORMAL | L430/960/2140 | 286.1 / 1,004.2 / 4,515.4 | proofs, language coverage, Tracer and Checker |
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
PASS tasks with lead, authority, unique output and both conditions 72 {'A': 18, 'G': 5, 'M': 18, 'R': 4, 'S': 22, 'X': 5}
PASS direct edges F/I/V=[4, 116, 57] cycles=0 missing endpoints=0 redundant I/V=0
PASS required producers, recovery hold, final verification, release boundaries
M-SEQ I ancestors after R0: S-LOCAL X-BASE
A-BOOL I ancestors after R0: S-LOCAL X-BASE
M1a I ancestors after R0: M-SEQ S-CLAIM S-LOCAL S-PKG S-POL X-BASE
A1a I ancestors after R0: A-BOOL S-LOCAL S-PKG S-POL X-BASE
A1b I ancestors after R0: A-BOOL A1a S-CLAIM S-LOCAL S-PKG S-POL X-BASE
M1b I ancestors after R0: M-SEQ M1a S-CLAIM S-IMPORT S-LOCAL S-PKG S-POL X-BASE
PASS todo.md -> dag.tsv byte match 411ab9bfefa32bfb5e06221f41dc922dca6cf01dc4e7e6c545f27529388d5863
PASS accepted plan extension
PASS rejected cycle
PASS rejected missing endpoint
PASS rejected missing identity contract
PASS rejected missing local or Base source
PASS rejected missing local or Base source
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

In a disposable copy, adding a new M-SEQ pair, a new TODO backlink and a 73rd row between R0 and S-TRACE passed regeneration and subsequent live validation without Git history or the archive. This tests extensibility only. Structural checks verify named prerequisites, reachability and populated fields. They cannot establish that a test is sufficient, an implementation works or an assumption is true.

| Check | Observation on this planning worktree |
|---|---|
| `git diff --check`, changed Markdown local links and fragments, inbound anchors | Passed. Historical Appendix C and Step 6 fragment spellings repaired. |
| `cargo test -p mizar-checker --test lint_policy` | 16 passed |
| `cargo test -p mizar-test --test lint_policy` | 27 passed |
| Unfiltered `cargo test` | Exit 101 after about 174 seconds, 313 passed, 11 failed, 2 ignored through mizar-atp. Both pinned executable paths absent. No claim about unrun targets. |
| Signed admission, authorization and release | Open. Worker diagnostics cannot issue a receipt. No test repair, Phase 5 implementation, merge or publication to main. |

The regression attempt was required by the incoming policy-change and push triggers. It ran during planning on the modified checkout based on 092f6fc3, before final report and editorial changes. It is neither an untouched baseline measurement nor a sealed candidate test. Keep the inherited full-success revision and outstanding count unknown until Muse can establish them. The existing stop takes precedence over feature dispatch. No fmt or Clippy obligation for this documentation and planning-only change. Logs in this run are under `/tmp/phase4-19-final/` (checker.log, lint.log, full.log, verification.txt). Cargo used four build jobs and an isolated target there.

**Outstanding decisions and evidence.** Obtain explicit recovery authorization and exact-environment evidence. Confirm compatible Base source, solver selection at SAT-EVAL, real performance budgets and hardware at S-SCALE, authentic article order at X-ORDER and the Formal repin. G2 and G3 lack accepted pilot measurements. No new semantic decision is proposed. Earlier architecture reports remain inputs to [19A decisions](doc/design/spec_phase4_19a_decisions.md), including the codegen ownership correction to 19A-3. See [release criteria](doc/design/release_criteria.md) and the [handoff](doc/design/spec_phase4_handoff.md).

**External references.** Paths below are relative to `~/orchestration/phase4-refs/`. Measurements are from the named reports unless explicitly marked as this run.

- `mizar-phase4-20261211/gaps-all.tsv`, SHA-256 `6cb8b72a8225ffe0c17bf329e8589985d377a76c65d06db8a8cd64d320b7e9b4`, and the [frozen index](doc/design/spec_phase4_gap_index.tsv).
- `mizar-phase4-19a-20261212/` with `19a-1-report.md` through `19a-4-report.md` (conclusions, boundaries), `19x-1-report.md` lines 3–120, `19x-2-report.md` §§2–12 and `19x-3-report.md` §§1–7.
- `mizar-phase4-19b-20261212/19b-1-report.md` §§1–5 and `19c-report.md` §§3–7. The later reviewed plan and Q1–Q5 take precedence.
- `mizar-phase4-19b2-19c-20261212/19b-2/` report §§2–6 and `plan/` table, DAG, indices, verifier and original output. Under sibling `19c/`, report §§1–5 and `plan/01-workflow.patch`, `02-local-verification.patch`, `03-test-costs.patch`.

Run started 2026-12-12 04:10:48 UTC. At 04:31:48 UTC the elapsed planning and verification time was 21 minutes, excluding final checks and delivery. No reliable per-run token or rate-limit counter was exposed.
