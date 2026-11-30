# MVM R8 — Staged Verification and Integration Corpus

> Canonical English; [Japanese companion](../ja/mvm_corpus_matrix.md).
> Owned by `MVM-R8-CORPUS-DESIGN`. **Design only**, not a set of
> executable fixtures, coverage claims or new test-runner identifiers.

## Stage and source authority

The [staged model](./staged_model.md) defines exactly seven stage IDs:
`lexical`, `parse_only`, `declaration_symbol`,
`type_elaboration`, `formula_statement`, `proof_verification`,
`advanced_semantics`. The [expectation schema](./expectation_schema.md)
has fixed `expected_phase` values ending at `kernel_check`; it
currently has **no runtime/MVM phase**. A future runner may use existing
stages for integrated verification only where semantics and test result
boundaries are supported. Introducing a runtime-specific stage/phase is a
separate reviewed test-infrastructure decision, not this task's authority.

`AST-CORPUS` retains ownership of
reflection-specific test preparation. This R8 matrix also covers ordinary
ground algorithms, but does not duplicate AST-CORPUS's implementation
contract or alter [traceability](./traceability.md) by assertion.
Each future accepted case needs one actual source, matching sidecar,
independently grounded oracle, active owning runner, complete `spec_refs`
and prerequisite stage evidence. Existing fixtures remain unchanged.

## Test-family matrix and completion gates

| R8 design family / producer gate | Positive oracle (future) | Rejection, corruption or metamorphic controls |
|---|---|---|
| **A — original source, resolution, typed call** (R1/R2; Parser/Resolver/Checker) | Genuine declaration and contextual argument rules; separate ordinary term from `expr`/Binder/captured `C`, with resolved identity and source provenance. | Missing/ambiguous target, argument type/order, recovered/edited AST, stale source/snapshot, invalid reflection formation; parser pass never counts as semantic success. |
| **B — body, CFG, contract and VC** (R2; Core/Checker/VC) | Real `idalgo` return profile and then `swapalgo` state / `loopalgo` control profiles; exact statement order, exits and requires/ensures/ghost placement. | Changed body, swapped statement/CFG, wrong local binding or ghost-to-runtime flow; generated Open VC must not become proof/termination/executable credit. |
| **C — trusted algorithm verification** (R2; VC/Kernel/Proof) | All applicable E1 typing/inhabitation/single-valuedness, E2 partial correctness, and E4 for promoted `terminating` algorithm are genuinely accepted and bound to the same body. | Missing/forged/tainted proof, wrong goal/context/polarity or policy, E4 inferred from `return` alone. |
| **D — runtime export and loader** (R3; Artifact/Build/Driver) | Exact accepted executable, signature, contract, private-helper closure, VM version and manifest load consistently for public computational entry. | Tampered bytes/hashes, changed dependencies/versions, private external target, missing runtime artifact, stale manifest, path/symlink violation and prohibited source fallback. |
| **E — real execution / failure and budgets** (R4/R5; VC-owned MVM) | Authentic typed ground direct call actually returns its independently expected value; later local state, branching, loops, calls and supported Pick/match source cases execute. | Noncomputable operation, explicit/implicit `fail`, zero divisor, ghost leak, wrong frame, `steps`/`timeout`/`nest` exhaustion, cancellation; no E5 on failure and no proof of non-return. |
| **F — complete computation admission** (R6; Resolver/Core/VC/Proof) | Genuine direct/transitive closure, exact non-ghost Pick/unordered-set triggers; accepted uniqueness proof or specified `result = t` / boolean-iff exemption per applicable value callee. | Open or forged proof/exemption, omitted imported/private helper, wrong set/sequence classifier, missing contract, fake E0330 on absent producer; no computation discharge. |
| **G — certified conversion, replay and reuse** (R7; Proof/Artifact/Cache/Build) | Independently justified requires/Adm/InputOK; entire ensures and ordinary equality candidates converted by T1–T8 and fully inspected; computed/default versus genuinely all-call replayed kernel_verified under matching policy and exact identity. | UID/context/`C`, T4 capture/empty Binder, T5/6 update-order/KΓ, T7 non-exact size, T8 partial ensures/residual AST; replay failure, strict computed-taint, stale executable, weaker cache hit. |
| **H — end-to-end verified computation** (R2–R7; Driver/test owner) | Real source → checked body/proof → validated executable → actual E5 normal return → accepted R6 → entire certified import → permitted Proof status → atomic Artifact/manifest read-back, with fresh and cached equivalence. | One missing stage, forged witness, stale edited source/dependency, failed/interrupted publication or cache, different replay configuration, mismatched output; no status or coverage promotion. |

