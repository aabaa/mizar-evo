# Module: dependency_slice

> Canonical language: English. Japanese companion:
> [../ja/dependency_slice.md](../ja/dependency_slice.md).

## Purpose

This module specifies conservative dependency slices for canonical `VcSet` data
after generation, normalization, status policy, and discharge. A dependency
slice records which local facts, generated formulas, imported facts,
definitions, registrations, cluster/reduction traces, policy inputs, and
evidence inputs a VC depends on for deterministic diagnostics, cache decisions,
artifact metadata, and later prover/proof consumers.

Task 26 extends the slice and proof-reuse identity boundary with the canonical
kernel evidence handoff hash produced by
[kernel_evidence_handoff.md](./kernel_evidence_handoff.md). Task 28 extends
that boundary with the non-imported source-binding `context_identity_hash()`.
Task 29 extends the kernel-evidence dependency payload with imported-statement
projection data whenever imported formula evidence is supplied. These fields
are reuse invalidation inputs only. They do not make `mizar-vc` a kernel caller
and do not promote a handoff package to proof acceptance.

Task 13 is specification-only. It refines
[architecture 18](../../architecture/en/18.dependency_fingerprint.md) and the
phase-12 boundary; it does not change language semantics, `.miz` fixtures,
expectations, `doc/spec`, traceability metadata, or Rust source.

## Responsibility

Owned by this module:

- stable per-VC dependency-slice data shape;
- dependency classification for context entries, premise refs, proof hints,
  discharge evidence, anchors, and generated formulas;
- conservative unknown-coverage markers that force cache misses or downstream
  recomputation instead of pretending dependencies are absent;
- stable dependency-slice fingerprints suitable for artifact and reuse keys.
- optional kernel evidence handoff identity entries, including the canonical
  formula-envelope hash, task-28 context-identity hash, and task-29
  imported-statement projection payloads, used to invalidate proof-reuse
  candidates after task 25.

Out of scope:

- computing the slice in Rust before task 14;
- ATP translation, proof search, kernel proof acceptance, and certificate
  validation;
- proof/cache artifact persistence or corpus-runner integration;
- kernel checking, SAT solving, ATP backend execution, proof-witness
  persistence, or cache lookup;
- new source extraction, new VC generation, or new semantic payload families;
- treating unknown dependency coverage as an empty dependency set.

## Gap Classification For This Spec

| ID | Class | Evidence | Handling |
|---|---|---|---|
| DEP-G001 | `spec_gap` | `dependency_slice.md` did not exist before task 13, while tasks 14 and 20 need a dependency/fingerprint contract. | Task 13 adds only the English/Japanese spec. |
| DEP-G002 | `source_drift` / `test_gap` | `src/dependency_slice.rs`, slice data shapes, fingerprint helpers, and focused slice tests do not exist yet. | Task 14 implements source/tests against this spec. |
| DEP-G003 | `external_dependency_gap` | Complete registration, cluster, reduction, import, proof/cache, corpus, and artifact consumers are not all wired to `mizar-vc`. | The spec requires conservative markers for unavailable coverage and defers consumer integration. |
| DEP-G004 | `deferred` | Cross-edit reuse identity, canonical VC/context fingerprints, and [architecture 22](../../architecture/en/22.incremental_verification_contract.md) proof-reuse gates are task-20+ work. | Task 13 defines how dependency slices must feed those later fingerprints without implementing them. |

## Source unary child canonical inputs

`source_unary_child_call_canonical_inputs(source, typed, symbols, core, request)` first regenerates the unchanged authentic child existential. It returns existing Hash values (VC, goal, context) and a whole DependencySlice, without a VcSet or seed. This bounded exception to graph-based collection supplies Proof's native child association only.
After authentication, normalize the fixed relationships into semantic slots: callee parameter/result/Return and caller parameter/result/Return-Apply, existential result binder, actual witness and object(actual) guard. Ordered callee/caller owners contain actual package/module/namespace/spelling/kind/visibility and terminating flags. Arena/source/range IDs, binder spelling and trivia are excluded. Existing bridge fingerprints use domains `mizar-vc/source-unary-child/{goal,context,vc}/v1` over VC-owned framed bytes; goal includes the whole normalized definition and witness, context the guard/binder, and VC the role plus goal/context hashes. Preserve the existing VC dependency boundary.
Raw slice entries bind the whole definition bytes, context and goal under Definition/LocalContext/GeneratedFormula, using the existing slice fingerprint function. Explicit UpstreamPayload footprint and DischargeEvidence unknowns retain IncompleteUncacheable/cache-miss. Local VcId(0), AlgorithmE4NormalReturn/Open classify only this child request; no graph status, evidence, complete dependency coverage or reuse authority is produced. Direct-return and generic collectors remain unchanged.

