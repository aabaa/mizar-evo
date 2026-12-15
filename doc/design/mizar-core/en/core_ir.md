# Core IR

> Canonical language: English. Japanese companion:
> [../ja/core_ir.md](../ja/core_ir.md).

## Purpose

`CoreIr` is the backend-neutral logical representation produced by
`mizar-core` phase 9. It is the first non-source-shaped semantic layer after
`ResolvedTypedAst`: terms, formulas, proof skeletons, definitions, algorithm
shells, provenance, and obligation seeds are normalized for later
control-flow preparation, VC generation, deterministic discharge, ATP
translation, and kernel checking.

This task-2 document specifies the data shape and invariants only. It does not
implement lowering, `ControlFlowIr`, VC generation, artifact schemas, proof
acceptance, or kernel replay.

## References

- [architecture 01](../../architecture/en/01.ir_layers.md) defines `CoreIr`
  and `ControlFlowIr` as immutable internal IR layers.
- [architecture 06](../../architecture/en/06.elaboration_and_core_ir.md)
  defines phase-9 elaboration responsibilities and the initial `CoreIr`
  interface shape.
- [architecture 07](../../architecture/en/07.vc_generation.md) defines how
  obligation seeds later become concrete `VcId`s.
- [architecture 16](../../architecture/en/16.substitution_and_binding.md)
  defines binder identity, alpha-equivalence, and substitution replay.
- [architecture 22](../../architecture/en/22.incremental_verification_contract.md)
  defines the split between snapshot-local `VcId`s and cross-edit
  `ObligationAnchor` candidates.
- [checker resolved typed AST](../../mizar-checker/en/resolved_typed_ast.md)
  defines the source-shaped semantic input to elaboration.
- [spec 03](../../../spec/en/03.type_system.md), [spec 13](../../../spec/en/13.term_expression.md),
  [spec 14](../../../spec/en/14.formulas.md), [spec 16](../../../spec/en/16.theorems_and_proofs.md),
  and [spec 20](../../../spec/en/20.algorithm_and_verification.md) define the
  language behavior represented by core nodes.

## Responsibility

`core_ir` owns:

- dense ids and tables for core items, terms, formulas, definitions, proof
  trees, algorithm shells, generated-origin records, and obligation seeds;
- backend-neutral term and formula node shapes after name, type,
  registration, overload, and inserted-view decisions are final;
- stable definition expansion boundaries without eager inlining;
- proof-skeleton data that records thesis transitions, assumptions, citations,
  and terminal goals without performing proof search;
- algorithm-shell data that preserves lowered contracts, ghost/runtime
  classification, source-shaped statement order, and phase-10 handoff material
  without building a CFG;
- source/core provenance for every diagnostic-, obligation-, or
  artifact-facing node;
- deterministic debug rendering used by task-local tests, snapshots, and
  audits.

`core_ir` does not own:

- source walking or source-to-checker payload extraction;
- name, type, registration, cluster, overload, or proof search;
- capture-avoiding substitution algorithms or alpha-equivalence decisions,
  which are specified in `binder_normalization.md`;
- `ControlFlowIr` construction, use-before-assignment analysis, or unreachable
  diagnostics;
- concrete `VcId` assignment, `VcIr`, ATP encodings, proof certificates,
  verified artifact schemas, cache records, or public diagnostic code-space.

## Data Model

All ids are dense within one `CoreIr` snapshot unless a field explicitly names
an upstream or downstream id. Dense ids are deterministic by insertion order
defined in this document and the lowering specs. Public enum types are
forward-compatible unless task 21 records an explicit exhaustive exception.

Illustrative Rust names below are normative for concepts and relationships, but
task 3 may choose ergonomic concrete fields while preserving these invariants.

```rust
struct CoreIr {
    module_id: ModuleId,
    source_id: SourceId,
    items: CoreItemTable,
    terms: CoreTermTable,
    formulas: CoreFormulaTable,
    definitions: CoreDefinitionTable,
    proofs: CoreProofTable,
    proof_nodes: CoreProofNodeTable,
    algorithms: CoreAlgorithmTable,
    algorithm_statements: CoreAlgorithmStmtTable,
    generated: GeneratedOriginTable,
    obligation_seeds: ObligationSeedTable,
    source_map: CoreSourceMap,
    diagnostics: CoreDiagnosticTable,
}
```

The root `CoreIr` is immutable once constructed. Builders may exist, but they
must validate references before producing the immutable value.

### Core Items

`CoreItem` is the module-level logical boundary. Each accepted or partially
lowered declaration that later phases may inspect has exactly one item row.

```rust
struct CoreItem {
    id: CoreItemId,
    symbol: SymbolId,
    kind: CoreItemKind,
    visibility: CoreVisibility,
    status: CoreItemStatus,
    dependencies: Vec<CoreItemId>,
    source: CoreSourceRef,
    diagnostics: Vec<CoreDiagnosticId>,
}
```

`CoreItemKind` covers at least:

- structures, modes, attributes, predicates, functors, theorems, lemmas,
  schemes/templates after instantiation metadata is concrete, registrations,
  reductions, local generated definitions, and algorithms.

`CoreItemStatus` distinguishes valid, skipped, partial, and error-preserving
items. A skipped or partial item may retain source maps and diagnostics, but it
must not provide verified premises to downstream phases.

Ordering:

- module items follow canonical source order after dependency summaries are
  loaded;
