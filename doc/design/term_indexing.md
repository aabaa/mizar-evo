# Term indexing for verification · Phases C–F

[Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7845761081) · Design and evaluation plan only

**When does indexing first-order syntax and resolved declarations reduce total verification cost
while preserving explicit citations and type constraints?** Decide by relation, eligible set size and reuse count.

These phase names are local. No prototype, product change, dedicated crate, specification or TCB change is authorized.
The work adds no dependency to #174 → #175 → #178, M1c, MML or release decisions.

## Existing work and proposed observation points

Use the [storage and retrieval roadmap](performance_optimization_roadmap.md#persistent-knowledge-storage-and-retrieval)
for PERF-A07 comparisons and PERF-B06 sharing. B08 owns common retrieval primitives, C06 persistent consumers.
PERF-B07 review precedes any persistent identity, encoding or migration decision. Use
[PERF-A08](performance_optimization_roadmap.md#declarative-inference-performance) for costs from statement through
checking and replay. [D12-D](https://github.com/aabaa/mizar-evo/pull/179) measured range and local-ID lookup
of declarations while preparing a linked sequence. Hold that preparation fixed and account for it separately.

At `e4807708` the following are possible measurement sites. A site may have no useful search.

| Owner and site | What to compare |
|---|---|
| [Core elaboration](../../crates/mizar-core/src/elaborator.rs), `insert_term` and `insert_formula` (10990–11002) | Count occurrences from the source map and unique structures after successful lowering. Keep all existing IDs. |
| [Kernel](../../crates/mizar-kernel/src/checker.rs), `block` → `theorem` (5651–5700, 5847–5871) | Separate universal instances of local facts from whole or instantiated unconditional theorems in the explicitly cited, checked prefix. Query anew as implications add facts. |
| Kernel `prove_from` (6689–6734, 6780–6797) | Measure `known` and `universal_instance` on the actual assumptions after normalization, outer conjunction splitting and branch-local equality elimination. Keep Boolean reasoning and structural guard membership intact. |
| Kernel `assertion` → `checkpoint` (5707–5843), `normalize` (6535 onward) | Single-law specialization and cited application lookup are controls. Count any search among guard facts separately. |
| [Checker](../../crates/mizar-checker/src/cluster_trace.rs), `ClusterTraceBuilder::close` and `ReductionTraceBuilder::record` | Compare with the existing antecedent waiting lists and ready order. Reductions arrive selected. Locate actual upstream choices before proposing a redex index. Preserve validation and [Kernel replay](../../crates/mizar-kernel/src/checker.rs). |

Keep [#183 at 53d49bb5](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-kernel/src/checker.rs#L5847-L5911)
as a separate comparison. Only that variant adds the [whole universal check](quantified_uniqueness.md#candidate-and-refusal-criteria)
after direct checks and before opening the goal. Retain its exact normalization budget and outer conjunction leaves.
No projection through implications, disjunctions or quantifiers. The [A and B proposals](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7845442310)
change fresh-variable search and binder correspondence within one comparison. Freeze the matcher within every scan/index
pair. If available, measure A or B separately on an identical ordered stream of pairs, then repeat the retrieval study
within each matcher version. Never attribute a change in inference or matcher to retrieval.

## Candidate API and trust boundary

Follow [scope and justification](../spec/en/16.theorems_and_proofs.md#1642-scope-and-visibility),
[quantified guards](../spec/en/14.formulas.md#1475-quantified-formulas) and
[definition obligations](../spec/en/10.functors.md#106-correctness-conditions).
The proposed interface is advisory and outside the TCB.

1. **Prepare.** The owner resolves the original references in the current environment. Validate visibility,
   scope, admitted prefix, applications and **every** citation, including unused ones, before any early success.
   Preserve the original refusal order. Apply grouped and bulk expansion only where supported. Freeze an ordered
   eligible list for this operation, including just its permitted ambient facts. A loaded module grants no premises.
2. **Retrieve.** Supply the relation, stage, query root or subterm path, permitted variable roles, context
   and snapshot identity, eligible occurrence list and resource limits. Return ordered occurrence IDs within
   that list or a request to scan with a reason. A posting binds the declaration or local fact to its origin,
   position and role. Restore scan order even across segments, retaining distinct occurrences of equal formulas.
3. **Check.** Re-resolve IDs against the list and original declarations in the live environment. The existing owner
   checks scope, types, simultaneous capture-avoiding substitution, all guards, the complete match and evidence.
   No ID, hash, empty result or suggested binding proves or refutes anything. Retain the original next step on a miss.
4. **Recover.** On context change discard results and prepare again. For unsupported shapes, malformed or stale
   postings, resource exhaustion or uncertain coverage, run the original scan from the start before using even a hit.
   An untrusted completeness flag cannot justify pruning. Require a reviewed necessary-condition argument and
   owner-validated coverage of the current list. Otherwise observe the index alongside the scan.
   Preserve budgets, first diagnostics and evidence selection. If the owner cannot check, preserve its failure.

## Phase C · Alpha normalization and sharing

Derive a search-only Term/Formula DAG from resolved Core IR following the
[binding design](architecture/ja/16.substitution_and_binding.md). Traverse ordered children with a lexical
binder stack. Encode bound references by distance to the nearest corresponding binder, restoring the stack
on exit. Retain binder kind, group boundaries, dependent guards and the surrounding binder context of open
subterms. Keep free IDs qualified by origin and scope, resolved declaration identity, arity and argument order.
Renaming a binder preserves the key. Switching an outer reference to a shadowing inner binder changes it.

Partition by accepted snapshot, semantic environment including imports and captured dependencies, type and view,
and normalization policy. Contextual keys also require the exact citation context, prefix, branch facts, stage
and fuel. Separate occurrence records carry source text references, spans and evidence provenance. Check structural
equality within hash buckets before interning. Kernel expressions and Core IDs inhabit different representations.
Use owner-local keys on the actual checked expressions unless a faithful correspondence is established.

Compare the unchanged scan with three variants on identical inputs. First normalize binders only and scan
the resulting keys. Then add exact hash buckets. Finally add hash-consing of structurally identical nodes
to those buckets. Charge key creation and occurrence storage in each variant. Expect sharing to help repeated
subterms most. Measure whether it pays for hashing, equality checks and retained memory.

## Phase D · Stored generalizations

For stored pattern P and fixed goal Q seek **Pσ = Q** under the site's matcher. Try a Discrimination Tree
over preorder constructor, resolved head, arity and binder tokens. Follow both compatible rigid edges and
a pattern-variable edge consuming one complete query subtree. Union their postings. Only parameters the owner
can instantiate take that edge. Fixed locals, witnesses and inner bound references stay rigid. Keep uncertain
paths or scan. A syntactic mismatch is unsafe for pruning if the owner can reduce it away.

| Case | Preserve during retrieval and full checking |
|---|---|
| Full and partial specialization | `universal_instance` (6480–6514) infers outside nested binders. At `checkpoint` keep residual universals fresh and arbitrary, including several around a fixed middle argument. Check the whole guarded matrix. |
| Repetition and nesting | P(x,x) may retrieve P(a,b). Reject inconsistent bindings during full matching. Preserve inner quantifier kind, dependencies and scope. Never let a local witness escape. |
| Equality and rewriting | Separate both operand orders of guarded equality from matching an authorized rewrite side against a specific redex. Keep orientation, path, substitution, guards and owner strategy. |
| Definitions and Clusters | Retain citation, declaration, arity, domain and view for unfolding. For registrations keep activation, all antecedents, conflicts, closure bounds and provenance. A conclusion can suggest a rule while a guard alone supplies a binding. |

## Phase E · Comparisons and controls

Measure exact equality modulo permitted binder renaming first, then stored generalizations at observed sites.
Count subterm queries separately by relation. Only pursue reverse retrieval (Qσ = P) or unification
(Pσ = Qτ with variables standardized apart and occurs checks) when a consumer and reference matcher exist.
Keep separate results for each relation. Heuristic ranking cannot substitute for complete retrieval.

Compare the tree with Fingerprint Indexing (sample root and child positions, retain wildcard-compatible
paths) and a Substitution Tree (traverse compatible partial substitutions). Freeze positions and construction
order before testing. Record unsupported cells. Complete each source and license record before any reuse.

| Source and version | Implementation path and license | Difference to investigate | Novelty still unverified |
|---|---|---|---|
| [Schulz, IJCAR 2012](https://wwwlehre.dhbw-stuttgart.de/~sschulz/PAPERS/schulz_fp-index.pdf) | E revision, source path and license pending | Sample guarded formulas under citation restrictions | Selectivity with repeated binders |
| [Graf, RTA 1995](https://doi.org/10.1007/3-540-59200-8_52) | Vampire revision, source path and license pending | Separate flexible parameters from fixed locals | Benefit over simpler trees under partial specialization |
| [Roadmap survey targets](performance_optimization_roadmap.md#persistent-knowledge-storage-and-retrieval) | Lean discrimination tree and LEO sharing versions, paths and licenses pending | Compare session scope and occurrence provenance | Transfer to resolved views and snapshots |

Cross each method with type pruning off and on, keeping type checks enabled. A type key for sharing
does not justify filtering. Test a subtype against a supertype parameter, inherited attributes, equivalent
presentations through views and a fact available only after another Cluster fires. Pair each with an
incompatible control. Equality of type IDs alone can lose matches. Retain unknowns and requery after closure
changes. Use only exclusions established necessary in the current owner context.

## Reproduction plan for a separately authorized experiment

1. **Freeze inputs.** Use fresh scratch exports. Record full processor, corpus, harness and dependency revisions,
   source digests, generated case manifest, allowed occurrences in order, budgets, seeds and expected first stops.
   Keep synthetic, comparison copies and original sources separate. Reproduce historical controls with their own pins
   before comparing scan and index on the same processor. No index results are measured here.
2. **Replay real cases.** Follow the [Formal reproduction block](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7845522256)
   with launcher `5cf77230`, source `ee847da5`, D3 `cfa83548` and comparison `53d49bb5`. Retain
   [#121](https://github.com/aabaa/mizar-evo-formal/pull/121) (78 individual-lemma cases) and
   [#123](https://github.com/aabaa/mizar-evo-formal/pull/123) (136 staged probes), local and linked.
   Include PcAdd, PcLeft, PcRight, PcGet, PcLength, PcGetLastIndex and PcConcat with subsequent uses.
   [Reported measurements](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7845534447)
   confirmed the #183 predictions for the 214 cases and downstream uses for seven comparison definitions.
   The original graph still stopped at PcAddDef. Keep pre-collection stops out of Kernel query counts.
   For [MML #5](https://github.com/aabaa/mizar-evo-mml/pull/5) at `00ba05eb`, follow
   [the inclusion pilot](https://github.com/aabaa/mizar-evo-mml/blob/00ba05eb1c14a57488f0c64357dbe5d91badaa8d/reports/inclusion.md)
   and `tests/inclusion.sh` (processor `605bc144`). Freeze TARSKI D3, XBOOLE_0 D8 and XBOOLE_1 T1 with
   negative controls. Distinguish local, strict imported and blocked paths. These are partial ports.
3. **Regenerate synthetic cases.** Preserve [#183's original table and generator](https://github.com/aabaa/mizar-evo/pull/183).
   Its reported same-shape depth-32, 32-premise miss rose from 4.29 to 23.58 ms. The
   [Minor-01 review](https://github.com/aabaa/mizar-evo/pull/183#pullrequestreview-6413420284)
   found free ID 507 inside the binder range 480–511. Exclude those timings from corrected baselines.
   Move distractor free IDs from 500+i to 10000+i throughout the 39 cells. Assert disjoint free and bound
   ID sets across each entire generated query including existential guards. Keep intentional capture tests separate.
   Cross depths 2, 8, 32 with 1, 8, 32 premises and hit, miss, fallback (27), plus all-same-shape
   hit and miss at 8 and 32 premises (12). Separately vary same-shape distractors (none, half rounded down,
   all), citation counts (0, 1, 8, 32, 128) and first versus last hit using independently eligible
   declarations. The original private call had no citations. Keep unsupported source cases visible.
4. **Audit without timing.** For each query exhaust the same ordered eligible list with the same owner matcher,
   even beyond the first hit. Record applicable occurrences A and raw returned occurrences R before fallback.
   Count misses A ∖ R, extras R ∖ A, illegal IDs, duplicates and fallback reasons separately. Compare final verdict,
   first failing phase, diagnostics and spans, selected dependencies, evidence identity and independent index-free
   replay against ordinary short-circuit verification. Repeat with shuffled insertion, cold rebuild and parallel reads.
5. **Challenge the filter.** Force hash collisions, capture, shadowing, wrong type exclusions and stale snapshots.
   Change only a free ID, guard, view, imported definition or branch. Pair with legitimate alpha-renaming.
   Exercise [partial specialization and scope controls](../../crates/mizar-test/tests/module_imports.rs),
   uncited matches, omitted necessary citations and an extra eligible or ineligible citation in both orders.
   Reject an invalid trailing citation even when an earlier citation would suffice.
   Inject a lost posting to test detection and recovery. Record the raw omission even when fallback repairs it.
6. **Time paired runs.** Record host, CPU affinity, RAM limit, OS, toolchain, build profile, solver versions,
   concurrency and cache policy. Use an idle host, separate counting and timing builds, identical inputs
   and alternating order for 12 warmed pairs per cell. Reuse #183's optimized Kernel profile and per-depth
   inner repeats (ordinary 200, 60, 8 and same-shape 40, 8, 1) for its microbenchmarks only.
   For real verification run 12 pairs per cold process, warm session and single-edit condition, separating
   first check from replay. Include failures, timeout counts and fallback costs. Keep preparation and solver
   time visible. Never add nested timings twice.

Report queries, eligible and returned counts, full matches attempted, unfolded occurrences N and unique nodes U
by kind, sharing fraction 1 − U/N for nonempty inputs, index bytes and peak process RSS. Report wall and CPU
for construction, updates, query, owner checks, replay and entire verification, including misses. Publish raw
pairs, paired median savings and tail latency. Measure fresh-variable scans and substitutions separately.

## Phase F · Decision by workload

Require zero omitted applicable occurrences on complete paths, zero unauthorized use and zero differences
in decisions, diagnostics and evidence replay. A filter with unexplained misses stays disabled. Zero observed
misses alone cannot establish completeness.

For each size and edit rate, estimate the first repetition count r where r × (scan cost per check − indexed
cost per check) exceeds extra build and cumulative update costs. Include key construction exactly once.
If per-check savings are nonpositive there is no amortization at that rate. Verify the crossover with measured
session totals at 1, 2, 4, … checks around it. Report no observed crossover if the tested range ends first.

Prefer a method only where end-to-end savings on real inputs repeat across sessions, the paired
95% bootstrap interval for median savings lies above zero and predeclared RSS and tail
limits hold. Retain scanning for small citation lists, one-off checks or inconclusive results. Consider exact
buckets for repeated whole facts and a separate tree for large generalization sets only where each pays.
Test their combined footprint and time before sharing infrastructure. Synthetic wins alone justify no adoption.

Start with immutable module segments shared read-only within a session and scope-local overlays discarded on exit.
Rebuild changed segments and invalidate dependents on edits, import, view, registration or policy changes.
Publish replacements atomically, isolate in-flight snapshots and recheck identity before consuming results.
Cap bytes per session including overlays and rebuild peaks. Evict derived segments or scan before exceeding
the cap. After separate approval, observe beside scans first, enable one measured use at a time, and on drift
disable retrieval, discard derived state and recheck from original declarations without the index.

**Open questions.** Which sites dominate real costs and admit a complete projection? Which relations justify
a shared representation? Set numeric memory and latency limits, sample sizes for tail estimates and workload
thresholds from the baseline before selection. Source audits, persistence under B07 and any implementation
or adoption decision remain open.