## Source unary caller E4 canonical inputs

`source_unary_caller_e4_canonical_inputs(source, typed, symbols, core, request)` first regenerates the authenticated caller descriptor. VC-owned framed bytes under `mizar-vc/source-unary-caller-e4/{definition,goal,context,vc}/v1` bind the caller goal and both owners/terminating flags, original Apply/Return/formal/actual/result-slot joins, guard and fresh binder. It returns existing VC/goal/context hashes and whole conservative slice without child-identity reuse. Three normalized entries and explicit footprint/evidence unknowns retain Open/IncompleteUncacheable/cache-miss; no policy/adoption, status, VcSet/seeds, currentness or complete-footprint authority follows.

## Source unary caller ensures E4 canonical inputs

`source_unary_caller_ensures_e4_canonical_inputs` takes the same five source inputs and first regenerates the unchanged authenticated ensures E4 request, preserving errors. It uses the caller E4 framing pattern under separate `mizar-vc/source-unary-caller-ensures-e4/{definition,goal,context,vc}/v1` domains and an ensures-specific existential role. Ordered owners/terminating flags and semantic joins additionally bind `caller.ensures=equals(caller.result,caller.parameter)` in operand order; the goal binds the caller existential and checked actual witness, and context binds the original object guard and fresh result binder. Binder spelling, trivia and arena/source/range IDs are neutral. Existing Hash values and whole raw slice retain local VcId(0), AlgorithmE4NormalReturn/Open, sorted definition/context/goal entries and ensures-specific footprint/evidence unknowns, with IncompleteUncacheable/cache-miss. Legacy canonical bytes/refusals remain unchanged; no native identity, policy, currentness, status or complete-footprint authority follows.

## Source unary caller E1 single-valuedness canonical inputs

`source_unary_caller_e1_single_valuedness_canonical_inputs(source, typed, symbols, core, request)` first regenerates the unchanged authenticated uniqueness tuple. Framed bytes under `mizar-vc/source-unary-caller-e1-single-valuedness/{definition,goal,context,vc}/v1` bind ordered callee/caller owners and terminating flags, complete Return/Apply/formal/actual/result joins, the universal two-returns implication to ordered result equality, actual input, original object guard and both ordered fresh result binders. Binder spelling, arena/source/range IDs and trivia are neutral. Return existing VC/goal/context hashes and whole raw slice: local VcId(0), AlgorithmE1SingleValuedness/Open, sorted Definition/LocalContext/GeneratedFormula entries and explicit footprint/evidence unknowns. Uniqueness-specific domains and role separate existing identities; IncompleteUncacheable/cache-miss remain, without policy, Kernel, graph/status or complete-footprint authority.

`source_unary_caller_ensures_e1_single_valuedness_canonical_inputs` first regenerates the unchanged authenticated ensures uniqueness tuple on the same five inputs. It uses the uniqueness framing above under separate `mizar-vc/source-unary-caller-ensures-e1-single-valuedness/{definition,goal,context,vc}/v1` domains and role `unary-caller-ensures-e1-single-valuedness`; the definition additionally binds ordered `caller.ensures=equals(caller.result,caller.parameter)`. Ensures-uniqueness-specific slice keys and footprint/evidence reasons preserve AlgorithmE1SingleValuedness/Open, unknown/IncompleteUncacheable/cache-miss. Legacy bytes/refusals and excluded authority remain unchanged.

## Source unary caller E1 typing canonical inputs