- generated items are ordered by owning item, generated-origin kind, local path,
  and normalized key;
- skipped/error items remain in traversal order so diagnostics stay stable.

### Core Terms

`CoreTerm` represents logical terms after overload and inserted-view decisions
are final.

```rust
struct CoreTermNode {
    id: CoreTermId,
    kind: CoreTermKind,
    source: CoreSourceRef,
}

enum CoreTermKind {
    Var(CoreVarId),
    Const(SymbolId),
    Numeral(String),
    Apply { functor: SymbolId, args: Vec<CoreTermId> },
    Select { selector: SymbolId, base: CoreTermId },
    Tuple(Vec<CoreTermId>),
    SetEnum(Vec<CoreTermId>),
    Generated { origin: GeneratedOriginId, args: Vec<CoreTermId> },
    Error(CoreDiagnosticId),
}
```

Rules:

- `Var` uses canonical core variable ids, not display names.
- `Numeral` preserves a nonempty ASCII digit spelling and its occurrence source, without fixed-width conversion or numeric canonicalization. Raw validation rejects invalid spelling with `CoreIrError::InvalidNumeral`; closed-leaf traversals add no variable uses.
- Numeral arithmetic, normalized binder representation and proof evidence remain unsupported; the bounded source producer admits only `0`.
- `Apply` functors and `Const` symbols are canonical `SymbolId`s.
- Stable choice terms such as `the T` are represented as ordinary `Apply`
  nodes whose functor is the generated `choice_T` symbol and whose arguments
  are the captured free parameters. The corresponding `GeneratedOrigin` record
  owns the generated symbol key and evidence. There is no magic choice-node
  semantics in core, and `CoreTermKind::Generated` must not be used for stable
  choice terms.
- Fraenkel comprehensions lower to generated set-valued terms with captured
  free parameters, sethood evidence in the generated-origin record, and a
  definitional membership-axiom obligation seed for the generated set.
- Source-written or inserted no-reduct `qua` views, such as cluster widening
  or a unique identity inheritance path, reuse the underlying term; their
  evidence remains in provenance, explicit predicates, and obligation seeds.
- Renamed, multi-path, or bounded-template view selections carry a
  checker-owned `QuaPathKey` plus ordered explicit reduct functors. They lower
  to ordinary `Apply` nodes, nested in functor order when a path composes
  multiple reduct functions. These `Apply` terms are the logical view identity:
  selectors, attribute atoms, template-bound formulas, and exact-instance
  guards must refer to the returned view term, not to the flattened base term.
  `CoreTermKind::Generated` must not be used for reduct views, and core must
  not infer source view paths that were not supplied by the checker payload.
- `Error` terms are first-class recovery nodes. They are never accepted as
  valid logical terms.

### Core Formulas

`CoreFormula` represents logical propositions and type predicates.

```rust
struct CoreFormulaNode {
    id: CoreFormulaId,
    kind: CoreFormulaKind,
    source: CoreSourceRef,
}

enum CoreFormulaKind {
    True,
    False,
    Atom { predicate: SymbolId, args: Vec<CoreTermId> },
    Equals { left: CoreTermId, right: CoreTermId },
    TypePred { subject: CoreTermId, ty: CoreTypePredicate },
    Not(CoreFormulaId),
    And(Vec<CoreFormulaId>),
    Or(Vec<CoreFormulaId>),
    Implies { premise: CoreFormulaId, conclusion: CoreFormulaId },
    Iff { left: CoreFormulaId, right: CoreFormulaId },
    Forall { binders: Vec<CoreBinder>, body: CoreFormulaId },
    Exists { binders: Vec<CoreBinder>, body: CoreFormulaId },
    Error(CoreDiagnosticId),
}
```

Rules:

- Type erasure always leaves explicit `TypePred` formulas, local assumptions,
  view provenance, diagnostics, or obligation seeds.
- Template type-parameter inhabitation is represented as an explicit
  `Exists` formula over a checker-supplied witness binder. Template type actual
  gate failures remain diagnostics/backrefs; Core IR does not add an
  actual-side existential axiom for rejected actuals.
- Conjunctions generated by type erasure use stable predicate ordering.
- Quantifier binders are represented by `CoreBinder` rows compatible with
  `binder_normalization.md`.
- Formula nodes do not preserve surface precedence, parentheses, or notation
  spelling.

### Binders And Variables

```rust
struct CoreBinder {
    var: CoreVarId,
    role: CoreVarRole,
    ty_guard: Option<CoreFormulaId>,
    source_name: Option<String>,
    source: CoreSourceRef,
}
```

`source_name` is diagnostic-only. Semantic equality, hashing, substitution, and
normalization use `CoreVarId` plus the canonical binder representation selected
by task 4. Free-variable sets and substitution side conditions are represented
by the binder module, but core nodes must store enough binder/source
provenance for that module to run without inspecting source syntax.

### Definitions And Expansion Boundaries

`CoreDefinitionTable` records the semantic boundary for every definition that
can be unfolded by later phases.

```rust
struct CoreDefinitionOwner { /* private fields */ }

struct CoreDefinition {
    id: CoreDefinitionId,
    owner: CoreDefinitionOwner,
    symbol: SymbolId,
    params: Vec<CoreBinder>,
    body: DefinitionBody,
    expansion: ExpansionPolicy,
    correctness: Vec<ObligationSeedId>,
    generated_dependencies: Vec<GeneratedOriginId>,
    source: CoreSourceRef,
}
```

