# Module: generator

The bounded theorem bridge uses the existing Core seed handoff, seed intake and
candidate normalization. Lemma references retain their real terminal obligations
and symbolic premises; generated VCs remain untrusted, with no kernel acceptance.

> Canonical language: English. Japanese companion:
> [../ja/generator.md](../ja/generator.md).

## Purpose

This module specifies phase-11 VC generation for `mizar-vc`.

The generator consumes the task-4 `SeedIntakeTable`, immutable `CoreIr`,
immutable `ControlFlowIr`, source/core provenance, proof hints, and verifier
policy inputs. It produces generation candidates that later task 8 normalizes,
classifies, maps back to seeds, and assigns deterministic `VcId`s to. It does
not parse source syntax, reconstruct missing checker payloads, discharge VCs,
call ATP backends, validate proofs, publish artifacts, or accept registrations.

Task 5 is specification-only. Rust source for theorem/definition and
registration-style correctness VCs is task 6; algorithm VC generation is task
7; normalization, classification, and `VcId` assignment are task 8.

## Gap Classification For This Spec

| ID | Class | Evidence | Handling |
|---|---|---|---|
| GEN-G001 | `spec_gap` | `generator.md` did not exist before task 5, while tasks 6-8 need a generation contract. | This task creates the English/Japanese generator spec without Rust source. |
| GEN-G002 | `external_dependency_gap` | `mizar-core` currently carries registration, redefinition, and reduction correctness through available definition/checker seeds and provenance rather than dedicated payloads for every registration-style condition. | Generate registration-style correctness VCs only from explicit core/checker seeds and provenance that are already present. Missing dedicated payloads are `DeferredExternal` or no-VC records, not fabricated obligations. |
| GEN-G003 | `test_gap` / `source_drift` | No `src/generator.rs` or generator tests exist before tasks 6-8. | This spec names the behavior and test obligations for the implementation tasks; task 5 changes no Rust source. |
| GEN-G004 | historical `external_dependency_gap`; exact exception resolved | Before Task 31, active source-derived `proof_verification` `.miz` runner support and extraction seams were unavailable. | Tasks 6-8 used Rust fixtures over explicit core/control-flow payloads; Task 31 adds the exact Task-180 source-derived exception, while broader corpus activation remains deferred under task 15 and the source-VC decomposition. |
| GEN-G005 | `external_dependency_gap` | `ObligationSeed` does not yet expose first-class theorem status dependency metadata or dedicated registration/redefinition/reduction correctness payload fields. | Task 6 preserves only namespaced explicit `CoreProvenance` markers supplied by upstream fixtures. Absent markers produce ordinary candidates or visible no-candidate records according to the seed kind/status; the generator must not infer these semantics from labels, generic paths, or source text. |
| GEN-G006 | `external_dependency_gap` | The current `ObligationSeedHandoff` carries flow-site metadata and goal formulas for contract, assertion, and invariant obligations, but it does not yet expose call-precondition, branch, match, range-loop, collection-loop, term-derived termination schemas, authenticated partial-call termination evidence, or complete ghost-isolation metadata. | Task 7 generates candidates only for explicit flow-derived seed rows that have `ControlFlowObligationSite` metadata and a goal formula. Missing proof families and zero-VC/static integration payloads remain visible no-candidate/deferred records instead of fabricated VCs. |
| GEN-G007 | `source_drift` / `test_gap` | After task 7 the Rust source has pre-normalized task-6/task-7 candidates, but no final `VcSet` normalizer, documented `VcKind` ordering rank, dense `VcId` assignment, or normalizer tests. | Task 8 implements the normalizer, documents the stable classification order below, and adds Rust tests for dense ids, seed accounting, duplicate rejection, deferred status preservation, expanded-mapping validation, and stable rendering inputs. |
| GEN-G008 | `deferred` | Status transitions, deterministic discharge, dependency slices, ATP translation, kernel/proof/cache/corpus integration, and source-derived corpus runner activation depend on later module specs or unavailable external seams. | Task 8 records those paths as out of scope and must preserve existing statuses instead of discharging, transitioning, slicing, translating, publishing, or fabricating external integration records. |

No `doc/spec`, `.miz` fixtures, expectations, or traceability metadata change
in task 5. This document refines existing architecture/spec requirements; it
does not introduce new language semantics.

## Inputs And Outputs

Required inputs:

- a validated `SeedIntakeTable` with every handoff row intake-accounted once;
- immutable `CoreIr` proof skeletons, theorem propositions, definition
  correctness payloads, proof hints, formulas, source maps, and provenance;
- immutable `ControlFlowIr` algorithm contexts, structured exits, contract
  sites, loop metadata, ghost/runtime facts, and termination metadata;
- explicit registration, redefinition, reduction, checker, cluster, and
  reduction-trace references when the upstream payload contains them;
- verifier policy inputs that affect status, premise restrictions, local
  unfolding, computation requests, or open/assumed handling.

Generator output is a pre-normalized candidate set:

- candidate VC records with stable seed references, owner references,
  generated formula references, local contexts, symbolic premise refs, proof
  hints, source/core provenance, and anchor ingredients;
- a VC-local generated formula table for split, instantiated, or schema-created
  formulas;
- seed-to-candidate bookkeeping with explicit zero, one, or expanded candidate
  cardinality;
- deterministic sort keys and classification ingredients consumed by task 8.

The candidate set is not final `VcIr`. It may not expose concrete `VcId`s, final
canonical ordering, final `SeedAccountingTable`, discharge evidence, dependency
slices, or ATP/backend text.

## Global Generation Rules

The generator must:

- consume only explicit `CoreIr`, `ControlFlowIr`, seed, provenance, and policy
  payloads;
- preserve the task-4 handoff order as input evidence while providing stable
  canonical sort keys for task 8;
- fail closed when required formula, source, owner, context, or provenance data
  is missing;
- represent skipped, invalid, deferred, policy-open, and missing-payload cases
  as visible candidate/status/accounting records;
- keep `NeedsAtp`-bound obligations concrete with full local context and proof
  hints;
- keep generated formulas in the VC-local table with provenance and generation
  schema versions;
- avoid mutating `CoreIr`, `ControlFlowIr`, the seed handoff, or upstream source
  maps;
- avoid any dependence on hash-map iteration, worker completion order, backend
  availability, local absolute paths, or timings.

The generator must not:

- infer a theorem, definition, registration, reduction, or algorithm obligation
  from raw syntax when the core/control-flow payload is absent;
- turn registration activation into proof acceptance;
- make an unavailable registration, redefinition, or reduction correctness
  condition available to downstream resolution as a fallback;
- silently drop local context, disabled seeds, policy-open obligations, or
  deferred external gaps;
- choose ATP encodings, backend process options, proof certificates, cache hits,
  kernel acceptance, or artifact schemas.

## Local-Context Construction

Every candidate VC gets a self-contained local context. ATP translation must be
able to encode the candidate without reading source syntax or reconstructing
semantic context.

Required context ingredients, when explicitly available at the obligation site:

- binder declarations, normalized binder roles, type predicates, sethood facts,
  and non-emptiness facts;
- proof assumptions, current thesis facts, local labels, diffuse-proof facts,
  contradiction assumptions, and scoped witnesses;
- symbolic citations from `by` justifications, grouped citations, bulk
  citations, and local proof labels;
- checker facts, generated facts, `qua` evidence, registration traces, cluster
  traces, and reduction traces;
- algorithm path conditions, branch facts, loop invariants, hidden immutable
  loop metadata, post-havoc facts, and structured exit contexts from
  `ControlFlowIr`;
- definition opacity inputs, permitted local unfolding requests, reduction
  policy inputs, and `by computation` requests;
- verifier policy inputs that affect status, dispatch, premise limits, or
  computation limits.

Context entries carry source/core provenance and a canonical context sort key.
The key is independent of insertion order and must be stable enough for task 8
to compute local-context fingerprints. Unknown or incomplete context is never
treated as an empty context: it must either make the candidate conservative,
deferred, or erroneous with diagnostics.

## Premise admission boundary

`VC-PREMISE-ADMISSIBILITY` separates raw obligation construction, source admission and logical evidence checking. These are distinct responsibilities. A self-consistent VC/context hash, earlier row ID or SAT refutation does not authenticate the source meaning of a premise.

### Source origins and supported paths

| Origin | Admission and retained context | Supported acceptance boundary |
|---|---|---|
| Local type guard / theorem citation | Checker and Core preserve resolved binder identity, set guard, source order and citation target; `generate_source_theorem_vcs` retains original context and dependencies. | `build_source_theorem_kernel_handoff` replays the whole raw graph and restricts the source profile to set-typed reflexivity. It checks earlier citation ownership/context, but proves the stronger local sequent using only the set guard; the original citation stays in target identity. This is not general earlier-claim adoption. |
| Registration / transparent attribute definition | `check_source_existential_registration_proof` authenticates source, typed arena and symbols; lowering and the bespoke generator retain definition owner, formal-to-actual substitution, object guard, source order and registration correctness leaves. | `prove_source_existential_registration` checks every leaf through ordinary Kernel and current policy before creating accepted activation inputs. A predicate defined by a false body does not assert that body as an ambient fact. General conditional registrations and declaration-time attributed inhabitation remain outside this bounded source profile. |
| Algorithm path/state / prior assertion | Source checking, Core/CFG and state projection retain algorithm/statement ownership, immutable inputs, current or snapshot values, assignment facts, branch guards and loop contexts. `PendingAlgorithmAssertion` points to its exact earlier goal in the same flow/algorithm. | VC validation checks formula, owner and source order; deterministic discharge excludes pending assertions and dependency slicing marks their support unresolved. State Kernel handoff refuses assertion-bearing profiles. Raw conditional generation supplies no clean acceptance for that chain. |
| Native direct return | Authenticated source/Core requests retain original guards, binders, immutable actual input, witness, algorithm/CFG/return site and obligation identity. | Native Kernel rules are conditional on supplied typed-input/environment premises. Proof adoption checks matching original requests, Core arena association, snapshot and current policy; whole direct-return acceptance requires E1 typing, single-valuedness and inhabitation, E4 return and E2 correctness together. Local success alone is insufficient. |
| Native unary child/caller | The bounded caller-ensures E4 route authenticates the original request and checks the callee existential before composing the caller return in the same Core. | `accept_source_unary_caller_ensures` conjoins original caller E1/E2/E4 adoptions with request/Core association and current policy. This child-dependent composition leaves currentness caller-owned and grants no symbol, status or general publication authority. |
| Imported/core facts | Generic ATP projection distinguishes imported facts, local hypotheses, cited premises and generated formulas; unsupported premise classes are refused. | Kernel checks imported statement/status/projection and exact local identity against its immutable caller context. Authentic dependency artifacts and source admission remain caller responsibilities; these generic APIs do not establish a general source import or lexical-proof route. |
| Policy inputs | Verifier policy controls scheduling, permitted evidence, taint and status; policy identity participates in adoption and reuse. | Policy inputs are not extra logical axioms. Generic status projection consumes selected evidence and supplied dependency metadata; it does not reconstruct source prerequisite closure. |

Implementation owners: [Checker registration](../../../../crates/mizar-checker/src/registration_resolution.rs), [Core lowering](../../../../crates/mizar-core/src/elaborator.rs), [VC generation](../../../../crates/mizar-vc/src/generator.rs), [VC validation](../../../../crates/mizar-vc/src/vc_ir.rs), [discharge](../../../../crates/mizar-vc/src/discharge.rs), [dependency slicing](../../../../crates/mizar-vc/src/dependency_slice.rs), [source handoffs](../../../../crates/mizar-vc/src/kernel_evidence_handoff.rs), [ATP projection](../../../../crates/mizar-atp/src/translator.rs) and [Proof adoption](../../../../crates/mizar-proof/src/status.rs).

### Checking, publication and reuse