`source_unary_caller_e1_typing_canonical_inputs(source, typed, symbols, core, request)` first regenerates the unchanged authenticated E1 typing tuple. Framed bytes under `mizar-vc/source-unary-caller-e1-typing/{definition,goal,context,vc}/v1` bind ordered callee/caller owners and terminating flags, complete bounded Return/Apply/formal/actual/result-slot joins, `forall caller-result.(returns(caller,caller-parameter,caller-result)->object(caller-result))`, actual input, original object guard and fresh binder. Binder spelling, arena/source/range IDs and trivia are neutral. Return existing VC/goal/context hashes and whole raw slice: local VcId(0), AlgorithmE1Typing/Open, sorted Definition/LocalContext/GeneratedFormula entries and explicit footprint/evidence unknowns. Typing-specific domains and role separate child/E4/inhabitation identities; IncompleteUncacheable/cache-miss remain, without policy, Kernel, graph/status or complete-footprint authority.

`source_unary_caller_ensures_e1_typing_canonical_inputs` first regenerates the unchanged authenticated ensures typing tuple on the same five inputs. It uses the typing framing above under separate `mizar-vc/source-unary-caller-ensures-e1-typing/{definition,goal,context,vc}/v1` domains and role `unary-caller-ensures-e1-result-typing`; the definition additionally binds ordered `caller.ensures=equals(caller.result,caller.parameter)`. Ensures-typing-specific slice keys and footprint/evidence reasons preserve AlgorithmE1Typing/Open, unknown/IncompleteUncacheable/cache-miss. Legacy bytes/refusals and excluded authority remain unchanged.

## Source unary caller E1 inhabitation canonical inputs

`source_unary_caller_e1_inhabitation_canonical_inputs(source, typed, symbols, core, request)` first regenerates the unchanged authenticated E1 tuple. Framed bytes under `mizar-vc/source-unary-caller-e1-inhabitation/{definition,goal,context,vc}/v1` bind ordered callee/caller owners and terminating flags, complete bounded Return/Apply/formal/actual/result-slot joins, object-inhabitation goal, actual-input witness, original object guard and fresh binder. The E1 role and domains separate this identity from child/E4; binder spelling, arena/source/range IDs and trivia are neutral. Return existing VC/goal/context hashes and whole raw slice, with local VcId(0), AlgorithmE1ResultInhabitation/Open, sorted Definition/LocalContext/GeneratedFormula entries and explicit footprint/evidence unknowns. IncompleteUncacheable/cache-miss and all deferred authority remain unchanged; no policy, Kernel, native identity, graph/status or complete-footprint authority follows.

`source_unary_caller_ensures_e1_inhabitation_canonical_inputs` first regenerates the unchanged authenticated ensures inhabitation tuple on the same five inputs. It uses the inhabitation framing above under separate `mizar-vc/source-unary-caller-ensures-e1-inhabitation/{definition,goal,context,vc}/v1` domains and role `unary-caller-ensures-e1-object-inhabitation`; the definition additionally binds ordered `caller.ensures=equals(caller.result,caller.parameter)`. Ensures-inhabitation-specific slice keys and footprint/evidence reasons preserve AlgorithmE1ResultInhabitation/Open, unknown/IncompleteUncacheable/cache-miss. Legacy bytes/refusals and excluded authority remain unchanged.

## Source unary caller E2 canonical inputs

`source_unary_caller_e2_canonical_inputs(source, typed, symbols, core, request)` first regenerates the unchanged authenticated four-row E2 tuple. Framed bytes under `mizar-vc/source-unary-caller-e2/{definition,goal,context,vc}/v1` bind ordered callee/caller owners and terminating flags, Return/Apply/formal/actual/result joins, ordered original ensures equality, universal returns-to-equality implication, original object guard and fresh result binder. Binder spelling, arena/source/range IDs and trivia are neutral. Return existing VC/goal/context hashes and whole raw slice: local VcId(0), AlgorithmPostcondition/Open, sorted Definition/LocalContext/GeneratedFormula entries and explicit footprint/evidence unknowns. E2-specific domains and role separate other identities; IncompleteUncacheable/cache-miss remain, without policy, Kernel, graph/status or complete-footprint authority.

## Inputs And Outputs

Required input:

- a validated `VcSet`;
- generated formulas, local contexts, premises, proof hints, anchors, statuses,
  seed accounting, and discharge output evidence/explanations when available;