### Structure-Property Definition Owners

The frozen [IR264 contract](../../task_contracts/en/CORE-STRUCTURE-PROPERTY-DEFINITION-OWNER-IR264.md)
replaces the definition's single item field with a private-field owner value.
`CoreDefinitionOwner::for_item` preserves ordinary item ownership and exposes
`anchor_item`, optional `item`, and optional `property_symbol` accessors. The
only property initializer is the `core_ir.rs` implementation of
`SourcePropertySelectorTypeContextHandoff::definition_owner`; no raw-value,
generic member, or field constructor is public or crate-visible.

The property form privately binds the carrier `Structure` item, authenticated
property symbol, and exact source/module environment. `CoreIr::try_new`
validates the anchor reference, `Valid` structure kind/status, equality with the
definition symbol, source/module identity, and non-aliasing with the carrier
symbol before body references. Invalid shapes fail as `InvalidReference` or
`InvalidDefinitionOwner`; they never publish a partial `CoreIr`.

Ordinary Step-4 seeds and their item-keyed maps remain unchanged and construct
`for_item` owners. Manual debug rendering preserves every legacy item-owned
`core-ir-debug-v1` definition row byte-for-byte; only the previously
unrepresentable property form renders `StructureProperty { anchor_item,
source_id, module_id, property_symbol }`. This owner value is zero-credit: it
does not create a property item, definition row/body, obligation, or semantics.

`DefinitionBody` distinguishes term definiens, formula equivalence, guarded
definiens branches, algorithm-backed computable bodies, and unavailable/error
bodies.

`ExpansionPolicy` covers at least opaque, transparent, reducible, and
computable policies. The policy permits later phases to unfold or reduce a
definition; it never forces eager inlining during elaboration.

Guarded definitions preserve branch order. Overlap, coverage, compatibility,
coherence, existence, uniqueness, and reducibility checks are represented as
obligation seeds, not as already-accepted proof results.

### Proof Table

`CoreProofTable` records proof skeletons, not proof acceptance.

```rust
struct CoreProof {
    id: CoreProofId,
    item: CoreItemId,
    proposition: CoreFormulaId,
    root: CoreProofNodeId,
    status: CoreProofStatus,
    source: CoreSourceRef,
}

enum CoreProofStatus {
    PendingAutomaticProof,
    Open,
    Assumed,
    Conditional,
    Error,
}

enum CoreProofNodeKind {
    IntroduceBinder { binder: CoreBinder, child: CoreProofNodeId },
    Assume { label: Option<CoreLabelRef>, formula: CoreFormulaId, child: CoreProofNodeId },
    Step { label: Option<CoreLabelRef>, formula: CoreFormulaId, justification: CoreJustification },
    CurrentGoal { thesis: CoreFormulaId, child: CoreProofNodeId },
    Sequence { children: Vec<CoreProofNodeId> },
    Branch { kind: ProofBranchKind, children: Vec<CoreProofNodeId> },
    TerminalGoal { obligation: ObligationSeedId, citations: Vec<CoreCitation> },
    ComputationGoal { obligation: ObligationSeedId, steps: String },
    Error(CoreDiagnosticId),
}
```

Rules:

- `thesis` is resolved to the current `CoreFormulaId`; it is not preserved as a
  magic identifier. Explicit current-goal transitions are represented by
  `CurrentGoal` nodes.
- `Sequence` nodes preserve ordered proof blocks and carry labels along one
  proof path; `Branch` children keep isolated sibling scopes.
- Citations remain symbolic references to labels, proof-like symbols
  (`Theorem`, `Lemma`, or `Scheme`) from the current module or dependency
  summaries, actual valid predicates with a matching owning formula definition,
  or generated origins. Core does not decide ATP premise selection,
  and non-proof local symbols such as functors or modes are not valid proof
  citations. Raw `CoreIr` validation enforces the kind of local symbols present
  in the item table; external dependency-symbol citation kinds are guaranteed
  by elaborator/context validation before Core IR construction and remain
  symbolic in this table set.
- `ComputationGoal` is a terminal request, not an established step: its source anchors the actual computation justification, and `steps` preserves the explicit natural-digit spelling. Raw validation rejects malformed steps or an absent/inactive/non-TheoremProof/goal-less seed or missing node backref with `CoreIrError::InvalidComputationGoal`; source authenticity is established by the checker/elaborator, not by ranges alone.
- Terminal goals store their durable citation list on the terminal proof node
  as well as referencing the generated theorem-proof obligation seed.
- `open`, `assumed`, and `conditional` statuses are preserved as policy input.
  Core does not accept or reject the proof.
- `pending-automatic-proof` is a processing state for an ordinary, unmodified
  theorem whose automatic proof has not yet been attempted, including an explicit computation request. It is not
  the source-policy state `open` and does not make the theorem accepted.
- `error` is a recovery status only; it records malformed proof skeleton input
  without accepting or rejecting the proof.
- Every terminal proof obligation references an `ObligationSeedId`.

### Task 267 Exact Task-180 Core Projection

Task 267 fixes the target-state specialization implemented by Core Task 31.
The public exact adapter consumes only the explicit Task-268 checker bundle.
It does not scan syntax or infer omission,
status, visibility, or a terminal goal. Resolver `Exported` is an exact-input
preflight condition and is intentionally erased because `CoreItem` has no
export-status field. Only declared visibility becomes
`CoreVisibility("public")`.

