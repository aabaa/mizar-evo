# Performance optimization roadmap

Canonical language: English. Planning inventory, not a second dispatch queue. The [top-level TODO Sequential Execution Plan](./todo.md#sequential-execution-plan) is the sole ordering authority; package rankings and earlier lane/VC53-E1 sequencing are historical inputs, not dispatch authorization. Phase 5a recovery requires independent review and owner authorization; Phase 5b ordinary development requires R0 and explicit GO. Owner-gated scope remains excluded. Audit base: `5593498e1d43240af96368732b2dfc93392f65a6` (2026-11-23). Findings are static observations, not measured speedups. Rows are work packages, not permission to dispatch unfrozen implementation contracts. Reconcile current local/in-flight work, verify each finding against current code and freeze a paired owner contract before dispatch. Existing owner tasks take precedence over duplicate work.

> Phase 4 owner-approved [Batch 19A decisions](spec_phase4_19a_decisions.md) supersede conflicting historical MVM/backend and sequencing targets. Reuse existing PERF contracts only after reconciliation in 19B. Measure real vertical source routes, dependency footprint versus total library size, cold/warm/edit, RSS, copy/compile/run/evidence costs. For independent SAT and proof-time Rust, start supervised subprocesses and separate startup/IPC/search/witness/check timings; preserve future resident workers/pools and Metis-like small-FOL evidence generation without enlarging TCB. Avoid speculative frameworks; optimize based on measurements. 19C investigates costly development-test targets without weakening tests. Existing release gates and the Phase 5a/5b boundary remain.

## Principles

- Preserve FOL semantics, acceptance policy, independent Kernel checking, canonical external outputs, diagnostics and provenance. No skipped trust checks, fabricated proof status, coverage changes or arbitrary new resource limits for speed.
- Reuse immutable producer results; do not replay upstream computation merely to cross a process-local owner boundary. Disk/untrusted payloads require validated context and structural/semantic authority as appropriate.
- Measure before and after on identical workloads; distinguish cold/warm/edit, test compile/run and product runtime. Record results outside doc; no numeric speed gate before baselines. Preserve active test obligations and [local verification](ci_receipt_model.md#local-development).
- Package dependencies below describe readiness, not a second execution order. B (structural debt) informs dependent implementation; C (Step 6/7 integration) follows actual producers, with C05 coordinated with C01/C03. D/E remain measured optimization work. Use the top-level Sequential Execution Plan for dispatch and the Phase 5a/5b boundary for authorization.

## Existing work to reuse

| Existing owner work | Treatment |
|---|---|
| `VELOCITY-LARGE-FILE-SPLIT`, `VELOCITY-GENERIC-SOURCE-TRANSPORT`, `VELOCITY-ELEMENT-RULE-TRANSPORT`, `QUALITY-METAMORPHIC-GUARD` | Preserve completed scope; actual compilation targets, generic corpus and reusable fixtures are residual work. |
| Driver tasks 53/57/60/63/68/72/76/84/93/97/101 | Retain completed replay handoffs; B01 changes storage mechanism, not semantic completion. |
| Build 24/28, Driver 16, Test 14, Cache 20/24, Proof 17/21, VC 20/26 | Reuse equivalence and fingerprint contracts; C01/C03 extend real execution. |
| `ATPK-INSTANCE-FINDER`, `ATPK-KERNEL-EQUALITY-INSTANCES`, `ATPK-PREMISE-RANKING`, `ATPK-BENCHMARK` | Existing Step 7 owns backend integration and success-rate evaluation; D03 is an early design/integration priority, D04/D05/D07 address distinct measured or architectural residuals. Do not duplicate existing producers. |
| Lexer benchmark, Frontend 27, Checker 14/16/17/23/25, Core seed memoization and normalized type interning | Extend implemented baseline; do not restart. |

## Work packages

| ID | Primary owner | Scope | Dependencies / readiness | Acceptance intent |
|---|---|---|---|---|
| PERF-A01 | mizar-test | Baseline development and product performance | Current sealed revision; re-measure relevant producer changes | Cargo timings: clean/no-change/test edit/owner edit; separate compile/link/run/Clippy; opt-in phase counters and RSS for supported native routes. |
| PERF-A02 | mizar-test | Split actual test compilation targets | Owner early-start; measured documentation family | Independently selectable `doc_profiles`; preserve private owner checks, assertions and inventory; compare focused/full costs and target reuse. |
| PERF-A03 | mizar-test | Generic data-driven corpus runner and admission | A01 | Use real owner/Driver stages, explicit capabilities and shared assertions; retire fixture-ID routing only when genuine generic route exists; preserve failure and coverage. |
| PERF-A04 | mizar-test | Shared test fixtures, plan and mutations | A01; A03 where applicable | Share immutable plans and fixture bases; isolate mutations; index doc headings, separate policy checks when useful; bounded parallel corpus execution and stable reports. |
| PERF-A05 | mizar-test | Local feedback and Cargo tuning | A01, A02 | Measure debug info, linker, target reuse, scoped Clippy/test selection and repeated full-corpus determinism/mutation costs. Propose frequency changes only with preserved detection capability and owner approval of receipt/full-test policy; keep affected checks mandatory. |
| PERF-A06 | mizar-test | Component scaling and end-to-end baseline benchmarks | A01 measurement method; each genuine supported route | P0: geometric component workloads and small genuine end-to-end source-to-artifact benchmarks before relevant optimizations; separate phase/cold timings and memory/clone/call counts. Measure D07 search/generation/conversion/checking and proof bytes when available. Extend existing Criterion; unavailable routes remain explicit gaps, not fabricated coverage. |
| PERF-A07 | mizar-test | Storage and retrieval comparative benchmarks | A01/A06 measurement method; B07 candidate interfaces; baseline may precede B07 | P0: compare JSON, compressed JSON, ordinary binary, interned/DAG binary, indexed/mapped variants and selective compression; quantify total bytes including indexes, peak RSS/PSS, cold/warm import, build/update, retrieval latency/throughput and proof outcomes. Separate supported genuine paths from synthetic microbenchmarks. |
| PERF-A08 | mizar-test | Declarative statement inference benchmark | A01/A06 method; genuine supported routes | P0, benchmark first: profile actual statement/VC workloads and proof-context changes; compare existing discharge, local algorithms, isolated/persistent backend, internal prover prototypes and evidence replay on identical allowed premises. Measure latency distribution, costs per phase, accepted success, failed attempts, memory and end-to-end throughput; no artificial acceptance. |
| PERF-B01 | mizar-driver | Replace routine source replay in IR storage | A01 | Inventory genuine theorem/algorithm paths; owner structural codecs or process-local sealed payloads; migrate by stage; count producer calls on normal encode/get. |
| PERF-B02 | mizar-ir | Share resident and decoded immutable IR | A01, B01 interface design | Avoid repeated hash/decode of immutable in-process bytes; exact schema/type/context/decoder identity; single-flight as safe; bounded active residency. |
| PERF-B03 | mizar-resolve | Real indexes and scope lookup | A01 | Replace insertion sorts and linear Symbol/Label/Definition/Registration/etc queries; index bindings and omitted witnesses; preserve duplicate, shadowing and recovery rules. For M-ALIAS, compare Checker `ModuleTypes::binding_type` scans, nodes visited and median release `check_module_references` time against equivalent builtin types as arena size and type references vary. Preserve declaration-site and use-site bindings. |
| PERF-B04 | mizar-checker | DAG-preserving type canonicalization | A01 | Replace recursively owned StructuralTypeKey expansion with canonical child identities, deterministic order and collision-safe equality; preserve source/status merge; shared-subtype scaling. |
| PERF-B05 | mizar-checker | Share typed arena, contexts and handoffs | A01; B04 as applicable | Persistent context deltas, indexed BindingEnv, immutable side tables; avoid clone/reinstall and upstream recomputation without weakening owner checks. |
| PERF-B06 | mizar-core | Shared IR and lowering indexes | A01; B05 as applicable | Index TypedNodeId/TermId/FormulaId/references; preserve seed memoization; measure and reduce existing table clones, re-indexing and repeated lowering validation; evaluate Term/Formula hash-consing with semantic context and separate provenance. Measure Algorithm ProgramContext clones, branch-join precision and VC size growth; coordinate VC owner, preserve old-state and path semantics. [SRC-07/TR-06 follow-up](https://github.com/aabaa/mizar-evo-formal/pull/49#issuecomment-7273504844): distinguish unfolded versus unique formula nodes, substitution/context cost and occurrence coverage; coordinate EXEC-01/03/05 and C03/C04/C05 for measured shared-continuation, DAG and incremental VC generation with exact old-state/capture-avoidance and provenance/refinement. No guarantee of polynomial growth or new dispatch condition. |
| PERF-B07 | mizar-artifact | Integrated persistent knowledge and retrieval architecture | review before affected structural implementation; A07 baseline as available | P0: compare ATP/ITP research and source implementations, choose shared semantic identity, module/package layout, canonical binary public format, static/dynamic indexes, validation and migration boundaries; review before B01/B02/B04/B06 persistence contracts. Design only; no schema or trust change here. |
| PERF-B08 | mizar-core | Term Bank and retrieval primitives | B07 reviewed design, B04/B06 interfaces, A07 baseline | P0: share canonical typed nodes and occurrence references; distinguish exact/variant, generalization, instance, unification and subterm relations; prototype discrimination/fingerprint/substitution/path/code-tree alternatives as workload warrants; verify against exhaustive reference with binders, type/context and visibility checks. B04/B06 own existing arena implementation, not duplicate banks. |
| PERF-C01 | mizar-build | Actual worker execution and event-driven DAG | A01, B02, Step 6 | Bounded concurrent workers, ready queue, no artificial batch barrier; preserve dependency/resource/cancellation and canonical commits; prove actual overlap and measure module/VC scaling with C05. |
| PERF-C02 | mizar-ir | Last-use collection and memory budgets | B02, C01 lifecycle design | Scheduler-aware retain/release, snapshot indexes, blob refcounts; shorten Publisher/Storage lock-held hashing and collection; bounded resident/encoded memory, disk spill as needed; protect LSP/commit owners. |
| PERF-C03 | mizar-driver | Module and VC incremental reuse | A01, Step 6/7 accepted producers; C04 shared design | Module then declaration/VC reuse; integrate ProofReuseValidator and RebuildTriggerEvaluator where current-callsite review confirms gaps; unchanged inputs avoid ATP; kernel skip only with reviewed trusted acceptance contract, otherwise replay witness; D07 certificate reuse binds the exact justified inputs and checker profile. Distinguish contract, definition and execution dependencies; reuse callers only when contracts and accepted guarantees remain valid, and measure local edits. |
| PERF-C04 | mizar-cache | Precise dependency and session reuse | A01, B03; shared C03/C04 design | Interface vs implementation and negative lookup/registration dependencies; integrate rebuild decisions, narrow frontend keys, reverse edges; verify/read immutable artifacts once per snapshot; VC slice index/shared fingerprints with VC owner; reuse import-scoped views with D01; coordinate D07 proof-cache identity and invalidation. |
| PERF-C05 | mizar-test | Incremental and parallel verification benchmarks | A06; corresponding C01/C03/C04 producer availability, not all packages complete | P0: establish cold/warm/edit and worker-count baselines as each real route becomes available; quantify module/VC reuse, ATP/Kernel work avoided, dependency invalidation, actual concurrency, RSS and equivalence, including D07 replay and retained proof bytes when available. Grow workload geometrically; do not defer to E04. |
| PERF-C06 | mizar-cache | Persistent library indexes and scoped consumer integration | B07, B08 relevant interfaces, E03 section reader as needed; B03/C04/D01/D02/D03/D05 owner slices | P0: immutable per-module index segments and dynamic local overlays, FQN/label/prefix/type/symbol and structural retrieval, origin filtering and dependency invalidation; no cloned global graph per import. Integrate LSP/doc/ATP/Checker consumers through their existing owners; rank separately from exact retrieval; optional natural-language search is P2, advisory and regenerable. |
| PERF-D01 | mizar-checker | Cluster and overload search | A01, B03, B04 for implementation; early design independent of them | Index trigger/registration ID and type facts; replace repeated full-rule scans with worklist saturation; measure import-scoped view construction, filtering, cloning, reuse and invalidation with C04; site grouping, viability filters and context-safe specificity reuse; preserve traces, ambiguity and termination. Evaluate state-versioned type facts, safe cross-VC context reuse and reduction in solver obligations; preserve visibility and proof evidence. |
| PERF-D02 | mizar-checker | Template and reduction reuse | A01, B04, B06 for implementation; genuine producers; early design before generalization | Assess sharing scope; separate use-site identity from semantic instantiation keys (template, actuals, relevant environment); share instantiated signatures across sites/modules only under equivalent dependencies and keep occurrence provenance separate. Design rule indexes, rewrite strategy, normalization and termination before extending Reduction; measure safe memoization, no eager global expansion. Measure evidence-backed symbolic reduction on array/word workloads when genuine producers exist; respect the specified decreasing order and guard evidence. |
| PERF-D03 | mizar-atp | Evidence-driven ground instance search | early design; A01 and genuine Step 7 producers for implementation | P0 design/integration: inventory actual Vampire substitution/inference extraction, exploit validated advisory information where available; avoid blind Cartesian enumeration, repeated SAT and redundant equality instances; consider incremental untrusted SAT screening; deterministic bounded fallback; independent Kernel validation. |
| PERF-D04 | mizar-kernel | Formula and SAT processing | A01; D03/D07 interfaces as applicable | Early design for equality generation and formula/Tseitin sharing; measure equality density, repeated formula nodes and SAT cost, reduce formula cloning/reconstruction/reserialization across ATP/Kernel boundaries without sharing trust authority. Kernel 32 remains pending/trigger-based until a pinned `batsat` version change; certificate redesign belongs to D07. |
| PERF-D05 | mizar-atp | Backend and portfolio scheduling | C01, Step 7 | Bounded concurrent processes, load balancing and shared resource budgets; safe preparation reuse, deterministic selection; measure success rate and time, retain ranking and re-proving tasks. Measure premise ranking scans; evaluate symbol-set/frequency precomputation and inverted indexes scoped to the actual candidate pool; measure repeated process/version-probe overhead; coordinate persistent sessions with SMT-05. |
| PERF-D06 | mizar-proof | Template proof evidence reuse | early design before general Template proof mechanism; genuine template/Core/VC/evidence producers for implementation | Evaluate reuse of parametric proof evidence versus identical-instantiation cached evidence, binding/actual constraints, dependency and policy compatibility, witness identity and occurrence provenance. Revalidate substituted evidence at the independent Kernel; no automatic transfer of acceptance between distinct instantiations. |
| [PERF-D07](./task_contracts/en/PERF-D07.md) | mizar-kernel | Untrusted SAT search and checked UNSAT certificates | early design before generalized Step 7; A01/A06 and D03/D04 inputs for evaluation | Owner direction: remove SAT search from the logical TCB; start with ordered-hint RUP (LRAT subset), exact FOL/CNF binding, independent checking and fail-closed admission. Measure coverage, generation/replay cost and certificate size; retain existing path until separately reviewed migration. If representative builds show that repeated CLI startup and waiting limit throughput, evaluate an isolated resident worker first ([measurements](sat_evaluation.md#local-comparison-including-imported-subsettrans)). Defer implementation until then. |
| PERF-D08 | mizar-proof | Inference strategy and dispatcher design | A08 initial results; B07/B08 interfaces as available; coordinate D03–D07, SMT-01/03/05 | P0 design: automatic default, optional explicit strategy selection, measured bounded fallback, common candidate evidence boundary; compare local, embedded and external routes without changing proof acceptance or implicit premise scope. Choose implementation slices only after benchmark and review. |
| PERF-D09 | mizar-vc | Lightweight local inference and internal prover evaluation | A08 baseline, D08 design; B08 relevant retrieval primitives as needed | P0 comparison; implementation conditional: extend existing pre-ATP discharge with equality/congruence, indexed rewriting, propositional/Horn and bounded quantified inference; compare a small Metis-like first-order prover, not a new full ATP by default. ATP owns search adapters; Proof owns policy and Kernel owns evidence checking. |
| PERF-D10 | mizar-atp | Persistent and in-memory ATP interfaces | A08 baseline, D08 design; D05 and SMT-05 coordination | P0 comparison: isolated process, resident worker/IPC, shared-memory or library API where supported, translation reuse and context deltas. Investigate actual E/Vampire interfaces and licensing; measure isolation/reset/cancellation, startup, search and evidence overhead. SMT session implementation remains SMT-05; no assumed incremental ATP support. |
| PERF-D11 | mizar-proof | Algorithm-based programmable proof automation | A08 evidence, D08 design; genuine Algorithm/reflection/MVM and accepted evidence producers for implementation | P1 design: no independent tactic language; assess existing Algorithm/Template/reflected syntax and minimal justification/interface extension for guided inference and reusable proof algorithms. Compare explicit checked evidence and verified reflection; no arbitrary tactic runtime, untrusted status or privileged proof-state mutation. |
| PERF-D12 | mizar-proof | Fast checked evidence replay for statement verification | A08 replay baseline; C03/C04, D04/D07, E03/E05 as applicable | P0 design/measurement: separate discovery from rechecking; reuse validated evidence for exact obligation/context/policy, replay without re-running search where supported, measure reconstruction/check/IO separately. Coordinate existing reuse, witness and Kernel owners; no new acceptance authority or unconditional skip. |
| PERF-E01 | mizar-lexer | Lexical lookup and frontend token allocation | A01 | Index local declarations with activation positions; source spans where safe; batch contextual disambiguation; preserve multi-pass semantics unless equivalence shown. |
| PERF-E02 | mizar-parser | Parser checkpoints and lookup | A01 | Avoid cloning claimed-child/trivia state for speculation; delimiter indexes preserving recovery; measure nested formulas. |
| PERF-E03 | mizar-artifact | Canonical binary publication and internal storage migration | A01, B07 reviewed design, A07 comparison; B01/B02/B04/B06 interfaces as applicable | P0 design, measured staged implementation: binary as target for published semantic artifacts and persistent IR, JSON compatibility/export for tools. Compare fixed-width relative offsets, section directory, validated partial reads/mmap, portable versioned encodings, stable semantic hashes versus physical integrity, atomic manifests and migration. Retain existing JSON contracts until approved spec/schema migration; remove redundant JSON traversal meanwhile where justified. |
| PERF-E04 | mizar-test | Large-scale performance and AI feedback evaluation | A06; C05 for corresponding measurements | Extend early baselines to large libraries and sustained workloads; track RSS, allocation, replay, calls and optional agent cost (time/token/review overhead); no requirement to defer smaller benchmarks until this package. |
| PERF-E05 | mizar-artifact | Compact payloads and selective compression | B07, E03/B08 representation, A07 comparison | P0 structural compaction: string/symbol/namespace tables, numeric tags/hash bytes, source-range and dependency encoding, typed DAG references and shared interface payloads; P1 block compression of cold witnesses/traces/debug data where beneficial. Keep hot indexes directly accessible; measure cross-module/package sharing, file-count overhead and decompression costs; preserve evidence and source provenance. |

## Priority and sequencing exceptions

- PERF-A01 establishes the measurement method; A01's measurement ranking informs the top-level Sequential Execution Plan; A02 freezes its measured family in its dispatched contract. A06 begins as soon as its measurement method is ready, before the optimization it measures; it does not globally block A02 or genuine feature work. C05 starts with available native routes and follows C01/C03/C04 incrementally. E04 is only the later scaling/agent-cost extension.
- PERF-D03 (original PERF-13/14, historical highest priority): design with the relevant Phase B work and integrate with existing Step 7 as genuine inputs become ready; do not defer the search architecture until feature completion. Preserve the backend-free finder and treat backend data as advisory. Profile proof success as well as time.
- PERF-D01/D02/D04/D06/D07: review structural index, rewrite/instantiation, evidence and SAT designs before broadening their corresponding producers (D06 before general Template proofs; D07 before generalized Step 7 acceptance design). Design readiness does not depend on the later implementation prerequisites in the table. Implementation remains evidence- and producer-gated; D07 is a design/benchmark decision, not authorization to replace the current Kernel.
- Kernel Task 32 (original PERF-20) is pending, trigger-based work, neither active nor owner-parked. Re-entry requires a pinned `batsat` version change under the task-24 audit procedure. This inventory does not activate it or add a Step 7 gate.
- C03/C04: freeze the shared dependency and reuse contract first, then implement owner-specific slices (C04 dependency inputs before dependent C03 reuse, C03 consumers after those inputs). No cyclic implementation dependency. C05 can exercise each slice independently.
- Original priorities below are preserved as audit priorities, not dispatch gates. Structural and integration dependencies constrain affected implementation readiness; measured residuals inform the top-level plan. Investigations marked “design before implementation” concern the relevant implementation only. The top-level Sequential Execution Plan remains the sole ordering authority.

## Persistent knowledge storage and retrieval

Owner direction (2026-11-28): binary publication, size reduction and retrieval are one architecture workstream, not unrelated late optimizations. B07 establishes the design in the top-level Sequential Execution Plan; affected persistent representations must not be frozen independently before B07 review. No global stop for independent work. A07 establishes comparisons early and accompanies incremental implementation. A01 ranking informs that plan; implementation contracts are separately frozen.

- Research: inspect LEO-II/Leo-III (perfect sharing, occurrence/road-sign indexing, binders/explicit substitutions), E (Term Bank, discrimination/fingerprint/feature-vector indexes), Vampire (substitution/code trees), Lean (lazy discrimination indexes and compacted regions), Isabelle (nets), Agda (shared serialization), and Zipperposition where relevant. Record actual versions, source paths, licensing and applicability; no assumption that any algorithm wins or is directly transferable. Starting references: Theiß/Benzmüller, [Term Indexing for the LEO-II Prover](https://ceur-ws.org/Vol-212/03_Theiss.pdf); Schulz, [Fingerprint Indexing for Paramodulation and Rewriting](https://wwwlehre.dhbw-stuttgart.de/~sschulz/PAPERS/schulz_fp-index.pdf).
- Semantic representation: canonical typed Type/Term/Formula DAGs with binder-safe identity, free-variable/environment and template dependencies, collision-safe equality, separate occurrence/source/evidence IDs; exact sharing does not imply logical equivalence. Compare module-local immutable tables plus session sharing first, then package/global sharing without sacrificing independent compilation or stable incremental identities. Measure reverse occurrences and memoized structural features rather than storing large summaries indiscriminately.
- Retrieval: define query direction and completeness for exact, variant, generalization, instance, unification and subterm relations; distinguish complete candidate filters (no false negatives for supported relation) from heuristic premise ranking. Verify candidates with owner matching, guards, visibility, types, binding/occurs checks and accepted context; deterministic result ordering; never use index membership as proof. Compare exhaustive reference, query/update cost and total index bytes; no mandate to implement all trees.
- Physical storage: binary is the target, not a frozen codec. Compare ordinary binary versus compact ID/offset tables and mmap-capable sections; hot interface/index data separate from cold witnesses/traces/diagnostics. Preserve validated manifest reachability, content and semantic identity, portability, schema/version rejection, deterministic output, publication atomicity and independent Kernel acceptance. JSON export/compatibility remains available; no raw Rust heap dump, unsafe unchecked casts, or unvalidated external payloads. Section authentication must not silently weaken whole-publication checks; any trust/format migration needs separate approved contracts and EN/JA specification updates.
- Query architecture: static immutable library segments plus mutable local overlay; origin-scoped filtering without cloning the whole index; exact/prefix/range lookups, inverted symbol/type indexes, structural retrieval, reverse occurrences and forward/reverse dependencies. Reuse canonical semantic nodes across consumer queries. Optional full-text/vector search is advisory, not proof authority. Indexes are derived, versioned, rebuildable and bound to exact accepted publication; stale/malformed indexes fall back or fail closed according to owner contract.

| Existing work | Boundary with new work |
|---|---|
| B01/B02 | Existing replay elimination and immutable residency remain owners; adopt B07 representation/loader interface, not a second store. |
| B03/B04/B05/B06 | Existing resolver/type/core owners implement local indexing and sharing; B08 coordinates retrieval primitives and structural identity, no duplicate arenas. |
| C02/C03/C04 | Existing lifecycle, reuse and dependency owners; C06 implements persistent query indexes with those contracts, not new proof reuse authority. |
| D01/D02 | Checker owns cluster/overload/rewrite/template semantics; B08/C06 supply candidate retrieval, owner verifies applicability. |
| D03/D05 and ATPK-PREMISE-RANKING | ATP owns ground search and ranking; use B08/C06 retrieval where measured, keep existing Step 7 producer contracts. |
| E03/E05 | E03 owns format/loader/migration; E05 owns compaction and cold payload compression. E03 may ship minimal binary before optional compression; agree schema evolution before implementation. |
| A06/C05/E04 | A07 owns storage/retrieval comparisons; reuse existing benchmark harness and extend actual end-to-end/parallel workloads, not a duplicate harness. |

### Additional audit traceability

These new planning findings supplement (do not renumber) the 79 original audit findings. Earlier provisional STORE/INDEX/RET IDs are aliases for the following packages, not separate dispatch queues.

| Scope | Work packages |
|---|---|
| STORE-01/04 (binary layout, mapped/partial reads) | B07, E03 |
| STORE-02/03 (interning, persistent DAG) | B04, B06, B08, E05 |
| STORE-05 (cold payload compression) | E05 |
| STORE-BENCH / RET-10 (measurement) | A07 |
| INDEX-01/03 (names, types, visibility, dependencies) | B03, C04, C06 |
| INDEX-02 (structural retrieval) | B08, C06, D02 |
| INDEX-04/05 (premise and advisory text search) | C06, D05 |
| RET-01/03/07/08 (research, relations, static/dynamic, visibility) | B07, B08, C06 |
| RET-02/04/05/06 (bank and alternative indexes) | B06, B08, A07 |
| RET-09 (owner integration) | C06, D01, D02, D03, D05 |

## Declarative inference performance

Owner direction (2026-11-28): high verification throughput is a project requirement, without shifting routine search-control work to users. Keep declarative proof and automatic inference as the default; allow optional manual strategy selection and reusable proof algorithms through the existing Algorithm language, not a separate tactic language. A08 precedes architectural selection; D08–D12 are conditional design/evaluation work, not permission to change the grammar or trust model. Follow the top-level Sequential Execution Plan and preserve independent development-efficiency work.

- Baseline the actual pipeline, not a presumed external call for every statement: inventory VC pre-ATP discharge, backend-free finder, Proof routing, Kernel and genuine backend paths. Attribute source statement to all its VCs; count non-ATP and unsupported routes separately. Measure preparation/premise retrieval, encoding, process/IPC, initialization, solve, failed attempts, extraction/reconstruction, kernel checking and replay; cold/warm/edit and serial/parallel runs, p50/p95/p99 and accepted throughput, wall/CPU/RSS. Count backend reports separately from independently accepted proofs and keep timeouts/unknown/open/rejected distinct.
- Workloads: existing genuine Mizar-evo theorem/algorithm routes first; stratified real statement corpus (logic, equality, rewriting, typed/quantified facts, arithmetic and difficult cases), including invalid/unsupported controls. Investigate MML extraction of original local assumptions, cited premises, implicit type/registration facts and scope; record fidelity/unsupported cases, not a claim of Mizar-evo source compatibility. Compare matched allowed premise sets, budgets, seeds/versions and hardware; report original proof acceptance, success overlap and marginal coverage, latency including failed tiers. Synthetic cases supplement, never replace native measurements. No fixed success threshold before baseline.
- Compare existing isolated ATP/SMT, resident workers, supported direct APIs and lightweight internal inference on the same obligations. Review Metis/Isabelle, Lean grind and classic Mizar inference as references; distinguish search from evidence reconstruction. Prefer cheap exact lookup, congruence, indexed rewrite, propositional/Horn/E-matching candidates and measured bounded resolution before a full general-purpose internal ATP. Existing D01/D02 and B08/C06 supply retrieval and guards; no duplicated term banks or unchecked equality.
- D08 specifies automatic and explicit modes (internal, ATP, SMT, Algorithm as candidates), manual strict selection versus explicitly requested fallback, configuration scope/precedence, explainable routing, budget/cancellation and deterministic evidence selection as required by existing contracts. Selection changes search, not admissible premises or acceptance; unknown/timeout never proves false. A fixed sequential cascade is not mandated: measure wasted pre-processing, difficult-goal regressions, routing and parallel alternatives. No exact syntax is adopted here; existing by clauses remain valid.
- D10 separates reusable declarations/translation from search state; test changed goals, local assumptions, import/context versions, push/pop/reset, cancellation/crash and cross-query isolation. No solver-state reuse without an explicit valid context contract. SMT-05 retains incremental SMT ownership; D05 retains process/portfolio scheduling.
- D11 treats Algorithm as the programmable automation mechanism. Inventory existing reflected syntax, MVM/termination and computation admission; compare proof-evidence-producing algorithms and verified reflection, with scoped read-only goal/premise inputs, output validation, failure/resource behavior and reproducibility. Any new proof-facing syntax/API is a separately reviewed minimal generic extension; no dedicated tactic language or unverified metaprogram privilege.
- D12 uses existing C03/C04 dependency identity, Proof acceptance, Kernel checking and E03/E05 storage: exact-context evidence replay can avoid search, but reuse must not conflate formula equality with proof validity or bypass an unfulfilled checking obligation. Benchmark first discovery separately from recheck. Preserve current policy, witnesses and cache invalidation.

| Provisional finding | Work packages |
|---|---|
| INFER-01/02 (statement profile and cost separation) | A08 |
| INFER-03/04 (Metis-like/local inference comparison) | D09, A08, B08, D01/D02/D04 |
| INFER-05/06 (resident/embedded backends, context reuse) | D10, D05, SMT-05, C04 |
| INFER-07 (automatic/manual dispatcher) | D08 |
| INFER-08 (evidence storage/replay) | D12, C03/C04, D07, E03/E05 |
| INFER-09/10 (guided justification, Algorithm automation) | D08, D11 |

ATPK-BENCHMARK retains its distinct theorem re-proving and premise-selection conditions. A08 measures the actual fine-grained checking workload; share harnesses and source slices where possible, do not wait for complete MML migration or all new engines. The existing backend-free finder, guarded backend extraction, theory mappings and evidence checkers retain their owner contracts. D08 depends on initial A08 measurements, not completion of hypothetical D09–D12 implementations; A08 is extended as candidate implementations become available.

## Source audit anchors

- A: `crates/mizar-test/src/runner.rs`, `runner/type_elaboration/admission.rs`, `tests/metadata.rs`, `tests/lint_policy.rs`; Lexer/Frontend Criterion targets; AGENTS.md identifies the library-test compilation bottleneck.
- B: `mizar-driver/src/frontend_adapter/{checking,core,vc,candidate}.rs` replay codecs; `mizar-ir/src/storage.rs` in-memory blobs/repeated decode; `mizar-resolve/src/{env,names}.rs`; `mizar-checker/src/{type_checker,binding_env,source_context,source_overload}.rs`; `mizar-core/src/elaborator.rs`.
- C: `mizar-build/src/scheduler.rs` synchronous advance and repeated ready scans; `mizar-driver/src/driver.rs` Source/Frontend cache; `mizar-cache/src/{cache_store,proof_reuse,dependency_fingerprint}.rs`; `mizar-vc/src/dependency_slice.rs`. Reuse validator/trigger integration needs current-callsite verification; code-search misses alone are not proof of absence.
- D: checker registration/overload/template paths, ATP instance finder, Kernel formula/SAT processing. Reconfirm earlier audit findings; advisory substitution coverage, equality density and reduction sharing are open measurements.
- Persistent storage/retrieval audit (main `22d63fd0673b9b00e589ef4c363f67ca350277ec`): `mizar-artifact/src/{store,module_summary,verified_artifact}.rs` canonical JSON and repeated rendered metadata; `mizar-cache/src/cluster_db.rs` import-scoped filter/clone/sort; `mizar-lsp/src/completion.rs` repeated summary/shape lookup; `mizar-doc/src/doc_build.rs` full artifact read for index construction. Reconfirm actual routes before edits; these are static findings, not measured bottlenecks.
- E: `mizar-lexer/src/lexical_environment.rs`, `mizar-frontend/src/lexing.rs`, `mizar-parser/src/module.rs`, `mizar-artifact/src/store.rs`. Existing benchmark edits rerun the full frontend, not actual incremental reuse.

- Inference baseline anchors: `doc/design/mizar-vc/en/discharge.md` (pre-ATP discharge), `mizar-atp/en/{backend,portfolio,instance_finder}.md` under design, architecture 07/10, existing ATPK-BENCHMARK and SMT-05 scopes; re-audit real production call sites and distinguish specification from implementation before measurement.

## Algorithm execution performance (owner direction 2026-11-30)

[EXEC-05](./task_contracts/en/EXEC-05.md) defines matched Coq/Rocq, Lean and Rust comparison planning, reusing A01/A06/E04 and MVM-R8; no new benchmark harness or release-speed gate. [EXEC-01](./task_contracts/en/EXEC-01.md)/[EXEC-02](./task_contracts/en/EXEC-02.md) inform the existing runtime representation/format decisions; [EXEC-03](./task_contracts/en/EXEC-03.md)/[EXEC-04](./task_contracts/en/EXEC-04.md) plan measured optimization and native extraction. Distinguish compiler/verification, loader, execution and proof admission/replay. Plan early, measure only supported genuine routes. Preserve current dispatch sequencing.


## Benchmark and exit policy

A01 measures the development/runtime baseline; A06 supplies component and genuine end-to-end baselines; C05 measures actual incremental/parallel execution; E04 expands scale. Start with small supported source profiles; add geometric workloads for indexes, shared types, clusters, templates, ground instances and scheduler DAGs. Grow real source-to-artifact workloads only with genuine producers. Measure wall/CPU time, peak RSS, allocation/clone counts, replay, ATP/kernel/SAT calls, cache reasons, I/O and actual task overlap. Measure accepted/rejected inputs; changes to trust boundaries need separate reviewed contracts. Benchmark success grants no semantic coverage.

Per-slice workload series reuse PERF instruments with fresh revision, host and toolchain records. Aggregate proof/inference, Algorithm VC, emitted Rust, compilation, IPC, run, copy, evidence, cancellation and reuse samples. Keep failures, tails and missing data visible. Reject toy, interpreter or older-revision timings as current baselines.

### Cross-system performance evaluation (owner direction 2026-12-16)

Reuse EXEC-05, PERF-A06/A08/C05/E04 and D12. Distinguish four comparison
tracks:

- Kernel replay of already generated, independently checkable evidence.
- Frontend/elaboration, holding search fixed or excluding it where supported.
- First proof discovery (ATP/SMT/SAT or tactics) with equivalent goals,
  allowed premises and matched resource budgets.
- Idiomatic source-to-accepted-artifact builds, including automation.

Never compare one system's first search with another's replay as a
verification-speed result. Measure first discovery and dependency-valid
evidence reuse separately, preserving trust and checking obligations.
For replay, include official Lean and representative high-performance
independent Lean kernels where compatible; disclose acceptance scope,
export format, import/I/O, parallelism and timing units.

Match hardware, resources and mathematical semantics; pin and report
tool versions. Report coverage, refusals, failures and timeouts alongside
costs. Record phase wall/CPU time (including external solvers), peak RSS,
evidence bytes and cold/warm/edit conditions. For proof productivity,
record source tokens and, where applicable, AI generation tokens/time/cost
and accepted proofs per fixed budget.

For Algorithm execution, follow EXEC-05's matched native Rust/Lean
comparisons; at least 90% of hand-written Rust throughput on representative
matched workloads is an aspirational research target, not a universal
promise or release gate. This direction adds no work package, dispatch,
implementation mandate, numeric release threshold or change to current
release priority.

### Cargo workspace freshness

For S-SCALE, put the [Driver CLI](../../crates/mizar-driver/tests/cli.rs)
`SubsetTrans` example in each of `n` independent members of a virtual workspace.
Compare locked offline `verify --workspace` with `verify --package NAME` at
each size. Pair ordinary and instrumented runs. Require identical ordered
decisions and unchanged inputs. Keep the stale-input rejection tests.

Exclude initial loading. For `k` selected members the current successful path
checks inputs twice around each proof and once after staging each member.
Use these baseline counts to check the timing probes.

| Recheck | Metadata calls | Package scans | Manifest and lock reads | Source reads |
|---|---:|---:|---:|---:|
| Around proofs, excluding graphs | 2k | 2kn | 6k | 0 |
| After staging, excluding graphs | k | kn | 3k(k+1) | k² |
| [Graph checks](../../crates/mizar-resolve/src/imports/interface.rs) across both, g = 2k + k(k+1)/2 | 0 | 0 | 3g | g |

Time the [Cargo metadata](../../crates/mizar-build/src/planner.rs) subprocess
through output collection, including its own I/O. Separately time JSON decoding
and local filesystem calls for discovery, path checks and reads. Count graph
I/O once. Report the remainder, including hashing and policy validation.

To isolate compiler discovery, start each run with the same external
`CARGO_TARGET_DIR` path either absent or present and empty. Trace `rustc`
launches separately from timings. Check whether Cargo writes and reuses
`.rustc_info.json` and repeat with `CARGO_CACHE_RUSTC_INFO=0` as a control.
Keep all `3k` locked offline metadata queries during revalidation.

In both directory states, select one member and temporarily change an
unselected sibling's Mizar edition for a single metadata query. Restore the
manifest before returning Cargo's output. Test each side of proof evaluation
and the final staging check separately. Require stale-input failure without
reported sequents even though the files on disk match the original capture.

### Development test costs

For a performance experiment only, use existing `mizar-test` work packages
PERF-A01/A02/A04/A05. Recheck the current tree
after the [solver preflight](ci_receipt_model.md#solver-preflight) and
authorized regression repair. The [A01 collector](../../tests/perf_baseline.py)
measures build and binary costs, excluding doctests. Measure ordinary
unfiltered full runs separately.

1. Profile `cargo test -p mizar-test --lib` and both `lint_policy` targets.
   Rank families and individual cases using listed exact names and warm
   binaries. Check counts and exits. Validate any gain on normal threaded
   runs. Isolated timings do not add up to wall time.
2. In slow library families distinguish setup, solver work and assertions.
   Reuse only equivalent immutable input construction. Clone before mutations,
   rebuild changed snapshots, keep independent oracles and all negative,
   policy, determinism and clean/parallel/incremental comparisons.
3. Time document reads, heading resolution, migration checks and contract
   fan-out separately. Try scanning each eligible document once for both
   contract paths. Preserve literal substring semantics, per-document
   deduplication, exclusions and every violation. Compare on malformed,
   duplicate, stale and mutated inputs. Keep caches local to one immutable
   invocation and retain both package targets.
4. For edit cost only, compare a measured family split with `doc_profiles`
   as precedent. Require a reviewed one-to-one case mapping, identical
   assertions, outputs, ignored inventory and ordinary full selection.
   Reconcile changed qualified names against the reviewed baseline.
   Keep feedback profiles local.

Change one factor at a time in isolated matched runs. Repeat each arm at
least three times, alternating order. Retain raw logs, host/load, pins,
features, concurrency, cold compile, warm execution, identical edit/restore,
CPU, wall time, peak RSS and inventory outside `doc/`. Compare medians and
ranges. Reject lost coverage, changed failure detection or resource regressions.
Keep existing paths when the gain is within run variation. Follow
[Verification Cadence](autonomous_crate_development.md#verification-cadence)
for changes to test selection or policy.

#### ATP capture and CLI watch under contention (2026-12-19)

[Owner P1](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7857227996) tracks two first failures.
**A common cause remains unconfirmed.** Times below are JST on December 19.
Command windows show overlap on dev-linux1. They do not identify which task
was waiting at the failing instruction.

##### ATP capture · [#175](https://github.com/aabaa/mizar-evo/pull/175#pullrequestreview-6420215273)

At `23427dcb` (tree `3572cf05`), the traced full run at 03:47:59–03:50:46
stopped with 324 passed, one failure and two ignored. In
[the pipe test](https://github.com/aabaa/mizar-evo/blob/23427dcbf3dc6cdbc778569eb1772fd65eeaea9e/crates/mizar-atp/src/backend/tests.rs#L657-L695)
the 500 ms assertion covers input preparation, spawn, child completion and
both capture joins. Script creation precedes timing. The shell exited
successfully while its background sleep held the pipes. The trace lacks
timestamps. The assertion failed before checks for reaping, incomplete
capture and rejection of proof evidence. This measures more than the two
20 ms join allowances and says nothing about exhaustion of a solver budget.

After failure, host I/O pressure (`some avg10`) was 53.61%. Four small
write, fsync and chmod probes took 2.69–6.59 s on /data and 0.038–0.066 ms
on tmpfs. The [stdin staging path](../../crates/mizar-atp/src/backend.rs)
flushes without fsync. Moving **both** temporary files and trace output
to tmpfs confounds their effects. After a separate package build passed,
the original workspace binary passed alone in 0.06 s. The 03:53:29 full
run passed 6,438 with three ignored, all 92 harness hashes unchanged.
Both full runs overlapped the #189 baseline and #190 full runs.

[Earlier #178](https://github.com/aabaa/mizar-evo/pull/178#pullrequestreview-6407458590)
used a different [30 ms mock](https://github.com/aabaa/mizar-evo/blob/29675a1896ad3e5c88822b8f2871c6d7c4b7c0eb/crates/mizar-atp/src/backend/smt_model/tests.rs#L680-L771).
SIGKILL during the version probe bypassed the batch. A fresh isolated probe
succeeded and only the isolated solve recorded a PID. A solve killed before
logging can also leave one of two expected PIDs. In the [#180 measurements](https://github.com/aabaa/mizar-evo/pull/180),
the old #178 binary passed all 20 solo trials each with and without tracing.
With four busy peers on one CPU it passed 20 untraced and zero of 20 traced
(first probe killed in 15). These results precede the fixture change in
`685c7bc9`. The [#178 integration check](https://github.com/aabaa/mizar-evo/pull/178#pullrequestreview-6420215831)
remains separate.

##### CLI watch · [#179](https://github.com/aabaa/mizar-evo/pull/179)

At `b7991d79` (tree `7dc4c08a`), the 03:39:30–03:43:55 CLI run passed
46 of 47. The [watch test](https://github.com/aabaa/mizar-evo/blob/b7991d79d56be6eed21fb949e4d27c9c3ef917a5/crates/mizar-driver/tests/cli.rs#L2524-L2599)
expected success at line 2544. Cargo metadata reported neither a package
nor a workspace in `math/Cargo.toml`. The log lacks the file bytes and
report index. The run overlapped work in #175, #189 (two lanes) and #190,
with five command streams including itself at 03:40. The two
failing command windows were disjoint. At 04:34:12, after the overlapping
commands ended, the exact test passed in 6.26 s. The CLI suite passed all
47 in 99.52 s versus 260.35 s initially. The unchanged tree then passed
6,438 with three ignored in a separate full run.

##### Matched runs

On Linux 6.8.0-155 (24 logical CPUs, Rust/Cargo 1.99.1), each saved
harness ran from its crate with `--exact` and the corresponding test name.

- `backend::tests::descendant_held_output_pipe_returns_bounded_incomplete_and_never_proves`
- `cargo_watch_rechecks_changed_inputs`

The ATP binary matches the failed full run. The initial CLI harness now
invokes the same tree's workspace build of `cargo-mizar`, so executable
identity with the first failure is unverified. Both crate subtrees match
`9c95b8be`. Five ATP and three CLI rounds alternated forward and reverse
order without tracing. Each row ran one fresh process per round except
four concurrent copies (20 ATP and 12 CLI processes). **All 55 ATP and
30 CLI executions in this matrix passed.** Times are median process wall
times [min–max] including setup, at 10 ms resolution. Pressure columns
give median host I/O and CPU stall percentages from changes in Linux
PSI `some total` per group window.

| Condition | ATP ms | ATP I/O, CPU % | CLI s | CLI I/O, CPU % |
|---|---:|---:|---:|---:|
| /data | 50 [50–60] | 0, 0.11 | 11.79 [11.23–16.85] | 0.35, 0.92 |
| /data × 4 | 50 [50–60] | 0, 0.91 | 17.92 [15.60–22.12] | 0.14, 1.28 |
| tmpfs | 50 [50–60] | 0, 0.07 | 10.25 [9.05–18.63] | 2.00, 0.51 |
| tmpfs + writer | 50 [50–60] | 0.18, 0.67 | 9.36 [9.16–19.03] | 0.61, 0.48 |
| /data + writer | 50 [50–60] | 0.23, 0.37 | 13.83 [9.40–18.63] | 0.32, 0.90 |
| /data, pinned | 50 [50–60] | 0, 0.19 | 15.91 [8.75–17.75] | 0.16, 1.96 |
| Pinned + 2 | 70 [70–80] | 0, 9.76 | 37.74 [31.56–45.19] | 0.42, 8.00 |
| Pinned + 12 | 160 [130–240] | 0, 8.99 | — | — |

Only `TMPDIR` moved between ext4 and tmpfs. The writer overwrote 4 KiB
on /data, called fdatasync and slept 5 ms per cycle. Pinning placed the
test and its children on CPU 23 with the indicated number of busy `yes`
processes there. CPU contention lengthened both tests. Four copies
increased CLI median time. Writer and control ranges overlap. Background
I/O varied even with tmpfs. These windows cannot establish the same
I/O conditions as #175, assign stalls to a test or estimate full-suite risk.

##### Reproductions under controlled delays

**ATP.** With strace 6.8 following process and file operations, the
pinned test passed three times each alone, with 12 peers, and with
12 peers plus the tracer pinned too. Lowering the test and its children
to nice 19 changed the outcome. Alone it still passed three times each
with and without tracing. With 12 normal-priority peers, all three trials
in each group failed at line 675. Without tracing, the last sampled
`/proc` schedstat for each failing test thread showed 3.90–4.10 s of
cumulative runnable delay over its lifetime. With tracing, private input
directory creation to script exec alone took 2.54–3.39 s. Scheduling
delay can exhaust the bound before capture joins. No comparable priority
or phase timing was recorded for #175.

**CLI.** [Fixture writes](../../crates/mizar-driver/tests/cli.rs) truncate
in place. [Watch](../../crates/mizar-driver/src/bin/cargo-mizar.rs)
compares observations before and after checking. Two equal metadata
errors can therefore consume a report. After the sibling edit, attach
strace only to the test thread. Delay its fourth subsequent write
(`inject=write:delay_enter=800ms:when=4`) to widen the interval between
truncating and restoring the manifest after the expected policy refusal.
All three traced controls passed. All three delayed trials exposed size
zero and reproduced line 2544 and the original JSON error after path
normalization. A broken pipe followed the assertion when the reader
closed. This shows a sufficient race window, without attributing that
window to disk or CPU contention in #179.

For a separate test PR, consider atomic replacement for the two complete
manifest edits while retaining the intentional missing lock, all reports
and stale-result checks. For ATP, first record staging, spawn, child
exit and join timings on recurrence. Preserve the bound, incomplete-output
rejection, product limits, isolated fallback and child reaping.

## Audit traceability

All 80 original audit rows are retained as 79 unique findings; the two PERF-06 rows are merged because sharing scope and use-site-dependent keys concern the same instantiation identity. PERF-07 signature sharing and PERF-12 proof evidence remain distinct. IDs in the first column are historical audit IDs, not dispatchable packages; cross-package references indicate shared responsibility. Original priorities are retained even where implementation is producer-gated.

| Original ID | Finding | Original priority | Work packages |
|---|---|---|---|
| PERF-01 | Registration trigger/ID lookup | high | PERF-D01, PERF-B03 |
| PERF-02 | Repeated full-rule cluster closure | high | PERF-D01 |
| PERF-03 | Type fact lookup | high | PERF-D01 |
| PERF-04 | All-pairs overload comparison | high | PERF-D01 |
| PERF-05 | Import-scoped view construction | investigate | PERF-D01, PERF-C04 |
| PERF-06 | Instantiation key/use-site dependence and sharing scope (merged two rows) | high + investigate | PERF-D02 |
| PERF-07 | Instantiated signature sharing | high | PERF-D02 |
| PERF-08 | CoreTerm structural deduplication | high | PERF-B06 |
| PERF-09 | CoreFormula structural deduplication | high | PERF-B06 |
| PERF-10 | Elaborator table cloning/re-indexing | medium–high | PERF-B06, PERF-B05 |
| PERF-11 | Reduction implementation strategy | design before implementation | PERF-D02 |
| PERF-12 | Template proof evidence across instantiations | design before implementation | PERF-D06 |
| PERF-13 | Ground instance Cartesian search and repeated SAT | highest | PERF-D03 |
| PERF-14 | Vampire substitution/inference information | highest | PERF-D03 |
| PERF-15 | Combinatorial equality axioms | high | PERF-D03, PERF-D04 |
| PERF-16 | Kernel SAT re-search | high / design change | PERF-D07, PERF-D04 |
| PERF-17 | Tseitin duplicate subformulas | high | PERF-D04 |
| PERF-18 | Formula cloning/reconstruction/reserialization | medium–high | PERF-D04, PERF-B06, PERF-E03 |
| PERF-19 | Sequential ATP portfolio | medium–high | PERF-D05 |
| PERF-20 | Kernel SAT search step budget | high | PERF-D04, PERF-D07, Kernel 32 |
| INC-01 | Large-scale incremental verification benchmark | P0 | PERF-C05, PERF-E04 |
| INC-02 | Proof reuse Driver integration | P0 | PERF-C03 |
| INC-03 | Verified module reuse | P0 | PERF-C03 |
| INC-04 | RebuildTrigger execution integration | P0 | PERF-C03, PERF-C04 |
| INC-05 | Local module dependencies | P1 | PERF-C04 |
| INC-06 | Session artifact sharing | P1 | PERF-C04 |
| INC-07 | Shared VC fingerprint memoization | P1 | PERF-C04 |
| INC-08 | VC dependency lookup index | P1 | PERF-C04 |
| INC-09 | Artifact serialization/hash deduplication | P2 | PERF-E03 |
| INC-10 | Evaluate binary internal cache | P3 | PERF-E03 |
| IR-01 | Eliminate replay on IR save | P0 | PERF-B01 |
| IR-02 | Direct IR serialization/rehydration | P0 | PERF-B01 |
| IR-03 | Share decoded blobs | P0 | PERF-B02 |
| IR-04 | Active IR residency | P1 | PERF-B02 |
| IR-05 | Last-use release integration | P1 | PERF-C02 |
| IR-06 | Blob refcounts/snapshot index | P1 | PERF-C02 |
| IR-07 | Budget-based disk spill | P2 | PERF-C02 |
| IR-08 | Term/formula hash-consing evaluation | P1 | PERF-B06 |
| IR-09 | IR clone/allocation measurement | P1 | PERF-A06, PERF-E04 |
| PAR-01 | Actual worker pool | P0 | PERF-C01 |
| PAR-02 | Remove batch barrier | P1 | PERF-C01 |
| PAR-03 | Event-driven ready queue | P1 | PERF-C01 |
| PAR-04 | Shorter Publisher/Storage lock scope | P1 | PERF-C02 |
| PAR-05 | Module/VC parallel benchmark | P0 | PERF-C05, PERF-C01 |
| PAR-06 | ATP load balancing/resource integration | P1 | PERF-D05, PERF-C01 |
| LEX-01 | Local symbol trie/position index | P1 | PERF-E01 |
| LEX-02 | Token string/source range sharing | P2 | PERF-E01 |
| LEX-03 | Remove per-token stream construction/clone | P1 | PERF-E01 |
| LEX-04 | Evaluate repeated disambiguation/scope construction | P2 | PERF-E01 |
| PARSER-01 | Speculation checkpoint instead of clone | P1 | PERF-E02 |
| PARSER-02 | Delimiter/boundary lookup index | P2 | PERF-E02 |
| RES-01 | Real SymbolIndex | P0 | PERF-B03 |
| RES-02 | Other Resolver indexes | P0 | PERF-B03 |
| RES-03 | Name/scope binding indexes | P0 | PERF-B03, PERF-B05 |
| RES-04 | Avoid repeated AST-wide variable scans | P1 | PERF-B03 |
| TYPE-01 | DAG-preserving canonicalization | P0 | PERF-B04 |
| TYPE-02 | Persistent binding context | P1 | PERF-B05 |
| TYPE-03 | Shared Typed AST/side tables | P0 | PERF-B05 |
| OVER-01 | Site-indexed overload candidates | P1 | PERF-D01 |
| OVER-02 | Specificity relation reuse | P1 | PERF-D01 |
| ELAB-01 | Typed AST/term/formula reverse index | P1 | PERF-B06 |
| ELAB-02 | Reduce repeated validation/cloning | P0 | PERF-B05, PERF-B06, PERF-B01 |
| TEST-01 | Cargo compile/link/test timing | P0 | PERF-A01 |
| TEST-02 | Split library test target | P0 | PERF-A02 |
| TEST-03 | Generic data-driven runner | P0 | PERF-A03 |
| TEST-04 | Retire per-case admission rules | P0 | PERF-A03 |
| TEST-05 | Shared fixtures/mutation engine | P1 | PERF-A04 |
| TEST-06 | Reuse test plans | P1 | PERF-A04 |
| TEST-07 | Parallel corpus execution | P1 | PERF-A04 |
| TEST-08 | Determinism/mutation test cadence | P1 | PERF-A05 |
| TEST-09 | Separate/accelerate lint and document checks | P1 | PERF-A04 |
| TEST-10 | Cargo profiles/fast linker | P1 | PERF-A05 |
| BENCH-01 | Per-phase measurement | P0 | PERF-A01, PERF-A06 |
| BENCH-02 | Component scaling benchmarks | P0 | PERF-A06 |
| BENCH-03 | End-to-end benchmark | P0 | PERF-A06 |
| BENCH-04 | Incremental verification benchmark | P0 | PERF-C05 |
| BENCH-05 | Parallel verification benchmark | P1 | PERF-C05 |
| BENCH-06 | Memory/structural sharing benchmarks | P1 | PERF-A06, PERF-B06, PERF-E04 |
| DEV-01 | Quantify AI development efficiency | P2 | PERF-E04 |

## Library dependency scaling

Include [AST save and reload](ast_storage_limits.md#local-prototype-and-recommendation)
in PERF-A06 and PERF-A07 peak RSS measurements. PERF-C05 should also measure
overlapping modules to capture simultaneous JSON, arena and green allocations.

The dependency tools in spec §§23.11–23.12 provide graph and semantic-footprint
reports, not performance guarantees. Reuse PERF-A06/BENCH-06 for geometric
library-scaling measurements: vary total library size with the active module
and its import/visible dependencies fixed, then vary actual dependency size
separately. Record peak RSS, imported interface bytes, active registration
footprint, load/resolve/check/ATP time, cold/warm/edit costs and parallel
worker memory; distinguish a shared index's memory from per-module or worker
copies. Compare equivalent verified workloads, including before/after
meaning-preserving import deletion. Reuse PERF-C04/D01 for scoped views and
invalidation, PERF-B03/B06 for indexing/sharing, and PERF-E04 for larger
scaling experiments. No universal numeric ceiling, new package family or
performance release gate is implied. Graph counts are not measured memory.

### D12-C · Sharing caller reference preparation

**Design only, [Issue #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7829922936).**
Share one successful whole-entry resolution within a single locked graph.
Keep every assertion check independent. This proposal changes no acceptance
condition, inference rule, axiom, TCB or processor pin.

On the old D8 workload (processor `555ad256`, generator `a10c72ff`),
[D11](../../report.md#d11--preparing-one-algorithm-assertion-2026-12-18)
counted 299,600,300 export rows tested per selection at D = 1,000 declarations
and A = 100 assertions. Import lookup took 750.078 ms within 753.428 ms of
reference checking. D12-B targets the cost of one lookup. C targets the
number of resolutions. At the same D, [D9](../../tests/stress/README.md#d9-input-graph-profile)
counted 1,017,865,348 range comparisons on load, twice the 508,932,674 per
collection in [D10](../../tests/stress/README.md#d10--building-a-producer-definition-sequence).
Do not add those counts or share independent collections (D12-A).
Declaration preparation belongs to D12-D. Neither these measurements nor
their ratios predict a gain on the design base `cf811790`.

#### What survives a selection

Use one private, initially empty slot in the [locked resolver](mizar-resolve/en/imports.md#locked-source-interfaces).
Only [`references_and_selectors`](../../crates/mizar-resolve/src/imports/interface.rs)
with the exact entry ModuleId and `algorithm = None` may read or fill it.
The resolver instance binds the snapshot, source arenas, lexical parents,
symbol environments, import views and transitive originals. An equal path,
spelling, node number, snapshot ID or interface hash cannot authorize reuse
across graphs. A reload starts empty even on identical input. Drop the slot
with the graph. No disk, global state or externally supplied entry.

On a miss run the unchanged traversal, including unrelated caller occurrences.
Publish the complete ordered `NameRefTable` **together with** the inferred
selector map only on success. Preserve occurrence IDs, ranges, recovery,
provenance and multiplicity. Use single assignment (`OnceLock`), allow racing
misses to finish independently and keep only the first complete pair.
Return resolution errors as before, leaving the slot empty on failure.
Keep the owned API by cloning the pair on hits and retaining a copy on first
success. A client can mutate its copy without affecting later calls.
This costs one retained pair and linear copying per request. Measure that
trade-off before considering a borrowed API. Keep slot state out of diagnostics.

The same query from `references_in(None)` also reads this slot. Its hidden-qualifier
refusal still runs on the returned map. An inferred receiver may instead
require Checker field resolution. Never substitute the result of one consumer
for the other. Bypass the slot for every restricted Algorithm query and every
other module, including dependency owners and forwarders.

#### D2 owns selection and refusal order

Follow the [D2 decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7829536814)
and [individual replay](mizar-checker/en/source_sequent.md#imported-registration-views).
The D2 candidate (tree `a688209e`) moves the executable caller check from
`definitions` to `check_staged_definitions`. C needs no D2 API. Reconcile with the actual D2 diff
before implementation and compare C on a fixed D2 state. Preserve pre-D2
refusals if measuring an earlier base. Attribute any direct versus split
citation change to its own diff. Keep D12-B fixed on both sides as well.

1. Leave [site selection](../../crates/mizar-checker/src/source_sequent.rs)
   before resolution. Recompute body, lexical prefix, selected range and extra
   operands, including D2's quantified writes through enclosing loop ends.
   Never turn an unrelated Algorithm's execution limits into a new site check.
2. At the original resolver call in `check_references`, only the raw pair
   can be shared. Rebuild aliases, binder formation, body and clause ranges.
   Recheck every head in order, including arity and the range-specific set
   restriction at that head. Then check inferred receivers, site operands and
   ordinary arguments in the existing order with fresh mutable tables.
   Hoisting a later bad head ahead of an earlier selected type error changes
   the first refusal. Keep error mapping and unique citation lookup in place.
3. Recompute lexical identities, legal writes, old and current values, path,
   [quantifier guards](../spec/en/14.formulas.md#144-quantified-formulas),
   earlier obligations, justification and selected dependency roots per site.
   Equal text across a write can denote different values. Rebuild the sequence,
   including hidden callees, in original views. Keep [D1](https://github.com/aabaa/mizar-evo/pull/166)
   body checks through the tail and ordered one-to-one assertion matching.
   Do not retry with an empty Algorithm list or use dependency assertions as premises.
4. [Proof](../../crates/mizar-proof/src/status.rs) still checks the complete
   graph before collection, before admission and after successful admission,
   with unchanged early returns. Every admission runs [Kernel](../../crates/mizar-kernel/src/checker.rs)
   on each declaration and dependency obligation before the selected goal,
   then applies policy and registration checks. Share no freshness result,
   proof, release decision or [execution authority](../spec/en/20.algorithm_and_verification.md#2042-inline-assertions).

#### Proposed implementation and checks

After separate authorization, first extend [module_imports.rs](../../crates/mizar-test/tests/module_imports.rs)
with differential controls (roughly 80–130 test lines). Then add the slot
and guards in `crates/mizar-resolve/src/imports/interface.rs` (20–40 production
lines), updating the paired `doc/design/mizar-resolve/{en,ja}/imports.md`.
Serialize integration with B in that file. No Checker, Proof, Kernel, CLI,
wire format or benchmark API edit is needed. Evaluate C alone before combining.

- Compare cold, repeated, reversed and interleaved selections, including
  restricted and dependency queries, against fresh graphs. Mutate a returned
  copy and verify isolation. Compare ordered references and selector maps,
  original keys, dependency rows, steps and goals with matched ID allocation.
  Compare [canonical summary bytes](../../crates/mizar-artifact/src/module_summary.rs)
  for entry and imports, source and interface hashes, export fingerprints and
  dependency hashes byte for byte on identical inputs. The slot has no encoding.
  Exercise aliases, re-exports, shadowing, private and ambiguous names,
  inferred selectors and an unresolved name outside the selected Algorithm.
- Require identical first diagnostic, phase, location where present and verdict.
  With D2, test direct `Match` and split `Guarded` with an unrelated object
  Algorithm. A true dependency and guarded goal pass. Missing the guard gives
  `kernel.theorem.unproved`. A false second dependency assertion must win with
  `kernel.assertion.unproved` even then. Reject nested assertions, bad tails,
  immutable writes, old-value goals and wrong operand types. Pair competing
  head and operand errors in both orders. Change caller, dependency (even at
  equal interface hash), manifest, lock or snapshot after warming and require
  `proof.registration.stale`. On a current graph deny the checker schema and
  require `proof.definition.policy` for a previously successful goal.
- Compare all 176 fixed Formal transcripts against the matched base, including
  first failures and whether each goal was reached. Keep the D1 reference
  (55 accepted, 121 refused) separate from added controls. Retain [CLI](../../crates/mizar-driver/tests/cli.rs)
  whole-entry checks, zero native builds on rejection and a positive build.
  Require full regression and independent soundness and diff review.

Use exclusive dev-linux1 runs under the shared measurement lock with process
checks before, during and after each run. Compare starting main (`cf811790`)
and the candidate. Record SHAs and trees. If main advances, also pair the
implementation base with only C added to isolate C from D2, A and B.
Use identical [D8 inputs](../../crates/mizar-driver/benches/definition_scaling.rs),
release toolchain, lockfile, four build jobs, affinity, site order and limits.
Vary D over 100, 250, 500, 1,000 and A over 1, 10, 100, 1,000. Use unchanged,
local and dependency edits. D = 10,000 only to resolve a remaining question,
one paired A = 1 attempt with a predeclared time and memory cap.

D8 primes the graph with a positive Proof call. Time that first call separately
and count fills after reload. Compare first, middle and last plus complete
passes where feasible. Separate load, resolution, copies, Checker, Kernel and
whole Proof calls. Report medians and ranges over three fresh processes,
peak RSS, allocations, traversals and replay counts from separate probes.
Expect one successful traversal per graph for serial eligible queries and
unchanged replay counts. Keep timeouts as censored prefixes, never successes.
Retain valid evidence on recording defects. Investigate regressions at A = 1
and after B before recommending adoption.


### D12-D sharing declaration preparation in one locked graph

[Design only](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7829922936)
at main `cf811790360eeb7f6feeec0a4f8b28548e934fad`. **Share the positions of
original declarations. Build a fresh sequence for every selected assertion.**
A second site can add an origin through a term or earlier claim even if it
cites the same theorem. This can shift every subsequent slot. Even identical
dependency sets can have different local writes, guards and proof steps.

#### What the measurements support

The D8 shared block used processor `555ad256` and generator `a10c72ff`, before
[D1](https://github.com/aabaa/mizar-evo/pull/166). These observations motivate
experiments only. D counts producer declarations and A counts caller assertions.
Performance on the starting revision and savings remain unmeasured.

- At D = 1,000, [D9](../../tests/stress/README.md#d9-input-graph-profile)
  counted 1,017,865,348 range tests across two load collections, twice the
  [D10](../../tests/stress/README.md#d10--building-a-producer-definition-sequence)
  count of 508,932,674 per collection. Count each pass once. D12-A owns normalization within
  each independent collection. Keep both load passes and every environment replay.
- At the same D, D10 measured 381.712 ms of replay and 6.784 ms assembling items. Finding
  origins took 500,500 visits and 1.968 ms inside assembly. This is the
  motivation for a narrow first experiment. The local producer benchmark
  itself has no locked resolver argument and stays a control.
- In [D11](../../report.md#d11--preparing-one-algorithm-assertion-2026-12-18)
  at D = 1,000 and A = 100, one selection spent 382.343 ms rebuilding
  declarations and 750.078 ms searching imports. The rebuild requested
  102,394,456 bytes. Neither this allocation total nor the 299,600,300
  public rows tested measures avoidable declaration work. D12-B owns public
  view lookup and D12-C with D2 owns caller reference preparation.

#### Invariant and lifetime

For a fixed query key, the frozen original arena and **complete** symbol
environment alone must determine the same ordered answer for every consumer.
Vary caller, alias, selected law, closure, prior slots, staged Algorithms,
site, policy and evaluation order independently. Any dependence disqualifies
it. Share input positions only. A check result never qualifies.

Keep one private, write-once index per original `ModuleSource` inside a single
successfully loaded [resolver](mizar-resolve/en/imports.md#locked-source-interfaces).
Build on first demand from its own [symbol index](mizar-resolve/en/env.md)
in `SymbolIndex::iter` order. Publish only complete immutable tables, including
under concurrent reads. Traverse the existing (symbol ID, storage offset)
order and retain the offsets. Iteration ranks can differ from storage offsets.
Resolve offsets internally and lend
entries only through that resolver. Expose no table constructor or detachable
handle. Use the old scan for unindexed calls. Each table costs one pass,
at most one offset per symbol plus keys and bucket storage. Use exact equality
on lookup even for colliding hashes. Keep the tables out of debug output,
environment equality, ordering and serialization.

| Query inside [declaration replay](../../crates/mizar-checker/src/source_sequent.rs) | Shared input | Decision retained at the original call site |
|---|---|---|
| `declaration_at` in `Definitions::item` | First offset for each exact range anchor (source ID, start, end), ignoring other anchors | Preserve first match for ties and `subset.source.unsupported_or_inconsistent` for absence. Check kind, binder context, collisions and suffixes there. |
| `definitions` matching a visible row to its original | Ordered offsets by exact `symbol().local().as_str()` within the original module, including private entries and duplicates | Keep row order. Absence gives `subset.source.unsupported_or_inconsistent`. Multiple matches, wrong visibility or kind and conflicting origins still give `checker.registration.origin`. Keep explicit-theorem checks and alias handling. |

Select the original by full package and module identity in this graph.
A facade, spelling, snapshot number, equal interface hash or reused node ID
cannot substitute for that binding. Never iterate buckets to emit declarations.
Reloading even identical bytes creates empty tables. Edits require the existing
stale check and reload. Drop all storage with the graph. No process registry,
disk cache, negative results, cross-collection normalization or new artifact keys.

#### Work repeated for every site

1. Keep [Checker](mizar-checker/en/source_sequent.md#imported-registration-views)
   selection, references, operands, citation eligibility and lexical prefix.
   Recompute staged symbols and the closure of citations, terms, earlier facts,
   visible originals and call-only dependencies in the original order.
2. Repeat `source_items`, [full symbol replay](mizar-resolve/en/symbols.md)
   and recovery checks. Rebuild the masked roots, hidden dependencies,
   registration visibility, structures and slots under each original view.
   Check each required body's types, calls and writes through its return.
   Preserve the caller gate.
   Compare the independent assertion walk with emitted non-citable obligations
   one for one by owner, declaration, path, position, formula, justification,
   bindings and prior facts. Equal formulas at two positions still yield two rows.
3. Build a fresh `DefinitionSequence` with all items and their proofs.
   Derive local versions, guards, facts, the selected goal and any proof
   steps at `items.len()` separately for this site.
   [Proof](mizar-proof/en/status.md#individual-algorithm-assertions) keeps
   `current_interface(snapshot)` before collection, before admission and
   after policy and registration replay, with the same early exits.
   [Kernel](mizar-kernel/en/checker.md#local-definitions) rechecks the entire
   ordered prefix including dependency obligations before the selected goal.
   Reapply the actual policy (including release), TG basis checks and registration
   activation on each call. Share no evidence, verdict or execution permission.
   No change to axioms, pins, TCB, inference, acceptance or release criteria.

#### Possible slices after separate approval

Estimates are changed lines, excluding measurements. Review the cross-crate
contract first. Serialize shared-file integration with D12-A/B, D12-C and D2.

1. Establish differential controls in `crates/mizar-test/tests/module_imports.rs`
   and `crates/mizar-resolve/src/env/tests.rs` (roughly 90–140 test lines). Instrument the
   remaining scans outside the product before deciding to add either table.
2. Try the range index alone (60–100 production lines). Keep offset access
   private to `crates/mizar-resolve/src/env.rs`, lifetime and borrowed lookup
   in `crates/mizar-resolve/src/imports/interface.rs`. Thread the locked resolver from
   `check_assertion_instance` through `definitions` and `read_definitions`
   to item lookup in `crates/mizar-checker/src/source_sequent.rs`. Leave
   standalone, header and other entry points on their current path.
3. Only if measured separately, add the local-ID lookup in the same files
   (35–65 production and 40–70 test lines). Check for overlap with D12-B
   first. Update the paired Resolve and Checker owner sections with each
   implemented boundary. No Proof, Kernel, Driver or format change planned.

#### Equivalence and performance experiments

Under [§1.4](../spec/en/01.introduction.md#14-performance-and-scalability),
[§12.6.1](../spec/en/12.modules_and_namespaces.md#1261-opaque-imports) and
[§20.4.2](../spec/en/20.algorithm_and_verification.md#2042-inline-assertions),
require identical results before interpreting timing.

- Compare indexed answers with scans for every query, including ties, missing
  and foreign ranges, repeated IDs, aliases, forwarding, hidden and conflicting
  origins. Compare signature keys, full environments, canonical AST and
  [module summary bytes](../../crates/mizar-artifact/src/module_summary.rs)
  (`write_module_summary`), source, interface and dependency hashes per input.
  Compare ordered items, masks, obligations, proof steps and goals structurally.
  No new sequence encoding. Check cold and supplied summaries, reordered and
  repeated selections, distinct graphs with equal public surfaces and stale
  snapshot, source, forwarding or manifest inputs (`proof.registration.stale`).
- Match success, first failing phase, diagnostic text, owner, span and order
  wherever emitted. In [imports](../../crates/mizar-test/tests/module_imports.rs)
  alternate valid and invalid sites on one graph, change writes and guards,
  and exercise direct and split citations. Keep two true dependency assertions,
  reject a false second before a bad goal (`kernel.assertion.unproved`),
  reject the unguarded goal alone (`kernel.theorem.unproved`), and reject
  nested assertions and const writes during collection
  (`algorithms.unsupported_source_types`). Mutate obligation identity,
  multiplicity and order. After success require a mismatched checker schema
  to fail at `proof.definition.policy`. Keep [CLI](../../crates/mizar-driver/tests/cli.rs)
  refusals before native build.
- Freeze the [Formal inputs and controls](https://github.com/aabaa/mizar-evo/pull/166)
  from #106–108. Compare all 176 individually against the starting revision
  (55 accepted, 121 refused). The 11 earlier diagnostic shifts belong to
  D1. Require zero new shifts. Include focused owner tests, both lint policies,
  fmt, Clippy, full local solver regression and independent integrity and
  soundness review on the implementation tree.
- Reserve dev-linux1 exclusively with the D9–D11 locks and process checks
  before, during and after. Exclude concurrent builds, tests and timings.
  Compare the main revision above and the candidate with identical inputs,
  paths, toolchain, locked release builds, four build jobs, affinity and limits.
  Isolate any intervening changes with a second matched parent comparison.
  Save revisions, trees, binary and fixture hashes, commands and raw records.
- Run the [D8 bench](../../crates/mizar-driver/benches/definition_scaling.rs)
  with [collector](../../tests/perf_definitions.py) sizes explicitly set to
  100, 250, 500 and 1,000 declarations crossed with 1, 10, 100 and 1,000
  assertions. Run `controls` separately for the positive, false goal and false
  dependency. Pair unchanged, local and dependency modes on the two binaries
  in alternating order over three fresh-process repetitions.
  Retain bounded partial results separately on the first 30 s timeout per
  profile. Only investigate unresolved scaling at D = 10,000 with A = 1,
  stage markers, 120 s and 2 GiB address space per side. Never infer completion.
- D8 primes Proof before its loop. Use separate matched probes for first
  construction and repeat lookup at first, middle and last sites. Measure
  load, reload, caller references, declaration replay, table build and lookup,
  Kernel and whole Proof directly. Split and whole calls are separate runs
  of the logic. Report medians and ranges, visits, allocation requests, copies,
  retained index size and peak RSS separately. Verify unchanged check counts
  and ordering. Drop a slice if costs outweigh repeat savings or results drift.
  Preserve valid evidence on record defects or incidental interruptions.
  Repair the cause separately without repeating the full set.

## MVM memory and call-cost evaluation

Once genuine R4/R5 runtime slices exist, extend the existing PERF-A06/BENCH-06
and PERF-E04 measurement work with the [MVM memory and value design](./mizar-vc/en/mvm_memory_model.md).
Compare geometric payload sizes for already materialized borrowed arguments,
identity returns and owned return chains; measure allocation/free counts,
payload bytes copied, retain/release counts, live/peak bytes and execution
time separately from serialization, conversion and proof replay. Add
supported unique/shared collection-update, bounded-live loop, recursion,
small/large exact arithmetic and reflected DAG workloads as they become
available. Add matched self-update chains (`S := insert(S, x);`) and
packed-result destructuring to measure return-slot construction, last-use
ownership transfer, allocation elision and safe reuse versus shared fallback.
Preserve the pre-state and all live observations. Cover scalar/boxed representation, direct-edge RC and shallow
copy, nested path-copy versus unique updates, last-use self-updates,
retained descendants and self-containing RHS. Evaluate dense sequences
with contiguous storage, finite maps/sets with exact-key operations,
and shared updates using chunked/persistent representations only where
measurements justify them. Include reclamation costs and live/peak
memory separately from transfer. Record native arithmetic allocation coverage. Use actual
measurements to prioritize liveness/RC elimination, region/escape analysis
and layout tuning; no new work-package family, numeric gate or MVM
implementation prerequisite is implied.

## Open questions

Actual local compilation/link/test durations, in-flight work, representative workloads and priorities after measurement. Untrusted persistent IR and proof reuse authority require separate review from in-process immutable sharing. Numeric memory budgets and backend scaling targets remain unset. B07 must resolve candidate file encoding, sharing scope, retrieval relation/API, static index layout, partial integrity verification and migration strategy; A07 determines which alternatives merit implementation.