- optional task-25 `VcKernelEvidenceHandoff` values keyed by `VcId`, when a
  caller wants dependency slices and proof-reuse keys to include kernel
  evidence identity;
- explicit upstream identifiers already present in `VcIr`, such as
  `CoreFormulaId`, `ContextEntryId`, `CoreDefinitionId`, premise refs,
  trace refs, policy keys, and evidence hashes. These identifiers may appear in
  diagnostic dependency entries, but they are not reusable cross-edit
  fingerprint payloads unless the producing crate also exposes stable payload
  content.

Required output for each concrete VC:

- the snapshot-local VC id, VC kind, and status observed when the slice was
  computed;
- sorted dependency entries with a stable class and source reference;
- conservative unknown markers for any dependency family whose coverage is
  incomplete or unavailable;
- a stable cross-edit dependency-slice fingerprint over the normalized entries,
  schema version, policy inputs, status/evidence boundary, and unknown markers.

The slice must preserve VC order in any batch output. It must not remove VCs,
rewrite goals, mutate statuses, infer hidden facts, or treat a missing upstream
payload as proof that no dependency exists.

Immutable slice lookup uses the validated dense `VcId` position with an identity
check; it preserves the existing vector, ordering, fingerprints and refusal rules.

`VcId`, `ContextEntryId`, `VcGeneratedFormulaId`, `CoreFormulaId`,
`CoreDefinitionId`, seed handoff ids, candidate sort keys, source ids/ranges,
and dense owner ids are ownership and ordering metadata for one build snapshot;
they are not reusable cross-edit dependency-slice fingerprint inputs. Artifact
records may store the current ids next to the fingerprint for diagnostics and
result collation, but proof/cache reuse must validate fingerprint content
through the `ObligationAnchor` and canonical VC/context keys described by
[architecture 22](../../architecture/en/22.incremental_verification_contract.md).

## Dependency Entry Classes

Task 14 may introduce a structured Rust enum, but the semantic classes are:

- `local_context`: a context entry diagnostic id plus stable sort key, kind,
  provenance, policy-input relationship, and resolved formula payload when
  available;
- `generated_formula`: a generated-formula diagnostic id plus formula
  kind/shape/provenance payload and every generated formula it transitively
  references, with generated ids resolved before fingerprinting;
- `core_formula`: a diagnostic `CoreFormulaId` used as a goal, context formula,
  checker fact, type predicate, generated formula leaf, or premise target. A
  raw core row id is not reusable payload; if stable core formula content is
  unavailable, the slice must add conservative unknown coverage and use only an
  unresolved marker in the fingerprint payload;
- `definition`: a diagnostic `CoreDefinitionId` referenced by definition
  boundaries, permitted unfoldings, unfold requests, or definitional discharge
  evidence. A raw definition row id is not reusable payload; if stable
  definition content is unavailable, the slice must add conservative unknown
  coverage and use only an unresolved marker in the fingerprint payload;
- `imported_fact`: imported symbols and cited premises already present as
  `PremiseRef`;
- `trace`: explicit registration, cluster, reduction, and conservative-unknown
  trace refs;
- `policy`: policy keys/values that affected status, discharge, unfolding,
  computation limits, or ATP dispatch;
- `anchor`: complete and incomplete anchor ingredients that affect cache/reuse
  eligibility;
- `discharge_evidence`: rule names, evidence hashes, evidence inputs, and
  preserved-evidence markers from `DischargeOutput`;
- `kernel_evidence`: task-25 canonical kernel evidence handoff hash, task-28
  context-identity hash and rows, task-29 imported-statement projection
  payloads, target binding, schema/encoding/profile identity, and imported
  formula context requirements when supplied by the caller;
- `seed`: seed handoff ids and seed mapping rows needed to keep concrete-VC
  cardinality stable for diagnostics, while reusable fingerprint payloads use
  the current-obligation mapping shape rather than handoff ids.

Entries must be ordered by VC id, class rank, stable local key, then debug-stable
payload. Hash-map iteration order, absolute paths, wall-clock time, backend
availability, and worker scheduling must not influence the order.

## Conservative Unknown Coverage