The exact successful `CoreIr` has these table counts and dense ids:

| Table | Exact result |
|---|---|
| items | one `CoreItemId(0)` |
| terms | empty |
| formulas | one `CoreFormulaId(0)` |
| definitions | empty |
| proofs | one `CoreProofId(0)` |
| proof nodes | one `CoreProofNodeId(0)` |
| algorithms / algorithm statements / generated origins | empty |
| obligation seeds | one `ObligationSeedId(0)` |
| diagnostics | empty |

Item zero preserves the checker owner symbol, has kind `Theorem`, visibility
`public`, status `Valid`, empty dependencies and diagnostics, and the owner
range as its source. `Valid` means only that the item lowered structurally. It
does not mean that its proposition is true or proved. Public resolver
visibility also does not publish a verified premise or accepted artifact:
`CoreProofStatus::PendingAutomaticProof` blocks that eligibility until a
separate downstream verification authority exists.

Formula zero is `CoreFormulaKind::False` with the existing checked formula
range as source. Proof zero has `item = 0`, `proposition = 0`, `root = 0`,
status `PendingAutomaticProof`, and the owner range as source. Its root is
directly `TerminalGoal { obligation: 0, citations: [] }`; there is no
`CurrentGoal`, `Sequence`, implicit `Thesis`, intermediate node, or error
fallback. The proof node has the formula range and no diagnostics.

Seed zero is exactly:

```text
owner = CoreItemId(0)
kind = TheoremProof
goal = Some(CoreFormulaId(0))       # direct Formula(False), never Thesis
context = []
local_path = "proof/0"
label = None
semantic_origin = NormalizedSemanticOrigin(owner_symbol.fqn())
source = formula range
core_refs = [Item(0), Formula(0), Proof(0), ProofNode(0)]
status = Active
diagnostics = []
```

`Active` means only that this undischarged obligation is eligible for a future
VC handoff. It is not acceptance, evidence, proof search, a generated VC, or
discharge. The atomic relation is
`proof.item == seed.owner == item0`,
`proof.proposition == seed.goal == formula0 == False`, and
`proof.root == proof_node0 -> seed0`.

Source-map entries are exactly item zero at the owner source, formula zero at
the formula source, proof-node zero at the formula source, and obligation zero
at the formula source. Every other source-map table is empty. `CoreProof`
carries its owner source directly; there is no proof-id source-map table.

The provenance key encoding is byte-canonical UTF-8 and versioned. Every
integer is unsigned base-10 without leading zeros (`0` is the sole zero
spelling), fields stay in the written order, and the FQN component is
`<UTF-8-byte-length>:<bytes>` so it needs no escaping. The exact keys are:

```text
R = task267/v1;owner-fqn=<L>:<fqn>;origin-path=<C>:<u0>,...,<uC-1>
S = task267/v1;statement=0;owner-node=<owner-node>;formula=0;formula-site-node=<formula-site-node>;formula-node=<formula-node>
P = task267/v1;proof=0;statement=0;policy=unmodified;justification=omitted;status=pending-automatic-proof
T = task267/v1;proof-node=0;terminal-goal=0;formula=0;formula-site-node=<formula-site-node>;formula-node=<formula-node>
K = task267/v1;local-path=7:proof/0
```

`<C>` is the number of `SemanticOrigin.structural_path` elements. An empty
path is exactly `origin-path=0:`; otherwise the comma-separated decimal list
has exactly `<C>` members. Both S and T accept only Task 266's real
`TypedSiteRef::Node`, never a role site. The separate final-tree formula node
is retained independently. `<owner-node>`, `<formula-site-node>`, and
`<formula-node>` are each encoded independently using the canonical unsigned
decimal grammar above; the distinct placeholders do not imply equal values.

The item source has `[Resolver(R), Checker(S)]`; the formula source has
`[Checker(S)]`; the proof source has `[Resolver(R), Checker(P)]`; and both the
terminal-node and obligation sources have
`[Checker(T), ProofSkeleton(K)]`. The obligation's own `provenance` vector is
also exactly `[Checker(T), ProofSkeleton(K)]` in phase order.

Core Task 31 must validate the complete checker bundle before construction and
the complete relation above after local construction. Missing, duplicate,
non-dense, reordered, recovered, cross-source/module, corrupt, or mismatched
data returns `Err` and no `CoreIr`; the exact adapter never publishes generic
`Error` or `Partial` rows. This contract adds no proof search, fact
publication, acceptance, ControlFlowIr, VC, artifact, or Step 6/7 semantics.

For this exact adapter, "complete checker bundle" is an allowlist, not a
minimum subset. The input is one borrowed `ResolvedTypedAst` with the Task-266
three-node source-preserved tree (formula, theorem, module root), one checked
`Contradiction` formula, one statement semantic row, and the three singleton
Task-268 proof tables. Singleton semantic/proof table ids are dense zero ids,
and the compact Task-266 tree ids are formula 0, theorem 1, and root 2. The
real `formula_site` node id is preserved and canonically encoded independently;
it need not be zero or equal to compact `formula_node` zero. Every source
id/module id/range/recovery/owner/origin link must agree. The formula is
`Checked`, normal, term/fact/constraint/candidate/
deferred-free, and uses a `TypedSiteRef::Node`. The owner origin is local,
unrecovered, range-anchored, and has no import edge; the owner is explicitly
`Public` and `Exported`. Expression metadata, overload/candidate/template/
coercion/cluster/diagnostic tables and all other semantic payload tables are
empty. Extra nodes, rows, diagnostics, or unrelated checker payloads are
rejected rather than silently erased. This strict allowlist is intentionally
not a general source-derived CoreIr entry point.

