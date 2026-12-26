# Elaborator

`lower_source_functorial_registration` consumes only checker-sealed SourceRegistrationCheck into existing Core definitions and full guarded functorial or reduction goals, without SymbolEnv access, repeated name/type checking, request-key parsing or accepted effects.
The reduction profile retains nested identity applications, a singleton or variable RHS, distinct definition/registration binders and the actual registration-owned `thus thesis` proof linked to its goal; its guard is bare set with no additional assumptions.
Both uncited profiles retain registration identity in the item/path and omit a seed premise-label; the actual reducibility seed carries `vc-registration-style:reduction`, selecting the existing `RegistrationStyleCorrectness` / `Reduction` VC family.

`lower_source_theorem_skeletons` consumes opaque checker `SourceTheoremCheck` plus an optional `&SourceAlgorithmCheck` and lowers
existing source owner/formula identities through Core item, formula and proof
seeds. Source ranges, binder correspondence, citation targets and obligation
provenance are preserved. This lowering admits only unmodified proof-bearing
owners; open/assumed registration stays in checker/policy. This seam admits no resolver
environment/Visibility and does not extend the Task-31 exception or generic checked-proof installation. Seal matching preserves the checker-owned variable/equality kind mapping and optional resolved-link convention, with exact node identity, children, anchors and recovery. With matching seals it lowers the exact void algorithm and claim theorem in one Core context: theorem item dependencies and seed CoreNodeRefs retain the actual algorithm, the obligation source anchors the claim wrapper, and theorem/proof rows retain their own sources and quantified proposition. No seal admits no claim wrapper; no empty execution tuple or target is invented.

For the bounded computation theorem, `CoreTermSeedKind::Numeral(String)` lowers each authenticated source zero to a separate `CoreTermKind::Numeral`; malformed digit seeds yield `TermAndFormulaLoweringError::InvalidNumeral`.
The existing terminal lowering creates the real equality obligation and backrefs; before Core validation, its node becomes `ComputationGoal` with the authenticated steps spelling and computation-justification source.
The theorem remains `PendingAutomaticProof`; there is no intermediate proof fact, citation, new proof-seed shape or raw-source parsing.

`normalize_source_membership_proof` consumes only the checked borrowed source transaction.
It reconciles proof-local bindings and discharges enumeration membership or identity-mapper
membership from the cited direct bound; it creates no generic IR, empty VC receipt, or kernel evidence.

> Canonical language: English. Japanese companion:
> [../ja/elaborator.md](../ja/elaborator.md).

`SourceStructureCoreNormalizer::lower_views` lowers [fixed views](../../mizar-checker/en/source_structure_semantics.md) into existing finite-set terms, guarded selector definitions and open obligations. Identity edges preserve the term; aggregate edges construct only mapped stored fields. Outer forgetting preserves nested values; declared storage recursively projects their declared targets and emits fixed-point obligations. Complete normalized actuals, selected receivers and preceding supplied/projected values instantiate guards. Definitions retain their member/body source; edge, theorem and generated storage-use items own their obligations. Only source-visible variable declarations supply use guards. Concrete parent Property correspondence remains an edge-owned guarded obligation even when implementation follows inheritance; a missing mapped child body refuses lowering. Abstract parents retain signature correspondence only. Field keys share lazily constructed byte ordinals within one lowering; closed shared nodes retain their first construction source, while key pairs and obligations retain their own source. Neither this lowering nor the legacy Step 5C.2 receipt grants proof or constructor-image status.