R8-A–H are **test-design families**, not eight new `mizar-test`
stages or runnable task IDs. Every positive corpus case is blocked
until its **entire** actual producer chain and independent semantic
oracle exist. A negative test may be installed earlier at its authentic
stage, but may not pretend later phases were reached.

## Existing non-execution baselines and evidence rules

- [`idalgo`](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz)
  and its [sidecar](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.expect.toml)
  claim **VC generation with Open obligations**, not accepted whole-body
  proof or MVM execution.
- [`swapalgo`](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_var_const_assert_001.miz),
  [`loopalgo`](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz)
  and their sidecars likewise do not claim runtime success.
- [`by computation` source](../../../../tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.miz)
  and [sidecar](../../../../tests/miz/pass/algorithms/pass_proof_verification_computation_justification_001.expect.toml)
  transport an **Open symbolic request** only, not genuine E5,
  `computed` or `kernel_verified`.
- A self-made synthetic witness, manually marked `Accepted`, mock
  runtime result, reused source text of an unavailable imported artifact
  or a changed expectation is never a positive oracle. Require precise
  source/goal/contract identity, independent expected semantics and
  positive/negative/corruption controls before activation.

## Open questions and dispatch order

**Open (all undecided):**

- **R8-Q1 — Test; blocks R8-E–H activation — stage and phase admission:** decide the minimal honest
  runner for actual MVM execution, computation acceptance and manifest
  readback. Current `expected_phase` has no MVM variant. Review any
  additional external stage/phase and its dependency/coverage semantics
  explicitly; do not coerce runtime errors to `vc_generation`.
- **R8-Q2 — Test (inputs: Resolver/Checker and R2–R6); blocks R8-H and the first positive case — first end-to-end oracle:** obtain the authentic typed ground
  call (the `idalgo(0)` proposal is not established), complete accepted
  E1/E2/E4 where required, verified export, real evaluation and Proof
  admission. A source snippet is not sufficient.