### Algorithm Shells

`CoreAlgorithmTable` holds phase-9 algorithm shells. It is not
`ControlFlowIr`.

```rust
struct CoreAlgorithm {
    id: CoreAlgorithmId,
    item: CoreItemId,
    symbol: SymbolId,
    declared_terminating: bool,
    params: Vec<CoreBinder>,
    result: Option<CoreBinder>,
    contracts: CoreContractSet,
    statements: Vec<CoreAlgorithmStmtId>,
    ghost_effects: Vec<GhostEffectKey>,
    source: CoreSourceRef,
    diagnostics: Vec<CoreDiagnosticId>,
}
```

Algorithm shells preserve:

- parameter and result binders;
- authenticated header `declared_terminating` intent, without verified normal-return credit;
- lowered `requires`, `ensures`, `assert`, `invariant`, and `decreasing`
  formulas/terms;
- `Pick` sites produced by executable `the` occurrences;
- ghost/runtime classification;
- source statement order and enough local path information for phase 10.

They do not contain basic blocks, control-flow edges, use-before-assignment
facts, reachability diagnostics, or generated VCs.

`CoreAlgorithmStmtTable` owns source-ordered statement-shell rows referenced by
`CoreAlgorithm.statements`.
Every statement listed directly or nested through `If`, `While`, `ForRange`, `ForCollection`, or `Match`
arms must have `owner` equal to the containing `CoreAlgorithmId`; phase 10 may
trust this owner relation when constructing `ControlFlowIr`.

```rust
struct CoreAlgorithmStmt {
    id: CoreAlgorithmStmtId,
    owner: CoreAlgorithmId,
    kind: CoreAlgorithmStmtKind,
    source: CoreSourceRef,
    diagnostics: Vec<CoreDiagnosticId>,
}

enum CoreAlgorithmStmtKind {
    Let { binder: CoreBinder, value: Option<CoreTermId>, ghost: bool },
    Assign { target: CorePlace, value: CoreTermId },
    AssignLocal { target: CoreVarId, value: CoreTermId },
    Assert { formula: CoreFormulaId },
    Snapshot { name: String, captures: Vec<CoreVarId> },
    If { condition: CoreFormulaId, then_body: Vec<CoreAlgorithmStmtId>, else_body: Vec<CoreAlgorithmStmtId> },
    While { condition: CoreFormulaId, invariants: Vec<CoreFormulaId>, decreasing: Vec<CoreTermId>, body: Vec<CoreAlgorithmStmtId> },
    ForRange { binder: CoreBinder, descending: bool, start: CoreTermId, end: CoreTermId, step: Option<CoreTermId>, invariants: Vec<CoreFormulaId>, body: Vec<CoreAlgorithmStmtId> },
    ForCollection { binder: CoreBinder, domain: CoreTermId, invariants: Vec<CoreFormulaId>, body: Vec<CoreAlgorithmStmtId> },
    Match { scrutinee: CoreTermId, arms: Vec<CoreAlgorithmMatchArm> },
    Return(Option<CoreTermId>),
    Fail,
    Break,
    Continue,
    Pick { binder: CoreBinder, witness_ty: Option<CoreFormulaId>, ghost: bool },
    Error(CoreDiagnosticId),
}
```

Task 3 may keep some variants minimal until task 13 and task 15 add behavior,
but it must provide an owning table, source refs, deterministic ordering, and
validation for statement references. `CoreAlgorithmStmt` rows are shells; they
do not encode CFG block ids.

## Generated Origins

Generated terms and internal symbols are tracked in `GeneratedOriginTable`.

```rust
struct GeneratedOrigin {
    id: GeneratedOriginId,
    owner: CoreItemId,
    kind: GeneratedOriginKind,
    key: GeneratedOriginKey,
    functor: Option<SymbolId>,
    params: Vec<CoreVarId>,
    evidence: Vec<CoreProvenance>,
    source: CoreSourceRef,
}
```

Kinds include stable choices, Fraenkel comprehensions, local abbreviation
expansion entries, generated type predicates, skipped/error placeholders, and
other generated bookkeeping records. Executable algorithm `Pick` bindings are
statement-local `CoreAlgorithmStmtKind::Pick` rows, not generated origins.
`GeneratedOriginKind::AlgorithmPick` is reserved for future non-executable
algorithm bookkeeping and is not emitted by task-13 shell lowering.

Generated keys use normalized semantic origins and alpha-normalized payloads.
They must not use source display names as identity. Generated names are
diagnostic-only unless an owning module spec later gives a stable artifact
projection.
Generated origins that correspond to an internal symbol record the generated
functor symbol in `functor`; origins that describe non-term bookkeeping may
leave it absent.

## Obligation Seeds

An `ObligationSeed` is the phase-9/10 handoff unit consumed by `mizar-vc`.
It is not a `VcId`, not proof evidence, and not an `ObligationAnchor` by
itself.