`SourceStructureCoreNormalizer::lower_declaration` uses the same record encoding
for a [sealed local structure](../../mizar-checker/en/source_sequent.md#local-definitions).
Match the ordered normalized formals against the scoped bindings before
lowering the guard. Give every index and field a fresh variable. For each
index require the empty set to satisfy its guard without premises. Under
the joint index and field guards require the aggregate guard and each
projection equation. Use preceding field variables in the tuple guard.
Under just the index guards check a nested aggregate built in dependency
order with empty sets at the leaves. For a fresh receiver under the full
instance guard require each field's declared guard using preceding selectors. The expanded guard retains the
ordered index guards before the field relations. Only fields enter the graph.

Status: `mizar-core` task 7 module specification. This document is the
normative task-local design for tasks 8-13. It refines
[architecture 06](../../architecture/en/06.elaboration_and_core_ir.md) and
uses [core_ir.md](./core_ir.md) and
[binder_normalization.md](./binder_normalization.md) as its output contracts.

## Purpose

`elaborator` lowers checker-owned `ResolvedTypedAst` material into
backend-neutral `CoreIr`. It is the last source-shaped semantic boundary:
inputs still preserve source expression metadata, overload records, inserted
views, type facts, diagnostics, and recovery status; outputs use canonical core
symbols, binder-normalized terms/formulas, explicit type predicates, definition
boundaries, proof skeletons, algorithm shells, source maps, and obligation
seeds.

The module must not inspect raw syntax, re-run resolver/checker/registration
closure/overload selection, run proof search, build CFGs, assign `VcId`s,
declare proof acceptance, or invent artifact/kernel schemas.

## References

- [architecture 06](../../architecture/en/06.elaboration_and_core_ir.md):
  phase-9 Step 1 through Step 6.
- [architecture 05](../../architecture/en/05.overload_resolution.md):
  overload selection, inserted `qua` views, and `ResolvedTypedAst` boundary.
- [architecture 08](../../architecture/en/08.reasoning_boundary.md):
  Mizar-side semantic processing before ATP/proof dispatch.
- [architecture 16](../../architecture/en/16.substitution_and_binding.md):
  binder identity, capture avoidance, and deterministic replay.
- [mizar-checker resolved typed AST](../../mizar-checker/en/resolved_typed_ast.md):
  source-shaped final semantic input.
- [mizar-checker source/spec audit](../../mizar-checker/en/source_spec_audit.md)
  and [crate exit report](../../mizar-checker/en/crate_exit_report.md):
  deferred upstream payload gaps and completed checker boundary.
- [core_ir.md](./core_ir.md): core data shape, generated origins, diagnostics,
  source maps, definitions, proof nodes, algorithms, and obligation seeds.
- [binder_normalization.md](./binder_normalization.md): normalized binder
  representation, guards, generated semantic records, substitution, and
  alpha-equivalence.

## Responsibility

`elaborator` owns:

- validating that checker-provided semantic records are sufficient for core
  lowering;
- preparing the current-module core context, including canonical item ids,
  definition boundaries, local binder contexts, source-map builders, generated
  origin registries, and dependency summaries;
- lowering normalized checker types and type facts to explicit core type
  predicates and assumptions;
- lowering resolved terms and formulas to binder-normalized core nodes;
- recording source-written and inserted `qua` views as explicit provenance and
  already-established type facts;
- lowering structures, modes, attributes, predicates, functors, theorems,
  schemes, registrations, reductions, and algorithms to core item shells;
- recording definition expansion policies, definition-time closures, formal
  type guards, generated-origin dependencies, and correctness obligation seeds;
- lowering proof skeletons into core proof trees with explicit thesis
  replacement, assumptions, labels, citations, and terminal goal seeds;
- lowering algorithm bodies only as core algorithm statement shells with
  contracts, ghost/runtime metadata, and termination terms;
- preserving explicit diagnostics and error/skipped nodes for failed semantic
  sites.

`elaborator` does not own:

- source-to-checker extraction or AST walking;
- name resolution, type checking, cluster saturation, registration activation,
  overload candidate selection, or template inference;
- proof acceptance, ATP dispatch, kernel checking, or certificate production;
- `VcId` assignment, VC slicing, or control-flow graph construction;
- artifact serialization, cache reuse anchors, public diagnostic-code registry
  allocation, or stable external schema publication.

## Input Contract

Task 8-13 implementations consume explicit checker-owned inputs only:

- `ResolvedTypedAst` nodes, expression metadata, overload records, inserted
  coercions/views, candidate summaries, diagnostics, and recovery state;
- checker type/fact rows referenced by `ResolvedTypedAst`;
- accepted cluster/reduction trace rows already materialized by checker;
- canonical `SymbolId`s from resolver/checker outputs;
- dependency core summaries supplied by the caller;
- caller-owned source-map spans from `ResolvedTypedAst`.

Missing checker payloads are not filled by source inspection. They are
classified as `external_dependency_gap` when they require upstream extraction or
an unavailable external/downstream crate. Work that is core-owned but scheduled
for a later `mizar-core` task is classified as `deferred`.

## Output Contract

Successful elaboration produces a `CoreIr` with:

- deterministic current-module item order;
- explicit source maps for all core nodes that can later produce diagnostics,
  obligations, metadata, snapshots, artifacts, or source-mapped downstream
  records;
- core terms/formulas whose binders satisfy `binder_normalization.md`;
- definition records with expansion policy and correctness seeds;
- proof records with terminal goal seeds, not accepted proof status;
- algorithm records with statement shells, not CFG blocks;
- generated origins for local abbreviations, comprehensions, type predicates,
  and error placeholders where the core shape requires them; algorithm `pick`
  sites are represented as local statement-shell binders, not generated
  symbols;
- structured diagnostics for unsupported or malformed lowering.

Failed semantic sites remain explicit `Error` nodes or skipped/error items. A
failed overload, missing type fact, unsupported source form, malformed proof
skeleton, or unavailable algorithm metadata must never become a valid core term
or formula.

## Gap Classification

| ID | Class | Description | Task-7 decision |
|---|---|---|---|
| ELAB-G001 | `spec_gap` | `elaborator.md` did not exist before task 7. | This document closes the module-spec gap for tasks 8-13. |
| ELAB-G002 | `test_gap` | No `src/elaborator.rs` tests exist before task 8. | Tasks 8-13 add Rust fixtures per section. |
| ELAB-G003 | `external_dependency_gap` | Source-to-checker extraction for full semantic payloads is still deferred by checker closeout. | Use explicit `ResolvedTypedAst` fixtures; do not scan source or fabricate payloads. |
| ELAB-G004 | `external_dependency_gap` | Artifact schema and cache reuse anchors are outside `mizar-core`. | Preserve provenance and dependency summaries only. |
| ELAB-G005 | `external_dependency_gap` | Proof acceptance, VC generation, kernel checking, and certificate schemas are downstream crates. | Emit obligation seeds and proof skeletons only. |
| ELAB-G006 | `deferred` | Source-derived `.miz` core snapshots require mizar-test stage support. | Use Rust fixtures until staged source-to-core snapshots exist. |
| ELAB-G007 | `source_drift` | Before task 8, source had no `elaborator` module. | Task 8 introduced the module; tasks 9-13 keep closing the remaining implementation slices. |

## Step 1: Core Context Preparation

Task 8 implements this section.

Input:

- `ResolvedTypedAst`;
- dependency core summaries supplied by the caller;
- resolver/checker canonical symbol identities;
- checker diagnostics and recovery records.

Output:

- `CoreContext`;
- current-module item registry;
- definition boundary registry;
- generated-origin registry;
- binder and variable metadata context;
- source-map and diagnostic builders;
- deterministic elaboration worklist.

Rules:

- Assign `CoreItemId`s in deterministic source/module order after recording
  source-order diagnostics.
- Store canonical `SymbolId`s, never raw source spellings, as item and
  reference identity.
- Record dependency summaries as read-only inputs. Missing summaries for a
  required reference are `UnsupportedLowering` or `UnresolvedSemanticInput`
  diagnostics, not a reason to inspect source.
- Initialize definition boundaries before lowering bodies so recursive and
  mutually dependent references can be represented without eager inlining.
- Create binder contexts from checker-resolved binder ids, roles, sorts, and
  type facts. Display names are diagnostic-only.
- Preserve failed `ResolvedTypedAst` sites in an error/skipped worklist state.

Tests for task 8 must cover deterministic item ids, dependency-summary absence,
canonical ids never using raw spelling, failed overload/worklist preservation,
and source-map builder initialization.

### Core-33 C4C8 capture-context prerequisite

[Task CORE-FRAENKEL-CAPTURE-CONTEXT-33C4C8](../../task_contracts/en/CORE-FRAENKEL-CAPTURE-CONTEXT-33C4C8.md)
adds one standalone immutable Step-1 handoff. It consumes the existing Task33C
checker receipt and an already prepared `CoreContext` by value, maps the
retained whole owner `SymbolId` to the existing valid functor item, and installs
only the two captured outer generator identities as fresh free term
`CoreVarId`s. Allocation is checked max-plus-one in the checker-authenticated
private capture order; the local inner generator is excluded. The handoff
retains exact source and checker provenance and empty type facts.

This API is a zero-semantic Core-33 association boundary. It does not extend
`CoreContextInput`, Typed, or Resolved; it creates no parameter, argument,
generated origin, term, formula, type evidence, diagnostic, or active route.
Core 35 may later consume it only after applicable Core-33 local-binder and
Core-34 prerequisites and may not allocate, infer, reorder, or repair it.

### Core-33 standalone source local-binder prerequisite

[Task CORE-SOURCE-LOCAL-BINDER-CONTEXT-33LB](../../task_contracts/en/CORE-SOURCE-LOCAL-BINDER-CONTEXT-33LB.md)
adds a separate immutable Step-1 handoff. It consumes an already prepared
`CoreContext` and one complete checker `BindingEnv` by value. For each admitted
reserve/default or definition-parameter binding, Core allocates a fresh free
term variable above the checked existing maximum, installs exact declaration
range and checker provenance with empty type facts, and records an explicit
`BindingId`-to-`CoreVarId` row in checker binding order.

The handoff retains the complete `BindingEnv`, so context parentage, local
scope, visibility, identity, and source provenance remain checker-owned and do
not depend on names or ranges as joins. Its default-deny oracle rejects
unsupported/recovered/partial binding state and any missing, extra, duplicate,
reordered, stale, or mismatched Core association. The API neither reconstructs
source items nor extends `CoreContextInput`, `CoreContext`, `CoreIr`, Typed, or
Resolved. It is zero-semantic and zero-credit; general Core-33 item association
and `MT10-CIR-TE` remain deferred.

### Core-33 Task259 predicate item context prerequisite

[Task CORE-SOURCE-PREDICATE-ITEM-CONTEXT-33I259](../../task_contracts/en/CORE-SOURCE-PREDICATE-ITEM-CONTEXT-33I259.md)
adds the first nonempty standalone item association after 33LB. It consumes the
complete 33LB handoff, the exact Task-248 Profile-B source context, and the
active Task-259 predicate owner by value. The predicate definition's exact
`BindingContextId` selects one `SourceContextLink` and containing
`SourceItemId`; its retained whole `SymbolId` selects one existing valid public
predicate `CoreItemId`. The association retains all four identities.

The admitted profile is exactly one predicate and one Core item with one
pending definitional boundary. Source order comes from the checker definition
table; source range and checker provenance validate the identity-selected item
but are never join keys. Missing, extra, duplicate, reordered, stale,
mismatched, recovered, diagnostic-bearing, partial, or orphan state fails
closed. The API adds no field or installer and does not generalize one
definition block to multiple semantic owners.

### First source context baseline

`SourcePredicateCoreContextProducer::lower` creates the authenticated predicate
seed and composes 33LB/33I259, returning their complete immutable handoff with
an item-only `CoreIr`. The `MT10-CIR-TE` baseline verifies complete CoreIr bytes;
normalized variables, binding order, contexts and binder provenance remain in
the separately validated handoff. This bounded identity-shell route does not
lower types, guards, definiens, correctness or proof bodies, or complete Core33.

### Core-33 Task260 functor item context

Current coordinates use checked d=source-item end−261 and require source-item start<=d.
Only profile ranges translate by d; source identity and all non-coordinate checks remain.
Arithmetic/geometry failures keep static InvalidCheckerOwner within the existing owner phase.
This scalar transport supplies no source authentication, semantic ownership or installation credit.

The completed [CORE-SOURCE-FUNCTOR-ITEM-CONTEXT-33I260 contract](../../task_contracts/en/CORE-SOURCE-FUNCTOR-ITEM-CONTEXT-33I260.md)
owns the Task-260-specific two-row Core-context association, immutable handoff,
error surface, producer boundary, and detailed invariants. Implementation,
verification, and the exact task-only commit `f8e9fc21` are complete. The public
enum inventory below includes `SourceFunctorCoreContextError`. This remains a
zero-semantic/zero-credit private-probe slice; production installation,
`CoreIr`, Core 34--36, `MT10-CIR-TE`, diagnostics, and Task277B remain deferred.

### Core-33 Task261 attribute item context

Current uniform coordinates use checked d=source-item end−115 and require source-item start<=d.
Only inner profile ranges translate; current source identity and all non-coordinate checks remain.
Arithmetic/geometry refusals stay static InvalidCheckerOwner in the existing owner phase.
This scalar transport supplies no source authentication, semantic ownership or installation credit.

The frozen [CORE-SOURCE-ATTRIBUTE-ITEM-CONTEXT-33I261 contract](../../task_contracts/en/CORE-SOURCE-ATTRIBUTE-ITEM-CONTEXT-33I261.md)
owns the immutable `SourceAttributeCoreItemAssociation` row/table,
`SourceAttributeCoreContextHandoff`, non-exhaustive error, producer, and their
durable invariants. The producer retains the complete 33LB, Task-248 source
context, and Task-261 checker handoff by value, and publishes only after
complete validation. The admitted mapping is one ordinary public `Attribute`
item selected by its whole `SymbolId`, with one source-ordered association row
keyed by `SourceAttributeDefinitionId`; source order, the inner definition
range, and versioned provenance are validated rather than used as join keys.
Implementation and verification are complete; final reviews have no findings
and the exact task-only commit `4c6ecafc2a9bee7a4eb6e3f27336733fc672bd57` are complete. This is zero-semantic/zero-credit and private-
probe-only: no generic definition-family API, `CoreContextInput`/Typed/
Resolved/CoreIr slot, installer, production route, Core 34--36 semantics,
`GeneratedOrigin`, `MT10-CIR-TE`, diagnostics, or Task277B readiness is added.

### Core-33 Task262 mode item context

Current uniform coordinates use checked d=source-item end−140, current source identity and start<=d.
Inner ranges translate by d, including every pattern branch; all non-coordinate and request/property links remain.
Geometry refusals keep static InvalidCheckerOwner and the existing validation order.
Checker Pending sethood stays separate; scalar transport adds no authentication, semantics or installation credit.

The frozen [CORE-SOURCE-MODE-ITEM-CONTEXT-33I262 contract](../../task_contracts/en/CORE-SOURCE-MODE-ITEM-CONTEXT-33I262.md)
owns the immutable `SourceModeCoreItemAssociation` row/table,
`SourceModeCoreContextHandoff`, non-exhaustive error, producer, and durable
invariants. The by-value handoff retains the complete 33LB, Task-248 source
context, and Task-262 checker handoff; all fields publish only after complete
postvalidation. The admitted mapping is one valid public `Mode` selected by
whole `SymbolId` and one source-ordered row keyed by `SourceModeDefinitionId`,
with inner range and versioned provenance used for validation, not joins. The
error precedence is `EnvironmentMismatch`, `InvalidSourceBindingContext`,
`InvalidCheckerOwner`, `InvalidCoreContext`, `InvalidItemAssociation`; the
producer signature is
`SourceModeCoreContextProducer::build(SourceBindingCoreContextHandoff, SourceBindingContextHandoff, SourceModeDefinitionHandoff) -> Result<SourceModeCoreContextHandoff, SourceModeCoreContextError>`.
Implementation and verification are complete; final reviews have no findings
after documentation repairs. This
is zero-semantic/zero-credit and private-probe-only; the RHS, inhabitation,
`sethood`, computation justification, pending obligation, generic APIs/slots,
installer, production route, Core 34--36 semantics, `GeneratedOrigin`,
`MT10-CIR-TE`, diagnostics, and Task277B remain deferred/not-ready.

## Step 2: Type And Fact Lowering

Task 9 implements this section.

Input:

- normalized checker type rows;
- visible type facts and cluster facts;
- inserted views and source-written `qua` metadata;
- explicit template type-parameter inhabitation assumptions and template
  type-actual gate results from checker existential-gate evaluation;
- explicit scheme-actual validation rows for type, predicate, and functor
  parameters, including directional widening evidence, skipped guard
  obligation seeds, and substitution-composition metadata;
- checker initial obligations and deferred evidence rows.

Output:

- `CoreTypePredicate` applications;
- core assumptions and guard formulas;
- view explanation provenance;
- schema-parameter inhabitation assumptions and template type-actual gate
  records;
- scheme-actual validation records and skipped guard obligation seed
  references;
- carried obligation seed references.

Erasure rules:

- A declared binder type `x be T` becomes a core binder for `x` plus a
  `TypePred { subject: x, ty: pred(T) }` guard/assumption.
- A formula assertion `x is T` becomes the same `TypePred` formula.
- Attribute chains lower to conjunctions of explicit predicate facts in
  deterministic predicate order. Negative polarity lowers to `Not(TypePred)`.
- Mode/radix expansions lower through the checker-normalized type head and
  must not reconstruct type syntax.
- A source-written `qua` and an inserted view lower in this step only to view
  provenance, optional checker-owned reduct metadata, and already-established
  type facts for the variable-subject fact being erased. This step does not
  create terms because Step 2 facts have variable subjects; view-specific
  attribute facts on reduct terms are Step 3 formula seeds. `qua` views are not
  new proof steps.
- A template type parameter `T` lowers from an explicit checker-owned seed to
  the schema-context assumption `Exists { binders: [witness], body:
  TypePred(witness, is_T) }`. The seed supplies the witness binder identity,
  role, source name, predicate, source, and provenance; the elaborator does not
  invent witness variables from source syntax.
- A template type actual carries the checker existential-gate result for
  §17.3.4. `Satisfied` gates preserve the checker registration id, base
  evidence pair, or guard facts that justified inhabitation. Non-satisfied
  statuses (`MissingExistential`, `BlockedGuard`, `InvalidCandidate`, or
  `DegradedRecovery`) produce a core diagnostic and checker-diagnostic
  backrefs only. They never emit an actual-side existential axiom or proof
  obligation.
- Template type-parameter sethood rows carry the §13.4.2/§18.10.2
  sethood decision keyed by template parameter and the checker-normalized
  sethood evidence key. `Accepted` rows must come from
  `BoundInherited` or `ConstraintSupplied` evidence and must carry explicit
  checker facts. A `BareParameter` row is diagnostic-only `Missing` evidence;
  it is a normative rejection for Fraenkel generators over bare template type
  parameters, not a source of sethood. Duplicate or conflicting rows fail
  closed before lowering. `DegradedRecovery` rows are also diagnostic-only,
  carry no facts, and cannot satisfy a Fraenkel sethood gate if referenced.
- A scheme actual carries explicit checker validation for Chapter 18
  instantiations. Predicate and functor actual rows record the directional
  widening evidence required by §18.10.4: schema domain types widen to the
  actual's declared parameter types, and functor result types widen to the
  schema codomain. Accepted functor rows carry a `Skipped` checker-initial
  guard obligation seed as traceability; the guard is not a core assumption,
  active VC, or instantiated functor axiom. Rejected rows such as result
  widening failure, partial algorithms, void algorithms, role mismatches, and
  arity mismatches are diagnostic-only or fail closed before lowering accepted
  evidence. Enclosing template parameters used as inner-scheme actuals record
  checker substitution-composition metadata only; the elaborator does not
  invent fresh predicate/function/type symbols or expand proof-local
  `defpred`/`deffunc` closures from source.
- Reconsider/narrowing payloads become a fresh or narrowed core binding plus
  a carried obligation seed when the checker supplied one.
- Missing sethood, non-emptiness, coercion, or cluster evidence becomes a
  diagnostic/error node or deferred seed; the elaborator must not prove it.

Tests for task 9 must cover each erasure rule, positive/negative attribute
polarity, inserted and source-written `qua`, missing evidence diagnostics, and
deterministic conjunction ordering.

## Step 3: Term And Formula Lowering

Task 10 implements this section.

Input:

- resolved expression metadata and overload resolution records;
- lowered type predicates/facts from Step 2;
- lowered template type-parameter sethood records from Step 2 when a Fraenkel
  generator ranges over a template type parameter;
- binder contexts from Step 1;
- generated-origin registry.

Output:

- `CoreTermTable` rows;
- `CoreFormulaTable` rows;
- a merged generated-origin table for validation, newly required
  `GeneratedOriginTable` delta rows, and references to generated origins that
  already exist in the Step 1 registry or current lowering delta;
- generated-origin use records that tie each generated application term to its
  `GeneratedOriginId`, generated functor symbol, and lowered arguments;
- Fraenkel membership/sethood obligation seed rows when checker evidence is
  not already carried by Step 2;
- expression source-map entries;
- explicit diagnostics for failed sites.

Term rules:

- Variables lower by stable checker/resolver `CoreVarId` and then normalize
  through `binder_normalization`.
- Constants and selected functor roots lower to canonical `SymbolId`s.
- Applications lower to `CoreTermKind::Apply` with already selected roots and
  lowered arguments.
- Selectors, tuples, and set enumerations lower to their explicit core nodes.
- Source-written or inserted no-reduct `qua` lowers to the underlying term plus
  view provenance and type facts; it does not create an implicit cast node.
- Source-written or inserted reduct `qua` carries a checker-owned `QuaPathKey`
  and an ordered list of explicit view functors. Step 3 lowers it by applying
  those functors, nested in order, to the lowered base term and returns the
  final view term. Attribute atoms, `TypePred` formulas, selectors,
  bounded-template actual formulas, and explicit exact-instance extensionality
  guards target that view term by referencing the `Qua` seed id. Core preserves
  explicit exact-instance guard formulas such as `exact_Magma(view_path(x))`;
  it does not synthesize source-derived extensionality axioms or infer view
  paths that the checker payload did not provide.
- Stable choice terms lower to ordinary `Apply` nodes whose functor is a
  generated choice symbol. `CoreTermKind::Generated` must not be used for
  stable choices.
- Stable choice generated symbols are keyed by the owning core item/proof or
  definition context, alpha-normalized target type, and explicit free
  parameters. The same owner/key pair reuses the same generated symbol.
- Step 3 must first look up `(owner, kind, key)` in the Step 1
  generated-origin registry and then in the current lowering delta. If present,
  it records a reference to the existing `GeneratedOriginId`; if absent, it
  emits exactly one new generated-origin delta row for that key.
- Reused generated origins must have the same normalized parameter payload as
  the current seed. A mismatch is malformed checker input and must not lower to
  a valid generated application.
- The generated functor selected for the `Apply` term must match the functor
  recorded on the generated origin and generated-origin use. A missing registry
  functor or mismatched ordinary functor is malformed checker input.
- Fraenkel comprehensions lower to generated set-valued symbols with
  alpha-normalized generator/mapper/predicate keys and explicit free-parameter
  payloads.
- Fraenkel comprehensions must preserve required sethood or membership evidence
  as either checker provenance on the generated origin or as an explicit
  active `ObligationSeedKind::FraenkelMembershipAxiom` handoff row. If the
  membership axiom was already carried by an earlier checker slice, Step 3 must record an
  explicit already-carried marker. Missing evidence lowers to an error term and,
  when the checker provides a deferred `ObligationSeedKind::GeneratedSethood`
  seed, that deferred seed; it is not fabricated as a valid set term.
- When a Fraenkel generator ranges over a template type parameter, Step 3 must
  receive a structured `TemplateFraenkelSethoodEvidenceSeed` that references a
  Step 2 `TemplateTypeParameterSethood` row by parameter and normalized
  evidence key. The referenced row must be accepted, must use
  `BoundInherited` or `ConstraintSupplied` source, must match the normalized
  type key, and must carry checker evidence. Missing rows, duplicate rows,
  wrong status/source, normalized-key mismatch, or empty evidence fail closed.
  A `BareParameter`/`Missing` row deliberately clears any raw sethood
  provenance and lowers through the missing-sethood error/deferred path.
- Algorithm statement picks lower to `CoreAlgorithmStmtKind::Pick` in Step 6,
  not to shared stable choice symbols.

Formula rules:

- Predicate applications, equality, type assertions, attributes, connectives,
  and quantifiers lower to explicit `CoreFormulaKind` rows.
- `contradiction` lowers to `CoreFormulaKind::False`; checker-provided tautology
  or synthetic guard constants may lower to `CoreFormulaKind::True`. `thesis`
  remains owned by Step 5 proof-skeleton lowering.
- Quantifier binders are processed left to right. A binder's guard may see
  prior binders and itself, but not later binders. This check is derived from
  the actual guard term/formula seed graph, not only caller-supplied summary
  metadata.
- Failed overload sites, missing selected roots, malformed type evidence, or
  unsupported surface forms lower to `Error(CoreDiagnosticId)` and never to a
  valid logical node.
- Generated term semantic records must include owner, kind, key, normalized
  params, and normalized arguments; evidence/source text is provenance only.

Tests for task 10 must cover variables, constants, applications, selectors,
tuples, set enumerations, predicates, equality, type predicates, connectives,
quantifier guards, inserted/source `qua`, stable choice, Fraenkel
comprehension, failed overload preservation, and generated-key determinism.
Stable-choice fixtures must assert that `the T` lowers to an ordinary
`Apply(choice_T(params))` generated symbol rather than `CoreTermKind::Generated`.
Fraenkel fixtures must assert that required sethood evidence is preserved as
explicit provenance or obligation input, and that missing sethood evidence
remains an error/deferred seed instead of a fabricated valid set term.

## Step 4: Definition Lowering

Task 11 implements this section.

Input:

- resolved declarations and signatures;
- lowered terms/formulas;
- checker correctness/deferred obligation metadata;
- dependency and visibility summaries.

Output:

- stable definition-to-item mappings and status/diagnostic deltas for the
  `CoreItem` rows prepared in Step 1;
- `CoreDefinitionTable` rows;
- correctness obligation seeds;
- generated dependency records tied to generated origin uses.

Rules:

- Definition boundaries are stable and registered before bodies are lowered.
- Visibility and export metadata from resolved declarations are preserved on
  the resulting `CoreItem` rows and dependency summaries.
- The elaborator records expansion policy (`Opaque`, `Transparent`,
  `Reducible`, or `Computable`) but does not eagerly inline definitions.
- Formal binders include type guards normalized under the binder-scope rule.
- `set`, `deffunc`, and `defpred` uses expand from definition-time closures
  using the binder-normalization closure machinery and capture-avoiding
  substitution. Captured free variables are stable ids, not display names. Task
  11 accepts already lowered term/formula bodies; source-to-checker extraction
  of these closure-use payloads remains deferred until the external checker
  payload is available.
- Conditional definitions lower to ordered guarded branches. `otherwise` is
  represented by a checker-owned guard plus the ordered list of earlier guards
  it excludes; mizar-core records that payload and does not synthesize or prove
  the negation itself. Missing coverage remains an explicit
  obligation/diagnostic.
- Existence, uniqueness, coherence, compatibility, reducibility, and coverage
  checks become obligation seeds with back-references to the owning
  `CoreDefinition` and relevant body nodes. They are not accepted in this
  crate.
- Items with failed prerequisites are skipped or marked error with structured
  diagnostics.
- Algorithm-backed definition bodies are not lowered in Step 4. They produce
  `DefinitionBody::Unavailable` plus skipped/error status deltas and remain
  deferred to Step 6.
- Generated dependencies are accepted only when the dependency id exists and is
  reachable from generated origin use records in the definition body, including
  terms reached through formula bodies.

Tests for task 11 must cover definition boundary ordering, expansion policies,
formal guards, conditional branches, correctness seed emission, generated
dependencies, skipped/error item preservation, and the deferred boundary for
local-abbreviation closure-use payload extraction. The Task 11 implementation
tests cover the Step 4 seed boundary: expansion policies, formal guards,
checker-owned `otherwise` records, definition correctness seeds, generated
dependencies reachable through formula bodies, skipped/error bodies, invalid
boundary inputs, and deferred/existing correctness metadata. Closure expansion
itself is covered by `binder_normalization` tests and remains a
source-extraction handoff until checker payloads can supply explicit
closure-use bodies.
Exported definitions that contain stable choices must reuse the
definition-owned generated choice symbols when unfolded; uses must not
regenerate fresh choice symbols at the unfolding site.

## Step 5: Proof-Skeleton Lowering

Task 12 implements this section.

Input:

- theorem/lemma propositions;
- checker proof skeleton payloads when available;
- proof labels and citations;
- lowered formulas and binder contexts.
- generated-origin and definition outputs from earlier steps.

Output:

- `CoreProofTable` rows;
- core proof nodes;
- theorem/proof status metadata;
- terminal proof goal obligation seeds.
- proof diagnostics and source-map entries for proof nodes and terminal
  obligations.

Rules:

- `thesis` is replaced by the current core formula. It is not preserved as a
  magic identifier. Task 12 lowers checker-owned thesis references to the
  proposition/current-goal `CoreFormulaId` supplied by the skeleton payload and
  records explicit current-goal transitions as proof nodes.
- Introduced variables become `CoreBinder`s with type guards.
- Assumptions and labeled steps become explicit proof nodes with source/core
  provenance.
- Sequential proof blocks preserve order and carry earlier step labels to
  later nodes in the same proof path; branch children receive isolated label
  scopes so sibling labels do not leak across cases.
- Citations reference labels, canonical symbols, or generated origins already
  present in the semantic input. mizar-core validates that symbol citations are
  proof-like current-module items or dependency summaries (`Theorem`, `Lemma`,
  or `Scheme`), rejects non-proof item kinds such as functors or modes, and
  validates that generated citations are existing generated origins; it does
  not perform premise selection.
- Label citations are local to the proof skeleton. A labeled assumption or
  step introduces a label after its node has been lowered; citations may only
  reference earlier labels in the same proof path. Duplicate labels in one
  proof, forward labels, labels from sibling branches, malformed label
  payloads, and missing cited symbols/generated origins are rejected as
  proof-seed validation errors before a proof row is emitted.
- Branching proof forms such as cases, suppose, and now preserve structure and
  produce terminal goal seeds at open proof leaves.
- `open`, `assumed`, `conditional`, and `error` statuses are recorded; none of
  them proves a theorem in `mizar-core`. Task 12 validates only that the
  checker-owned skeleton status maps to a `CoreProofStatus`; item/proof status
  deltas remain metadata for downstream phases. `Open` and `Conditional`
  proofs may produce active terminal obligations, `Assumed` proofs record an
  assumed proof skeleton without terminal proof acceptance, and `Error` proofs
  use an error root plus diagnostics. Acceptance, discharge, and dependency
  soundness checks remain external/deferred.
- Explicit malformed or missing proof skeleton payloads produce
  `MalformedProofSkeleton` diagnostics and error proof nodes.
- Terminal proof goals become `ObligationSeedKind::TheoremProof` seeds with
  back-references to the owning `CoreProof`, terminal proof node, theorem item,
  goal formula, and surrounding proof formulas. These seeds are not accepted by
  this crate.
- A justified conclusion step with citations lowers to a `Step` node. It is
  not itself a terminal obligation when the checker payload marks it as already
  justified. Open proof leaves and omitted justification payloads must be
  represented by checker extraction as explicit terminal-goal seeds; mizar-core
  does not synthesize them by scanning source text. Explicit terminal-goal
  seeds lower to `TerminalGoal` nodes and `TheoremProof` obligations. Terminal
  obligation `core_refs` include the owning proof, the terminal node, the
  theorem item, the goal formula, active path formulas, and cited generated
  origins or cited local proof-like symbols as `Generated`/`Item` references.
  The original citation list is preserved on the durable terminal proof node
  and on a terminal-obligation citation record so label citations and external
  proof-like symbol citations remain available to downstream VC/proof phases
  without fabricating core refs for external symbols.
- Proof skeleton lowering does not build VCs, invoke proof search, call the
  kernel, or allocate artifact schema ids.

Tests for task 12 must cover thesis replacement and current-goal transitions,
sequential label propagation, introduced binders, assumptions, labels/citations,
branch kinds, terminal goal seeds, theorem statuses, and malformed proof
skeleton diagnostics. Theorem and lemma proposition fixtures must include
stable choices whose generated symbols are owned by the theorem/lemma
proposition context and are preserved through proof-skeleton lowering. Tests
must also cover invalid citations, missing or wrong-owner proof items, active
path formulas, external dependency citations, and terminal-goal obligation
back-references.

### Task 267 Exact Task-180 Adapter Boundary

Core Task 31 adds a narrow `lower_exact_task180_handoff` adapter; Task 267 only
specifies it. The adapter preflights the complete Task-268 singleton checker
bundle, creates every generic lowering input in local unpublished state, and
calls `lower_proof_inputs` only after the exact identity/status/cardinality
predicate passes. The terminal `ProofFormulaRef` is
`Formula(CoreFormulaId(0))`, never `Thesis`.

The production signature is public and borrowed:

```rust
pub fn lower_exact_task180_handoff(
    resolved: &ResolvedTypedAst,
) -> Result<CoreIr, ExactTask180LoweringError>;
```

`ExactTask180LoweringError` is a public non-exhaustive typed error whose
variants are `InvalidCheckerBundle`, `GenericLowering`,
`ProvenanceEnrichment`, and `InvalidProjection`, distinguishing checker-bundle
preflight, generic lowering, exact provenance enrichment, and final projection
validation. It owns no partially
lowered output. The adapter extracts a private core-owned draft after checking
the strict input allowlist in `core_ir.md`; it does not expose free-standing
proof-table inputs or add checker table mutators. A private `cfg(test)` failure
selector may force each of the four categories, but that selector is not part
of the public API.

The only resolver-environment metadata admitted at this boundary is typed
comparison of the already checker-authenticated `Visibility::Public` and
`ExportStatus::Exported` fields. This does not admit `SymbolEnv`, perform name
resolution, or weaken the existing frontend/downstream boundary guard.

The generic `CheckerOwnedProvenance` rule does not change. The terminal
`CoreSourceRef` enters generic lowering with exactly `ProofSkeleton(K)` already
in its source provenance, while its `CheckerOwnedProvenance` contains only
`Checker(T)`. Generic lowering therefore produces the required terminal-node
and seed sources without admitting `ProofSkeleton` as checker-owned input.
After generic lowering, the exact adapter appends `ProofSkeleton(K)` to the
sole final `ObligationSeed.provenance`, sorts/deduplicates it into exact phase
order `[Checker(T), ProofSkeleton(K)]`, and performs the complete Task-267
postcondition over counts, dense ids, relations, sources, source maps,
provenance keys, empty fields, and status.

Any preflight, generic-lowering, enrichment, or postcondition failure returns
`Err` and discards the local value. No `CoreIr`, error proof, partial item, or
partial source map is published. Generic proof callers and their accepted
provenance phases remain unchanged. The adapter does not prove or discharge
the formula, make the public theorem a verified premise, build VCs, or
generalize beyond the exact Task-180 source.

Traceability adds a new exact Task-31 snapshot requirement backed by the
existing contradiction sidecar and committed CoreIr baseline. Its id is
`spec.en.mizar_core.core_ir.task180_type_elaboration_snapshot`, stage is
`type_elaboration`, status is `covered`, coverage is `snapshot`, and its sole
test/backlink is the existing contradiction expectation path. The sidecar adds
that id to `spec_refs`. The older broad
CoreIr/type-elaboration snapshot requirement remains deferred with empty tests
for every non-Task-180 family now assigned to Core Tasks 33-47; Task 31 does not promote that
broad row. `spec_coverage_audit.md` records this exact-only split.

## Step 6: Algorithm-Shell Lowering

Task 13 implements this section.

Input:

- resolved algorithm declarations;
- lowered contract formulas and termination terms;
- ghost/runtime metadata;
- source-shaped resolved statement payloads.

Output:

- `CoreAlgorithmTable` rows;
- `CoreAlgorithmStmtTable` statement shells;
- contract sets;
- algorithm diagnostics and local `Pick` statement-shell bindings.

Task 13 classification:

- `external_dependency_gap`: source-to-checker extraction of full algorithm
  statement payloads, including mizar-parser task 32-34 coverage, remains
  outside this task. Tests use explicit checker-owned Rust fixtures.
- `deferred`: CFG construction, control-flow diagnostics, use-before-
  assignment, reachability, VC generation, and proof/kernel handoff stay in
  phase 10+ tasks.
- `design_drift`: earlier wording that described generated pick origins is
  repaired here; executable `the` sites lower to local `Pick` statements, not
  reusable stable-choice/generated symbols.

Rules:

- Parameters and optional result binders are recorded with roles, guards, and
  source maps.
- `requires`, `ensures`, `assert`, `invariant`, and `decreasing` clauses lower
  to core formulas or terms in phase 9.
- Statement order and nesting are preserved, but basic blocks and CFG edges are
  deferred to `control_flow.md`.
- Every `CoreAlgorithmStmt` row, including nested statements, records the
  containing algorithm as its owner. Phase 10 may trust this owner relation.
- Assignments preserve resolved target places and lowered value terms.
- `if`, `while`, `match`, `return`, `break`, and `continue` remain statement
  shells for phase 10.
- Algorithm `pick` statements record local binders and witness type facts as
  `CoreAlgorithmStmtKind::Pick`; they do not reuse stable choice symbols.
- Ghost/runtime classification is preserved as metadata. The elaborator does
  not perform extraction-oriented erasure.
- Missing or malformed algorithm payloads become `AlgorithmShell` diagnostics
  plus error statement shells; they do not produce valid executable bodies.

Tests for task 13 must cover parameters/results, contracts, assertions,
invariants, decreasing terms, statement nesting/order, pick bindings,
ghost/runtime metadata, and diagnostics for missing algorithm payloads.
Executable algorithm statement occurrences of `the` must lower to local `Pick`
bindings, not shared stable choice symbols. Ghost-only `Pick` sites must remain
marked as ghost metadata for later phase-10/phase-11 erasure and checking.

## Diagnostics

Elaboration diagnostics use `CoreDiagnostic` rows with deterministic ordering.
The local classes are those in `core_ir.md`:

- `UnresolvedSemanticInput`;
- `InvalidErasure`;
- `UnsupportedLowering`;
- `MalformedProofSkeleton`;
- `SourceMapping`;
- `AlgorithmShell`.

Diagnostics include source provenance from `ResolvedTypedAst`, semantic
provenance such as overload result or inserted view ids, and the owning core
node when one exists. Public diagnostic-code allocation remains an
`external_dependency_gap`; task 7 does not allocate registry codes.

## Determinism

Elaboration must be deterministic across worker counts, map iteration order,
and diagnostic rendering:

- item worklists are sorted by canonical source/module order;
- generated origin keys use alpha-normalized semantic records;
- conjunctions from erasure use stable predicate ordering;
- source-map provenance is sorted by phase and source range;
- diagnostics are emitted in source/core order with stable message keys;
- skipped/error nodes are preserved in traversal order.

## Public Enum Policy

Task 21 classifies every `elaborator` public enum as a downstream
forward-compatible API surface. Each enum must remain `#[non_exhaustive]` so
future context, lowering, seed, evidence, diagnostic, proof, and algorithm
payload categories can be added without breaking downstream exhaustive matches.

| Public enum | Decision |
|---|---|
| `CoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceNestedFraenkelCaptureCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceBindingCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourcePredicateCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceFunctorCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceAttributeCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceModeCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceStructureCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourceStructureCoreNormalizationError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourcePropertyCarrierCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourcePropertySelectorTypeContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourcePropertyParameterCoreContextError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourcePropertyEqualsSelectorTermSeedError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `SourcePropertyEqualsSelectorTermLoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionBoundaryKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionBoundaryStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CheckerSiteKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CheckerSiteSeverity` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ElaborationWorkItemKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ElaborationWorkStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TypeAndFactLoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ViewExplanationKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `MissingEvidenceKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateSchemeParameterKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateSchemeActualKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateSchemeActualStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateWideningEvidenceStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateTypeParameterSethoodSource` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateTypeParameterSethoodStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TermAndFormulaLoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `TemplateSethoodRecordErrorKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreTermSeedKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreFormulaSeedKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `FraenkelMembershipObligationSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `GeneratedOriginReuseSource` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionLoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionBodySeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionGuardSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionCorrectnessSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ProofLoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ProofSkeletonSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ProofNodeSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ProofFormulaRef` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ExactTask180LoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `AlgorithmLoweringError` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `AlgorithmPayloadSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `AlgorithmStmtSeed` | `#[non_exhaustive]` downstream forward-compatible surface. |

No exhaustive public enum exceptions are owned by this module. Internal
`mizar-core` matches may remain exhaustive where they deliberately enumerate the
current variants.

## Task-32 Source-Derived Follow-ups

[source_family_decomposition.md](./source_family_decomposition.md) assigns
Core Tasks 33-47 and the `MT10-CIR-*` consumers. Algorithm Tasks 42-47 are
bounded joint vertical tasks: `mizar-test` alone reads the AST, checker emits a
syntax-free final projection, and this crate lowers it. Core 34 owns reusable
conversion/evidence APIs while Core 37 owns source `reconsider`. Core 46 carries
call/result substitution requests only; substitution results and VCs remain
downstream.

## Task 33I263 Standalone Structure Item Context

Uniform retained ranges use checked d=inheritance end−314, the largest required endpoint.
Current-source/origin and all non-coordinate checks, static owner phase and Derived→Base dependency remain.
Scalar transport claims no block offset, source authentication, member/view semantics or installation credit.

The canonical [Task 33I263 contract](../../task_contracts/en/CORE-SOURCE-STRUCTURE-ITEM-CONTEXT-33I263.md)
owns the standalone `SourceStructureCoreContextProducer`, immutable two-row
definition/Core-item association, handoff, and typed failure surface. The
producer consumes only a prepared `CoreContext` and the exact Task-263 checker
handoff. It authenticates two public valid `Structure` items and materializes
the direct inheritance as the Derived item's sole local dependency on Base.

Task-248 and 33LB are not inputs. Member, constructor, mapping, view,
coherence, obligation, and acceptance artifacts remain validation-only or
deferred. No generic adapter, context/IR slot, installer, or production route
is introduced.

## Task 33I264 Task264 Carrier Item Context

The canonical [Task 33I264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-CARRIER-ITEM-CONTEXT-33I264.md)
owns a separate singleton association for the same-source Task264 carrier. It
does not reuse or generalize Task263's different-source two-row API.

The durable public surface is exactly
`SourcePropertyCarrierCoreContextHandoff`, non-exhaustive
`SourcePropertyCarrierCoreContextError`, and
`SourcePropertyCarrierCoreContextProducer`. The handoff retains a prepared
`CoreContext` and complete `SourcePropertyImplementationHandoff` by value plus
one private `CoreItemId`. Its getters are `source_id()`, `module_id()`,
`context()`, `checker_owner()`, `carrier_item()`, and `debug_text()`; no public
association row or table is added. The producer's only entry point is
`build(CoreContext, SourcePropertyImplementationHandoff)`.

The producer rechecks the immutable three-role carrier receipt, target/property
link, source/module environment, and one-item Core shape. Exact whole-symbol
lookup must select one public valid `Structure` item at the validated carrier range, no
dependency or diagnostic, checker provenance
`source-property-carrier-core-item-v1.structure`, one exact item-source row,
one pending `DefinitionalItem` boundary, and one pending worklist entry.
Binder/checker-site/dependency-summary/generated-origin and every other Core or
source-map domain are empty. Validation order is environment, checker owner,
Core context, then scalar association; complete postvalidation precedes
publication.

The exact debug value is
`source-property-carrier-core-item-context-v1|module=<package>.<path>|carrier=<whole-fqn>:0:0|item=<id>`
with no final LF. It is non-authoritative. The property-implementation shell,
field, and property receive no Core item; Core34 retains selector/type
ownership. No dependency, item-kind change, semantic lowering, installer, or
production route is introduced.
Uniform carrier geometry uses checked d=structure origin end−101 for all three origins.
Complete origins and owner-error precedence remain; Core sources use that validated range.

## Task 34I264 Task264 Selector/Type Context

The canonical [Task 34I264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-SELECTOR-TYPE-CONTEXT-34I264.md)
owns a separate immutable Core34 authentication context. It consumes the
complete Task33I264 handoff plus the exact Task249PI
`SourceTypeApplicationHandoff`, validates the retained fingerprint against the
complete typed rows, and derives the sole authenticated selector/type edge:
the checker target's `marker` property to its explicit return member/root
`1/2`. No lower handoff authenticates `carrier` field to member 0, so no field
association is published.

The durable public surface is `SourcePropertySelectorTypeAssociation`,
`SourcePropertySelectorTypeContextHandoff`, the non-exhaustive error, and its
unit producer. Both complete inputs are retained by value. Validation order is
environment, carrier context, source type, association, and complete
postvalidation precedes publication.
The association exposes whole `SymbolId`, member id, and root id only;
typed definition/contribution identities remain in the retained checker owner
and are validated there, so resolver-environment types do not enter Core's
public boundary.

This context publishes no selector item or `CoreDefinition` row/body and does
not create `CoreTypePredicate`, normalized types, facts, coercions, views,
binders, terms, formulas, diagnostics, or semantics.
Uniform selector/type geometry shares the validated carrier d=end−101 and checks d+144.
All three expression source/head and two member ranges move together; other joins and errors remain.

## Task IR264 Authenticated Property Definition Owner

The frozen [IR264 contract](../../task_contracts/en/CORE-STRUCTURE-PROPERTY-DEFINITION-OWNER-IR264.md)
adds `SourcePropertySelectorTypeContextHandoff::definition_owner`. Its inherent
implementation lives in `core_ir.rs`, where the property-form owner fields are
private, so no other module can mint an owner from raw values. It copies the
already validated source, module, carrier item, and sole `marker` symbol into a
`CoreDefinitionOwner`; callers receive no field-owner constructor or mutator.

The private Task264 tests prove the means/equals handoffs return carrier item 0
and only the authenticated property symbol. This is a zero-credit owner value,
not a selector item, `CoreDefinition` row/body, normalized type, term, formula,
obligation, production route, or semantic result. Core35/36 remain separate.

## Task 34D264 Task264 Domain/Return Type Input

The canonical [Task34D264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-DOMAIN-RETURN-TYPE-34D264.md)
extends the complete Task34I264 handoff with one private immutable
`SourcePropertyDomainTypeAssociation`. Its accessors expose only the checker
parameter binding, written-type application, domain root, and the existing
Task33I264 carrier item. The existing selector association remains the return
side and continues to expose only `marker` and return member/root `1/2`.

Construction follows parameter 0 to binding/application/root `0/0/0`, requires
property target 0's subject to be the same binding, replays the whole
`Task264Carrier` symbol/contribution, and requires exact registry lookup to the
retained carrier item 0. Postvalidation repeats every link before publication.
The existing v1 debug bytes are unchanged. This Core34 input creates no
normalized type, predicate/guard, binder, field/member association, term,
formula, definition, obligation, route, or semantic result.

## Task 33P264 Task264 Parameter Core Context

The canonical [Task33P264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-PARAMETER-CONTEXT-33P264.md)
adds one private-field association from checker property parameter 0/binding 0
to the existing Task33LB free term Core variable. The producer consumes the
complete Task34I264/34D264 selector context and exact Task264 source context,
then invokes the existing `SourceBindingCoreContextProducer` on an exact clone
of the retained carrier context and binding environment.

The handoff retains both complete inputs, the complete derived 33LB handoff,
and association `0/0/0`. Replay rebuilds the 33LB value deterministically and
compares it completely. The resulting context keeps carrier item 0 and adds
only free term variable 0, its checker declaration-source record, and an empty
type-fact entry. No binder frame, normalized type, term, formula, `it`,
definition, route, diagnostic, obligation, or semantic credit is created.
The complete declaration written-type range must equal the validated selector-domain range.

## Task 35E264 Task264 Equals Selector Term Seeds

The canonical [Task35E264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-EQUALS-SELECTOR-SEEDS-35E264.md)
adds one standalone Core35-input handoff. It retains the complete Task33P264
parameter context, complete Task264D equals-selector identity, and the IR264
property definition owner. It publishes exactly two immutable local seeds:
`Var(CoreVarId(0))` for the authenticated `M` use, followed by
`Select { selector: <whole carrier-field SymbolId>, base: seed 0 }` for
`M.carrier`.

The handoff does not call generic term/formula lowering. The generic input
still takes an ordinary `CoreItemId`, whereas IR264 deliberately represents the
property as a non-item definition owner. Carrier item 0 is therefore retained
only as the owner's anchor and is never substituted as the property owner.
Seed-local ids, exact use-site sources, and checker provenance are inputs for a
later owner-aware lowerer; no `CoreTermId`, term table, source map, formula,
definition body, route, or semantic credit is published here.
Uniform seed geometry uses checked carrier-origin end−101 and checked d+182 for all three ranges.
The complete Property join to validated parameter context keeps body and carrier offsets coupled.

## Task 35L264 Task264 Equals Selector Term Lowering

The implemented [Task35L264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-EQUALS-SELECTOR-LOWERING-35L264.md)
owns one specialized pure-term lowerer over the complete Task35E264 capability.
It delegates the authenticated non-item property owner and publishes a local
dense term table with `Var(CoreVarId(0))` at term 0 and
`Select { selector: <whole carrier-field SymbolId>, base: term 0 }` at term 1.
The seed/term/root association is `0->0`, `1->1`, root 1.

Each `CoreTerm.source` merges the Task35E264 checker provenance into its exact
direct source. A term-only `CoreSourceMap` repeats those two term sources and
keeps every other domain empty. The table and ids are an unattached local
lowering result: they are not installed in `CoreIr`, term 1 is not yet a
definition body, and carrier item 0 is not substituted as property owner.

The task does not call or change generic term/formula lowering. That path
continues to require an ordinary item owner for generated origins, diagnostics,
and obligations. No formula, generated origin, diagnostic, obligation,
definition, route, acceptance, fact, or coverage credit is created.

## Forbidden Behavior

`elaborator` must not:

- inspect raw source syntax to fill checker payload gaps;
- compare source display names for semantic identity;
- re-run name resolution, type checking, registration activation, cluster
  closure, overload selection, or template inference;
- turn failed semantic sites into valid core terms/formulas;
- eagerly inline every definition;
- assign `VcId`s, build CFGs, run proof search, mark proof acceptance, call the
  kernel, emit artifact schemas, or invent cache/proof reuse anchors.

## Static source algorithm lowering

`lower_set_module` keeps each checked Algorithm in a separate Core in
source order. Preserve ordered parameter binders, original Structure result
guards and the actual while condition, ordered invariants, assignments and exit. Report any
mathematical prefix for separate admission before compilation.
Keep each `Assert` statement with its formula and source position in both
selected and complete bodies. Lowering grants no proof credit.

`lower_module_set_algorithm` rechecks the locked entry and retains the
parameter, result and local set guards, ordered Apply and Atom operands,
plain contracts and branch returns in Core. [Linked checking](../../mizar-checker/en/source_sequent.md)
and `lower_linked_set_algorithm` support nullary entries, original imported
Algorithm calls in executable bodies only, inequality, negation and disjunction.
Standalone checking rejects unavailable callees. Calls never enter contracts.
[Ordinary transfers](../../mizar-driver/en/cli.md#public-set-transfers) require complete modules.

For a plain record parameter, retain its Structure symbol in the guard,
each set field in declaration order and the exact selector in `Select`.
`SET_GRAPH_OPERATIONS` supplies optional comparison code for Kuratowski
rows. Lookup requires one value at the key, even off sequence. Length
and concatenation require an exact finite ordinal domain and one row per
key. Invalid operations return the empty set. No slot is assigned implicitly.

Finite-set comparisons select individual bodies. Link earlier Algorithms by symbol,
propagate precondition failures, short-circuit disjunction and report one program
and Apply site per remaining operation, including those on unselected branches.
`emit_set_constructors` expands a separate checked DefinitionSequence in item order.
Allow unconditional equals Functors built from variables, finite enumerations
and earlier applications. Reject means, assumptions and restricted guards.
The client explicitly binds constructor slots. Missing operations remain unresolved
Rust names. Comparison grants no implementation, executable admission or proof.

`lower_source_unary_child_call(&SourceUnaryChildCallCheck)` consumes the separate bounded Checker seal and returns existing CoreIr plus one `SourceUnaryChildCallRequest`. Two algorithm owners, their parameter/result binders, the callee return and the caller's selected Apply/Return retain checked identity, object guards and source provenance. An optional checked caller equality retains its exact operand ranges and provenance in existing Equals/Var rows and CoreContractSet.ensures, using the caller result and parameter slots. The request references these actual Core rows for later call substitution and normal-return work; it supplies no substitution, VC53 admission, proof/evidence adoption, promotion or execution. Existing static lowering and downstream direct-return consumers retain their profile boundaries.

One top-level `ForRange` or `ForCollection` followed by return retains authenticated variable inputs, a loop-scoped immutable binder without a written type guard, equality invariants and assertion body. Bounds/domain/step are outer-scope inputs for future hidden eval-once values; omitted step remains absent metadata for default one. Collection classification, processed tracking, numeric/finite typing, hidden values and CFG/VC semantics remain deferred; semantic payload consumers refuse these shells.

`lower_source_algorithms(&SourceAlgorithmCheck) -> Result<CoreIr, String>` consumes the sealed static or flat object-state profile. It preserves actual parameter/local/result identities, written return type, var/const/ghost roles, initializers, statement order and checker provenance through existing lowering. Direct-variable writes become typed AssignLocal seeds from the checked destination BindingId; the target belongs to the same algorithm, and opaque CorePlace strings do not encode binding identity. Source-owned formula maps place only header equalities in CoreContractSet.ensures and each body assertion in its own Assert seed. Prefix-negated equality lowers to existing Equals then Not(child), retaining both checked formula identities, parent edge, ranges and provenance; Assert references the outer formula. The contract result binding maps to the existing distinct implicit result slot. Source maps and empty Core obligation tables remain unchanged boundaries; CFG owns placement and static assignment diagnostics, while VC owns value versions and concrete formulas. No raw resolver authority, accepted algorithm fact or terminating promotion is introduced.

For the local object profile, match each header token to its checked binding, keep the header order, and lower the written result type independently. Non-unary and single-conditional lowering checks reads, write targets, formula operands and clause order against Checker and retains the original typed syntax in `CoreIr::algorithm_source`. Construction from public Core parts supplies no such authority. The closed nullary control uses the checked numeral zero.

Boolean lowering uses the selected Mode identity and the complete `x = 0 or x = 1` guard for every storage slot. Original false/true sites become ordinal numerals 0/1. Each stored field has a distinct variable in declaration order and retains the enclosing binding’s ghost flag. Checked field indices select those variables on reads and writes, including named constructors supplied in reverse order. A tuple write saves both old components in fresh immutable bindings before publishing either write. The shared CFG retains ordinary local writes and their join effects.

Lower ordinary and ghost Algorithm applications inside out as separate Apply occurrences with original symbols, operand IDs and source spans. Their interpretation belongs to the [finite transition check](../../mizar-kernel/en/computation.md).

All safe clauses, including mandatory checked clauses, enter the proved contract in source order. In the absence of plain ensures the full result guard supplies the terminal obligation. Nested `If` preserves checked equality/Not conditions and statement ownership. `Fail` keeps the literal statement's source site. The object profile still refuses terminating failure and conditional proof credit.

Checked Boolean clauses lower through the same typed Apply map as body calls. `CoreContractSet.recipes` retains every attached whole clause and ordered roots, including unsafe recipes; unsafe clauses remain excluded from ensures. Conjunction and parentheses retain the checked whole-clause identity through existing And/Not/Equals lowering.

## Source existential-registration proof

`lower_source_existential_registration(&SourceRegistrationCheck) -> Result<CoreIr, String>` consumes
the [checker
seal](../../mizar-checker/en/registration_resolution.md#source-existential-registration-proof).
Preserve the original attributed Exists goal and guarded definition; transport its authenticated source citation as the canonical `Label("definition:<attribute FQN>")` in the Step and Terminal, not as a proof Symbol.
Definition formal, existential binder and choice identity are distinct. The separate active
GeneratedNonEmptiness seed has exactly `Exists z. is_set(z)`, a fresh local binder and no extra
conjunct or premise.

One proof-owned StableChoice origin has the actual normalized bare-set key, generated functor and
zero params. Both written occurrences are applications of that functor with empty args and their
distinct actual ranges; never replace the choice by empty set. Existing
CurrentGoal/Step/Sequence/TerminalGoal and typed CoreNodeRefs connect both seeds, origin, terms,
type step and cited terminal. Validate complete formula/term/source maps, order, reachability and
owners; provenance text is no gate receipt. No Take DTO, raw environment, repeated checker
evaluation or accepted status.

## Three-registration source-proof extension

The implemented aggregate profile retains two actual definitions and three original existential parents through the existing lower_source_existential_registration signature; the single-registration graph remains unchanged.
Each parent owns a separate stable-choice origin, two actual occurrence ranges and an independent active bare-set nonempty seed. Formal, existential and nonempty binders retain their actual identity and capture boundaries.
The conjunctive registration retains both attribute predicates on the same witness and both exact canonical definition citations, with typed definition/backreferences and source maps. Never infer one conjunct from the other.
Existing tables carry all three proofs; no new public record, callback or copied source is introduced. [VC generation](../../mizar-vc/en/generator.md#three-registration-source-proof-extension) owns per-parent expansion, not Core acceptance.

## Flat snapshot lowering

The implemented extension to `lower_source_algorithms` consumes the seal's snapshot names and BindingIds through `AlgorithmStmtSeed::Snapshot { name, captures, source, provenance }`, producing the [existing statement table](./core_ir.md#flat-snapshot-statement). Require exact source-node coverage and map each capture through the same algorithm's real variable allocation; snapshot adds no binder, term, formula or proof seed.

## Source phrase predicate theorem

The exact phrase branch of `lower_source_theorem_skeletons` consumes only checker-sealed source receipts, without a resolver environment or repeated type checking.
It retains the actual predicate item/symbol, ordered formal binders and equality-body `CoreDefinition` with `ExpansionPolicy::Transparent`; this declaration carries no correctness or accepted-proof receipt.
Its source-owned definition context is `forall x,y ((set(x) & set(y)) -> (P(x,y) iff x=y))`, using existing Core formula kinds and actual formal identities.
The theorem proposition remains `forall q (set(q) -> P(q,q))`; its distinct local binder `l` ends with the actual goal `P(l,l)` and ordered context `[set(l), guarded definition]`.
Occurrence/declaration correspondence connects the producer bindings and theorem scope without conflating their numeric IDs; source maps, definition/formula/term backrefs, dependencies and proof provenance remain complete.
Exactly one Active TheoremProof seed belongs to a `PendingAutomaticProof` theorem; no theorem fact, proof discharge, global definition installation, Task274 acceptance or general predicate unfolding follows.

## Bounded symbolic predicate theorem

The existing sealed `lower_source_theorem_skeletons` route additionally lowers the actual body `forall z (object(z) -> (z in X -> z in Y))` inside the guarded predicate biconditional. Use existing Forall/Implies/Iff and primitive Membership seeds; retain five distinct declaration identities for the two formals, body binder, theorem binder and proof-local binder. Source/formula/term maps and definition-owned provenance authenticate both membership edges and capture boundaries; do not infer formals by zipping body operands with declarations. The actual user-symbol predicate goal, ordered local-set-guard/definition context and pending terminal proof remain unchanged in kind. No unfolding, correctness proof or accepted fact follows.

## Bounded while lowering

`lower_source_algorithms` consumes the existing seal and emits existing `AlgorithmStmtSeed::While` with the actual condition, invariant, empty decreasing list and nested `AssignLocal`; the loop annotation is not an assertion or algorithm-wide invariant. Authenticate each nested source node exactly once and preserve all formula, statement and owner maps. No parallel syntax representation or synthesized proof is introduced.

## Bounded means-prefix functor theorem

The sealed source-theorem route retains the actual user-functor applications and an Opaque formula definition: substitute the application for source `it` in the body, without publishing that equation as a premise. Existing definition-correctness seeds encode guarded existence `forall x:set exists r:set r=x` and uniqueness `forall x:set forall r1,r2:set ((r1=x & r2=x) -> r1=r2)` with distinct generated result binders and clause provenance. The theorem remains `forall q:set F(q)=q`; its separate local binder ends at `F(l)=l` under only its set guard. Two active definition seeds and one Active TheoremProof seed for a PendingAutomaticProof theorem retain complete owners, source maps and backrefs. No definition registration, unfolding, accepted fact or new Core representation follows.

## Bounded return Pick lowering

The sealed `return the set` lowers to one existing runtime `Pick` and a `Return` of its fresh hidden binder, with the actual set predicate. Pick source is the choice occurrence contained within the owning return range; this authenticated containment replaces flat disjoint-range checking only for this pair. A separate fresh logical binder forms `exists q. is_set(q)` in an Active `GeneratedNonEmptiness` seed linked by existing Core references to this Pick and algorithm, with complete source maps. Reuse existing terms/formulas/seeds and expose no hidden binder to source contracts; emit no StableChoice origin, witness, accepted inhabitation proof or termination promotion.

## Bounded equals-infix functor theorem

The existing sealed route stores the actual formal-reference RHS as an Opaque term definition with both set formals. Under §16.6.2, one Active DefinitionCorrectness seed encodes `forall x,y ((set(x) & set(y)) -> set(t))` using the actual RHS t and declared result type, with clause/source provenance and complete body/goal backrefs. Keep the theorem `forall q1,q2:set F(q1,q2)=q1` and the two-local IntroduceBinder chain ending at `F(l1,l2)=l1` under only their set guards; one Active TheoremProof seed belongs to the PendingAutomaticProof theorem. Preserve operator/argument order and six distinct binder identities. No pending defining equation, coherence goal or static result type is an accepted premise; no unfolding, registration or new Core representation follows.

## Source registration formula payloads

`source_registration_formula_payloads(check: &SourceRegistrationCheck<'_>, core: &CoreIr, owners: &BTreeMap<SymbolId, Vec<u8>>, roots: &[CoreFormulaId]) -> Result<BTreeMap<CoreFormulaId, Vec<u8>>, String>` replays unchanged lower_source_existential_registration and requires whole Core equality. Preserve its errors; other unavailable data uses the internal error unsupported source registration formula payload. Only its existing one/three-registration profile is supported. Require owners to cover exactly its actual Attribute/Registration items, with nonempty pairwise-distinct values; reject missing/extra keys, repeated requested roots or unresolved roots atomically. Empty roots yield an empty map after validation. Opaque owner bytes must be the caller's unmodified same-source [Resolver result](../../mizar-resolve/en/symbols.md#source-registration-owner-payloads); these checks do not certify that provenance or source freshness.
Derive the one actual shared definition formal from replayed definition params and its actual role, and declare it Free/Term in the existing BinderContext. Reuse unchanged normalize_core_formula and canonical_formula for every selected root; normalization/validation failure withholds the whole map. Bound variables retain canonical de Bruijn indices, not original CoreVarIds; only the actual shared Free formal is slot zero. Preserve all old normalized/canonical structures and alpha-equivalence. Attribute identities use the opaque owner value at the actual predicate SymbolId. A zero-argument choice Apply must join the genuine StableChoice origin's functor to its actual registration item's SymbolId; include that owner's bytes and the origin semantic key, never parse a functor suffix as authority.
Every value starts with UTF-8 mizar-core/source-registration-formula/v1 and zero, then package, module path and shared-formal role, each checked big-endian u32 UTF-8 byte length followed by bytes. The remaining tree has formula tags 1 Atom, 2 Equals, 3 TypePred, 4 Not, 5 And, 6 Exists; terms use 1 Bound plus big-endian u32 index, 2 shared Free formal plus big-endian u32 zero, or 3 choice plus length-framed owner bytes and semantic key. Atom writes framed attribute owner bytes, checked u32 argument count and ordered terms; Equals writes left then right; TypePred writes framed type spelling then subject; Not writes its child; And writes checked u32 count and ordered children. Exists writes checked u32 binder count, each framed role and zero guard marker (this source profile has no binder guards), then body. All other shapes, guards or variables are unavailable, with whole Err. Normalizer errors do not allocate public diagnostics.
This is selected-root unhashed Core content under explicit input responsibilities. No source/row/contribution/structural ordinal, free CoreVarId, generated functor's transient SymbolId, binder display name, source range or debug/provenance text enters bytes. Existing CoreVarIds, SymbolIds, body/child order and kernel evidence naming stay unchanged. Formula bytes are not a canonical VC/context hash, complete anchor/dependency slice, accepted evidence, proof reuse key or execution receipt. VC owns its generated formula/provenance and full fingerprint profiles; a future fresh source factory must bind genuine inputs before any trusted consumer.
Tests use genuine single/aggregate sources and current root associations, independent framed expectations for all six shapes and actual shared-formal/bound/choice roles, neutral edits and actual allocator relocation, participating module/owner/body changes, foreign seal/Core and missing/duplicate/unsupported controls.

## Source theorem formula payloads

`source_theorem_formula_payloads` replays unchanged `lower_source_theorem_skeletons(check, None)` and requires whole Core equality. It accepts a nonempty finite module of Valid Theorem owners, each with one PendingAutomaticProof proof, IntroduceBinder/TerminalGoal nodes and one Active TheoremProof seed. Multi-owner modules require public owners. Each terminal may cite zero or one earlier local theorem; its symbol/dependency/proposition must agree. Lemma, other tables, diagnostics and unsupported shapes refuse.
Each owner has one original quantifier and one distinct proof-local binder, with actual `quantifier`/`proof-let` roles, bare set guards and reflexive equality bodies. Validate exact disjoint owner node/formula/term unions and canonical seed references; no extra or unreachable row is admitted. Context is the actual local guard plus the cited quantified proposition, when present. Duplicate, unknown and non-context/non-goal requested roots refuse; subsets and empty roots still validate the complete graph.
Local guard/goal bytes retain exact `mizar-core/source-theorem-formula/v1` framing: package, module path and local role are BEu32 byte-length frames; TypePred tag 3 frames the type then subject, Equals tag 2 writes ordered terms, and local terms are tag 2 plus BEu32 zero. Normalize/canonicalize actual local formulas before encoding. A cited proposition uses that prefix followed by Forall tag 7, BEu32 binder count, framed role, guard-present byte 1, TypePred guard and Equals body; original terms use Bound tag 1 plus BEu32 index zero. The validated profile fixes every encoded role, type and variable occurrence. These bytes grant no proof, currentness or publication authority.
Lowering errors propagate; later failures are `unsupported source theorem formula payload`, atomically without mutation or public diagnostics. Generic binder identity is unchanged.

## Source theorem Core semantic payload

`source_theorem_core_semantic_payload` deduplicates all actual seed context/goal roots and calls the formula operation once, preserving its errors and complete replay/profile validation. It additionally normalizes/canonicalizes each actual original proposition with an empty BinderContext. Later failures are `unsupported source theorem core semantic payload`.
Singleton bytes remain exact: domain `mizar-core/source-theorem-core-semantics/v1` plus zero, followed by twelve LEu64 byte-length fields: Core package/path; item SymbolId package/path/local/FQN; visibility; original canonical tree; local guard/goal payloads; seed local_path/semantic_origin. The original tree uses the Forall/TypePred/Equals/Bound grammar above. Refuse output above 32 MiB.
Multi-owner output uses domain `mizar-core/source-theorem-core-semantics/module/v1` plus zero and LEu64-framed owner payloads in item order. Each owner extends its singleton payload with a BEu32 dependency count and LEu64-framed resolved dependency FQN and actual quantified proposition payload. Dense ids, display names, ranges and provenance remain excluded. Whole semantic content is separate from storage, hashing, currentness and accepted proof status.

## Source algorithm formula payloads
`source_algorithm_formula_payloads(check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>, core: &CoreIr, roots: &[CoreFormulaId]) -> Result<BTreeMap<CoreFormulaId, Vec<u8>>, String>` supplies selected unhashed formula content, separate from whole-Core content or storage. Define it before the existing source_theorem_formula_payloads documentation/function; preserve all old bytes and APIs.
Call actual [lower_source_algorithms](#static-source-algorithm-lowering) first, propagating its exact error String. Then require whole Core equality, one Valid Algorithm item and its one matching algorithm, no item dependencies/diagnostics, algorithm diagnostics/ghost_effects, Core diagnostics, definitions, proofs, proof nodes or generated origins. Other profile/selection/normalization/framing failures return exactly internal `unsupported source algorithm formula payload`, with no partial map, mutation or public diagnostic.
Retain the existing static/flat/while/[Pick](#bounded-return-pick-lowering) profile: requires/invariants/assertions/decreasing contract vectors are empty; actual ensures remain ordered. Admit only Snapshot, Let, AssignLocal, Assert, While with empty decreasing, Return, Break and Pick statement kinds; do not change their producer or inspect syntax. Actual choice Active non-emptiness and flow-owned deferred termination remain unchanged.
Available roots are the actual present parameter/result/Let/Pick guards, ordered ensures, Assert formulas, While condition/invariants, Pick witness guards and obligation context/goals, deduplicated by actual id. Reject duplicate requested roots and any id outside this set, including internal-only Not children or quantifier bodies. Validate every available root recursively even for empty selections; return exactly requested actual keys.
Build unique variable slots from actual params, required result, then Let/Pick binders in actual statement-table order. Require present guards and actual roles: parameter/local:var/local:const are Free; result/pick are Generated. Preserve role/class, declare Term variables in the existing BinderContext, and map actual CoreVarIds to checked u32 slot ordinals. No logical quantifier binder is declared globally free.
Use unchanged [normalize_core_formula/canonical_formula](./binder_normalization.md#alpha-equivalence) with that context and each real root's source. Bound variables retain de Bruijn indices; Free/Generated terms must join the actual slot of the same class. Exists traversal owns its logical binder; generic variable identity, normalization and canonical structures stay unchanged.
Each value starts with UTF-8 `mizar-core/source-algorithm-formula/v1` and zero, then seven frames: Core module package/path, item SymbolId module package/path/local/FQN and actual visibility. A frame is checked big-endian u32 byte length plus bytes. Then write checked big-endian u32 slot count, each slot's class byte (1 Free, 2 Generated) and framed actual role, followed by its actual canonical tree.
Formula tags are 2 Equals plus ordered left/right terms, 3 TypePred plus framed actual type and subject, 4 Not plus child, 6 Exists plus checked big-endian u32 binder count, each framed actual term-binder role and absent-guard byte0, then body. Terms are tag1 Bound plus big-endian u32 index, tag2 Free or tag4 Generated plus big-endian u32 actual slot. Reject every other canonical shape, role, guard or variable.
Check all length/count conversions and additions before extending buffers; prefix/value and sum of selected value lengths must each stay within32MiB. A failure withholds the whole result. No dense row/variable id, source/display name, range/map/provenance, source text, Debug or hash enters content; map keys remain within-Core ids.
This is neither closed VC/context identity nor whole algorithm content, header/termination policy, runtime/interface fingerprint, dependency footprint or acceptance. Missing phase footprints remain [uncacheable](../../architecture/en/18.dependency_fingerprint.md#dependency-slice); publication/full services/nonempty phase10/Proof/Artifact/cache/Hit/reuse/LSP/Steps6–8 remain separate.
### Source algorithm formula payload tests
Append only `source_algorithm_formula_payloads_preserve_actual_content` and `source_algorithm_formula_payloads_preserve_refusals` inside the existing mizar-test runner/proof_verification test module before its final brace; preserve all old helpers/tests. Inline setup with existing real parse/resolver/original-input/neutral-typed/opaque-check/lower operations; no copied producer, new dependency or positive fabricated receipt/Core.
Use unchanged [while](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz), [var/const/assert](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_var_const_assert_001.miz), [ghost/snapshot](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ghost_snapshot_001.miz) and [choice](../../../../tests/miz/fail/algorithms/fail_proof_verification_algorithm_ensures_unprovable_001.miz) fixtures. Before the API establish actual Core/roles/entry roots, nonempty CFG/handoff, deferred termination and actual choice Active non-emptiness without proof credit; independently frame literal expected canonical values and compare complete maps.
Check repetition/root permutation/subset/empty/purity; same-owner alpha/trivia preserves bytes despite changed Core; actual owner/formula/ordered-operand changes alter relevant bytes where genuinely admitted. A return-expression-only edit leaving formulas unchanged preserves selected content, preventing a whole-algorithm claim. Quantified choice goals use Bound(0), with internal body roots refused.
Refusals establish genuine foreign Core/check, duplicate/unknown/internal-only roots, including empty-selection validation. The unchanged [claim fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_claim_block_theorem_001.miz) supplies a genuine empty-interface seal: establish its actual lower error before requiring identical propagation with a genuine other Core. Static-review unreachable size/width branches; never force fake states, races or accepted/completed controls, copy old matrices, or change expectations/trace/coverage.

## Source algorithm Core semantic payload
`source_algorithm_core_semantic_payload(check: &mizar_checker::type_checker::SourceAlgorithmCheck<'_>, core: &CoreIr) -> Result<Vec<u8>, String>` supplies whole semantic content for the existing bounded single-parameter algorithm Core, separate from lossless source storage and whole execution/interface identity.
Gather actual optional entry guards, ensures, statement formulas and seed context/goals without rejecting input, deduplicate them, then call [source_algorithm_formula_payloads](#source-algorithm-formula-payloads) first. Propagate that operation's exact lower/profile errors. After it authenticates replay/whole equality and the existing profile, extra whole-content failures return exactly internal `unsupported source algorithm core semantic payload`, atomically and without mutation or public diagnostics.
Retain all selected-operation checks and require exactly one actual parameter, the actual result and unique runtime slots in the same params/result/statement-table Let/Pick order. Every field excluded from content must be source association or explicitly checked fixed profile state: item Valid/Algorithm, matching symbol/owner, empty dependencies/diagnostics/excluded tables/ghost effects and contract vectors other than ensures; While decreasing is empty. No source syntax/spelling interpretation, copied normalizer or new payload representation.
Use returned actual formula values for every referenced guard/contract/assert/while/witness/goal. Those values already bind the seven module/symbol/visibility fields and all runtime roles/classes; do not duplicate that identity prefix. Runtime operands use unchanged [normalize_core_term/canonical_term](./binder_normalization.md#alpha-equivalence), the actual BinderContext and actual term source. Only Free/Generated variable terms with matching actual slot/class are admitted; logical Exists binders never become global slots.
Traverse ordered algorithm roots and While children in preorder. Refuse repeated/cyclic/unowned statements and require the visited ids to equal the entire actual statement table; map actual statement ids to checked preorder ordinals. Preserve all actual statement fields below, including ghost flags, optionality, capture order and semantic Snapshot name; binder display names, source ids/ranges/maps/provenance and dense allocation order stay source/storage associations.
Account for every formula row through actual entry-root reachability over Equals/TypePred/Not/Exists and for all their actual term occurrences plus program operands. Do not normalize an internal quantifier body outside its scope. Exactly one unreferenced term must be the genuine header parameter Var and canonicalize to that actual parameter slot; every other term must be reached. No hidden table tail or syntax/hash surrogate supplies semantic content.
Output starts with UTF-8 `mizar-core/source-algorithm-core-semantics/v1` and zero. All counts, lengths, indices and slots below are checked big-endian u32; a frame is length then bytes. Check conversions/addition before extension and bound the complete output to32MiB. Then write parameter count and ordered guard-value frames, required result guard-value frame, ensures count and ordered formula-value frames, root statement count and preorder nodes. Existing selected values are framed intact.
Statement tags/fields are:1 Snapshot(name frame,capture count,ordered slots);2 Let(slot,guard frame,ghost byte,optional initializer);3 AssignLocal(target slot,value term);4 Assert(formula frame);5 While(condition frame,invariant count and frames,child count and children);6 Return(optional value);7 Break;8 Pick(slot,guard frame,optional witness formula frame,ghost byte). Optional fields use byte0 absent or1 then value; booleans use0/1. Terms are tag2 Free or4 Generated followed by actual slot. Reject other kinds/shapes/joins.
Finally write seed count0or1. With no Pick require no seed; with one actual Pick require one actual GeneratedNonEmptiness Active seed owned by this item, an actual Exists goal, empty context/label/diagnostics and exact producer-ordered typed references [Item, Algorithm, Pick-statement, goal-Formula]. These fixed states are implicit in this versioned profile. For the seed write actual Pick preorder ordinal, framed selected goal value, framed actual local_path and framed actual semantic_origin, in that order. Refuse any other seed/Pick association or state.
Actual choice non-emptiness stays Active and separate flow-owned termination stays Deferred. Core lacks header terminating/promotion policy; this content grants no executable/interface fingerprint, complete dependency footprint, closed VC/context identity or acceptance. Missing footprints stay [uncacheable](../../architecture/en/18.dependency_fingerprint.md#dependency-slice); coherent publication/full services/nonempty phase10/runtime/Proof/Artifact/cache/reuse/Hit/LSP/Steps6–8 remain separate.
### Source algorithm Core semantic payload tests
Append only `source_algorithm_core_semantic_payload_preserves_actual_program` and `source_algorithm_core_semantic_payload_preserves_refusals` in the existing mizar-test runner/proof_verification test module before its final brace. Preserve every old helper/test; inline existing genuine parse/resolver/original-input/neutral-typed/opaque-check/lower setup, without fabricated positive Core/check/status or new dependencies.
Use unchanged [while](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_while_invariant_001.miz), [var/const/assert](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_var_const_assert_001.miz), [ghost/snapshot](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ghost_snapshot_001.miz) and [choice](../../../../tests/miz/fail/algorithms/fail_proof_verification_algorithm_ensures_unprovable_001.miz) fixtures. Establish actual signature/slots/guards/program and complete row/seed associations, nonempty CFG/handoff and actual Active choice/Deferred flow before the API. Independently frame literal old formula/term values and the complete expected program/signature/seed output, including scoped Bound(0); do not use the new writer as its own oracle.
Check repeatability/purity and genuinely changed Core under same-owner alpha/trivia with equal content. Genuine owner/formula changes alter content; genuine return-operand, assignment-operand, statement-order, Snapshot-name and ghost-flag controls must preserve their actual semantic differences. In particular a return-only change leaves selected formula values equal but changes whole content. Do not copy the old root-selection matrices.
Refusals use genuine foreign Core/check and the unchanged [claim fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_claim_block_theorem_001.miz): establish the actual existing lower error before demanding exact propagation with another genuine Core. Statically review unreachable size/u32/profile branches; never force fake receipts, races or Accepted/Complete controls or modify existing expectations/trace/coverage.