- **R8-Q3 — Test (follows [R7-Q3](../../mizar-proof/en/mvm_computation_import.md#trust-controls-and-next-implementation-freeze)); blocks R8-G and R8-H — release and reuse:** freeze replay/strict-policy positive
  and rejection results plus exact transitive dependency/cache identities
  and proof/witness/manifest publication order, including failure on
  stale/corrupt inputs.

Every positive R8 case awaits its entire actual producer chain:
R8-C requires R2, R8-D requires R2/R3, and R8-E–H require their
applicable R2–R7 producers and required stage runner. No change to existing
`.miz`, expectations, `spec_trace.toml`, acceptance status,
proof policy or compiler behavior follows from this design.

## Execution performance comparison plan

Test coordinates comparison design; existing producers retain authority.
This is a measurement plan, with no execution, proof or coverage credit.
Use the R8 gates above and the [performance method](../../performance_optimization_roadmap.md#benchmark-and-exit-policy).
Extend [A06's collector](../../../../tests/perf_scaling.py) and existing Criterion targets when eligible;
reuse [A01 provenance/resource conventions](../../../../tests/perf_baseline.py), with E04 only for later scale.
The current A06 theorem-publication route is not an MVM baseline.

### Matched suite and eligibility

Freeze a workload record before collecting timings: algorithm/pseudocode, operation count,
input generator/seed and geometric sizes, result encoding and independent oracle,
integer precision/overflow/division rules, representation and complexity, tool versions,
source revisions, build modes/flags and effective execution/replay limits.
Match these across systems; label unavoidable representation/library/GC differences.
Keep a separately labelled idiomatic implementation if it changes the algorithm or layout;
do not merge it into the matched ratio. Produce/force the entire result inside execution
timing; check it independently outside. Prevent dead-result elimination and report input/output conversion separately.

Start with the first two small families; expand only after one authentic positive fixture
and its refusal control pass setup. Other rows are conditional, not required implementations.

| Review case / geometric input family | Independent result oracle and eligibility |
|---|---|
| Exact integers: Euclidean GCD and repeated exact arithmetic; vary operand bit lengths and iterations. | Reference arbitrary-precision calculation plus algebraic identities and boundary/zero cases. Machine integers qualify only within a proved common range; no wrapping substitute. |
| Finite sequences/sets/maps: grow element count and duplicate/key distributions; same explicit traversal/update algorithm and layout where possible. | Small exhaustive model; full ordered sequence or canonical set/map entries, including empty and repeated updates. Disclose enumeration/ordering and hashing differences; require supported finite operations. |
| Graph/closure: grow vertices and edge density with the same adjacency representation and closure algorithm. | Exhaustive reachability on small graphs and independent larger reference; canonical edge relation, including cycles/disconnected vertices. Require actual control-flow/collection support. |
| AST/FOL transformations: grow tree size/depth/sharing, using one explicitly specified traversal/substitution. | Independent structural reference and binding/capture checks; exact canonical structure, not pretty-printed equality. Require genuine typed operations and matching identity/binder semantics. |
| Tracer/evidence checker: authentic helper, then connected slice, then whole application; grow trace/evidence size. | Independent expected trace or existing checker decision, with malformed/stale evidence refused. Preserve the same premises, evidence and trust mode; only measure genuine supported implementations, never a mock helper. |
| Reporting controls: repeat a fixed supported case with fresh/warm state, plus invalid input, exhausted limit and unavailable route. | Same checked result across repetitions; failures retain outcome/phase and attempted cost, never a successful timing or proof of non-return. Missing counters are unavailable, not zero. |

### Stages, intervals and reports

Comparison labels are separate experiment configurations: basic MVM versus Rocq/Coq
`vm_compute`; optimized MVM versus Lean interpreted execution; native versus Lean native.
Record the exact command/runtime meant by “interpreted” for the pinned Lean version.
Report Rocq `native_compute` and extraction separately, with their compile/link costs;
Rust is a selected compute-kernel reference with matched exact arithmetic, not a general guarantee.
Long-term aspirations are Lean native competitiveness and Rust-class selected kernels;
native initially aims at <=2x Lean native elapsed, then parity or better on agreed workloads.
These are research targets, never forecasts, release gates or permission to choose a backend.

Record frontend/verification; compile/extraction/link; artifact validation/load; cold and warm
execution; proof-time admission and replay; and complete end-to-end intervals separately.
Tag overlapping intervals instead of summing them. Runtime-only comparisons may exclude proof
work only when clearly labelled; end-to-end reports include each system's actual required work.
Use fresh processes for process-first samples, fresh application/storage state for cold-state
samples, and explicit warmup for warm execution. OS-cache coldness requires its own controlled
experiment; fresh state alone does not establish it. State which setup, allocation and I/O each
interval includes. Record effective steps/timeout/nest and external watchdogs; MVM zero defaults
remain unlimited. Equal step counts across different VMs do not imply equal work.

Predeclare repetitions, warmups and size range; start with ten fresh-process samples per size
and existing Criterion sampling for components. Keep all samples, failures and outliers;
report median, spread/quantiles, throughput with units, CPU/wall time and matched elapsed ratios.
Record host/CPU/OS, compiler/runtime versions, affinity/concurrency, load, memory and cache state,
commands, source/dirty identity, seeds, raw outputs and resource logs outside `doc/`.
Distinguish process peak RSS from sampled concurrent PSS; report allocations/bytes only with
identified counters and their scope. Unobservable internal calls, allocations and phases remain gaps.
Rank bottlenecks by measured exclusive phase cost, scaling and memory only after genuine samples;
report uncertainty and correctness/coverage alongside speed. No automatic tuning or speed gate.

### Existing-owner handoff and unresolved choices

| Existing owner / bounded later freeze | Required input and deliverable |
|---|---|
| Artifact with Build/Driver: [runtime export](../../mizar-artifact/en/mvm_runtime_export.md#consequences-and-next-freeze-prerequisites) | Accepted R2 body correspondence and approved R3 format/loader; validated executable identity, dependency closure and load interval. No source fallback. |
| VC: [executor](../../mizar-vc/en/mvm_executor.md#readiness-and-test-design) | Genuine R1–R3 inputs and frozen R5 accounting; first authenticated call/result and failure/budget controls before broader workloads. Optimization stays with that owner. |
| Proof with Artifact/Cache: [computation import](../../mizar-proof/en/mvm_computation_import.md#trust-controls-and-next-implementation-freeze) | R6 closure admission and R7 conversion/replay; preserve computed versus kernel_verified, strict policy and reuse identities; measure separately. |
| Doc with IR/Driver: [extraction selection](../../mizar-doc/en/extract_select.md#authority-and-fixed-boundaries) | Separate Doc18/21 and native-strategy design decisions, approved extraction route/configuration for terminating algorithms; matched native build/result measurements only after real producers exist. No target or numeric mapping is selected here. |
| Test: R8 and A06 measurement extension | Resolve R8-Q1/Q2/Q3 as applicable; freeze one supported workload/runner, oracle/refusal pair and collector delta before scaling. |

Before each later measurement freeze, Test and the relevant owner must settle the exact
workload/layout, independent oracle, tool versions/commands (including Lean execution mode),
observable counters and cache controls. Tracer owners must supply authentic helper/evidence
boundaries before that row opens. These are local prerequisites, not a new dispatch queue.
VC53-E1, P6/P13, P10, PERF-A01 and all existing execution/admission gates retain their ordering.