```rust
struct ObligationSeed {
    id: ObligationSeedId,
    owner: CoreItemId,
    kind: ObligationSeedKind,
    goal: Option<CoreFormulaId>,
    context: Vec<CoreFormulaId>,
    local_path: LocalProofOrProgramPath,
    label: Option<CoreLabelRef>,
    semantic_origin: NormalizedSemanticOrigin,
    provenance: Vec<CoreProvenance>,
    source: CoreSourceRef,
    core_refs: Vec<CoreNodeRef>,
    status: ObligationSeedStatus,
    diagnostics: Vec<CoreDiagnosticId>,
}
```

Goal invariant:

- `status = Active` requires `goal = Some(_)`.
- `status = Skipped`, `Deferred`, or `Error` may use `goal = None` only when
  the seed is preserved for traceability after an invalid/skipped item,
  external dependency gap, or failed lowering site.
- A seed with `goal = None` must carry a diagnostic or provenance reason and
  must not be converted into a concrete VC.
- If a seed kind expands into multiple future VCs, the seed still records the
  aggregate normalized goal or a generated conjunction goal; the split belongs
  to `mizar-vc`.

Seed kinds cover at least:

- theorem or lemma proof terminal goals;
- definition existence, uniqueness, coherence, compatibility, coverage,
  overlap consistency, and reducibility correctness;
- checker-initial obligations carried forward from type/coercion checking;
- non-emptiness or sethood obligations for generated choice/comprehension
  terms;
- definitional membership axioms for generated Fraenkel comprehension sets;
- algorithm preconditions, postconditions, assertions, invariants, termination
  measures, ghost-erasure safety, and phase-10 flow-derived checks after task
  18.

`local_path` must be anchor-ready:

- proof paths record proof block, branch, step, and terminal-goal positions;
- program paths record algorithm statement, branch, loop, contract, and
  generated obligation positions;
- generated paths record owner item, generated-origin kind, and normalized key.

`semantic_origin` is normalized and independent of source display spelling. It
identifies the theorem, definition, registration, generated symbol, algorithm,
or checker-origin row that caused the seed.

`provenance` must include source/core information consumed by `mizar-vc`:

- source range and resolved/checker ids when available;
- core item/term/formula/proof/algorithm references involved in the seed;
- label or citation hints when available;
- generated-origin id when the seed comes from generated material;
- erasure/view/template/proof-skeleton provenance when applicable.

Seeds are ordered deterministically by owner item, source range, local path,
kind, label, normalized semantic origin, and dense id tie-breaker.

### Obligation Seed Handoff

Task 18 exposes an `ObligationSeedHandoff` view for `mizar-vc` seed intake.
The handoff is still core-owned phase-9/10 metadata. It does not assign
`VcId`s, compute `ObligationAnchor`s, build `VcIr`, fingerprint contexts, or
decide proof acceptance.

The handoff has a distinct, snapshot-local id space:

```rust
struct ObligationSeedHandoff {
    entries: ObligationHandoffTable,
    source_map: Map<ObligationHandoffId, CoreSourceRef>,
}

struct ObligationHandoffEntry {
    seed: ObligationSeed,
    origin: ObligationHandoffOrigin,
    flow_site: Option<ControlFlowObligationSite>,
}

enum ObligationHandoffOrigin {
    ExistingCore { seed: ObligationSeedId },
    FlowDerived { flow: ControlFlowId, algorithm: CoreAlgorithmId },
}
```

`ObligationHandoffId` is local to this handoff value. It is not an
`ObligationSeedId` and not a `VcId`. The handoff source map is keyed by
`ObligationHandoffId`; existing core seeds also retain their original
`CoreSourceMap.obligation_sources` entry through
`ObligationHandoffOrigin::ExistingCore`.

`ControlFlowObligationSite` identifies a CFG-local site without embedding
control-flow ids into `CoreNodeRef`. It records the site class and the relevant
flow-local indexes, such as contract-site ordinal, assertion-site ordinal,
loop-invariant-site ordinal, termination-measure-site ordinal,
partial-termination-site ordinal, `LocalId`, `AssignmentEffectId`, `LoopId`,
`BasicBlockId`, `ControlFlowExitId`, and statement id when applicable.

The handoff contains:

- every existing `CoreIr.obligation_seeds` row, sorted by the canonical seed
  order and linked back to its original `ObligationSeedId`;
- additional phase-10 seed rows derived from `ControlFlowIr` contract,
  termination, and ghost-erasure sites, linked to the originating
  `ControlFlowId`, `CoreAlgorithmId`, and local CFG site;
- a source map for the handoff seed ids so `mizar-vc` can trace every seed to
  source without inspecting raw syntax.

Existing core seeds preserve their original `kind`, `status`, goal, context,
local path, label, normalized semantic origin, provenance, source, diagnostics,
and `CoreNodeRef`s. This covers theorem/lemma terminal goals, definition
correctness, checker-initial obligations, generated choice/comprehension
obligations, and deferred/error traceability rows already created during
elaboration.

Flow-derived seeds are generated only from explicit `ControlFlowIr` metadata:
entry `requires`, return `ensures`, algorithm and statement assertions, loop
invariants, decreasing/partial termination sites, and ghost-only local or
assignment sites. They include `CoreNodeRef::Item`, `CoreNodeRef::Algorithm`,
the formula or term when one exists, and the statement ref when the site is
statement-owned. CFG-local ids stay in the handoff entry's flow-site metadata,
not in `CoreNodeRef`, because `CoreIr` must remain independent of
`ControlFlowIr` table ids.

