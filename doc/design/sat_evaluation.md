# Independent SAT evidence for SAT-EVAL and SAT-CHECK

## Current decision

The [owner accepted the comparison](https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7718742545)
on 2026-12-15. Use the isolated CaDiCaL CLI to produce text LRAT and
the [Kernel checker](mizar-kernel/en/sat_checker.md#independent-registration-checking)
to verify ordered RUP against the exact CNF. Keep C++ solver code outside
the Kernel process. BatSat remains a tracked development-only option.

[SAT-UNIFY](todo.md#ready-order) extends the registration approach to imported
claims so strict propositional refutations use one checker. Freeze the scope
of `signed-elimination/v1` now and retire it after coverage and migration
checks. M1b remains complete. The [performance roadmap](performance_optimization_roadmap.md)
records when to reconsider a resident producer.

## Original evaluation plan

The selection questions below predate adoption. Evaluate whether a small Kernel checker can establish
UNSAT for a registration's exact CNF with the search engine removed. The
[owner decision][decision] puts CaDiCaL first, Varisat as the alternative and
BatSat as the development baseline. Start with bounded reverse unit propagation
(RUP) using ordered positive hints in text LRAT. The [original study][study]
records the source investigation. Solver selection, patch, wire format, limits
and production contracts remain open. This plan grants no proof or coverage credit.

The [English specification][spec] at local R0 `c098c7af44493c8e847f7d7c4c67de1c1d5490a0`
(§§20.9.2, 21.4, 21.7, 23) and [Batch 19A](spec_phase4_19a_decisions.md) govern trust.
That baseline includes the [owner correction][correction] and [#33 design][design].
[Issue #29][coordination] retains the independent SAT strategy. Pin the reviewed
specification and encoding inputs at evaluation. Coordinate any change to the
recovery base or scope with Muse for separate review and approval under [#30][repair].
The [reviewed TODO][plan] at `7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f`
sets the order reflected in its DAG.
[PR #28](https://github.com/aabaa/mizar-evo/pull/28) is review-only.
The [local R0 decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7666804102)
authorized SAT-EVAL after the Phase 5a repairs. SAT-CHECK followed owner
selection and contract review. See the [current order](todo.md#ready-order).
M1b starts from M1a and S-IMPORT. SAT-CHECK joins at final verification.
For the [first source pair][pair], keep a primitive-only membership prelude.
Refuse unsupported competing forms. M-PROOF with M-ROOT, S-TRACE and S-CACHE
exercises the wider alias, refinement and chain matrix as those forms land.
No general chain support is required to start SAT-CHECK or the pilot.

## What the evidence shows

[PERF-D07][history] reported **480/480** diagnostic checks on eight small
source/VC cases repeated 20 times in each of three processes with CaDiCaL
[3.1.0][old]. Repeated medians were 5.340 µs for primed BatSat re-search,
9.848 µs for replay alone and 4.076878 ms for external production plus replay,
including startup, wrapper and transfer. The [harness][harness] required normal
BatSat-backed admission in both `admitted_problem` and `replay_bound`.
These observations establish neither independent admission nor current production
performance. SAT-EVAL keeps BatSat separate and pins genuine solver outputs
in the [harness][harness]. Reject stale deletion anchors without rewriting proofs.

| Role and pinned source | Static findings and proposed run |
| --- | --- |
| First trial · CaDiCaL [3.0.0][cad] (MIT) | Build the C++ CLI with GNU make. Try `cadical --lrat --no-binary --no-factor input.cnf proof.lrat`. Binary and factoring default on. [Factoring][factor] can introduce fresh variables and RAT steps. Restrict simplification and check every transformation against the original clauses. |
| Alternative · [Varisat family][var] 0.2.2 (MIT or Apache-2.0) | Lock `varisat`, `varisat-checker` and `varisat-lrat` in an isolated Rust helper. Before loading clauses register `WriteLrat::new(writer, false)` via `add_proof_processor`. Solve once without assumptions, check close and flush errors. Charge self-check and conversion to production. |
| Baseline · [BatSat][bat] 0.6.0 (MIT) | Keep the [locked](../../Cargo.lock) in-process Rust `BasicSolver` with default features disabled. Measure loading and re-search. The wrapper returns no witness. Upstream DRAT logging supplies no direct independent replay here. |

**Varisat collision control.** On originals `(1), (-1), (2)`, [loading][load]
may stop counting after the first conflict. Test whether the empty step is
`3 0 1 2 0` (collides with reserved original 3) against the valid control
`4 0 1 2 0`. Record a collision as unsupported. Never drop input or overwrite an ID.

If differences need investigation, compare separately pinned [3.0.1][patch]
(`factor` and `preprocesslight` off by default) or the D07 3.1.0 build.
Verify source pins and check downloaded crates against the study's registry checksums.
Record the lockfile, features, compiler, flags, tools and binary digest. Isolate build scripts
and record external tools and skipped checks. Check transitive licenses, notices
and redistribution terms before selection. Source inspection alone cannot verify
the distributed bytes, executable or proof compatibility.

## Local comparison including imported SubsetTrans

At the observed serial rates, 1,000 such checks would take about 8.5 seconds
with the CLI and 0.10 seconds with the worker. These are projections from
four distinct DIMACS inputs on a shared host.

The [requested experiment](https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7716770662)
at `56fbc06731a766f712f45d05b91da5b4b04c9ec3` paired the eight
[registration cases](#sat-eval-comparison-after-r0) with
[imported SubsetTrans](../../crates/mizar-test/tests/module_imports.rs#L555-L675).
Each of nine release processes rotated the method and input order, ran one
initial pass and timed 40 more. Times start at the prepared Kernel problem.
First means the first request per method, including worker startup. Steady
rates use elapsed batch time. The last two rows cover SubsetTrans alone.

| Method | First µs median / p95 | Steady µs median / p95 | Steady items/s |
| --- | ---: | ---: | ---: |
| BatSat 0.6.0, development only | 32 / 60 | 5.08 / 10.53 | 195,325 |
| Isolated CLI and replay | 12,712 / 15,431 | 6,472 / 15,338 | 118 |
| In-process binding and replay, timing only | 205 / 555 | 82.5 / 156.3 | 10,691 |
| Resident child and replay | 6,360 / 10,094 | 90.6 / 158.7 | 9,924 |
| Direct signed elimination | 7.66 / 11.74 | 0.36 / 0.81 | 1,936,754 |
| Fixed M1b proof replay | 10.19 / 15.85 | 3.71 / 8.20 | 208,272 |

All three producers used the same [CaDiCaL 3.0.0][cad] library, seed zero,
factoring off, fresh solvers and text LRAT. The CLI retained both binary
checks and the Driver's 5 ms supervision poll. Median supervision took
5.26 ms. The worker took 6.17 ms to start and 16.5 µs per round trip
outside proof production. The in-process solver provides no isolation.

With [mrs-cadical 0.2.3](https://docs.rs/crate/mrs-cadical/0.2.3) linked
to that library, clause-by-clause loading produced invalid initial deletion
anchors on every registration. Only SubsetTrans replayed. Both timed binding
paths exposed CaDiCaL's DIMACS reader to reserve original IDs before loading.
The three producers then emitted identical bytes per input. All 9,963 fresh
proofs passed [ordered RUP](mizar-kernel/en/sat_checker.md#independent-registration-checking).
SAT controls, damaged and foreign evidence and swapped replies yielded no
false acceptance. Shared clauses still require separate source binding.

Fresh CLI evidence also passed the imported claim check. It can replace
`signed-elimination/v1` for the final refutation of this example. Keep
the signed instances, guards, authenticated imports and closure checks.
Removing direct checking would require coverage of its remaining inputs,
isolated production for imports, fail-closed resource handling and migration
of method-bound evidence. The [report](https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7717368114) carries per-input
results, reproduction procedure and prototype limitations.

## First acceptance and later reuse

**Before search (R-TRUST).** Assemble all and only authorized premises, including
scoped hypotheses and let equalities, expanded citations, loop justifications,
applicable registrations and justified generated facts. Check the effective
`max_axioms` after expansion. On excess, report E0321 before any ATP call.
Never prune or retry a subset. When independent evidence is required, exclude
inadequate candidates from early stopping, selection, cache reuse, import and publication.
Track BatSat as solver-trusted development evidence only. Keep adequate independent
non-SAT routes for the exact claim. No legacy certificate upgrade or trusted fallback.

**First acceptance or required replay (proposal).** From the current source and VC
revisions, reconstruct the exact obligation, occurrence, context, profile, purpose,
goal and polarity. Check complete premise and import provenance, scopes, symbol
and binder identities, types, freshness, explicit substitutions and equality
schema actuals. Reject missing coverage or self-justifying builtins even if every
submitted row matches. The Kernel constructs the instances and negates the goal
for proof obligations. A consistency check cannot establish a theorem.

**Membership under #32.** Every TG object is mathematically a set. Keep distinct
static `object` and `set` identities and directed widening. A sethood proof alone
neither supplies a static registration nor ranks overloads. Use ordinary visible,
statically applicable candidates and greatest-root selection before proof search.
Authenticate the virtual module (language edition, TG interface digest,
`core`), its authority and designated non-Template `in` declaration
(`object × set`) against the Foundation pin. Check qualification and shadowing.
Only that root with correctly mapped operands has TG semantics. A library
`in` uses its own admitted definition. No implicit carrier projection,
singleton-image encoding, spelling shortcut or retry after proof failure.

**Reconstruction.** Expand each [chain][chain] in source order as a left-associated
conjunction. Share the last written ordinary term before alias permutation.
Check each link independently, including fixed binary `=` and `<>`. For
`A contains x in B` with the reversing synonym and primitive continuation,
check `x core.in A & x core.in B`. Trace the same written `x` as the
first link's right operand and the second's left, even if atoms coalesce.

Bind each constituent and both boundary uses to the source occurrence,
segment, scope, substitution and VC origin through Core and ATP. Reconstruct
the selected root, complete type, value and declaration actuals, static
evidence, views, guards and ordered operand maps. Compose alias polarity with
segment negation and track enclosing polarity separately. Check each unfolding
and relied-on refinement against its earlier signed target and authenticated
guarded coherence proof. Check the derivation from these origins to the Kernel
atom map and canonical CNF. DIMACS cannot supply missing provenance.

Branch after [Kernel encoding][kernel] and **before** `check_sat_problem`.
Only ATP/Driver runs the producer. The Kernel checker cannot invoke search.
Retain the immutable canonical problem with versions, atom and auxiliary mapping,
assertions, signs and ordered clauses. Project it to DIMACS unchanged, reserving
original IDs 1 through m by position. Compare the handoff, candidate and full
problem structurally against the reconstruction. Bind the exact proof bytes,
method, rules and checker version to that input and replay to completion.
A foreign proof may replay on a shared contradiction.
Neither a matching hash nor identical DIMACS authenticates its origin.

**Reuse of admitted evidence (Q2-5, Q5-2/Q5-3, [§23][reuse]).** Artifact stores
the record. Proof evaluates the current policy resolved by Build/Driver. Cache
may reuse authenticated independent acceptance under the applicable contract
when the exact claim, relevant resolved dependencies and semantics match, the
evidence and checker/rule versions remain adequate, and current closure policy
is satisfied. Ordinary import then needs neither fresh CNF reconstruction nor
full LRAT replay. Reject stale, incomplete, weaker or status-only records.
Rebuild affected VCs, atom maps and CNFs and recheck claims after changes
to guards, resolution, chain origins, definitions, relied-on coherence or
encoding, even for identical propositional bytes. Retain eligible unaffected
exact claims under the same checks.

Check the actual transitive guarantee closure, including implicit dependencies,
assumptions, consumer approvals and unfinished obligations, using a complete
conservative superset only when necessary. Applicable minima combine by OR.
[Local `evidence:true`][local] requires independent evidence for the exact
computation, relied-on nested computations and newly required SAT/evidence
steps. Previously admitted external premises retain their tracked status.
Effective `proof_evidence=true`, including publish/release, covers the relied-on
closure. Optional checks cannot weaken it.
Record producer provenance separately. Changing solver, seed or timeout alone
need not invalidate an independent proof. Required executions still depend on
actual code, inputs, runtime context and resource policy. Report their failures.

## SAT-EVAL comparison after R0

The linked registrations use set attributes defined by `X = X`. They do not
exercise overloaded membership. Regenerate guards, VCs, atom maps and CNFs
under the pinned inputs before pairing runs. Keep the following comparison
separate from the proposed membership controls below.

1. **Prove setup first.** Follow [WMarkedExists][single] through Checker, Core,
   VC, discharge and `NeedsAtp` to a genuine registration candidate. Reconcile
   origin, instances, canonical bytes, DIMACS and IDs. Run both producers and
   independently replay each output on that CNF without requiring BatSat success
   in screening, preparation or replay. Run BatSat separately on the same input.
2. **Pair the runs.** Add [OAExists, OBExists and OABExists][multi] from the
   failing overload fixture. Count only the registrations. Rebuild originals and
   rename edits for all three routes (eight source/VC cases per route).
   Try three fresh parents with five repetitions each. Rotate the order,
   running serially with a fresh child per proof. Separate first,
   repeated and edited cases. Claim a cold OS cache only if established.
3. **Probe compatibility.** Negate the first definition in each fixture, checking
   affected and unchanged VCs separately. Keep hand-checked SAT/UNSAT, early unit
   conflict, duplicate, tautology, deletion and preprocessing probes separate.
   Compare default factoring and `--plain` on triggering cases. Record which
   transformations fired and the first unsupported step.
4. **Measure end to end.** Record input/run identities, host, versions, options,
   seed, budgets and problem size. Count every planned attempt including setup
   failures and non-launches. Count proofs produced, independent replay successes,
   unsupported cases, refusals and leaks by cause. Pair startup-only, transfer-only,
   search with and without proof, and saved-proof replay. Measure reconstruction,
   encoding, IPC, search, witness generation and conversion where separable,
   parsing, propagation and policy, total wall/CPU, parent/child peak memory,
   disk and raw/retained CNF and proof sizes. Report sample sizes, medians,
   ranges and overlap. Output can change search, so differences cannot isolate
   proof cost.

Before proposing a selection, require complete replay on declared genuine
positives, zero false acceptances or leaks, reproducible builds and review of
isolation and distribution. Give the owner coverage, trusted checker complexity,
measured total cost and failure records. Defer ranking and selection until the
owner reviews real comparisons. Leave selection open if neither qualifies.

## Proposed checks for SAT-CHECK and its consumers

Run the general overload, signed alias, refinement and chain cases with
M-PROOF and successors. SAT-CHECK can close on its supported primitive slice.

Reuse the [D07 rules and controls][rules]. Pair every mutation with a valid case
that reaches the intended check. A skip or unrelated parse failure proves nothing.

| Boundary | Required observation |
| --- | --- |
| Independent replay | A fresh process reconstructs the genuine problem and checks the saved proof with zero ATP, producer or BatSat calls. Exercise auxiliary variables, multi-step propagation and valid deletions. |
| Clauses | Reject implicit or producer-supplied originals. Each addition needs a fresh increasing ID above m and existing variables only. Reject duplicate or complementary literals within an addition. |
| RUP | Falsify the addition in a fresh assignment. Follow positive active hints in order, forcing only unsatisfied units until conflict. Only then activate it. Require a checked empty addition and complete parsing through EOF, even on contradictory input. |
| Deletion | Require the latest addition ID (initially m) as anchor, remove only active IDs and leave the anchor unchanged. Reject stale or future anchors, repeated deletion and reuse of deleted IDs. Deletion supplies no proof. |
| Refusal | Reject absent or truncated proofs, missing terminators, trailing garbage, overflow, unknown, future, reused or deleted IDs, invalid deletion, satisfied or non-unit hints, missing conflict or hints after conflict. Refuse binary, negative hints, RAT, extension variables, unproved simplification or renumbering. No automatic rule expansion. |
| Origin and coverage | Test the premise limit and one above. Reject omitted or extra premises, scope escape, captured binders, changed equality actuals, tainted imports and reversed polarity. |
| Membership | For a Structure `R` without static set typing, refuse primitive-only `x in R` before ATP. Compare a visible overload defined by `x in R.carrier` with primitive `x in S` after proving `reconsider S = R as set` (same value). Refuse ambiguous selection. Reject a swapped root even with identical CNF. |
| Signed aliases and refinement | Pair a valid reversing synonym, antonym and coherent same-root refinement with separate mutations of operand permutation, sign, complete actuals and relied-on coherence proof. Keep the trusted origin fixed. Reject each substitution, including a changed dependency with byte-identical DIMACS. |
| Chains | Pair valid mixed links and repeated terms (including `a <> b = c`) with a swapped link, a dropped boundary use and a substituted occurrence from another position. Require rejection even when equal terms or shared atoms leave DIMACS byte-identical and the proof still replays. |
| Foreign evidence | Keep the trusted VC and a proof that replays. Substitute a record bound to another VC, atom map or provenance with identical DIMACS. Separately change clause order, signs or auxiliary mapping and recompute outer hashes. Reject each mismatch against the reconstructed input. |
| Supervision | ATP/Driver isolates the untrusted producer from checker memory, inputs, storage, network and signing authority. Use read-only input, bounded concurrent output capture and immutable parent-held proof bytes. Bound wall/CPU, memory, descendants, descriptors, disk and logs. Verify termination, reaping and cleanup of the whole process tree. Refuse unsupported isolation. |
| Limits and faults | Bound bytes, tokens, IDs, clauses, literals, hints, work and live/cumulative storage before consumption or allocation. Test below, at and above limits, sparse IDs, cancellation, timeout, OOM, crash, I/O failure, stale or replaced output and surviving children. Refuse every fault, SAT, unknown or incomplete result even with plausible output. |
| Local evidence | With only `evidence:true` in force, reject a newly required SAT step supported only by BatSat. Accept adequate independent evidence for that step without upgrading external premises. Check those premises separately under strict closure. |
| Strict integration | An early BatSat-only result cannot stop the portfolio or win over eligible independent evidence. At M1b atomically export the admitted subset definition. In a second module import only its contract and prove the same strict `SubsetTrans` by `SubsetDef`, first with adequate non-SAT evidence, then with independently checked SAT evidence. Delete only `& Y c= Z` for a well-formed unproved goal. Change only the dependency identity to reject stale evidence. Test valid reuse. Changed dependencies, incompatible rules, weaker caches and interrupted publication cannot grant acceptance. |

Source correspondence, encoding soundness, checker correctness, policy, platform
integrity and existing foundation and G3 obligations remain in scope for assurance.
Defer resident producers or pools until representative workloads warrant them.
Sharing assumptions or learned clauses needs a separate soundness contract.

## Conditional effort

| [Planning proxies][cost] in active hours | Low | Base | High |
| --- | ---: | ---: | ---: |
| SAT-EVAL | 2.0 | 4.2 | 12.7 |
| SAT-CHECK | 5.6 | 10.6 | 32.0 |
| Combined | 7.6 | 14.8 | 44.7 |

These scenarios vary work size, review and repair effort. They exclude recovery,
shared integration and waiting. Assume the [#33 allowance][delta] and existing
matrices absorb the later controls. Reprice only demonstrated additional work.
Only five large repair samples inform the high case. Recalibrate after SAT-EVAL
using actual compatibility, isolation, checker and review work. The figures predict neither elapsed delivery time nor speedup.

[design]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/spec_32_tg_membership.md
[pair]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/todo.md#first-source-pairs-to-freeze
[chain]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/14.formulas.md#1421-predicate-applications
[delta]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/todo.md#membership-amendment-proposal
[decision]: https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7648568323
[coordination]: https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7649613322
[correction]: https://github.com/aabaa/mizar-evo/issues/32
[repair]: https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7649613722
[local]: ../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step
[study]: https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7648170803
[spec]: https://github.com/aabaa/mizar-evo/tree/c098c7af44493c8e847f7d7c4c67de1c1d5490a0/doc/spec/en
[plan]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/todo.md#ready-order
[cost]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#item-estimates
[history]: https://github.com/aabaa/mizar-evo/commit/eadb95f7f417f308fa52023181be8e4b985288f1
[harness]: ../../crates/mizar-test/src/runner/tests/source_candidate.rs
[kernel]: ../../crates/mizar-kernel/src/checker.rs
[rules]: mizar-kernel/en/sat_checker.md#certificate-evaluation-design
[reuse]: ../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility
[single]: ../../tests/miz/pass/types/pass_type_elaboration_argument_attribute_widening_001.miz
[multi]: ../../tests/miz/fail/overload/fail_advanced_semantics_overload_ambiguous_candidates_001.miz
[cad]: https://github.com/arminbiere/cadical/blob/7b99c07f0bcab5824a5a3ce62c7066554017f641/VERSION
[factor]: https://github.com/arminbiere/cadical/blob/7b99c07f0bcab5824a5a3ce62c7066554017f641/src/factor.cpp#L593-L722
[patch]: https://github.com/arminbiere/cadical/blob/c60730422e758ef1cebe7aeddf2dda31c996bf04/NEWS.md#L1-L12
[old]: https://github.com/arminbiere/cadical/blob/e4d9bd93af444c6575a908a24da2c4130cb2a1c7/VERSION
[var]: https://github.com/jix/varisat/blob/8c1bd5957c35cd7587bd0e24da190086e5b4078c/varisat-lrat/src/lib.rs#L251-L292
[load]: https://github.com/jix/varisat/blob/8c1bd5957c35cd7587bd0e24da190086e5b4078c/varisat/src/load.rs#L45-L152
[bat]: https://github.com/c-cube/batsat/blob/d3084b531c6f3cfc75aebc97927f6a18db30c491/src/batsat/Cargo.toml