The [Kernel soundness assumptions](../../mizar-kernel/en/soundness_argument.md#trust-model) require an authentic immutable caller context. Ordinary checking validates target/polarity, exact formula/source identity, imports, substitutions and its own SAT refutation. It intentionally permits genuine contradictory hypotheses in their supplied scope; satisfiability or a false-premise ban cannot replace source admission. Native Algorithm rules inspect their owned operational inputs; they are not a complete independent source-to-FOL checker.

The bounded [Driver candidate route](../../../../crates/mizar-driver/src/frontend_adapter/candidate.rs) reconstructs original source/Core/VC parents and the immutable Kernel context. [Artifact publication](../../../../crates/mizar-driver/src/frontend_adapter/artifact.rs) checks all theorem items in the bounded source module, selected roots, policy and witness binding before publishing accepted statements. General status projection is not this whole-module acceptance gate. [Cache validation](../../../../crates/mizar-cache/src/proof_reuse.rs) checks current owner-exported context, dependency/status/policy/schema metadata and footprint completeness; it cannot certify an incorrectly admitted premise. Native adoption currentness and authentic environment premises remain caller obligations. Generic artifact decoding checks structure, identity and witness relationships rather than replaying source semantics; Driver stored candidates are replayed separately. Proof-reuse scheduling remains unwired, and bounded theorem phases use `NoKey` for incomplete dependency footprints, so cache fixtures are not live source-proof restoration tests.

### Regression and unsupported boundaries

| Audit class | Existing boundary and remaining coverage |
|---|---|
| Unjustified falsum / prior-claim laundering | Genuine registration candidate tests reject false defining-body correctness goals; source handoffs reject altered graphs. They do not inject a semantically false premise with fully matching metadata into a general source proof, because that source admission route is absent. |
| Scope, state, guards and transitive support | Genuine Algorithm tests cover assignment/snapshot contexts and assertion-profile refusal; exact pending-assertion owner/order/goal checks also have unit fixtures. General nested lexical hypotheses and transitive conditional-claim adoption are unsupported. |
| Wrong declaration/stage / premature axioms | Registration proof precedes activation; the bounded mode request authenticates declaration owner/site/context and accepts builtin set only. General attributed declaration and model-extension ordering belongs to `DEF-INTRODUCTION-ORDER`, not use-site hash validation. |
| Pending/failed proof / stale reuse | Genuine candidate, publication and native adoption tests reject changed inputs, wrong snapshots/Core association and denied policy. Generic Kernel/import/cache mismatch fixtures test their local contracts, not source-level premise truth. |
| Legitimate contradiction hypothesis | Preserve Kernel's conditional logical rule. No genuine general source lexical-contradiction admission route is established by the bounded profiles above; generic evidence fixtures cannot supply that E2E claim. |
| Justified earlier conditional claims | Source theorem citations are identity-retained but unnecessary to the stronger checked sequent; pending assertions retain their prerequisite without adoption. A prerequisite-dependent accepted earlier theorem/assertion chain remains a regression gap for its future owning producer. |

Existing genuine test owners: [registration](../../../../crates/mizar-test/src/runner/tests/source_registration.rs), [Algorithm state](../../../../crates/mizar-test/src/runner/tests/source_algorithm.rs), [native return/adoption](../../../../crates/mizar-test/src/runner/proof_verification/term_proof_tests/source_algorithm_return.rs), [unary caller](../../../../crates/mizar-test/src/runner/tests/algorithm.rs) and [Driver candidates](../../../../crates/mizar-driver/tests/source_load/native_theorem_candidate.rs). Direct-return tests use actual frontend/checker/lowering; unary caller evidence tests also use runner-built typed adapters and are owner-level checks, not full Driver E2E. Fixture-only Kernel and Cache controls retain that limitation.

`FOL-OBLIGATION-EXPORT` must retain these origins, original versus checked sequent, exact guards/formulas, binder/state substitution, source/event/signature stage, required support and unresolved status. A general staged origin certificate, complete model-extension admission, source import closure and general conditional-claim composition remain unsupported here. This inventory authorizes no new acceptance route, export interface, owner gate or coverage credit.

## Step 3: Theorem And Definition VCs

Theorem, lemma, proof-step, and terminal-proof candidates are generated from
explicit proof skeletons and terminal goals in `CoreIr`.

Generation rules:

- instantiate theorem binders and type predicates from the core proof context;
- preserve the current `thesis` as the goal for terminal proof obligations;
- attach proof assumptions and scoped witnesses only inside their owning block;
- preserve cited premises from `by` justifications as symbolic `PremiseRef`s;
- preserve theorem status dependencies for clean, non-clean, open, assumed, and
  conditional theorem checks;
- record proof hints, local unfold requests, and computation requests as
  symbolic hints, not backend dispatch decisions.

Definition correctness candidates are generated only from explicit core
definition-correctness payloads. Supported correctness families include
existence, uniqueness, coherence, compatibility, consistency, reducibility, and
definition-specific sethood or non-emptiness obligations when the upstream seed
names such a condition. Generated formulas must carry the definition owner,
correctness kind, source/core provenance, seed reference, and generation schema.

Each ordinary theorem, proof-step, definition-correctness, or checker-initial
eligible seed generates one candidate unless this spec or a later owned spec
defines an explicit expansion schema. Any split of a conjunction, schema
instantiation, or generated helper formula must be represented in the VC-local
generated formula table and in task-8 seed mapping.

## Generated Core Obligation VCs

Generated core obligation candidates are generated from explicit core seed
kinds only. The required families are:

- generated non-emptiness obligations;
- generated sethood obligations carried by an explicit upstream handoff. This
  is compatibility for the existing task-6/task-8 payload/kind, not authority
  for a Task-30 source-derived generator;
- generated Fraenkel membership axioms.

These candidates use the core formula named by the seed when one exists, or a
VC-local generated formula when the generator must instantiate a schema from
explicit core payloads. The candidate must preserve the seed kind, owner,
source/core provenance, local proof path, semantic origin, and generated-formula
schema. Missing generated-obligation payloads are `DeferredExternal` or visible
no-VC mappings; the generator must not reconstruct them from source syntax.

Each generated core obligation seed generates one candidate unless a later
owned spec defines an explicit expansion schema. Task 8 records the concrete
seed-to-VC mapping and rejects duplicate ownership deterministically.

## Registration-Style Correctness VCs

Registration-style correctness covers registration, redefinition, and reduction
conditions only when explicit core/checker payloads are present. The generator
must not synthesize missing correctness obligations from registration
activation, inferred attributes, or raw source syntax.

When explicit payloads exist, candidate kind and provenance must distinguish:

- existential cluster existence;
- conditional or functorial cluster coherence;
- redefinition compatibility or coherence carried by the core/checker seed;
- reduction `reducibility` equality only. Simplification-order, size, and
  variable-occurrence rules are structural registration-time checks that reject
  invalid registrations and never become proof VCs;
- checker-initial carried obligations whose provenance identifies a
  registration-style owner but whose exact future seed kind is not yet stable.

For registration-style candidates:

- the registration label/FQN, owner item, activation boundary, and correctness
  condition are provenance, not proof acceptance;
- pending or failed correctness must remain unavailable to downstream
  resolution;
- unavailable dedicated registration/redefinition/reduction payloads are
  recorded as `DeferredExternal` or visible no-VC mappings with concrete
  reasons;
- reduction traces may be referenced as context or premise evidence only when
  the upstream payload explicitly records the applied rule.

## Step 4: Algorithm VCs

Algorithm candidates are generated from `ControlFlowIr` and the algorithm seed
rows prepared from it. The generator follows the structured Hoare-style schema
from the language spec and must not reconstruct control flow from source text.

The complete algorithm VC model includes these candidate families:

- call preconditions for each algorithm call;
- postconditions for every return edge and algorithm contract exit;
- assertion obligations;
- ordered branch/match contexts, `otherwise` and partial implicit failure;
  no match-exhaustiveness VC or legacy `exhaustive` syntax;
- while-loop invariant entry, preservation, break, continue, and
  decreasing-measure obligations; normal exit is successor context, not an
  exit VC;
- range-loop positive-step, invariant-entry, and invariant-preservation
  obligations for both `to` and `downto`; bounds and hidden indices are context,
  not standalone VCs;
- collection-loop finiteness, processed-set, invariant-establishment,
  invariant-maintenance, and order-independence obligations;
- recursive and mutually recursive termination obligations grouped by call
  graph component and decreasing measure;
- partial body-call continuations retain fresh `returns` and postcondition facts;
  terminating callers separately require normal-return evidence (§20.13.1);
- Pick non-emptiness obligations for every set-based or type-based Pick site,
  including ghost-only Pick sites;
- ghost-isolation static checking and ghost-only `Pick` erasure records;
  isolation produces no `GhostErasureSafety` proof VC.

Algorithm contexts must preserve:

- old-state assignment facts from the pre-state of an assignment;
- field-update alias identity from resolved lvalue paths;
- post-havoc loop contexts that forget or freshen may-write locations while
  preserving immutable hidden loop values;
- break exits without adding the loop's normal-exit `not C` fact;
- continue exits with invariant and decreasing checks when a measure exists;
- range-loop hidden values `a0`, `b0`, `s0`, `S0`, and hidden exit indices;
- Pick bindings as fresh site-local logical values with explicit
  non-emptiness/type-inhabitation obligations;
- ghost facts only in logical verification contexts, never as runtime
  dependencies.

Task 7 owns the concrete generator implementation only for the subset whose
flow-derived handoff rows currently carry explicit `ControlFlowObligationSite`
metadata and goal formulas: requires, ensures, assertions, and supported
loop-invariant phases. The remaining listed families stay visible
no-candidate/deferred records until upstream payloads and generated formula
schemas expose them explicitly.

### Staged set copies

`generate_set_copy_conditions` consumes a single staged Core body after CFG
checks. Its consumer checks builtin set guards, the supported contract profile
and every generated equality. Each goal carries its kind, actual formula ID and
two local symbolic value IDs. A returned parameter index is usable only when
all checks succeed. No proof, reusable VC artifact or E4/E5 claim is produced.

Start with distinct parameter values. Copies preserve identity until rebound.
Check every invariant equality at entry, including conjunctions. At an arbitrary
head give all written bindings fresh values, keep the frame, then identify the
values equated by the invariants. Compute the source map W from identity by
updating W(target) to the current W(source) for each write in order. Check
preservation on this substitution even without the true guard.

For a disequality guard, after k complete bodies each operand v reads its
original head value at W^k(v). Require equal head values at some positive k.
A repeated pair of binding IDs without equality fails this sufficient progress
test. An earlier exit needs no further iterations. Continue from the head with
the false guard equality alone added, including zero trips. Check all result
equalities at the actual return. Calls inside these loops, nested control,
other formula shapes and general termination remain outside this profile.

## Controlled Definition Unfolding

The generator may unfold or simplify definitions only through explicit policy
from `CoreIr` and proof hints.

Allowed inputs:

- definition opacity or transparency metadata;
- local unfold requests from proof hints;
- reduction registrations explicitly present in resolution traces or checker
  payloads;
- computation requests that remain symbolic until the discharge/computation
  policy fixes limits.

Unfolding output must be represented as generated formulas or premise refs with
source/core provenance. The generator must preserve opaque boundaries when no
explicit policy permits unfolding. It must not use traversal order, global
availability of a definition body, or ATP convenience to strengthen a goal.

## Step 5: Normalization And Classification Handoff

Task 8 owns final canonicalization, classification, and `VcId` assignment. The
generator supplies the inputs required for that task:

- stable candidate sort keys based on module, owner, source/core provenance,
  seed canonical key, generation schema, and expansion index;
- normalized binder and local-context ingredients where upstream APIs provide
  them;
- explicit `VcKind` classification ingredients and priority hints;
- symbolic premises sorted by stable references or marked conservative when
  sorting inputs are incomplete;
- generated formula provenance and schema versions;
- seed-to-candidate cardinality: no candidate, one candidate, or expanded
  candidates with dense zero-based expansion indices;
- incomplete-anchor markers when required anchor ingredients are unavailable.

Task 8 converts these candidates into canonical `VcIr`, assigns dense
within-snapshot `VcId`s, creates the final `SeedAccountingTable`, rejects
duplicates deterministically, and prepares fingerprint inputs. A matching
candidate key, source range, or future `VcId` is not cross-edit proof reuse.

## Task 6 Implementation Slice

Task 6 implements the first source module, `src/generator.rs`, for explicit core
seed families only. The public surface is a pre-normalized
`CoreGenerationCandidateSet` built from a validated `SeedIntakeTable` plus the
matching `ObligationSeedHandoff`.

Task 6 candidates preserve:

- the handoff id, seed origin, seed status, stable candidate sort key, and
  schema version;
- the selected `VcKind`, source reference, owner, local proof path, label,
  semantic origin, local context, symbolic premises, proof hint, goal formula,
  open status, provenance, and incomplete anchor;
- no-candidate records for skipped, deferred, error, missing-goal, and later
  generator-task seed kinds.

Before generating candidates, Task 6 recomputes the seed-intake table from the
same `ObligationSeedHandoff` and rejects the request unless the supplied
`SeedIntakeTable` matches it exactly. This rejects stale, partial, reordered, or
otherwise mismatched intake rather than silently omitting or resurrecting
obligations.

Task 6 supports these active seed kinds:

- `TheoremProof`;
- `DefinitionCorrectness`;
- `CheckerInitial`;
- `GeneratedNonEmptiness`;
- `GeneratedSethood`;
- `FraenkelMembershipAxiom`.

`AlgorithmContract`, `AlgorithmTermination`, and `GhostErasure` active seeds
are represented as visible `DeferredExternal` no-candidate records until task
7. Task 6 does not assign final `VcId`s, build a final `VcSet`, generate
algorithm VCs, transition status beyond `Open` / visible no-candidate records,
compute dependency slices, discharge obligations, call ATP, or activate corpus
fixtures.

Task 6 stable candidate sort keys are built from the module, generation schema,
owner, seed canonical key, source, core provenance, dense expansion index,
handoff id, and candidate kind. Context entries are sorted by core formula id
before dense context ids are assigned; original context insertion order is used
only as a tie-breaker for duplicate formula references.

Registration-style correctness is detected only from namespaced explicit
`CoreProvenance` markers such as `vc-registration-style:registration`,
`vc-registration-style:redefinition`,
`vc-registration-style:reduction`, or
`vc-registration-style:explicit-core-seed`. Labels, generic local paths, and
semantic-origin text alone do not classify a seed as registration-style
correctness. Otherwise `DefinitionCorrectness` and `CheckerInitial` remain
ordinary core/checker candidates or visible no-candidate records.

Explicit theorem status dependency markers such as `vc-theorem-status:clean`,
`vc-theorem-status:non-clean`, `vc-theorem-status:open`,
`vc-theorem-status:assumed`, and `vc-theorem-status:conditional` are preserved
as `VerifierPolicyInput` entries in the candidate local context. Absent
theorem-status payloads are not invented from labels, paths, semantic origins,
or source text.

Task 6 emits terminal proof goal candidates only when the upstream provenance
includes an explicit `vc-proof-goal:terminal` marker; otherwise `TheoremProof`
seeds remain proof-step candidates. Task 6 creates local definition unfold
requests only when an explicit `vc-unfold:*` provenance marker permits local
unfolding.

## Task 7 Implementation Slice

Task 7 extends `src/generator.rs` to generate algorithm candidates from
explicit flow-derived handoff rows. The input may include immutable
`ControlFlowOutput` so the generator can validate that a flow-derived seed's
`ControlFlowObligationSite` belongs to the referenced `ControlFlowIr` and can
classify loop-invariant phases from explicit CFG metadata. Raw source text,
labels, and generic semantic-origin strings are not algorithm payloads.

Task 7 may generate an open candidate for a deferred flow-derived seed when the
task-7 seed-intake rule has marked the row eligible and all of these conditions
hold:

- the row origin is `FlowDerived`;
- the entry has a `ControlFlowObligationSite`;
- the referenced `ControlFlowIr` exists in the supplied `ControlFlowOutput`;
- the seed kind and site kind form an owned task-7 algorithm family;
- the seed carries an explicit goal formula.

Seed intake preserves the original deferred seed status in bookkeeping while
using an eligible one-candidate mapping for goal-bearing flow rows. The
generated candidate uses `VcStatus::Open`. Task 8 owns the final seed-to-VC
mapping and must make this status transition auditable.

Task 7 supports these explicit goal-bearing site mappings:

- `Requires` -> `AlgorithmPrecondition`;
- `Ensures` -> `AlgorithmPostcondition`;
- `AlgorithmAssertion` and `StatementAssertion` -> `AlgorithmAssertion`;
- `AlgorithmInvariant` -> `LoopInvariant { phase: Entry }`;
- `LoopInvariant` -> `LoopInvariant` with phase `Entry`, `Preservation`,
  `Break`, or `Continue` when the supplied `ControlFlowIr` exposes the loop
  header or exit kind required to distinguish the phase.

Task 7 records these cases as visible no-candidate records:

- flow-derived algorithm rows without a `ControlFlowObligationSite`;
- rows whose referenced `ControlFlowIr` is missing from the input;
- algorithm rows with no explicit goal formula, including current
  `TerminationMeasure`, `PartialTermination`, `GhostPick`, and
  `GhostAssignment` rows;
- call-precondition, branch, match, range-loop, collection-loop, and Pick
  non-emptiness proof families not yet present as explicit handoff payloads;
- historical ghost-erasure rows as zero-VC/static-check integration data, not
  as a specification-backed proof family.

Task 7 algorithm context entries are symbolic and conservative. They may record
explicit site metadata such as site kind, ordinal, statement, block, loop id,
exit id, local id, assignment-effect id, and the matching flow id as
`VerifierPolicyInput` records or metadata-only local-context entries. They must
not invent path conditions, old-state assignment facts, alias identities,
post-havoc facts, hidden range values, branch facts, or ghost runtime facts when
those formulas are absent from the handoff or `ControlFlowIr`.

Task 7 may add a test-only `mizar-resolve` dev-dependency so Rust fixtures can
construct the `SymbolId` values required by `ControlFlowIr`. Production
`mizar-vc` code remains limited to `mizar-core` and `mizar-session` inputs.

## Task 8 Implementation Slice

Task 8 normalizes the task-6/task-7 pre-normalized candidate set into final
`VcSet` data. It assigns dense `VcId`s only within the current build snapshot,
orders concrete VCs by stable classification rank, candidate sort key, and
handoff id, and builds final seed accounting rows sorted by handoff id.

The task-8 `VcKind` classification rank is:

1. `TheoremProofStep`
2. `TerminalProofGoal`
3. `DefinitionCorrectness`
4. `RegistrationStyleCorrectness`, ordered by
   `Registration`, `Redefinition`, `Reduction`, `ExplicitCoreSeed`
5. `CheckerInitial`
6. `GeneratedNonEmptiness`
7. `GeneratedSethood`
8. `FraenkelMembershipAxiom`
9. `AlgorithmPrecondition`
10. `AlgorithmPostcondition`
11. `CallPrecondition`
12. `AlgorithmAssertion`
13. `LoopInvariant`, ordered by `Entry`, `Preservation`, `Break`,
    `Continue`, `Exit`
14. `RangeLoop`, ordered by `PositiveStep`, `RangeBound`, `HiddenIndex`
15. `CollectionLoop`, ordered by `Finiteness`, `OrderIndependence`
16. `Termination`
17. `PartialTermination` (existing validation/sort shape only; not
    source-generated by the current canonical specification)
18. `GhostErasureSafety` (existing validation/sort shape only; ghost isolation
    is a static check and not a source-generated VC)
19. `PolicyDeferredTraceability`

Future `VcKind` variants must be appended by an owning spec task before the
generator may emit them. Task 8 treats the existing candidate sort key as a
stable tie-breaker and duplicate-detection key, not as the sole source of kind
classification semantics.

Task 8 supports:

- `One` mappings for every concrete task-6/task-7 candidate;
- `NoConcreteVc` mappings for every visible no-candidate record;
- validation of the existing `Expanded` mapping shape in `VcSet`, while no
  task-8 generator family creates expanded candidates until an explicit
  expansion schema is introduced.

Normalization must reject duplicate candidate sort keys and duplicate seed
ownership deterministically. It must preserve source references, local
contexts, symbolic premises, proof hints, status, provenance, incomplete
anchors, and the original `seed_status` recorded by intake/generation. It may
append normalization provenance, but it must not discharge VCs, transition
policy status, compute dependency slices, call ATP, activate corpus fixtures,
or add new algorithm payload families.

## Task 20 Reuse-Identity Wiring

Task 20 completes the milestone's generated-obligation reuse identity wiring.
For every concrete generated candidate, the generator must build an
`ObligationAnchor` with stable source-shape, canonical-goal, and
canonical-context hash markers. The generator-owned source-shape hash is
available whenever source-shaped provenance is available, uses stable
source-shaped ingredients, and excludes `VcId`, source range, `SourceId`,
handoff id, candidate sort key, and dense owner row id. Canonical goal/context
hash markers are available only when `mizar-vc` has stable payloads for the
referenced formulas and context entries. Current CoreFormulaId-only generator
payloads therefore remain incomplete/conservative-unknown rather than hashing
raw upstream row ids.

Task 20 does not authorize cache reuse by itself. It only supplies stable
candidate ingredients to later consumers: complete `ObligationAnchor`,
canonical VC fingerprint, local-context fingerprint, dependency-slice
fingerprint, compatible verifier-policy fingerprint, and selected
proof-evidence hash. Matching `VcId`, source range, or anchor alone remains
insufficient.

## Task 30 Source-Derived Integration Contract

The exhaustive contract is canonical in
[source_vc_decomposition.md](./source_vc_decomposition.md). VC Task 31 must use
a narrow Core-aware adapter to validate the exact Task-180 direct terminal
proof-node relationship before candidate classification. The generic generator
currently sees only the seed handoff and would classify the real marker-free
seed as `TheoremProofStep`; Task 31 must instead classify that authenticated
structure as `TerminalProofGoal` without inserting or mutating provenance.

Tasks 32-55 own every broader source-derived family. In particular, a declared
entry `requires` is callee-body context and not a source-generated
`AlgorithmPrecondition` proof VC; loop normal exit and range hidden/bound values
are context unless an explicit canonical formula exists; simplification-order
and ghost isolation are static checks; no source `PartialTermination` or
`GhostErasureSafety` VC exists.
Task 30 assigns no source-derived family to the existing `GeneratedSethood`
compatibility kind: explicit mode-declaration sethood uses
`DefinitionCorrectness`, and Fraenkel sethood is accepted prerequisite evidence
rather than a VC. Source generation of `GeneratedSethood` requires future
canonical authority and its first real source.
Generated formula,
substitution, binder, path, trace, and old-state representations are extended
only with the first real owning family, never by an empty infrastructure task.
Current source behavior that differs from these canonical rules is
`source_drift` assigned to the relevant descendant, not authority to preserve
that behavior.

## Planned Tests

Task 6 must add Rust coverage for:

- theorem/proof-step terminal goals with explicit local contexts and symbolic
  citations;
- clean, non-clean, open, assumed, and conditional theorem status dependency
  preservation;
- definition correctness candidates for available existence, uniqueness,
  coherence, compatibility, consistency, reducibility, sethood, and
  non-emptiness payloads;
- generated core obligation candidates for generated non-emptiness, generated
  sethood, and Fraenkel membership axiom seeds;
- registration-style correctness candidates when explicit checker/core payloads
  are available;
- unavailable registration-style payloads recorded as deferred/no-VC rather
  than fabricated candidates;
- proof hints and local unfold requests preserved symbolically.

Task 7 must add Rust coverage for:

- goal-bearing algorithm precondition, postcondition, assertion, and
  loop-invariant candidates from explicit flow-derived sites;
- visible no-candidate/deferred records for unavailable call-precondition,
  branch, match, range-loop, collection-loop, term-derived termination, Pick
  non-emptiness, plus historical partial/ghost rows that Task 30 classifies as
  evidence-admission or zero-VC/static boundaries rather than source-generated VCs;
- conservative symbolic context preservation for explicit flow-site metadata,
  including loop header/backedge and break/continue exit classification, while
  not inventing old-state assignment facts, field-update alias identity,
  post-havoc facts, range-loop hidden metadata, branch facts, or Pick facts
  that are not present in the payload;
- deterministic ordering of algorithm candidates independent of traversal
  helper map iteration.

Task 8 must add Rust coverage for:

- deterministic candidate normalization and dense `VcId` assignment;
- complete seed-to-VC accounting with no-VC and one-VC mappings, plus
  validation coverage for the existing expanded-mapping contract;
- duplicate candidate or seed ownership rejection;
- stable rendering/fingerprinting inputs for local contexts, generated
  formulas, and incomplete anchors.

No active `.miz` proof-verification fixture is added by task 5 because runner
support and source-derived extraction seams remain external gaps.

## VC Task 31 Exact Task-180 Adapter

Task 31 adds one public borrowed adapter,
`generate_exact_task180_vc(ExactTask180VcInput)`, backed by the private
`generator/task180.rs` leaf. The input carries an immutable `CoreIr`, the
target `BuildSnapshotId`, and explicit generation/VC schema versions. The
adapter derives `VcModuleRef` from the Core package and module using the
length-framed UTF-8 form
`package=<byte-len>:<package>;module=<byte-len>:<module>`; it never derives
module identity from a source path or debug text.

The adapter atomically validates the exact Core Task-31 public/valid theorem,
`False` formula, pending proof, direct terminal node, active theorem seed,
source maps, references, ranges, and provenance. It constructs and validates
the empty control-flow output, singleton `ExistingCore` handoff, and freshly
recomputed `EligibleOneVc` intake internally. Only after those checks does it
use the existing candidate builder and normalizer to return one open
`TerminalProofGoal`. Failure returns `ExactTask180VcError` and exposes no
partial candidate set.

This is an exact structural exception to the generic marker-based terminal
classification and closes that `design_drift` only for Task 180. No terminal
marker is injected. The adapter performs no discharge, `NeedsAtp` transition,
ATP/kernel/proof-policy execution, theorem acceptance, fact publication, or
general theorem/definition/algorithm generation.

## Public Enum Policy

Task 17 classifies every `generator` public enum as a downstream
forward-compatible API surface. Each enum must keep `#[non_exhaustive]` so later
candidate, normalization, and handoff validation errors can be added without
breaking downstream exhaustive matches.

| public enum | decision |
|---|---|
| `ExactTask180VcError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `GeneratorError` | `#[non_exhaustive]` downstream forward-compatible surface. |

No exhaustive public enum exceptions are owned by this module. Internal
`mizar-vc` matches that intentionally enumerate current variants may remain
exhaustive.

## Bounded source return postconditions

`generate_source_algorithm_postconditions(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` validates the single-object-parameter flat profile, derives CFG/handoff and preserves existing intake/normalization. The immutable one-return case retains its Core-term equality representation. Initialized var/const, typed local writes and equality assertions use authenticated program-value versions: evaluate RHS before a write, preserve old facts and independent storage, then add the new equality/type guard. A single prefix-negated equality assertion retains existing Not(Generated(ProgramEquals)) rows with actual variable/write identities and both source formula ranges; all rows remain accounted for, and ensures stays equality-only. Each assertion goal sees its pre-context; later contexts carry that exact goal only as a pending dependency on its assertion handoff. Return substitutes the current value for result. Raw normalized contexts remain internal; complete source/owner/maps/provenance, write order and dependency links are validated atomically. Assertions and ensures yield open VCs, while metadata termination retains original-status NoConcreteVc accounting; no obligations yields the complete zero-VC result. Unsupported control flow, ghost picks or unsupported ghost flow, malformed or diagnostic input fail closed. Anchors and unresolved dependencies stay reuse-ineligible; no discharge, acceptance or terminating promotion occurs.

Non-unary object generation and the separate one-conditional profile require both `ALGORITHM_GENERATION_V2` and `ALGORITHM_VC_V2` and the [original checked syntax](../../mizar-core/en/elaborator.md#static-source-algorithm-lowering). Match ordered header, immutable CFG locals, initialized set, and each guard premise including unused inputs at loop cutpoints. The empty interface contributes no premise. Check same-value result typing against the returned object's guard or the checked zero literal independently of the clause. For one conditional with two direct returns, pair each exit with each plain clause and preserve the signed condition. Check the complete context and goal against source-checked operands and reaching definitions at assertions, loop entry, preservation and exit. Driver regenerates from source. The unary proof projections stay separate.

## Bounded void-claim generation

`generate_source_void_claim(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` authenticates the single earlier zero-parameter void algorithm with bare return, claim-anchored theorem seed, typed algorithm dependency, genuine quantified proposition and proof-local generalization/goal. The empty interface contributes no execution-variable binder or state premise. It derives a fresh CFG/handoff and uses existing intake/normalization for one open theorem-proof VC plus honest metadata-only termination accounting. The VC retains the ExistingCore seed dependency and related theorem, terminal and algorithm sources; malformed ownership, missing wrapper/dependency, nonempty execution interfaces and incomplete source/maps fail closed. No execution, theorem acceptance, reuse eligibility or Task274 evidence is inferred; state/snapshot claims remain deferred.

## Source existential-registration proof

`generate_source_existential_registration(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion,
&VcSchemaVersion) -> Result<VcSet, String>` validates the complete [Core
profile](../../mizar-core/en/elaborator.md#source-existential-registration-proof), including exact canonical definition labels and their real definition/backreferences, guard, body and sources; labels alone are neither premises nor evidence, and kernel definition substitution remains required. The original
registration seed maps through ordered Expanded accounting to exactly two open leaves: witness type
and attributed body under the actual capture-safe binder substitution.

Only this source operation maps the separate active nonempty seed to
NoConcreteVc(BuiltinSetInhabitation { origin }), preserving its real Exists-set goal and accounting
row. Generic intake still considers that active goal eligible for a VC. Independently validated base
inhabitation licenses the generated choice-type fact; the attributed goal is never assumed.
Missing/extra seeds, terms, formulas, leaves, source maps or owner links reject; no public reason/ID
or provenance text certifies acceptance.

## Three-registration source-proof extension

The implemented aggregate profile authenticates the whole Core graph and maps each original parent to ordered witness-type and complete attributed-goal leaves, yielding six Open VCs without changing the existing generator signature.
Retain three independently replayed active nonempty seeds and their own BuiltinSetInhabitation accounting; generic intake keeps its existing behavior. Shared type spelling or another parent's proof cannot satisfy a gate.
The conjunctive leaf uses an existing generated And over both witness attributes and both real guarded definition premises. Canonical labels alone supply no premise; no selected conjunct or theorem truth replaces the goal.
Resolve each VC through its actual parent, proof, origin and typed references; reject omitted/extra/cross-parent evidence. Preserve all original single-registration outputs and [handoff](./kernel_evidence_handoff.md#three-registration-source-proof-extension) replay.

## Bounded computation request generation

`generate_source_computation_request(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` validates the sole source-linked theorem, two separate zero occurrences, equality, terminal computation request and active theorem-proof seed/backrefs.
It retains the real Core goal and exact seed accounting through existing intake/candidates/normalization, attaching `ComputationHint::SymbolicRequest(ProofHintKey("by-computation(steps:<digits>)"))` from the actual request before normalization.
Steps spelling and source provenance are preserved; `0` remains an unlimited request, with no execution claim. The VC stays Open, without premises, discharge, policy substitution or reflexivity acceptance.
Core goal hashes stay conservative, dependency slicing retains an opaque computation dependency, and the request is ineligible as discharge/reuse evidence. The source route builds its active handoff directly from the validated Core seed; the generic Core-aware handoff explicitly defers computation terminals instead of dropping their request.

## Flat snapshot postconditions

The implemented snapshot extension uses `generate_source_algorithm_postconditions` after complete Core/CFG capture validation. Initialized ghost var/const use the existing program-value generations; runtime sinks still reject ghost dependencies. Snapshot capture leaves state and assumptions unchanged; the ordinary return postcondition remains Open.
Preserve every handoff row: ghost initialization retains its existing GhostErasure/NoConcreteVc accounting and termination its original unresolved status. A capture is neither a proof nor a ghost-erasure certificate; snapshot claim substitution, loops beyond the bounded while and postcondition failure beyond the bounded return Pick remain unsupported.

## Bounded while postconditions

`generate_source_algorithm_postconditions` additionally validates this one-loop Core graph and fresh CFG/handoff, including loop-owned header/backedge sites and the actual final return. Compute MayWrite from the authenticated body destination; at the cutpoint freshen only that local and preserve the immutable parameter. Entry initialization facts remain entry-only. Emit Open entry and preservation invariant VCs and an Open return VC; preservation uses the havoced invariant/guard context followed by the actual old-state assignment, while return uses the cutpoint invariant and negated guard, never body-write facts. Authenticate both invariant handoffs and the exact instantiated exit summary inside this source generator. Use existing LoopInvariantAvailable for the exit hypothesis and PremiseRef::ConservativeUnknown for unresolved dependencies, keeping real dependency slices reuse-ineligible; no typed dependency links or detached VcSet source authentication are promised; the body invariant is the induction hypothesis, not an accepted proof or a self-dependency. Preserve every handoff row and unresolved metadata-only termination; no decreasing VC, evaluation, discharge or promotion follows.

## Bounded runtime Pick postconditions

`generate_source_algorithm_postconditions` additionally authenticates the complete source-derived Pick/Return pair, contained ranges, distinct parameter/result/Pick/logical binders, bare-set predicate, single ExistingCore inhabitation seed and fresh CFG/handoff. Emit an Open `GeneratedNonEmptiness` VC for the actual `exists q. is_set(q)` goal without assuming the selected value, and an Open postcondition over exactly object(a), set(p), where p is keyed by the actual Pick statement. Substitute p for result; never infer p=a from type compatibility or distinctness from IDs. Preserve unresolved algorithm termination accounting; no builtin suppression, StableChoice origin, Discharged evidence or generic CFG redesign. Whole-result replay owns semantic authentication, and dependency/reuse remains conservative.

## Bounded unary child-request descriptor

`generate_source_unary_child_call_descriptor(source, typed, symbols, core, request)` consumes the [bounded Core producer](../../mizar-core/en/elaborator.md#static-source-algorithm-lowering) only after fresh Checker authentication and whole regenerated Core/request equality. Upstream errors precede `algorithms.unary_child.invalid_request` refusal. The descriptor remains contract-free: a retained caller ensures clause is refused before downstream obligations or their existing identities are produced. It returns existing-ID pairs `((formal, actual), (formal_guard, actual_guard), (callee_result, caller_result))` atomically. Original atomic object guards describe capture-free input instantiation; result slots record association only. Immutable Core/request retain the original Apply/Return/source joins.

This descriptor excludes schedulable E4 graphs, Kernel/Proof checking, evidence/adoption and semantic credit. The [child existential producer](#bounded-unary-child-existential) owns checked caller-input instantiation; Proof adoption remains separate. Result equality or terminating intent supplies no evidence. Ranges and syntax/environment generalization remain deferred.

## Bounded unary caller E2 request

`generate_source_unary_child_call_caller_e2_request(source, typed, symbols, core, request)` freshly authenticates through unchanged Checker unary checking and Core lowering, then compares the whole Core/request before requiring the retained caller `ensures result = actual`. Upstream errors precede local `algorithms.unary_child.invalid_caller_e2_request` refusal. The existing `(LocalContext, [VcGeneratedFormula; 4])` contains only the original caller object guard and a result declaration fresh above all authenticated parameter/result and Var IDs (checked addition). Empty policy inputs and provenance carry no evidence.

Rows are caller AlgorithmReturns with the exact rebuilt flow/Return/actual association, ProgramEquals of fresh result and actual, Implies, and Forall over the declared result. IDs are row indices; all rows are SplitGoal, values have no definition annotation. This requests `object(actual) |- forall r. (returns_caller(actual,r) -> r=actual)` without installing returns or ensures as a premise. Inputs remain immutable. This request excludes checking, Proof authority, acceptance/status, currentness, complete footprints/cache and promotion/publication. Old descriptor/E4/E1/child/direct-return/Proof routes continue to refuse clause-bearing unary pairs.

`check_source_unary_child_call_caller_e2_request_with_schema` first calls the unchanged five-input producer once, then projects its original guard, declared binder, caller relation and ordered equality into Kernel `check_unary_caller_return_postcondition_schema` once, with callee flow rebuilt from authenticated Core. It returns the entire unchanged tuple and actual same-call schema only on success; projection/flow or Kernel refusal retains the local E2 error and upstream errors pass through. The old `check_source_unary_child_call_caller_e2_request` delegates and discards only the scalar. No schema storage or later authority is added.

## Clause-bearing unary caller E1 typing request

`generate_source_unary_child_call_caller_ensures_e1_typing_request(source, typed, symbols, core, request)` calls the unchanged [E2 producer](#bounded-unary-caller-e2-request) once first, preserving authentication and errors. It replaces only row one's equality shape with `ProgramTypePredicate(object(original result))`, taking the result from row zero's AlgorithmReturns and retaining the exact context, four rows, metadata, binder and links. Under only the original object-input guard it requests `forall r. returns_caller(actual,r) -> object(r)`; returns remains an antecedent. Local shape refusal retains the E2 error. No checking, Proof or later authority follows; legacy refusals and E2 deferrals remain.

`check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema` calls that unchanged producer once first on identical inputs. It projects the original guard, fresh declared binder, exact caller target and atomic object conclusion, with callee flow rebuilt from authenticated Core, into existing [Kernel typing schema reporting](../../mizar-kernel/en/checker.md#bounded-unary-caller-e1-typing) once. Only success returns the exact whole tuple and actual same-call Kernel schema; upstream errors pass through and local refusal retains `algorithms.unary_child.invalid_caller_e4_request`. The old checker delegates and discards only the scalar. No requested schema is accepted or stamped. This checks only caller result typing under the original object-input guard; no schema storage, Proof or later authority follows.

## Clause-bearing unary caller E4 request

`generate_source_unary_child_call_caller_ensures_e4_request(source, typed, symbols, core, request)` calls the unchanged [E2 producer](#bounded-unary-caller-e2-request) once first, preserving authentication and errors. It retains the exact context, fresh binder and caller AlgorithmReturns row; the second row existentially binds that result over Generated(0), with ID 1 and original metadata. It returns existing `(LocalContext, [VcGeneratedFormula; 2])` without equality, implication or universal goal, requesting only `object(actual) |- exists r. returns_caller(actual,r)`. Impossible local shape refusal retains the E2 error. This grants no checking, witness, evidence or acceptance authority; the legacy E1/E4 routes still refuse caller ensures, and E2 plus this API still require the exact clause. All E2 deferrals remain.

`check_source_unary_child_call_caller_ensures_e4_result(source, typed, symbols, core, request)` calls that unchanged request producer once first. From the authenticated Core and descriptor it derives the callee flow/Return, actual input, fresh result and original guard, obtains genuine same-Core child evidence through the unchanged Kernel child rule, then invokes the unchanged caller composition rule. Only success returns the unchanged descriptor and existing opaque caller result atomically. Authentication errors retain precedence; local refusal is `algorithms.unary_child.invalid_caller_e4_request`. The result retains the actual witness and guard; equal cloned Core is checked in its own arena. Legacy refusals and all Proof identity/policy/adoption, whole acceptance/status, currentness, footprint/cache and publication deferrals remain.

## Clause-bearing unary caller E1 single-valuedness request

`generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request(source, typed, symbols, core, request)` calls the unchanged [ensures E4 producer](#clause-bearing-unary-caller-e4-request) once first, preserving authentication/errors, exact context prefix/policy inputs and first caller relation. Append a second result declaration with the next context ID, distinct sort key and checked successor variable; reuse the existential row's metadata for the same caller/flow/Return/actual relation with that second result. Append And, ordered ProgramEquals, Implies and Forall over both ordered declarations in the existing six-row tuple; appended rows are SplitGoal with empty provenance. Local shape/overflow/context refusal retains `algorithms.unary_child.invalid_caller_e4_request`.

Under only the original object-input guard this requests `forall r,s. (returns_caller(actual,r) & returns_caller(actual,s)) -> r=s`. Both returns remain antecedents; ensures, E1/E3 and child returns supply no premise or proof. No identity, adoption, storage or later authority follows; legacy refusals and E4 deferrals remain.

`check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema` calls that unchanged producer once first, preserving upstream errors. It projects the sole original guard, both declared binders, exact caller targets and ordered equality, rebuilds callee flow from authenticated Core, and invokes the existing [Kernel schema checker](../../mizar-kernel/en/checker.md#bounded-unary-caller-e1-single-valuedness) once. Only success returns the entire unchanged six-row tuple and actual same-call schema; local shape/flow/Kernel refusal retains `algorithms.unary_child.invalid_caller_e4_request`. The old `check_source_unary_child_call_caller_ensures_e1_single_valuedness_request` delegates and discards only the scalar. No requested schema is accepted or stamped; no storage, Proof or later authority follows.

## Clause-bearing unary caller E1 inhabitation request

`generate_source_unary_child_call_caller_ensures_e1_inhabitation_request(source, typed, symbols, core, request)` calls the unchanged [ensures E4 producer](#clause-bearing-unary-caller-e4-request) once first, preserving authentication and errors. It replaces only row zero's AlgorithmReturns shape with `ProgramTypePredicate(object(result))`, preserving the exact context, fresh binder, Exists row and metadata, and returns `request.actual` as witness in the existing tuple. Impossible local shape refusal retains the E2 error. Under the sole caller object guard it requests `exists r. object(r)` on all typed inputs, assuming neither returns nor requires/ensures. It grants no checking, evidence, identity, adoption or later authority. Legacy clause-bearing refusals and all E4 deferrals remain.

`check_source_unary_child_call_caller_ensures_e1_inhabitation_result` calls that unchanged request producer once first on identical inputs, preserving upstream errors. It projects the fresh declared binder, atomic object body, retained actual witness and sole original guard into unchanged [Kernel introduction](../../mizar-kernel/en/checker.md#bounded-e1-inhabitation-witness-introduction) once, using the guard as both child obligation and sole context. Success returns the entire unchanged tuple and same-call opaque `ObjectInhabitationCheck`; local refusal retains `algorithms.unary_child.invalid_existential_request`. Equal cloned Core receives evidence bound to that clone. Only caller object inhabitation is checked; all excluded later authorities remain separate.

## Bounded unary child existential

`generate_source_unary_child_call_existential_request(source, typed, symbols, core, request)` first authenticates the whole pair through the descriptor. Its existing-type tuple `(LocalContext, [VcGeneratedFormula; 2], CoreTermId)` retains only the original caller object guard as a CheckerFact, a fresh result binder, row zero `AlgorithmReturns(callee, flow, callee Return, actual, r)`, row one `Exists r` over row zero, and the actual witness. The complete immutable Core/request preserve source, Apply, Return and formal/actual/result-slot joins. This is a request without VcSet, seeds, scheduling or snapshot identity.

`check_source_unary_child_call_existential_result` regenerates that request and invokes the [Kernel instantiation rule](../../mizar-kernel/en/checker.md#unary-child-existential-instantiation) in the same call, returning the unchanged request and existing opaque result atomically. Upstream authentication errors precede `algorithms.unary_child.invalid_existential_request`. Original direct-return APIs remain unchanged. Proof identity/current-policy/adoption, caller E4 acceptance, E1 discharge, generic substitution, ranges and syntax/environment generalization remain deferred; this producer supplies no evidence, status, promotion, publication or coverage credit.

## Bounded unary caller E1 inhabitation request

`generate_source_unary_child_call_caller_e1_inhabitation_request(source, typed, symbols, core, request)` first calls the unchanged [child existential producer](#bounded-unary-child-existential), preserving whole fresh authentication and upstream errors. It retains the exact context, fresh binder, row metadata, existential row and actual-input witness; only row zero's shape becomes `ProgramTypePredicate(object(r))`. Under the sole caller object-input guard it requests `exists r. object(r)` on all typed inputs, assuming neither normal return nor requires/ensures. Impossible local shape refusal retains `algorithms.unary_child.invalid_existential_request`.

This tuple grants no checking, native adoption, identity, status, acceptance, currentness, cache, promotion or publication. E1 typing/single-valuedness, E2 and whole-algorithm credit remain separate; E4 and direct-return APIs are unchanged.

`check_source_unary_child_call_caller_e1_inhabitation_result` calls that request producer first on the same inputs, preserving upstream errors. It passes the fresh declared binder, atomic object body, actual-input witness and original guard to the unchanged [Kernel introduction rule](../../mizar-kernel/en/checker.md#bounded-e1-inhabitation-witness-introduction) once, using that guard as both child obligation and sole context. Success returns the unchanged tuple with an opaque same-Core `ObjectInhabitationCheck`; local refusal retains `algorithms.unary_child.invalid_existential_request`. This checking supplies only caller object inhabitation; all later authorities above remain separate.

## Bounded unary caller E1 typing request

`generate_source_unary_child_call_caller_e1_typing_request(source, typed, symbols, core, request)` first calls the unchanged [caller E4 producer](#bounded-unary-caller-e4-descriptor) once, preserving whole fresh authentication and upstream errors. Its existing `(LocalContext, [VcGeneratedFormula; 4])` retains the original context, caller returns row and fresh binder. Row one becomes object(result), row two implies returns to object, and row three universally quantifies the original result binder. Original row metadata is retained; appended rows are SplitGoal with empty provenance. Local shape refusal reuses `algorithms.unary_child.invalid_caller_e4_request`.

Under only the original caller object-input guard this requests `forall r. returns_caller(actual,r) -> object(r)`, with no return/requires/ensures context fact. The request producer supplies no checking.

`check_source_unary_child_call_caller_e1_typing_request_with_schema` calls that unchanged producer first on the same inputs, preserving upstream errors. It passes the exact caller target, declared result binder, atomic object conclusion, sole original guard and rebuilt callee flow to [Kernel typing schema reporting](../../mizar-kernel/en/checker.md#bounded-unary-caller-e1-typing) once. Only success returns the entire unchanged tuple paired with the actual same-call Kernel schema; local refusal retains `algorithms.unary_child.invalid_caller_e4_request`. The old `check_source_unary_child_call_caller_e1_typing_request` delegates and discards only the scalar. No requested schema is accepted or stamped. This supplies no Proof schema association, policy/native adoption, single-valuedness, E2, whole acceptance, status, currentness, complete footprint/cache, promotion or publication; raw identity unknowns/incomplete/cache-miss and child/E4/inhabitation/direct-return routes remain unchanged.

## Bounded unary caller E1 single-valuedness request

`generate_source_unary_child_call_caller_e1_single_valuedness_request(source, typed, symbols, core, request)` first regenerates the unchanged [caller E4 request](#bounded-unary-caller-e4-descriptor) once, preserving authentication and upstream errors. Its existing `(LocalContext, [VcGeneratedFormula; 6])` retains the original context prefix, policy inputs and caller returns row. Append one result declaration with the next context ID and a variable checked one greater than the original fresh result; both are fresh above the authenticated Core variables. Reuse the existential row's metadata for a second identical caller/flow/Return/input relation with the new result. Append And, ProgramEquals, Implies and Forall rows over both ordered result declarations; IDs are row indices, appended rows are SplitGoal with empty provenance. Local shape/overflow/context refusal reuses `algorithms.unary_child.invalid_caller_e4_request`.

Under only the original caller object guard this requests `forall r,s. (returns_caller(actual,r) & returns_caller(actual,s)) -> r=s`. Returns remain antecedents; E1/E3, requires/ensures, child returns and the function equation supply no premise or proof. It grants no checking, Kernel/Proof authority, identity, policy/native adoption, E2, whole acceptance/status, currentness, complete footprints/cache or promotion/publication; existing routes remain unchanged.

`check_source_unary_child_call_caller_e1_single_valuedness_request_with_schema` calls that unchanged producer once first on the same five inputs, preserving authentication and upstream errors. It projects both caller targets, both declared binders, ordered equality, sole original Core guard and rebuilt callee flow into [Kernel schema reporting](../../mizar-kernel/en/checker.md#bounded-unary-caller-e1-single-valuedness) once. Only success returns the whole unchanged six-row tuple and its actual same-call Kernel schema; local shape/flow or Kernel refusal reuses `algorithms.unary_child.invalid_caller_e4_request`. The old `check_source_unary_child_call_caller_e1_single_valuedness_request` delegates and discards only the scalar. No requested schema is accepted or stamped. No Proof association, identity, policy/native or later authority follows.

## Bounded unary caller E4 descriptor

`generate_source_unary_child_call_caller_e4_request(source, typed, symbols, core, request)` first regenerates the unchanged child existential, preserving whole fresh source/Core/request authentication and upstream errors. It returns existing `(LocalContext, [VcGeneratedFormula; 2])`: the same sole caller object guard and fresh result binder, with row zero targeting `AlgorithmReturns(caller, caller CFG flow, original caller Return, actual, r)` and row one existentially binding that result. Whole immutable Core/request retain the exact Return→Apply→callee/actual and formal/result-slot/source joins. It returns no child witness and creates no VcSet, seeds or scheduling identity.

`check_source_unary_child_call_caller_e4_result(source, typed, symbols, core, request, child)` first regenerates this authenticated descriptor, preserving upstream errors before inspecting explicit child evidence. It passes the exact caller relation and original guard to the [Kernel composition rule](../../mizar-kernel/en/checker.md#bounded-unary-caller-operational-composition), returning the unchanged descriptor and existing opaque result atomically; local refusal is `algorithms.unary_child.invalid_caller_e4_request`. Equal cloned Core requires newly checked child evidence in that arena.

The descriptor alone supplies no checked operational composition or normal-return evidence. Passive [Proof caller identity](../../mizar-proof/en/status.md#arena-local-caller-e4-association) adds no current-policy/adoption, E1/E2 or whole-algorithm acceptance; child identity cannot authorize the caller target. Unknown dependencies, cache misses and caller-owned currentness remain unchanged. No generic evidence, status, publication, complete footprint or broader-profile authority follows.

## Bounded direct-return E1/E4 producer design

`generate_source_algorithm_direct_return_requests(source, check, symbols, core, snapshot, generation_schema, vc_schema)` is a separate request-only route for the unchanged [idalgo source](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz): one immutable object parameter, object result, equality ensures and sole `return a`. The [fixture expectation](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.expect.toml) and existing postcondition generator stay unchanged. Calls, loops, Pick, recursion, groups, syntax inputs and premise exposure are excluded.

**Authentic input and relation.** Direct Checker/Resolver dependencies own source typing and resolved symbol authentication; Core owns lowering and CFG. Freshly check the same immutable resolved source, typed tree and symbol environment; lower and compare the complete Core graph, then derive and validate its complete CFG/handoff. Require the exact algorithm symbol, authenticated terminating intent, ordered object parameter/result guards, equality ensures, actual parameter return reference, complete sole-statement body, source maps and provenance. Missing requires means P=⊤. Supplied IDs, names, metadata or equalities authenticate nothing alone. The relation atom refers to that algorithm, flow and return statement with the actual immutable input and a separately bound candidate result; it means normal execution of this source body returning that result. It is an untrusted operational request, never an alias for equality, a function equation or checked evidence.

**Four separate Open goals.** Under only object(a), use capture-free, explicitly declared result binders: E1 typing is `forall r. returns(a,r) -> object(r)`; E1 single-valuedness is `forall r,s. (returns(a,r) & returns(a,s)) -> r=s`; E1 all-input inhabitation is `exists r. object(r)`; E4 is independently `exists r. returns(a,r)`. The actual returned a is available as a future inhabitation witness, not an emitted proof. Inhabitation assumes neither a return nor P. Uniqueness assumes neither E1/E3 nor ensures. E4 assumes neither declaration intent, the function equation, E2 continuation nor an accepted postcondition.

The new VcSet retains the original postcondition and expands its source seed to account separately for the four requests. Its goal-free PartialTermination row stays Deferred. Each request retains source/type/body/return/CFG associations, snapshot and generation/VC schemas through authentic regeneration; binders are declarations, never premises. Whole-result regeneration is required for semantic authentication; detached VcSet construction grants none. Incomplete dependency footprints remain conservative and reuse-ineligible. No proof policy or checker-schema receipt is invented; adoption must bind the actual checker and policy as well.

**Proof boundary.** Proof owns genuine Kernel checking, policy, per-obligation identity and atomic replay/adoption. The [existing source identity route](../../mizar-proof/en/status.md#source-algorithm-return-obligation-identity) and [return reflexivity result](../../mizar-proof/en/status.md#source-algorithm-return-reflexivity-status) cover only the old substituted postcondition. Open/missing/rejected/stale/cross-bound E1 blocks symbol introduction; E4 remains unavailable until independently checked. Accepted E1 cannot supply E4, and E4 cannot supply E1/E2. No status promotion, aggregate receipt, acceptance, coverage, E5 execution or import follows.

**Producer matrix (five cases).** Use authentic source/check/Core/CFG; compare whole formulas, contexts, seed accounting and provenance.

| Case | Producer outcome and separate proof control |
|---|---|
| Exact unchanged fixture | Compare complete output against actual upstream data; preserve old postcondition and Deferred termination, with four separate Open goals. |
| E1 typing | Reject missing/cross-bound parameter/result typing; return typing remains an Open goal requiring actual proof. |
| E1 single-valuedness | Two distinct quantified results share exactly the same execution relation/input; ensures/E3 never supply a premise or proof. |
| E1 inhabitation | Existential object result on all typed inputs, with no return/P assumption; no precondition-only witness generalization. |
| E4 and isolation | Independent return existential; stale/cross-source/check/Core/CFG and changed schema controls regenerate differently or refuse. Missing/swapped proof, declaration, old postcondition, continuation or stopping-only evidence cannot authorize adoption; this producer supplies no adoption. |

### Original E1 typing descriptor

`generate_source_algorithm_e1_typing_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` regenerates the authentic direct-return graph before selecting only Open E1 typing. Require its original single Forall result binder, implication, exact algorithm/CFG/return/input association in the AlgorithmReturns antecedent, atomic object conclusion and sole CheckerFact input guard/premise. Source/Core/CFG authentication remains with the unchanged producer; errors precede selection refusal.

Return `(VcSet, ContextEntryId, VcFormulaRef, VcFormulaRef, VcFormulaRef, DependencySlice)`: whole unchanged graph, original binder, antecedent, conclusion, Core typed-input guard and whole original raw slice. References describe the original formula without substitution, child scheduling, checking or proof credit. Preserve Open4/Deferred, unknown/incomplete/cache-miss states and caller-owned currentness. No environment interpretation, single-valuedness, adoption, symbol introduction, promotion, reuse or acceptance/coverage follows; formula-cycle hardening remains separate.

`check_source_algorithm_e1_typing_request` regenerates that descriptor first, preserving upstream errors and selection refusals. Project only its original binder, returns antecedent, object conclusion and Core guard to Kernel's [bounded typing rule](../../mizar-kernel/en/checker.md#bounded-original-e1-typing); return the complete unchanged six-tuple on success, otherwise refuse. No E4 converse, native evidence, Proof adoption or status change follows; the descriptor's Open4/Deferred and other exclusions remain unchanged.

`check_source_algorithm_e1_typing_request_with_schema` authenticates the same descriptor first and obtains the Kernel-owned `u16` schema through successful checking in that call; return `(unchanged six-tuple, schema)` atomically. Failure preserves `algorithms.direct_return.invalid_e1_typing_check`. The descriptor-only API delegates and discards only the schema. This scalar supplies no Proof policy eligibility or adoption.

### Original E1 single-valuedness descriptor

`generate_source_algorithm_e1_single_valuedness_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` regenerates the authentic direct-return graph before selecting only Open single-valuedness. Require the original two ordered distinct Forall result declarations, implication over exactly two AlgorithmReturns atoms sharing algorithm/CFG/return/input, matching ProgramEquals conclusion, and sole CheckerFact input guard/premise. Producer errors precede selection refusal (`algorithms.direct_return.invalid_e1_single_valuedness_request`).

Return `(VcSet, [ContextEntryId; 2], [VcFormulaRef; 2], VcFormulaRef, VcFormulaRef, DependencySlice)`: unchanged graph, original binders, original returns atoms, equality conclusion, Core guard and whole original raw slice. No native typing result is required. These are original formula projections without substitution, checking, new proof premises or credit. Preserve Open4/Deferred, unknown/incomplete/cache-miss states and caller currentness; environment interpretation, adoption, symbol introduction and acceptance remain excluded. Formula-cycle hardening remains separate.

`check_source_algorithm_e1_single_valuedness_request` authenticates that descriptor first, preserving producer/selection errors. Project its original ordered binder declarations, both returns atoms, equality and Core guard through Kernel's [bounded single-valuedness rule](../../mizar-kernel/en/checker.md#bounded-original-e1-single-valuedness). Return the whole unchanged six-tuple/raw slice on success; local refusal is `algorithms.direct_return.invalid_e1_single_valuedness_check`. No native typing prerequisite, Proof association/adoption, status change, symbol introduction or acceptance credit follows; all descriptor exclusions persist.

`check_source_algorithm_e1_single_valuedness_request_with_schema` authenticates the same descriptor first and obtains the Kernel-owned `u16` schema through successful checking in that call; return `(unchanged six-tuple, schema)` atomically. Failure preserves `algorithms.direct_return.invalid_e1_single_valuedness_check`. The descriptor-only API delegates and discards only schema. This scalar supplies no native typing prerequisite or Proof association/policy/adoption.

### E1 inhabitation witness-reduction request

`generate_source_algorithm_e1_inhabitation_witness_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` first regenerates the complete authentic four-request graph through the existing producer, preserving its errors. Select only the Open E1-inhabitation existential. Return the unchanged `VcSet`, actual returned `CoreTermId`, original `ContextEntryId` binder, instantiated child `VcFormulaRef::Core(parameter.ty_guard)` and entire original raw `DependencySlice`. The selected ID plus whole original set retain its goal, context, anchor and fingerprints; Proof's existing original-identity route remains authoritative for Proof identities.

The explicit binder-to-term pair describes substitution of fresh r by actual immutable a in object(r). Require the single existential binder, object body and distinct parameter variable; its atomic body contains no nested binders, so capture is impossible. The child is the authenticated object(a) input guard under the original typed-input context, a request descriptor rather than a new schedulable VC or checked premise. Preserve all parent formulas, provenance, Open requests, Deferred termination and incomplete/reuse-ineligible slice. The descriptor supplies no generic substitution framework, Kernel wire/evidence, checking, existential-introduction validation or Proof adoption, symbol introduction, status promotion, publication or acceptance/coverage credit.

### E1 inhabitation witness-introduction check

`check_source_algorithm_e1_inhabitation_witness` takes the existing descriptor
producer inputs and regenerates that descriptor before checking. Require the
selected original Exists with one result binder and an atomic, definition-free
object body. Its original context must contain exactly the sole CheckerFact
Core guard followed by that binder, with the guard as its sole local premise.
Project these original entries and body to Kernel's bounded borrowed schema;
invoke `check_object_inhabitation_result` with the actual witness, instantiated
child and entire original typed-input context. VC depends on Kernel for this
rule; Kernel does not depend on VC. Return the unchanged descriptor only after
the child/guard, substitution and introduction check succeeds. Upstream errors
retain precedence; association/check failures produce no descriptor.

This is a fresh local check. Raw unknowns and incomplete/cache-ineligible slices,
all four Open requests and Deferred termination persist. No evidence, Proof
identity/checker-policy binding, adoption, status, symbol, promotion, publication
or acceptance/coverage credit follows from this API. [Original E4 checking](#e4-checked-original-existential) is separate.

`check_source_algorithm_e1_inhabitation_result` uses that same fresh association
and returns the unchanged descriptor paired with Kernel's opaque borrowed
`ObjectInhabitationCheck`. The original binder/body/context are the inputs of the
result-producing check, rather than a target attached to earlier bool success.
The descriptor-only API delegates to this route. The result borrows only Core;
the whole returned set, selected ID, witness/child and raw slice retain authentic
original-request association. This API performs no Proof identity/policy consumption
or adoption; Proof owns the implemented [bounded native E1 consumption](../../mizar-proof/en/status.md#bounded-native-e1-result-consumption) and [inhabitation adoption](../../mizar-proof/en/status.md#native-e1-inhabitation-adoption). Currentness remains caller-owned.

### E4 operational-reduction request

`generate_source_algorithm_e4_operational_reduction_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` regenerates the complete authentic direct-return graph before selecting only its Open E4 existential. Return an existing-type tuple: unchanged `VcSet`, actual returned `CoreTermId`, original existential `ContextEntryId`, detached instantiated `VcGeneratedFormulaShape::AlgorithmReturns` and detached residual `VcGeneratedFormulaShape::True`, followed by the entire original raw `DependencySlice`. The original selected goal/context/anchor and Proof identity remain unchanged.

Require one fresh existential binder and the original relation's exact algorithm, CFG, sole return statement and immutable input. Substitute its candidate result with the actual parameter returned by that statement; the atomic relation has no nested binder. The resulting `returns(a,a)` to `True` pair requests the concrete operational step: evaluating the immutable variable yields that input, and the sole `Return` exits normally with it. This is an untrusted reduction proposal, not checked execution or a normal-return fact. The residual `True` supplies no proof of the operation or existential introduction. No equality alias, premise, relation interpretation, graph rewrite, new schedulable VC, evidence, checking, adoption, symbol introduction, status promotion, publication or acceptance/coverage credit is installed. All four requests stay Open, termination Deferred and raw slices incomplete/reuse-ineligible; calls, other bodies and arbitrary candidate-result reductions remain excluded.


### E4 authenticated validator handoff

`generate_source_algorithm_e4_validator_handoff_request` takes the operational-reduction producer's inputs plus a borrowed `[(CoreVarId, CoreFormulaId, T)]` environment. Regenerate the authentic E4 descriptor before inspecting that environment. Require exactly one binding matching the authenticated immutable parameter and its guard; malformed bindings yield no handoff. Return only existing tuples: `(original_descriptor, (core, algorithm_id, environment), (statement_id, returned_term_id, &value))`. The raw slice retains the selected target ID. Preserve the descriptor's entire original graph, existential binder, raw slice and detached shapes; borrow the exact supplied Core, environment and opaque value without copying or interpreting it.

The input tuple is the exact request to Kernel's [conditional validator](../../mizar-kernel/en/checker.md#bounded-varsole-return-local-validation); the output tuple is its expected local association, not a checked result. This function never invokes Kernel. Initialization and semantic satisfaction of the parameter guard remain explicit caller premises; guard IDs establish association only. No environment premise is installed into the VC context. Kernel checking, original E4 proof, existential introduction, result typing/contracts, Proof identity/currentness/policy binding and adoption remain separate. Four requests stay Open and termination Deferred, with no evidence, symbol, status, publication or acceptance/coverage credit.

### E4 checked local request

`check_source_algorithm_e4_local_request` takes the handoff's arguments and calls it first, preserving upstream errors. Invoke unchanged Kernel `check_sole_return_var` on exactly the returned input tuple. Require actual statement/term IDs and borrowed-value pointer identity to match the expected output; refusal returns an error, and only success returns the unchanged original descriptor. Arbitrary T needs neither Eq nor Clone; no value is interpreted or copied.

This is conditional local checking under the handoff's caller premises, with no semantic environment association or original AlgorithmReturns proof. E4 existential introduction, Proof identity/current-policy binding and adoption remain deferred. The descriptor/raw slice and Open4/Deferred states stay unchanged; no generic evidence/status/reuse or broader credit follows.

### E4 checked instantiated child

`check_source_algorithm_e4_instantiated_request` takes the operational-reduction
producer's arguments and calls it first, preserving errors. Authenticate the
original E4 existential's result binder, sole typed-input Core CheckerFact and
premise association; pass the full instantiated AlgorithmReturns tuple, actual
witness and original assumption to Kernel's [symbolic child rule](../../mizar-kernel/en/checker.md#symbolic-instantiated-algorithmreturns-child).
Only success returns the unchanged original descriptor; refusal is atomic.
This checks `returns(a,a)` under the symbolic typed-input assumption, without
interpreting opaque runtime values or altering the local consumer's premises.
This child consumer leaves original E4 existential introduction, semantic environment
association and Proof identity/current-policy binding/adoption deferred. Whole raw unknowns,
incomplete/cache-ineligible slices, Open4/Deferred and all credit exclusions persist.

### E4 checked original existential

`check_source_algorithm_e4_existential_result` takes the operational-reduction
producer's arguments and calls it first, preserving errors. Authenticate the sole
original existential binder, original AlgorithmReturns body, typed-input Core
CheckerFact and exact premise association. Pass that original tuple, unchanged
binder, actual witness and original assumption to Kernel's
[existential rule](../../mizar-kernel/en/checker.md#original-algorithmreturns-existential).
Success pairs the unchanged descriptor with the genuine Kernel
`AlgorithmReturnsExistentialCheck` produced in that same authenticated call.
`check_source_algorithm_e4_existential_request` delegates and drops only the result,
preserving its descriptor-only behavior. No earlier boolean or detached
child/residual supplies proof; the instantiated-child consumer remains independent.
[Proof original identity association](../../mizar-proof/en/status.md#original-e4-request-identity-association) is separate. Proof owns bounded [current-policy consumption](../../mizar-proof/en/status.md#original-e4-current-policy-consumption) and [native original-E4 adoption](../../mizar-proof/en/status.md#native-original-e4-adoption).
Semantic environment association, separate E1 duties and broader body interpretation remain deferred. Whole raw
unknowns, incomplete/cache-ineligible slices and cache misses, Open4/Deferred and
all evidence, symbol, promotion, publication and acceptance/coverage exclusions persist.

## Reflected Algorithm Obligations

§§20.7/20.13.1 require E1 typing/inhabitation/single-valuedness and verified E2 partial correctness; E4 normal return applies in terminating/promotion contexts, not to every partial definition.
Consume complete core/CFG input with context/C; retain Adm/InputOK and compatible-environment guards, never declarations as proof.
Child preconditions/normal return, failure, ranges, invariants and the selected decreasing measure belong to the generated obligations.
Tests accept guarded partial correctness without E4 where permitted, including guarded open syntax; reject missing all-input result inhabitation/single-valuedness, continuation-only child return, missing implicit-failure handoffs for legal omitted partial match endings and unverified promotion/equation labels. Selected-measure, child requires/return and explicit/implicit failure controls retain complete guards.
Existing symbolic computation requests remain Open transport; E5 execution and publication belong to their actual producers.

## Reflected Formation Requests

Generate source-authenticated conditional library and all-input Binder formation goals from provisional requests, independently of algorithm E1/E2/E4. Retain finite KΓ/Adm equivalence, range/construction/uniqueness, exact premise and UID/context/C bindings; Open goals cannot certify formation. Proof acceptance returns to Checker before the corresponding formation-dependent checked or runtime consumer.

### Formation dependency inventory and request-only design

This is a documentation design, not an implemented request format. [§13.10](../../../spec/en/13.term_expression.md#1310-function-binder--) and [§20.5.3](../../../spec/en/20.algorithm_and_verification.md#2053-reflected-syntax) determine applicability. Require only the selected operation's stated prerequisites: structural retrieval/matching and T7 can use open Var nodes without current mathematical values; formation and meaning require their own conditions. Neither structural access nor a vacuous universal claim supplies a domain element or compatible environment.
The [pinned library inventory](../../mizar-checker/en/typed_ast.md#pinned-library-inventory) owns exact references, conditional premises and missing D1–D3 certification routes. Each applicable use must bind the actual instantiated proof and its premises to its resolved declarations, original types/attributes, source/tree, ordered UIDs and retained context/C; a library name, scheme name or accepted unrelated instance is insufficient.

| Request dependency | Required authentic inputs and conditional obligation | Missing production route |
|---|---|---|
| Selected classification/use | Resolved/desugared term or formula, complete explicit/implicit value arguments, signature/application guards, opaque saved original and free UIDs, original type/view premises. R1 correspondence and R2 insertion context remain distinct. | AST-PARSE/resolved reflected records and AST-TYPE formation intake. |
| Fresh Binder domain/codomain | Construction mode fixed before resolution; outer declaration types and expected certified Function/PartFunc or exact carriers determine A/B, independent of fresh UIDs. Every input satisfies the head type; no individual assumption or invented image/carrier. | Certified type/carrier inputs and per-use compatibility request generation. |
| Multi-head Binder | Ordered distinct heads, left-nested Pn/Dn factors in the outer context, certified pair/product laws and finite decomposition; extend with all heads at once. No arbitrary subset-product or dependent-head generalization. | Library binary foundations/derivation and reflected product/decomposition requests. |
| Body/range/view | For every packed input in the actual A, extended-context compatibility, body typing/application and E(u)∈B with used premises. Dependent original types use that environment; a fixed view needs an all-input proof. Restriction follows full construction. | All-input formation goals and matching validated instances. |
| Construction/uniqueness | Actual well-formed certified scheme instance with exact dom=A, rng⊆B, pointwise values and uniqueness, including B={}⇒A={}. A PartFunc expectation does not shrink a new Binder's actual A. | Applicable scheme-premise validation and per-use construction/uniqueness evidence. |
| Empty domain | Supported syntax/types and certified construction still required. Empty A yields the empty function without current head/body values or a body environment; no inference of factors from A={}. | Genuine empty-domain validation through the same formation route. |
| Capture/reconstruction | Saved actual A, input types, complete ordered capture group, outer/extended contexts and capture-specific C/default B. Function expects A=A0; PartFunc expects A⊆A0, retaining A. Explicit B' retains range proofs; bare Var equality cannot identify C. R2 preserves free UIDs, renaming only colliding inner binders and dependent references. | Authentic capture/C correspondence, per-use reconstruction goals and adoption. |
| Finite KΓ/Adm | Classification-row records of only used type/attribute/dependency/application/view conditions and proof of AdmΓ(ρ) iff ∧KΓ(ρ). Retain quantified restrictions/local implication guards; finite formulas are not enumerated or replaced by all ambient assumptions. | Reflected condition-record producer and equivalence validation. |
| M1–M3 | Conditional compositional node meanings include implicit values/signatures/guards; pure R1 correspondence, mixed R2 meaning and saved opaque term/formula/FV context require their actual foundations. Boolean terms and truth conditions remain distinct. | Conditional foundation requests and Proof validation. |
| M4 | Binder meaning uses the preceding all-input construction in internal extended environments, including empty A, without a new kernel lambda rule or unconditional public val_at. | Per-use Binder evidence joined to conditional valuation. |
| M5–M7 | M5 retains current Adm and proves updated compatibility equivalence; v is interpreted before update. M6 additionally needs local valid_at and UID-independent return type or justified view. M7 requires both environments compatible and agreeing outside the changed UID, plus structural non-occurrence, not its converse. UID substitution avoids capture, includes type/domain references and never re-enters inserted terms. | Guarded update/view/non-occurrence/substitution requests and accepted instances; expanding valid_at proves no condition. |

Actual seams and ownership:
- Checker input: [syntax Binder nodes](../../../../crates/mizar-syntax/src/ast.rs), [resolver collect_declarations](../../../../crates/mizar-resolve/src/names.rs) and [Checker source-context installation](../../../../crates/mizar-checker/src/type_checker.rs) supply bounded mathematical Binder shape/head/context metadata. Resolver rejects algorithm/match and explicit expr-annotation hosts; this is not authentic reflected classification or all-input formation. [BindingEnv/BindingContextOwner/BinderIdentity](../../../../crates/mizar-checker/src/binding_env.rs) retain identities, not KΓ or compatible valuation environments. [SourceEvidenceRequestKind](../../../../crates/mizar-checker/src/source_evidence.rs) has no reflected formation payload.
- Core transport: [provisional formation boundary](../../mizar-core/en/core_ir.md#provisional-formation-transport) owns zero-credit preservation of authentic provisional formulas/structure and exact inputs. [Core IR](../../../../crates/mizar-core/src/core_ir.rs) and [elaborator](../../../../crates/mizar-core/src/elaborator.rs) have no reflected formation transport; existing checked lowering cannot be substituted for that route or used to execute provisional requests.
- VC requests: [generator](../../../../crates/mizar-vc/src/generator.rs) has source-theorem, symbolic-computation and algorithm-postcondition generation, not reflected formation goals. Existing Open requests discharge nothing. Future formation requests must preserve the table's exact conditional meaning independently of E1/E2/E4, then reach Proof; they need not already contain accepted formation evidence.
- Proof acceptance: [formation evidence policy](../../mizar-proof/en/policy.md#formation-evidence-boundary) owns genuine library/per-use validation. [ProofStatusProjectionInput/ProjectedProofStatus](../../../../crates/mizar-proof/src/status.rs) and [Kernel imported/formula evidence](../../../../crates/mizar-kernel/src/checker.rs) consume/project supplied evidence; neither produces reflected formation authority.
- Checker adoption: [formation boundary](../../mizar-checker/en/typed_ast.md#reflected-syntax-formation) owns re-entry of genuinely accepted evidence matching the original request, exact premises, current source/tree, library version/content/declaration, types/UIDs/context/C. Open/rejected/missing, stale, wrong-premise, cross-context or swapped evidence blocks adoption. No production adoption join exists; regenerate without weakening the requested meaning. Only after adoption may final checked Core handoff proceed; runtime execution, algorithm-contract acceptance and public-fact import need their separate producers.

Existing [Binder parser tests](../../../../crates/mizar-test/src/runner/tests/binder.rs), [resolver binding tests](../../../../crates/mizar-resolve/src/labels/tests.rs), [Kernel evidence tests](../../../../crates/mizar-kernel/src/formula_evidence/tests.rs) and [Proof status tests](../../../../crates/mizar-proof/src/status/tests.rs) cover syntax/identity or generic evidence controls. They do not exercise this request→proof→adoption route. Genuine accepted versus Open/failed all-input and empty-domain formation, used-only KΓ/equivalence and conditional M1–M7, wrong/missing premise, stale UID/context/C, capture collision, same-name library impostor and swapped-evidence rejection remain deferred until authentic producers exist. Formation alone must not satisfy E1/E2/E4 or authorize T4/T6 import. No executable coverage or acceptance is supplied by this inventory; unresolved foundational/acceptance meaning remains human-owned.

## Full Computation Closure Admission

Source-owned R6-A/B closure/classification preparation may precede R3; R6-C uniqueness-goal generation, including VC58 same-package Open goals, requires R3 validated exports.

Future computation admission covers every direct/transitive evaluated algorithm through authentic local or validated exported bodies/dependencies, including internal private helpers. For each value-returning callee with non-ghost Pick or unordered set iteration, retain type/precondition guards and the complete ensures uniqueness goal (§20.9.2), or the exact result=t/result=true iff φ exemption with no result occurrence in t/φ. Procedures themselves do not acquire this obligation; non-trigger value-returning controls have neither a non-ghost Pick nor an unordered set loop. Ordered sequence plus non-ghost Pick and ghost Pick plus unordered set loop still trigger the requirement. Missing closure/classification/contract inputs block admission. Tests cover each applicability boundary, imported/transitive nondeterministic callees, genuine proof/exemption versus Open/failed goals, stale contracts/group/call/dependency data and forged exemptions, for explicit computation and ground-evaluation discharge alike.

## Source theorem VC generation

`generate_source_sequent` lowers the checked local or importing sequent and
returns its Core together with the complete raw `m-seq` graph for Proof and export.

`generate_source_theorem_vcs(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` owns only the existing generic raw generation block in generator.rs.
Run build_control_flow_ir, build_obligation_seed_handoff and SeedIntakeTable::try_from_handoff, preserving their existing validations and Display error text.
Construct VcModuleRef from actual Core package/path UTF-8 byte lengths and values as `package={}:{};module={}:{}`; use actual intake, handoff and Some(flow) in CoreGenerationCandidateSet::try_from_seed_intake with the supplied generation schema.
Then try_normalize with the supplied VC schema/snapshot, actual core.source_id() and those candidates, preserving Display errors and the exact original graph.
Three direct production callers belong to the same task: Proof canonical inputs, VC theorem-handoff replay and fresh Proof theorem reflexivity checking. Registration's bespoke generator and independent test construction stay unchanged.
At the first caller preserve lower/roots/Core56 before generation; at replay preserve selected lookup before generation and whole equality/profile checks afterwards, using that selected anchor's actual generation schema and set VC schema/snapshot. All old surrounding statements, validations, structures, order and errors remain unchanged.
This is not a theorem-profile validator, source seal or acceptance/currentness API. Add no type, field, adapter, helper, dependency, encoder, receipt or new validation; preserve anchors, statuses, schemas and all generic behavior.

## Production obligation export boundary

This approved boundary governs the bounded profile below; it does not freeze a general wire schema. It supersedes the preliminary static inventory with the production paths present at `5743abecf`. The existing [premise-admission boundary](#premise-admission-boundary), [definition-introduction boundary](../../mizar-checker/en/source_mode_definition.md#inhabitation-request-and-initial-obligation-boundary) and [Kernel logical/native distinction](../../mizar-kernel/en/soundness_argument.md#conditional-logical-boundary) continue to own admission and acceptance; this projection changes neither. Export remains untrusted input to independent Translation Validation, not a proof of parsing, source translation, P=>R or Kernel soundness.

### Current production inventory

Paths below are under `crates/`; symbols identify implementation seams rather than a promised new API.

| Actual producer / consumer | Available material and export limit |
|---|---|
| `mizar-core/src/core_ir.rs`: `ObligationSeed`, `CoreTermKind`, `CoreFormulaKind`; `mizar-checker/src/type_checker.rs`: `check_source_theorem_registration_closure` | Seeds retain owner/source/context/optional goal and theorem, correctness, generated, Algorithm and erasure origins. Core includes language-specific terms, type predicates and errors; it is not itself an independent FOL encoding. The bounded theorem admission uses an empty registration database and refuses registration-dependent inputs. |
| `mizar-vc/src/generator.rs`: `generate_source_theorem_vcs`, `CoreGenerationCandidateSet::try_from_seed_intake` / `try_normalize`; `generator/task180.rs`: `generate_exact_task180_vc` | Source/Core → CFG → handoff/intake → candidates → raw VcSet. The theorem-named helper is generic raw generation, not all production generation: separate registration, computation, void-claim, Algorithm contract and direct/unary request producers also exist. Request-only tuples need inventory entries even when they create no VcSet/seed. |
| `mizar-vc/src/vc_ir.rs`: `VcSet`, `VcIr`, `SeedAccounting`, `SeedVcMapping`, `PremiseRef` | Complete generated-formula/VC tables, original seed mapping, anchors, local contexts, symbolic premises, goals and statuses are accessible without ATP selection. One/expanded/no-concrete mappings distinguish deferred, invalid, missing-goal, builtin and policy cases. Symbolic premise references and operational/generated formula kinds require owner material or explicit unsupported disposition. |
| `mizar-vc/src/discharge.rs`: `try_discharge`, `DischargeEvidenceRecord` | Discharge preserves formula/seed inventory while updating status/provenance and producing replay inputs/explanations. Rules include tautology, local contradiction/fact, trace, definition reduction and bounded computation; pending Algorithm assertions are excluded from fact/contradiction discharge. Export the pre-discharge content and separate resulting observation/evidence. |
| `mizar-vc/src/kernel_evidence_handoff.rs`: `build_source_theorem_kernel_handoff`, `build_source_theorem_discharge_kernel_handoff` | Raw regeneration authenticates the graph; bounded set-reflexivity can drop original citations and prove a stronger guard-only sequent while retaining original target identity. The configured discharge/ATP handoff is singleton and NeedsAtp-only. Both original and actual checked premise bodies must survive export, with the explicit stronger-sequent relation. |
| `mizar-core/src/elaborator.rs`: `source_theorem_formula_payloads`, `source_theorem_core_semantic_payload`; `mizar-vc/src/vc_ir.rs`: `source_theorem_canonical_components`; `dependency_slice.rs`: `DependencySlice` | Reuse bounded canonical Core/VC bytes, symbol/variable manifests, anchors and dependency completeness/unknown families. They do not supply general historical signatures, premise authority or full prerequisite validity. A digest authenticates association only; export the corresponding bodies and exact source/variable interpretation. |
| `mizar-atp/src/translator.rs`: `translate_declarations`, `translate_source_theorem_sequent`; `problem.rs`: `AtpProblemParts` | Status/profile-restricted lowering supplies backend declarations/axioms/conjecture, type/symbol maps, provenance and target binding. TPTP/SMT encoders cover selected problems only; no forced translation of discharged/open/native/unsupported cases. Record backend format, polarity and map to original and checked sequents. |
| `mizar-driver/src/frontend_adapter/vc.rs`: `native_theorem_kernel_handoff_with_core_vc_parents`; `candidate.rs`: bounded Vampire check; `mizar-proof/src/status.rs`: `check_source_kernel_handoff` | Driver authenticates original source/Core/VC ancestry; candidate checking compares manifests, formula bodies, substitutions, provenance and final goal before constructing immutable Kernel context. Proof separately constructs context from local/cited/generated formulas and refuses imported requirements in this bounded consumer. Capture the actual invocation, not a reconstructed expected context. |
| `mizar-kernel/src/checker.rs`: `KernelEvidenceCheckInput`, `check_kernel_evidence`; `sat_encoding.rs`: `encode_formula_evidence` | Exact target, parsed evidence, optional context, check-kind, policy and limits feed substitution/equality/CNF/SAT checking. ProofObligation negates G; ConsistencyCheck asserts G and proves no goal. Ordinary formula trees are Atom/Not/And/Or, not a general quantified calculus. Generic PolicyBoundedBuiltin admission lacks context matching; current VC/ATP producers refuse it, so a designation cannot become exported justified background. |
| `mizar-kernel/src/checker.rs`: sole-return, typing, single-valuedness, existential, object-inhabitation and unary caller/child APIs; `mizar-proof/src/status.rs`: native consumers; `mizar-driver/src/request.rs`: current unary consumers | Native checks inspect Core and sometimes rebuild CFG under caller guard/environment/currentness premises. Logical wires can follow native prerequisites. Export original request/input/target, actual rule/result and composition edges separately; no FOL equivalence, generic evidence or whole-Algorithm validity follows from local success. General Algorithm scheduling is absent from the registered theorem phase chain. |
| `mizar-checker/src/source_mode_definition.rs`: `validate_input_rows`; `type_checker.rs`: dependent mode/functor checking; `registration_resolution.rs`: `evaluate_existential_candidate` | B2 retains bounded source/request/site bindings and activated registration pattern/correctness/evidence/guard checks. General attributed declaration consumers, historical declaration environments, old/new signature events and stage-local evidence association remain unavailable. B1's general lexical/import and accepted conditional-claim chains remain unsupported. |
| `mizar-proof/src/policy.rs`: `evaluate_candidate`; `mizar-artifact/src/verified_artifact.rs`: `ObligationMetadata`; `proof_witness.rs`; `mizar-proof/src/witness_store.rs` | Policy distinguishes checked, externally tainted, assumed/open and diagnostic outcomes. Artifact/witness JSON contains projected IDs, summaries, identities/status and witness references, not complete premise/goal/stage bodies. Read actual witness payloads where available; metadata or an accepted bit cannot supply missing obligation content. |
| `mizar-cache/src/proof_reuse.rs`: `validate_proof_reuse`; `mizar-driver/src/driver.rs`: source/frontend rehydration; `frontend_adapter/{core,vc,candidate}.rs`: storage codecs | Reuse validates class, schema/toolchain/policy/dependencies/evidence/completeness; uncertain inputs miss. Driver cache restores bounded frontend/Core inputs; theorem/Algorithm VC codecs store schema plus Core bytes and regenerate. These are not independent sequent bundles and do not establish old-stage validity. Reused evidence must retain its original request/check association or be reported unavailable. |
| `mizar-driver/src/cli.rs`: `run_batch` → `run_invocation_with_driver`; `registry.rs`: `assemble_registry`, `PhaseService`; `frontend_adapter/frontend.rs`: semicolon exports | CLI Build, sealed phase services, direct request APIs, ATP encoders, frontend text, Artifact/witness JSON and cache codecs were inspected, including public export/write/encode surfaces. No general status-independent complete production obligation bundle interface was identified. Registered bounded theorem services run through ArtifactCommit; catalog availability gaps do not describe every assembled native service. |

### Projection and completeness decisions

Use an opt-in read-only library operation on existing VC/Driver owner surfaces after authentic generation and alongside actual check calls. Preserve ordinary Build scheduling, acceptance and cost; no new crate, parallel IR, automatic project replay or general CLI extension is needed for the first slice. Snapshot owned material immutably; status or later evidence attaches as a separate observation referencing the exact content/request identity. Reuse canonical bytes where justified; Core storage requiring recompilation is insufficient for an independent consumer.
The versioned envelope has separate content and observations. Content identifies source bytes/unit/dependency inputs, Core/schema/tool/profile/policy identities, signature and stable symbol/variable interpretation, raw VCs/generated formulas and every seed disposition; it also lists request-only/native/semantic side duties and unmaterialized producer gaps. Preserve original IDs/anchors, full premise roles/bodies/guards, binder order/free variables, lexical/path/shared assignment, goal/polarity, exact direct/transitive prerequisites and transformation edges. No-concrete seed records and unsupported operations remain entries, never disappear through filtering. A manifest cannot claim all source obligations merely because its VcSet is exhausted.
Each source event must carry its declaration/goal/extension ID, declaration-time environment, exact S_i and B_i, old/new signatures, licensed introduction conditions and support origins/status. B_0 must be closed and well-formed in S_0; B_i extends B_0 only with earlier legitimately introduced defining axioms. Export supplied production material and its authority, never reconstruct old stages from terminal Core/theory. Conditional generation is separate from justified stage-local validity; replacing old-stage validity with terminal-signature validity needs an independent model/reduct coverage argument. Missing event, stage, background or license is explicit incomplete material even when current checking succeeds.
Represent original→discharged/backend/native request→actual checked sequent as explicit linked records, preserving actual formula/premise bytes on both ends. Record substitutions, strengthened/dropped premises, guard/polarity changes and their claimed justification. Associate each check/evidence observation with its exact request, actual context, check-kind, target, profile/policy and evidence bytes/reference; preserve rejected/open/assumed observations without promoting them. Native records identify their rule, complete operational input and caller limitations and keep FOL coverage incomplete pending separate justification.
Distinguish inventory completeness, materialized logical-content completeness, stage/admission completeness and actual-check association from logical validity. Every missing field/link carries a reason and owner, including unavailable input snapshots on cache hits. An export error must not publish a complete bundle; an inspectable partial bundle explicitly lists missing material. No current profile earns complete independent staged FOL coverage solely from the identities already available.
Coordinate the eventual minimal decoder/sample with formal #18/#19, without forcing reference identity schemas or compatibility before both interfaces are reviewed.

### Bounded follow-up and comparison fixtures

The first implementable profile is genuine set-typed declarative reflexivity through source→Checker/Core→raw VC, using existing Driver tests `tests/source_load/native_theorem_vcs.rs`, `native_theorem_discharge.rs`, `native_theorem_kernel.rs`, `native_theorem_candidate.rs` and `scheduled_theorem_candidate.rs` under `crates/mizar-driver/`; `mizar-test/src/runner/proof_verification/term_proof_tests/source_theorem_reflexivity.rs` supplies original/handoff/witness comparison. Establish that shared source fixture through the actual export setup before adding mutation cases. These existing tests justify the producer seams, not general source closure.
Later tests compare original and checked bytes on pre-ATP and configured ATP routes; mutate missing/extra/wrong-origin premises, guards/goals/polarity/symbol/context, obligation/seed/prerequisite accounting, and assumed-versus-checked observations. Preserve legal scoped contradiction; generic Kernel contradiction fixtures do not substitute for a genuine source-scoped admission route. Staged definition tests require a genuine producer and cover future symbols/background, premature axiom, wrong stage, later registration at an earlier declaration and mismatched request/evidence. Until available, these stay explicit gaps. Existing `native_algorithm.rs` and `native_disk.rs` cover genuine native storage/currentness and cache rehydration boundaries; they cannot supply missing declaration-stage or native-to-FOL semantics. No source fixtures, acceptance expectations, trace credit or audit ownership change in this design.

### Local quantified sequent

`generate_source_sequent` shares the current checked Core and raw `m-seq` generation
between Proof and the [Driver projection](../../mizar-driver/en/frontend_adapter.md#source-sequent-export).
The supported inventory has one active theorem seed, one handoff and one open VC.
Keep the complete ordered context and its premise references. The guarded definition
is available only by citation. Its primitive prerequisites and the theorem's
direct dependencies are distinct. No generated side rows, policy premises or
other partitions are supported. Refuse an expanded inventory without truncation.
Stage licenses and independent source closure remain outside this profile.

### Implemented raw reflexivity profile

`SourceLoadInputs::native_theorem_obligation_export_with_core_vc_parents` in [Driver](../../../../crates/mizar-driver/src/frontend_adapter/vc.rs) returns opt-in JSON bytes after authenticating captured source and the entire raw Core/VC graph. Schema 1 uses `content_id`, immutable `content` and separate raw `observations`; the ID is BLAKE3 of `mizar-driver/obligation-export/content/v1\0` followed by serialized content. Numeric byte arrays retain the existing canonical Core/formula codecs and Kernel request codecs, with explicit IDs, origins, guards, variables and dependency edges. The supported producer is set reflexivity, including earlier citations; the original citation bodies survive alongside the stronger guard-only request. This request records no actual Kernel invocation.
The envelope distinguishes bounded inventory and logical material from source closure, stage/admission and actual-check association. Each unavailable producer/stage/background/license/native justification or check/backend/evidence/cache association has an owner and reason. Unsupported or changed graphs fail without publishing a bundle. Ordinary Build, acceptance and scheduling do not call this operation. [Genuine export tests](../../../../crates/mizar-driver/tests/source_load/native_theorem_vcs.rs) exercise the interface; broader comparison fixtures above remain future profiles.

## Bounded Boolean validation

A-BOOL uses `check_source_boolean_foundation` to authenticate the selected original base.boolean source context, complete typed projection and declaration environment. Locked offline Build selection authenticates the owning package/source file and the client's exact normal `base` dependency edge; a caller-supplied module identity cannot select a different foundation. The immutable sealed result retains its actual Mode and Kernel-checked ordinary ordinals; source bytes authenticate the noncircular definition, existence citation, guards and order. `check_source_boolean_algorithm` rechecks the original Algorithm, exact Core lowering and shared CFG before Kernel E2/E4 validation. Its sealed result retains source/Core/CFG/foundation, snapshot and exact Open VcSet association. Each E2 request quantifies the actual return, with full result processing and one plain postcondition. The domain for E2 and verified E4 conjoins the input guard with every requires. Precondition requests stay Open. Only verified termination requests total return. An excluded input has no path, whereas a failure has a path and no result. The validation retains unsafe clause sites as assumptions and refuses their use for E5 import.

`BooleanAlgorithmValidation::program` exposes the authenticated Core, CFG and public spelling to Codegen. `runtime_context` rechecks the two sources and locked inputs and binds them to the checked snapshot. A missing executable projection does not invalidate mathematical checks.

The sealed validation retains ordered recipe applications, theorem references and candidate paths. Primitive-only references use the authenticated ordinal equality. Import rechecks the locked dependency bodies including checker and data operands. Each import pairs an original call site with a fresh context check and the [Kernel judgment](../../mizar-kernel/en/computation.md). Candidate steps have no return authority.
