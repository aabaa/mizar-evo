# Phase 4 — Batch 18 handoff and Batch 19 preparation

> 2026-12-12 JST. English canonical planning record. Baseline: `dbcb7ff8fce313740668c96f56c88e326e6ff804` (merged PR #25).
> For Batch 19 delivery order and the Phase 5 hold see the [successor plan](todo.md#sequential-execution-plan).
> Historical Batch 18 handoff and original Batch 19 plan. Q1–Q6 now owner-approved in [Batch 19A decisions](spec_phase4_19a_decisions.md); that record supersedes conflicting proposals/order here. Neither implementation dispatch nor release/coverage credit. Implementation hold remains until Phase 5 owner authorization.

## 1. Authority and audit inputs

- The frozen [EN specification](../spec/en/00.index.md), paired JA and Appendix A are normative. The [Phase 1 decision index](spec_semantics_phase1_decision_index.md) and [Phase 3E dispositions](spec_phase3e_review_resolution.md) explain controlling owner decisions; older architecture, tasks and tests cannot override them.
- The eight individual reports and gap TSVs plus `gaps-all.tsv` were received in `Phase 4 報告書一式.gz` (directory `mizar-phase4-20261211/`); `集約文書.md` is the separate cross-batch narrative. Preserve these exact original files in the orchestrator's external run storage. [Audit lookup](spec_phase4_gap_index.tsv) identifies every source record and input digest without copying run logs into design documents.
- The lookup preserves the original classifications and confidence, not a new task ledger. All 143 distinct IDs and their classifications/confidence were checked against the combined and individual TSVs. Cross-batch duplication of subjects remains. Static CONFIRMED is not proof of working source-to-artifact behavior. Source/consumer assertions, estimates and reported tests have not all been independently reproduced.
- KEEP/REVISE assets include the parser/AST, resolver identities, type/fact/registration/trace tables, Core FOL and binding, VC IR, ATP problem/encoder, Kernel evidence envelope and CNF, artifact store, cache, scheduler, diagnostics, LSP snapshot, corpus harness and PERF assets. Retain and extend these substrates unless a concrete incompatibility requires replacement. Do not conflate a bounded caller-payload checker, pending obligation or parsing result with a general source producer or accepted proof.

## 2. Working planning constraints

Prioritize the earliest usable release under [the existing G1/G2/G3 release criteria](release_criteria.md); reconcile the obsolete MVM wording there, not the three gates. No silent reduction of release scope. Preserve historical completion under the contract actually tested; current conformance is separate. No automatic reactivation of suspended/obsolete contracts.

Use a real source-driven vertical slice as the delivery/acceptance unit. Build general reusable producers and consumers for the selected fragment, not new fixture-specific recognizers or fabricated payloads. Unsupported shapes fail closed. Lower-stage tests and owner-unit milestones remain valuable but cannot grant higher-stage credit. Prefer the smallest implementation that completes a useful language feature; avoid optional rearchitecture, abstractions, duplicate arenas and broad refactoring.

Distinguish (a) unsound or falsely upgraded acceptance/trust, (b) conflicting old behavior, (c) pre-existing incomplete producers/integration, (d) genuinely new features and (e) release-only UX or performance work. This is a proposed scheduling classification, not a waiver of requirements. The same subject can have separate safety containment and delivery tasks. Do not serialize unrelated tasks solely because their final milestones share an interface.

## 3. Cross-cutting reconciliation anchors

| Subject | Audit aliases / boundary |
|---|---|
| Lexical and syntax change | 18A-004–017; match the final grammar; synchronize consumers, old positive fixtures and diagnostic registry. |
| Common identity and resolver | 18A-018; B18B-TYPE-001/002/003; B18B-PROP-001/002; B18B-TEMPLATE-001/002; 18F-002. Preserve complete actuals, scopes, owner and package/version/source identities. Build the general ModuleResolver route early, not after all semantic features. |
| Structure and storage | B18B-STRUCT-001–004; 18A-008/012; 18D-004; 18E-IR-01. Same-value view, changing view, forgetting and recursive storage are distinct; remove only the obsolete set inheritance path. |
| Registration and selection | B18B-CLUSTER-001/002, B18B-REDUCE-001, B18B-OVERLOAD-001–003. Reuse indexes/trace machinery; finite occurrence-local static closure, signed facts and greatest viable root, separate proof obligations; no proof-driven reselection. |
| General proof route | C18C-002/003/009/014, 18A-018; real source lowering, VC, exact premises, ATP/evidence and accepted publication. C18C-008: reject over-budget premises with E0321, no pruning. |
| Strict evidence | C18C-011–013, 18E-SAT-01/02, 18E-POLICY-01, G18G-007/008. First contain false strict acceptance (no solver-trusted UNSAT upgrade); independently deliver exact-CNF witness checking. Preserve solver-trusted dev classification and legacy audit-only path. |
| Reflection | 18A-016, C18C-004/005/006, 18D-008. Raw quantified syntax and structural construction/match plus required basic semantic fragment remain in scope; do not equate syntax with semantic admission or E5/T1–T8. |
| Algorithm | 18D-001–011, 18E-IR-01/PICK-01/REL-01/COMP-SYNTAX-01/CERT-01, H-03/08/09. Mandatory results, relational outcomes, frozen normalized storage, frame/MayWrite, loops, SCC termination, ghost and checker clauses. Retire legacy void/steps/replay/runtime Pick and general single-valuedness admission, not mathematical choice or backend-neutral obligations. |
| Cargo and native execution | 18E-CARGO-01/RUST-01/MAP-01/NATIVE-01/STDLIB-01, 18F-001/002, H-02/04/05/06/07/16. Use Cargo identity; reuse native-independent Core/CFG and existing scheduling; require representation, binding, source correspondence and actual execution. |
| Claim closure and publication | 18E-E5-01/ARTIFACT-01, 18F-006/008/010/011, G18G-007, H-10. Exact E5 plus T1–T8 and per-claim transitive evidence/assumptions/native conformance; one producer/reader contract for downstream projections, no status/hash-only trust. |
| Operations and performance | 18F-012/014/015/017/019/021, G18G-003–006/009–011, H-13/14. Real CLI/build, diagnostics, tools, docs, incremental/parallel/cache and measured release workloads. Canonical binary publication is adopted (G18G-013). |

These are navigation anchors, not a deduplicated inventory or a dependency DAG. The original rows (including KEEP/DEFER) must each receive a disposition in Batch 19; do not delete a source gap when consolidating overlapping work.

## 4. Batch 19A — architecture and contract reconciliation

ChatGPT owns cross-crate design supervision; Codex may perform targeted read-only follow-up and prepare reviewed documentation under the owner's direction. Work against the common baseline plus explicitly identified documentation revisions. Do not change normative semantics to match implementation.

| Packet | Deliverable |
|---|---|
| 19A-1 — type, identity, Structure, Template, Reflection | Canonical normalized type/actual/alias/implementation IDs, source producers, admitted views and guards, finite registration/overload, Reflection representation and foundation interfaces; identify consumers and schema owners. |
| 19A-2 — Core, VC, Kernel and trust | General source/VC route, precise premise and substitution boundary, evidence taxonomy and strict refusal, independent SAT experiment/selection contract, exact claim/E5/T1–T8 evidence interface, closure provenance. |
| 19A-3 — Algorithm and Rust | Relational outcomes, CFG/storage/termination/ghost contracts; smallest existing-IR-to-Rust projection, emitter/runner and native mapping boundaries, Cargo staging/isolation and first real execution fixture. Do not assume a new crate or independent RuntimeIr is necessary. |
| 19A-4 — infrastructure and tests | Shared Cargo/package identity, versioned artifact/cache schemas, safe cutover, real build/CLI, durable indexes, diagnostics/LSP/docs, source-based test strategy, performance budgets/method and receipt protocol reconciliation. |

Produce a single cross-packet decision record and a gap-to-disposition map, with affected owner docs/contracts and test/consumer dependencies. Reuse existing architecture/internal/crate document locations, keeping EN/JA architecture pairs aligned. Do not repeat facts in multiple owner documents. Reconcile all references to the old authority, including legacy contracts and successor conditions.

### Disposition of the 28 discussion items

Numbers refer to the aggregate narrative §4, not task IDs. The following separates existing decisions from pending implementation design; it does not approve new public behavior.

| Items | Disposition / packet |
|---|---|
| 1, 2, 3, 4, 5 | Preserve the nonrecursive/justified finite well-founded Structure scope, required formal roles, semantic alias and required Reflection/FOL scope. Define initial supported slices, explicit refusal and foundation evidence in 19A-1/2. Raw quantified Reflection is not deferred. |
| 7, 8, 9, 10 | Chapter 20 permits initial all-terminating SCC support; mixed groups outside supported scope reject. Stage bodyless declaration vs native admission; keep adopted CLI/LSP/tools and actual parallel/incremental requirements. Any further release-scope change needs owner approval. |
| 6, 11 | Evaluate/provision the first real ATP route (existing Vampire route is a candidate); select a minimal real execution fixture. Delegate investigations, not authorization to waive required routes. |
| 12, 13, 14 | 19A-2: independent exact-CNF SAT witness format/checker/TCB/isolation; evidence taxonomy; exact E5 proof/summary. CaDiCaL 3.0/LRAT is an evaluation candidate, not selected by this record. |
| 15 | 19A-3: retain specified timeout/nest defaults and scope; confirm current text before freezing accounting, cancellation, isolation and panic contracts. No arbitrary new limits. |
| 16, 17, 18, 19 | 19A-1/2/4: stable identities, owner schema and wire cutover, tombstones vs versioned rejection, roles and provenance. Prefer cache miss for obsolete data; no unproved migration or legacy trust upgrade. |
| 20, 21 | 19A-4/3: durable cluster-db and separate semantic/runtime artifact contracts. Physical layout is delegated within agreed boundaries. |
| 22, 23 | 19A-4/19B: preserve historical contracts and use successors; maintain one active ordering authority. Select ledger representation after inventory, not a parallel source of truth. |
| 24, 25, 26, 27 | 19A-3/4: codegen ownership, minimal projection, mapping/ABI/lifetimes, Cargo integration and distribution. Establish boundaries before delegation; implementation details remain open. |
| 28 | 19A-4/19B: measure real workloads and propose hardware/budgets for owner approval, not invented thresholds. |

## 5. Batch 19B — delivery plan, ledger and estimates

- Reconcile all audit IDs with existing task IDs and preserve historical receipts; create successors only for actual gaps. Tag the cause (pre-existing incomplete path, changed specification, genuinely new capability, process/test or performance). A KEEP retains compatible assets, not automatically completion credit; DEFER requires an exact already-approved scope. Include the separately specified semver-check --rdeps deferral.
- Build the active plan in the existing [todo](todo.md), owner ledgers and dependency representation. Every active item has a reviewed contract or an explicit contract-freeze prerequisite, real producer/consumer, test intent, owner and completion boundary. Distinguish implementation, contract and final verification dependencies. Verify no cycle, missing edge endpoint, duplicated live owner or obsolete dispatch.
- Use minimal shared seams and early strict refusal as prerequisites, not an all-crates-complete milestone. Mathematical lane: early general source-to-accepted-artifact route, then set/relational foundations, Mode/Attribute/Cluster, Structure/Property and Template/Overload as dependencies permit. Algorithm lane: basic VC and smallest real Rust run, then broader control flow, data and calls, exact computation/checker routes and binding. Reflection, package/publication and measured performance integrate as soon as their actual dependencies permit. Order and lane conflicts must be checked, not assumed.
- Align Base, MML and Formal with compatible pinned processor interfaces. Base is the shared Foundation/Stdlib repository; its documentation-only bootstrap is recorded in the [library strategy](library_strategy.md#repository-setup-and-release-coordination). Reconcile MML's existing foundational inventory and Formal's current foundation obligations with the Base ownership boundary, without duplicating definitions or surrendering independent semantics. G2/G3 are independent release gates and parallel consumers, not prerequisites for every processor task. No fourth gate is introduced.
- Estimate deduplicated executable units using actual prior Codex task, review, compile/test and integration timings, resource contention and owner decisions. Do not add heterogeneous report XS–XL labels or extrapolate old tiny-fixture benchmarks. Give low/base/high estimates and a resource-constrained critical path; separate processor feature completion from the three-gate release and identify unknown cross-repository costs.

## 6. Test and verification transition

Preserve the existing staged corpus, `.expect.toml`, `spec_trace.toml`, unit/contract/property/fuzz tests and independent validation. Invert scheduling emphasis: reviewed pass/fail source intent first, then implement the minimum general pipeline through the required consumer (verified artifact or actual Rust execution). Use meaningful metamorphic cases and MML dogfooding; do not hard-code fixture names, skip unsupported cases as success, or mistake refusal for the intended semantic rejection. Keep existing lower-level tests; avoid duplicate fixtures and pin only contractual IR/wire properties.

Before enabling implementation, Muse must obtain or reproduce exact-baseline full regression in the proper Rust environment and account for the reported diagnostics/keyword failures, distinguishing stale-spec expectations, genuine regressions and environment limits. Reconcile active and inactive corpus/trace rows, source-to-consumer coverage, old positive fixtures, invalidation/identity matrices and existing ledger blockers. Baseline failures remain visible; no weakening, silent ignore, fabricated test evidence or coverage upgrade. Resolve the full-test failure stop under the existing policy by an explicit owner-reviewed migration/repair plan; it does not authorize feature work.

Keep the [verification cadence](autonomous_crate_development.md#verification-cadence), review tiers and [local receipt custody](ci_receipt_model.md). Focused tests and real E2E on changed obligations; heavy checks immediately when their obligations change, full unfiltered regression on the existing triggers and exact sealed integration tree. Remove obsolete hosted-CI wording in the later process reconciliation, not custody gates. Preserve genuine negative/trust tests and exact clean/incremental/parallel equivalence. Benchmark actual paths (cold/warm/edit, relevant dependency growth, RSS, native compile/run/copy/evidence overhead) separately from correctness.

## 7. Exit and next action

Batch 18 is usable input, not independent conformance verification. Outstanding follow-up includes baseline toolchain/tests, exact corpus migration inventory, complete affected consumers and wire versions, foundation/Reflection correspondence, solver/native feasibility, current performance baselines and MML/Formal dependencies. Scope further investigations to decisions or acceptance criteria that need them.

Next: use the approved 19A record and revised architecture for 19B; coordinate narrow 19C process review and exact baseline repair plan. No ordinary implementation dispatch before authorization and successful regression. A Phase 4 exit requires every original gap accounted for, architecture and trust boundaries reconciled, active contracts/todo/ledger/DAG consistent and reviewed, test transition and release obligations recorded, estimates and first safe Phase 5 dispatches ready. Independent review and explicit owner authorization are required before implementation resumes. No implementation, coverage, acceptance, release or historical status is changed by this handoff.