Unknown coverage is a first-class dependency result, not an error by itself.
Use conservative markers when:

- a premise is `ConservativeUnknown`;
- an anchor is incomplete or a required anchor ingredient is unavailable;
- a registration, cluster, reduction, import, definition, or computation trace
  is only known by an opaque textual marker;
- discharge preserved pre-existing status evidence without replay data;
- upstream crates have not exposed enough payload to enumerate a dependency
  family completely.

Any slice containing unknown coverage must force cache misses or downstream
revalidation for consumers that need complete dependency precision. It must
still be deterministic and explain which family is incomplete. Unknown coverage
must not be silently dropped from fingerprints.

## Fingerprint Contract

The dependency-slice fingerprint is not a proof certificate. It is an
untrusted, deterministic reuse input. The reusable cross-edit fingerprint must
exclude snapshot-local ids (`VcId`, context/generated-formula/core/definition
row ids, handoff ids, source ids/ranges, candidate sort keys, and dense owner
ids) and include:

- dependency-slice schema version;
- `VcKind`, status boundary, and evidence boundary;
- ordered dependency entries and conservative unknown markers;
- relevant policy keys/values;
- generated formula references and discharge evidence boundaries;
- kernel evidence handoff hash, context-identity hash, imported-statement
  projection payloads, and imported formula context requirements when a
  handoff is supplied;
- stable anchor and context hash markers when available, or conservative
  unknown markers when unavailable.

`AlgorithmReturns` contributes only ID-free structure: input/result variable
alias, each definition’s presence, equality between present definitions and
equality to the return statement. Plain collection leaves Algorithm/CFG/body/value semantics
unresolved; retain unknown markers, `IncompleteUncacheable` and cache misses.

### Authenticated direct-return Core contribution