Flow-derived seeds are `Deferred` in task 18, even when they carry a formula
goal. The concrete VC context for assertions and invariants, caller-side
substitution for `requires`, result substitution for `ensures`, termination
well-foundedness schemas, and ghost-erasure proof shape belong to `mizar-vc`.
The deferred seed preserves the anchor-ready program path, source/core/CFG
provenance, and status without pretending the obligation is already ready for
VC generation.

The handoff order is deterministic across the combined core and flow-derived
seed set: compare each seed's canonical key, then the origin class, flow id,
site kind, and local site indexes as tie-breakers. Handoff ids are local to
the handoff snapshot and are not `VcId`s.

## Source Map And Provenance

Every core item and every term/formula/proof/algorithm node that can produce a
diagnostic, obligation seed, snapshot line, artifact projection, or later
source-mapped metadata must have a source map entry.

```rust
struct CoreSourceMap {
    item_sources: Map<CoreItemId, CoreSourceRef>,
    term_sources: Map<CoreTermId, CoreSourceRef>,
    formula_sources: Map<CoreFormulaId, CoreSourceRef>,
    definition_sources: Map<CoreDefinitionId, CoreSourceRef>,
    proof_sources: Map<CoreProofNodeId, CoreSourceRef>,
    algorithm_sources: Map<CoreAlgorithmStmtId, CoreSourceRef>,
    generated_sources: Map<GeneratedOriginId, CoreSourceRef>,
    obligation_sources: Map<ObligationSeedId, CoreSourceRef>,
}
```

`CoreSourceRef` contains:

- `SourceId` and source range when available;
- upstream `ResolvedTypedAst` node/expression/metadata ids when available;
- originating symbol, label, or checker row id when available;
- `GeneratedFrom` markers for generated nodes;
- a sorted list of `CoreProvenance` entries.

`GeneratedFrom` is required when a node has no direct source range. It records
the owning source/core node, generated-origin kind, normalized key, and reason.
When a `GeneratedFrom` marker names an item owner, its `(owner, kind, key)` must
correspond to exactly one `GeneratedOrigin` row. Generated-origin rows are
unique by owner item, kind, and normalized key. Stable-choice terms still lower
to ordinary `Apply(choice_T(...))` terms; the `GeneratedOrigin` row records the
generated symbol and evidence, not a magic term node.

Source maps are required data, not debug extras. Task 3 tests must ensure every
node reachable from `CoreItem`s maps to direct source or carries
`GeneratedFrom`.

## Diagnostics And Error Nodes

Core diagnostics classify boundary failures such as:

- unresolved or blocked semantic input from `ResolvedTypedAst`;
- invalid type erasure or missing view evidence;
- unsupported lowering for a source construct;
- malformed proof skeleton;
- malformed generated-origin or source-map data;
- algorithm shell lowering failures.

Diagnostics are local structured records. Public diagnostic code allocation is
deferred to `mizar-diagnostics`.

The local diagnostic table has a minimal deterministic shape:

```rust
struct CoreDiagnostic {
    id: CoreDiagnosticId,
    class: CoreDiagnosticClass,
    severity: CoreDiagnosticSeverity,
    recovery: CoreDiagnosticRecovery,
    message_key: CoreDiagnosticMessageKey,
    primary_source: CoreSourceRef,
    related: Vec<CoreSourceRef>,
    owner: Option<CoreNodeRef>,
}
```

`message_key` is a crate-local stable key for tests and debug rendering, not a
public diagnostic code. Diagnostic rows are ordered by primary source range,
owner node, class, message key, and dense id tie-breaker. Related source refs
are sorted by phase, source range, and provenance. Error nodes must reference a
diagnostic row whose owner node, primary source, or `GeneratedFrom` marker
explains the failed lowering site.

Error nodes preserve invalid lowering sites without turning them into valid
logical terms or formulas. Downstream phases must treat `Error` nodes and
skipped/partial items as non-verified input.

## Deterministic Debug Rendering

Task 3 implements a deterministic debug renderer for the data shapes in this
document. Rendering is internal and test-facing; it is not a stable published
artifact schema.

Rendering rules:

- tables render in dense id order;
- symbol ids, source ids, labels, local paths, and generated keys use canonical
  textual forms;
- maps render by sorted key;
- provenance lists render by phase, source range, semantic origin, and dense
  id;
- error and skipped nodes render explicitly;
- source display names may appear for diagnostics, but semantic equality and
  generated keys must not depend on them.

## Validation And Test Obligations

Task 3 must add Rust tests for:

- constructing a minimal `CoreIr` with each core table present;
- stable dense ids and deterministic debug rendering;
- validation rejecting invalid references between items, terms, formulas,
  definitions, proofs, algorithms, algorithm statements, generated origins,
  obligation seeds, diagnostics, and source maps;
- every node reachable from items mapping to source or `GeneratedFrom`;
- `ObligationSeed` ordering and preservation of local paths, labels,
  normalized semantic origins, source/core provenance, and status;
- active obligation seeds requiring a goal, while skipped/deferred/error seeds
  without a goal carry diagnostic/provenance reasons and never become VCs;
- error nodes remaining explicit and non-verified.

No `.miz` fixture is required for task 2. Source-derived pass coverage remains
deferred until checker payload extraction and mizar-test stage support can feed
core lowering without fabrication.

## Public Enum Policy

Task 21 classifies every `core_ir` public enum as a downstream
forward-compatible API surface. Each enum must remain `#[non_exhaustive]` so
future semantic categories can be added without breaking downstream exhaustive
matches.