`try_compute_source_algorithm_direct_return_dependency_slices` accepts genuine
source/check/symbol/Core inputs, a VcSet and generation schema. First regenerate
all requests using the supplied set's snapshot/schema; reject any whole-set
mismatch before collecting. Then obtain Core's existing
[source semantic payload](../../mizar-core/en/elaborator.md#source-algorithm-core-semantic-payload).
Append a GeneratedFormula entry per reachable original relation, with versioned
request role, result-binder ordinal and hex payload, to E1 typing, single-valuedness
and E4 slices, then
recompute its fingerprint. Whole-graph equality binds actual relation, flow,
statement, input/result and binder/witness scope; numeric IDs are not payload.
Inhabitation/postcondition and the plain collector remain unchanged. Original
reduction descriptors and Proof identity inputs use this authenticated path.
Retain all entries/unknowns and incomplete/cache-miss boundaries. Core content
supplies neither complete raw coverage nor operational proof, terminating
policy, currentness or adoption; Open4/Deferred and all credit exclusions persist.

Diagnostic entry local keys may contain snapshot-local ids so that a developer
can inspect the slice, but fingerprint construction must not hash those local
keys. It must hash stable entry payloads and conservative-unknown family/reason
markers. When the only available payload for a dependency family is an opaque
row id, the slice is incomplete/uncacheable and the Task 20 proof-reuse
candidate key must not be produced.

Discharge evidence records may carry raw evidence-hash bytes for diagnostics or
artifact payloads. A reusable cross-edit dependency-slice fingerprint may include
those bytes only when the hash is known to be cross-edit stable. If the current
evidence hash may include snapshot-local ingredients such as `VcId`, the slice
must fingerprint the rule and hash availability/stability boundary instead, and
leave actual witness or deterministic-discharge hash validation to the
consumer-specific proof-evidence gate.

Consumers must not authorize proof/cache reuse from matching `VcId`, source
range, or anchor alone. Later reuse tasks must combine a confident
`ObligationAnchor` match, canonical VC fingerprint, context fingerprint,
dependency-slice fingerprint, policy/evidence hash, and consumer-specific
validation policy.

Task 20 adds a proof-reuse candidate-key helper for the currently available
deterministic discharge evidence boundary. Task 26 tightens that helper so a
candidate key is unavailable unless a current task-25 kernel evidence handoff
is supplied and its canonical hash participates in the slice/key identity. The
helper must return a key only when all of the following hold:

- the queried VC is taken from the same `DischargeOutput::vc_set()` that
  produced the evidence;
- the supplied `DependencySliceSet` matches a freshly computed slice for that
  same `VcSet`, `DischargeOutput`, and kernel evidence handoff by fingerprint,
  completeness, kind, and status;
- the `ObligationAnchor` is complete and the slice is complete;
- canonical VC and local-context fingerprints are available;
- a task-25/28/29 `VcKernelEvidenceHandoff` is supplied for the same VC and
  its canonical formula-envelope hash, `context_identity_hash()`, and
  imported-statement projection payload boundary are included in the
  proof-reuse key payload when the slice is otherwise complete;
- explicit verifier-policy inputs and status policy are included in a policy
  fingerprint;
- a newly produced replayable deterministic discharge evidence record exists
  for the same VC and matches the VC's `Discharged` status evidence.

The helper must return no key for absent kernel evidence handoff identity,
preserved/pre-existing discharged status, missing replay data, missing or
unstable evidence hashes, incomplete anchors, incomplete slices, stale slice
sets, non-discharged statuses, or policy/evidence mismatches. Proof-witness
hashes, cache lookup, kernel acceptance, ATP certificate validation, and
artifact consumers remain downstream `external_dependency_gap`s.

## Planned Tests

Task 14 must add Rust coverage for:

- local context, generated formula, core goal formula, premise, proof hint,
  policy, anchor, seed, and discharge-evidence dependencies;
- definition and permitted-unfolding dependencies;
- trace refs for registration, cluster, reduction, and conservative unknown
  markers;
- stable ordering and deterministic debug/fingerprint rendering;
- reusable fingerprint boundaries: otherwise identical slices with different
  snapshot-local `VcId`s must keep distinct owner/order metadata but have the
  same reusable dependency-slice fingerprint;
- unused local facts excluded when they are not referenced by the goal, premise,
  proof hint, discharge evidence, or policy boundary;
- missing or incomplete dependency coverage producing conservative unknown
  markers, cache-miss intent, and fingerprint participation;
- preservation of `NeedsAtp`, policy, skipped, deferred, error, and discharged
  status boundaries.

Later tasks must add coverage for cross-edit reuse identity and architecture-22
gates when canonical VC/context fingerprints and artifact consumers exist.

Task 26 adds Rust coverage for:

- canonical kernel evidence handoff hashes participating in dependency-slice
  fingerprints and proof-reuse candidate keys;
- proof-reuse keys being unavailable when no kernel evidence handoff is
  supplied;
- proof-reuse invalidation when the canonical kernel evidence hash changes;
- duplicate, unknown, or selected-VC-mismatched kernel evidence handoff inputs
  failing closed;
- downstream proof/cache/artifact consumers remaining external/deferred.

Task 28 adds Rust coverage for:

- context-identity hashes participating in dependency-slice fingerprints and
  proof-reuse candidate keys;
- proof-reuse invalidation when the context-identity hash changes while the
  canonical evidence hash is unchanged;
- local-hypothesis, cited-premise, and generated-VC-fact rows being covered by
  context identity, with imported axiom/theorem entries excluded.

Task 29 adds Rust coverage for:

- imported-statement projection payloads from imported formula evidence
  participating in the `kernel_evidence` dependency payload;
- dependency-slice fingerprints changing when the projection payload or mapped
  statement/formula fingerprints change;
- proof-reuse keys staying unavailable while imported facts still carry
  conservative import coverage;
- kernel-side trusted validation and pass fixtures implemented by paired
  `mizar-kernel` task 33.

## Public Enum Policy

Task 17 classifies every `dependency_slice` public enum as a downstream
forward-compatible API surface. Each enum must keep `#[non_exhaustive]` so later
slice completeness states, dependency classes, unknown families, and slice
errors can be added without breaking downstream exhaustive matches.

| public enum | decision |
|---|---|
| `DependencySliceCompleteness` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DependencyEntryClass` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DependencyUnknownFamily` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DependencySliceError` | `#[non_exhaustive]` downstream forward-compatible surface. |

No exhaustive public enum exceptions are owned by this module. Internal
`mizar-vc` matches that intentionally enumerate current variants may remain
exhaustive.