| Public enum | Decision |
|---|---|
| `CoreItemKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreItemStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreTermKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreFormulaKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionBody` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `DefinitionBranchBody` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ExpansionPolicy` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreProofStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreProofNodeKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreCitation` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ProofBranchKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CheckRun` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreAlgorithmStmtKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `GeneratedOriginKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ObligationSeedKind` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `ObligationSeedStatus` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreSourceAnchor` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreProvenancePhase` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreDiagnosticClass` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreDiagnosticSeverity` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreDiagnosticRecovery` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreNodeRef` | `#[non_exhaustive]` downstream forward-compatible surface. |
| `CoreIrError` | `#[non_exhaustive]` downstream forward-compatible surface. |

No exhaustive public enum exceptions are owned by this module. Internal
`mizar-core` matches may remain exhaustive where they deliberately enumerate the
current variants.

## Drift And Gap Classification

| ID | Class | Evidence | Action |
|---|---|---|---|
| COREIR-G001 | `spec_gap` | No `core_ir.md` existed before task 2. | This document closes the module-spec gap for task 3. |
| COREIR-G002 | `test_gap` | `core_ir` source and tests do not exist before task 3. | Task 3 implements data shapes and Rust tests listed above. |
| COREIR-G003 | `external_dependency_gap` | Source-to-checker extraction and source-derived semantic pass fixtures remain deferred by checker closeout. | Use explicit Rust fixtures for task 3; defer source-derived `.miz` core fixtures until payload seams exist. |
| COREIR-G004 | `external_dependency_gap` | `mizar-vc`, `mizar-kernel`, and `mizar-proof` crates are not workspace members yet. | Specify seed and provenance shape only; do not implement downstream consumers. |
| COREIR-G005 | `deferred` | Published artifact schemas and public diagnostic code allocation belong to later crates. | Keep debug rendering internal and diagnostics local. |

## Task-32 Source-Derived Follow-ups

[source_family_decomposition.md](./source_family_decomposition.md) is the
canonical task/dependency authority for Core Tasks 33-47. It keeps context,
type/evidence, term/formula, definition, proof, registration, template, and
algorithm families in separate logical tasks and attaches each to a complete
source-derived `CoreIr` consumer. Existing Rust-fixture behavior and the exact
Task-180 adapter do not gain broader source coverage from this ownership-only
decomposition.

## Forbidden Behavior

`core_ir` implementations must not:

- inspect raw syntax or perform source-to-checker extraction;
- run name/type/registration/overload/proof search;
- activate registrations or cluster rules;
- eagerly inline definitions outside explicit expansion policy;
- assign `VcId`s or cross-edit proof reuse identities;
- emit artifact schemas, ATP encodings, proof certificates, cache records, or
  public diagnostic codes;
- treat generated display names or source spelling as semantic identity.

## Flat snapshot statement

The implemented `CoreAlgorithmStmtKind::Snapshot { name: String, captures: Vec<CoreVarId> }` preserves source name, exact visible declaration order and statement identity without copying bindings or encoding values. Validate unique names and complete same-algorithm captures at the statement; result, future, hidden, duplicate and foreign declarations are invalid.
Snapshot shells retain normal source maps and provenance; CFG owns capture-point context, while snapshot claims and value substitution remain separate.

## Primitive membership formula

`CoreFormulaKind::Membership { element: CoreTermId, set: CoreTermId }` represents the primitive membership relation; the corresponding `CoreFormulaSeedKind::Membership { element: CoreTermSeedId, set: CoreTermSeedId }` lowers through the existing term/formula path. Validate both terms and same-owner source references; preserve operand order in traversal, remapping, source maps and deterministic debug output. This is neither Equals nor a fabricated user-symbol Atom. Existing conservative VC transport grants no membership proof or truth. Alpha-normalizer conversion remains fail-closed for membership; Core seed guard normalization and operand traversal retain it.

## Reflected Syntax Handoff

§20.5.3 and architecture 06/16 govern immutable structure, UID equality and complete logical/runtime input including C.
Consume checked classification/context records; preserve Var/node/opaque/Abs and original conditions, without logical alpha-normalization on retrieval.
Preserve lowering of ordered child/variable primitives and exact ghost occurrence size; evaluation belongs to execution/proof producers, and sharing/storage cannot change structure.
Tests inspect duplicate/implicit child and opaque saved-original/FV ordering, empty Binder contexts, UID/display-name identity, sharing-independent unfolded-occurrence size requests and complete-input corruption, rejecting approximate/corrupt handoffs; execution/proof tests own actual size calculation and resource failures.
Corrupted or missing type/UID/context/C records fail closed before VC/MVM handoff; this boundary creates no acceptance evidence.

## Provisional Formation Transport

Request-only formation transport preserves authentic provisional structure/formulas, source/UID/context/C and exact premises for VC checking. It grants no certified meaning, checked runtime input or execution route; final checked handoff requires Checker re-entry after genuine formation acceptance.

`CoreContractSet.recipes: Vec<CoreRecipe>` stores a whole clause FormulaId, ordered Apply root TermIds, `CheckRun`, timeout_ms, nest and evidence. `CheckRun` is a non-exhaustive Copy/Eq enum with Mandatory, Optional and CertificateOnly modes. Core validation checks every referenced clause and root; storage grants no checker acceptance or proof credit.
