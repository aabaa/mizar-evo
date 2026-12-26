# mizar-checker: Type Checker

> [#32 target](../../spec_32_tg_membership.md) for M-ROOT. Retain Task 9 and its tests as history. Apply the primitive right-set constraint only to that candidate. Check ordinary `in` roots independently, including cases where only a carrier definition qualifies.

`check_source_functor_definition_cycles` authenticates explicit definiens/original-target maps through Resolver, then rejects cycles among canonical func identities with `logic.circular_definition`. Its immutable inputs and `Result<(), String>` convey no graph-completeness or acceptance credit; automatic selection, mixed/algorithm cycles and public diagnostic adoption remain deferred.

`check_source_dependent_mode_types` implements the [bounded dependent-mode owner](./source_mode_definition.md#step-5c4-mode-semantics) using existing binding, declaration and inference tables.

`SourceVariableSemanticsChecker::check_theorem_skeletons` consumes the existing typed
arena, occurrence scope, symbols, sealed label inputs and an optional `&SourceAlgorithmCheck`, returning an opaque borrowed
`SourceTheoremCheck`. It authenticates theorem/lemma role and status,
builtin universal/equality shapes, ordered generalization, pending conclusions and
module-local citation provenance. Skeleton errors remain distinct from malformed inputs.
The seal exposes `Vec<(SourceTheoremOwnerInput, &'static str)>` by shared slice:
visibility is checker-projected `"public"`/`"private"`; unsupported visibility fails closed.
Read-only typed/scope/label receipts accompany it, never SymbolEnv or resolver Visibility.
With no algorithm seal, only the existing top-level theorem/lemma profile is admitted. Projection matching preserves node identity, children, anchors and recovery; only receipt-owned variable-reference and actual equality nodes may use their existing semantic kind tags, and an optional resolved link must match the neutral node. The optional seal admits one unmodified set-equality theorem inside the matching later void-algorithm claim, after complete source-projection, target, wrapper and proof authentication; it adds no trusted proof or execution fact.

The top-level theorem profile also admits the actual `0 = 0 by computation(steps: n)` shape, with one explicit natural-digit option.
`check_theorem_skeletons` additionally borrows the caller’s immutable `&SurfaceResolvedArena` to authenticate full neutral/typed correspondence and the resolver environment before issuing its unchanged seal; both numeral occurrences infer Known builtin `object`, and option digits remain metadata; receipt-owned `source.term.numeral` tags are allowed only for these bounded zero operands.
Only this bounded producer admits numeral `0`; other numerals/options, recovered or extra syntax and foreign receipts fail closed, without proof acceptance.

`SourceVariableSemanticsChecker::check_proof_organization` takes the same inputs as
`check_formula_statements` and returns `Result<bool, String>` after bounded builtin typing,
existential instantiation, block/branch goal checks and source-identity-based citations.
The boolean records whether all encountered case-completeness obligations are discharged
by reflexive equality or complementary conditions; unsupported obligations return an error.
It is not theorem acceptance. Existing node IDs/edges, primary/atomic/set handoffs and
resolver scopes carry terms and formulas; no second expression representation is introduced.
Guarded `assume` matches the instantiated antecedent. Root-block `then`/`hence`
requires identity agreement with the actual immediately preceding checked formula;
`hence` also matches and closes the thesis. Intervening nonpropositional steps and
block boundaries clear the predecessor; no theorem goal or older cited fact substitutes
for it. Sequential justifications/nesting/per-cases and the `case` branch surface remain deferred.

`SourceVariableSemanticsChecker::check_formula_statements` checks the bounded formula/statement
slice through existing typed arenas, primary/atomic handoffs and sealed resolver bindings/labels.
It checks builtin atom types, connective/quantifier structure, generalization and ordered witness
substitution without constructing another formula IR or granting theorem/proof acceptance.
Inputs are `&TypedAst`, `&ResolvedVariableScope`, `&SymbolEnv`,
`&ProofLabelSourceCollection`, `&LabelResolutionResult`; output is `Result<(), String>`.
The arena retains original node IDs, child edges and structural `SurfaceAst` kind names;
primary/atomic nodes retain their existing checker source-kind tags and immutable handoffs.

`occurrence_binding_env` projects a resolver receipt into one module transaction, not a lexical
visibility authority. `step5c7_type_detail_keys` infers actual terms/formulas before choice evidence and consumes source-bound CoercionInput pairs.
Bare set -> local structure earns invalid narrowing only from its normalized pair and exact SourceQua rejection; both source sites are checked, with no proof credit.

> Canonical language: English. Japanese companion:
> [../ja/type_checker.md](../ja/type_checker.md).

## Intrinsic Type-Assertion Admissibility

`TermFormulaChecker` preserves normalized-reflexive assertions and additionally admits Known plain normalized BuiltinSet to BuiltinObject with empty arguments and attributes.
Actual subject types and written asserted types retain distinct identities; authenticated normalization may supply a builtin normal form without a new nominal reachability computation.
Other pairs keep existing behavior. Newly inserted caller facts follow the existing Checked/Known versus Partial/Degraded policy; fact identity and interning stay unchanged. Native formula requests supply no facts; intrinsic admissibility supplies no proof, refinement or guard discharge.

## Purpose

`type_checker` specifies phase-6 type checking and inference after resolver name
resolution and binding-environment construction. It refines:

- [architecture 04](../../architecture/en/04.type_and_registration_resolution.md)
  Step 2, "Normalize Type Expressions";
- [architecture 04](../../architecture/en/04.type_and_registration_resolution.md)
  Step 3, "Check Declarations and Local Bindings";
- [architecture 04](../../architecture/en/04.type_and_registration_resolution.md)
  Step 4, "Infer Terms and Formulas";
- [spec chapter 03](../../../spec/en/03.type_system.md) soft types, radix
  types, attributes, and widening;
- [spec chapter 08](../../../spec/en/08.type_inference.md) conversion,
  `qua`, and `reconsider`;
- [spec chapter 13](../../../spec/en/13.term_expression.md) term expressions,
  set enumeration, set comprehension, and choice terms;
- [`typed_ast.md`](./typed_ast.md) type, fact, coercion, obligation, and
  diagnostic tables;
- [`binding_env.md`](./binding_env.md) local binding and context construction.

Task 6 is a specification-only task. It adds no Rust source, no active checker
runner, no language behavior change, no registration closure, no final overload
root selection, no VC generation, and no proof acceptance. Tasks 7-11 implement
the named sections below.

## Boundary

`type_checker` owns:

- normalization of source type expressions into deterministic normalized type
  keys;
- declaration, local-binding, and binding-type checks over `BindingEnv`;
- term and formula type inference before final overload root selection;
- expected-type constraints and unresolved typed candidate groups;
- widening, source-written `qua`, and narrowing coercion candidates;
- checker-local `InitialObligation`s for sethood, non-emptiness, and
  narrowing claims;
- type facts, local assumptions, and deterministic fact queries;
- partial typing and diagnostic recovery for recoverable semantic errors.

`type_checker` does not own:

- resolver name lookup, label lookup, import/export validation, or symbol
  allocation;
- binding-context construction or binder identity rules already owned by
  `binding_env`;
- cluster saturation, registration activation, general reduction normalization
  beyond the authenticated Step 5C.1 identity-based slice below, or the
  canonical `ResolutionTrace` schema;
- final ordinary overload root selection, active refinement joining, or inserted
  overload-disambiguating `qua` views;
- expansion replay for `set`, `deffunc`, or `defpred` bodies beyond the bounded
  Step 5C.1 local-definition slice below and preservation of definition-time
  closure metadata supplied by `binding_env`;
- `VcId`, `ObligationAnchor`, proof witness, prover result, accepted verifier
  status, or kernel replay;
- public diagnostic-code allocation while the checker diagnostic code-space
  remains an external planning gate.

## Inputs And Outputs

The type checker consumes:

- one resolver `ResolvedAst`;
- the matching resolver `SymbolEnv`;
- a validated `BindingEnv`;
- checker-local configuration controlling recovery and feature gates;
- dependency summaries and activated registration summaries when later tasks
  expose them through a task-scoped seam.

The type checker produces a checker-local `TypedAst` snapshot:

```rust
struct TypeCheckOutput {
    typed_ast: TypedAst,
    diagnostics: TypeDiagnosticTable,
}
```

The logical implementation may use a mutable `TypeCheckState` while checking,
but accepted output is expressed through `TypedAst` tables:

- `LocalTypeContextTable`;
- `TypeTable`;
- `TypeFactTable`;
- `CoercionTable`;
- `InitialObligationTable`;
- `TypeDiagnosticTable`.

No phase-6 output is a stable artifact schema. Later artifact tasks may project
stable summaries from `TypedAst` only through their own specifications.

## Normalized Type Model

Type checking treats Mizar types as soft predicates over untyped objects. A
normalized type is a radix/type-head key plus a canonical attribute set:

```rust
struct NormalizedType {
    id: NormalizedTypeId,
    head: TypeHeadRef,
    args: Vec<NormalizedTypeArgument>,
    attributes: AttributeSet,
    source: TypeSource,
    status: NormalizedTypeStatus,
}

enum TypeHeadRef {
    BuiltinObject,
    BuiltinSet,
    Mode(SymbolId),
    Structure(SymbolId),
    Error(TypeHeadErrorKind),
}

enum TypeHeadErrorKind {
    Unknown,
    WrongKind,
    Ambiguous,
    Unsupported,
    Recovery,
}

struct AttributeSet {
    positive: Vec<AttributeInstance>,
    negative: Vec<AttributeInstance>,
}

struct AttributeInstance {
    symbol: SymbolId,
    args: Vec<NormalizedTypeId>,
    source_range: SourceRangeKey,
    spelling: String,
}
```

Canonical type keys are ordered by head kind, canonical `SymbolId`, normalized
argument keys, then attribute keys. Source ranges are retained for diagnostics;
source spelling and ranges are retained on normalized records for debug
rendering, but neither defines semantic equality.

Required invariants:

- built-in `object` and `set` heads are canonical singleton heads;
- mode heads unfold to their declared radix and attribute chain when the resolver
  exposes enough signature payload;
- structure heads remain radix heads and are not silently treated as `set`;
- duplicate attributes with identical polarity and arguments collapse to one
  canonical instance;
- positive and negative occurrences of the same attribute key create a
  diagnostic and degraded normalized type rather than being silently removed;
- type arguments are normalized before they participate in the parent type key;
- missing signature, mode-definition, structure, or attribute payload is an
  `external_dependency_gap`, not an invitation to inspect raw parser syntax.

## Task 7: Type-Expression Normalization

Task 7 implements this section.

Inputs:

- checker-owned resolved type-expression payloads that identify typed sites,
  source ranges, type-head symbols, type arguments, and attribute occurrences;
- type-head, attribute, mode, and structure identities validated through
  `SymbolEnv`;
- an explicit mode-expansion provider for radix/attribute payloads when later
  resolver or artifact tasks expose those payloads.

Outputs:

- a task-local `TypeNormalizationOutput` owning `NormalizedTypeTable` entries in
  deterministic key order;
- `TypeEntry`s for type-expression sites;
- diagnostics for unknown heads, wrong arity, wrong symbol kind,
  contradictory attributes, unsupported checker-owned payloads, and missing
  explicit mode-expansion provider payloads.

Task 7 does not walk `ResolvedAst` directly because the current resolver does
not expose a typed site table for type expressions. The integration seam is the
checker-owned payload listed above. A later resolver/source-walk task may fill
that payload from `ResolvedAst`, but task 7 must not infer it from raw surface
node kinds.

Rules:

1. Resolve the type head only through resolver/symbol payloads. The checker must
   not redo name lookup or inspect raw syntax node kinds.
2. Normalize type arguments left-to-right, then use canonical type keys in the
   parent type.
3. Normalize attribute polarity by storing `non A` in the negative set and `A`
   in the positive set.
4. Sort attributes by canonical symbol id, normalized arguments, polarity, and
   source range; this order is for storage and rendering only.
5. Unfold mode definitions only through the explicit mode-expansion provider
   when it supplies defining radix and attribute payload. If that payload is
   absent, record an `external_dependency_gap` and keep a degraded type headed
   by the mode symbol.
6. Preserve source ranges for every diagnostic. Preserve source spelling and
   range on normalized type and attribute records for debug rendering, using a
   deterministic representative source for semantically equivalent type keys.
7. Never use cluster closure to "fix" a normalized type during task 7. Cluster
   closure is phase 7 and belongs to later registration tasks.

## Task 8: Declaration And Local-Binding Checking

Task 8 implements this section.

Declaration checking attaches normalized types to bindings and introduces local
facts into the appropriate `LocalTypeContext` snapshot.

Task 8 uses a checker-owned declaration payload. The payload identifies the
`BindingEnv` binding/context ids, typed declaration sites, optional explicit
type-expression payloads, and source ranges to check. The current resolver does
not expose an AST-wide declaration/type-site table, reserve default payload,
right-hand-side term payload, or definition body payload, so task 8 must not
walk raw syntax to reconstruct them.

Current source-derived producer seam: the `type_checker` module may accept a
syntax-free reserve-only payload extracted by an upstream runner and build the
checker-owned `BindingEnv` plus `DeclarationCheckingOutput` for builtin
`set` / `object` reserve declarations. For the successful pass slice the
payload is bare builtin `set` / `object`. Task 50 additionally permits
source-derived attribute payloads on those builtin heads only when the
attribute symbol is already present in resolver `SymbolEnv`; attributed
reserve declarations are marked with `MissingEvidenceQuery` and remain active
fail cases until a real existential/evidence-query seam exists. Task 51
additionally permits un-attributed reserve type heads that resolve to a unique
same-module `LocalSource` `SymbolKind::Mode` entry with no type arguments.
Those local-mode reserve declarations reach type normalization and fail closed
with `checker.type.external.mode_expansion_payload` until a real
mode-expansion provider/extraction seam exists. Task 54 permits that
local-mode slice to carry same-module source-derived attributes, which still
fail closed with `checker.type.external.mode_expansion_payload` when no
supported real mode-expansion payload is available or the same local mode is
mixed with a bare reserve use; the bridge does not claim existential evidence
for the fully expanded attributed type. Task 55 permits one real mode-expansion
producer slice for bare local-mode reserve uses only: the runner may provide a
`ModeExpansion` for a unique unrecovered same-module no-argument
`ModeDefinition` that precedes the reserve type use, has no definition-local
parameter/assumption context, and has a bare builtin `set` / `object` RHS with
no attributes or arguments. The runner withholds that expansion for sources
where any reserve binding uses attributes on the same local mode head, so task
54's attributed local-mode fail-closed behavior is preserved until task 59.
Task 59 then permits that same real direct bare-builtin RHS expansion for an
attributed local-mode reserve head only when the same local mode is not also
used as a bare reserve head in the same bridge input. The expanded attributed
declaration reaches `checker.declaration.deferred.evidence_query` because
real attributed-type existential evidence is still absent; mixed bare/
attributed uses stay on the missing-expansion path. Task 56 extends
that producer by one source-derived chain edge: a bare local-mode reserve head
may expand through a unique preceding same-module no-argument mode definition
whose RHS is another bare same-module no-argument local mode, but only when
that dependency mode has its own accepted task-55 bare builtin `set` /
`object` expansion, the dependency definition precedes the chain definition,
both definition nodes are uniquely paired in the AST, and no reserve binding
uses attributes on either chain symbol. Forward, ambiguous, partial, imported,
argument-bearing, parameterized, contextual, cyclic, attributed-structure RHS
outside the task-62 bare one-edge chain slice, attributed-RHS chains outside
the task-58/task-61 direct slices and task-63 bare one-edge chain slice,
attributed-root bare-builtin chains outside task 64, attributed-root
structure-RHS chains outside task 65, or broader attributed-builtin RHS mode
definitions remain on the missing-expansion /
extraction-gap path, and the checker-owned seam must not fabricate expansion
or existential evidence. Task 72 extends only the bare builtin terminal pass
slice one more source-derived dependency edge: a bare local-mode reserve head
may expand through `Outer -> Middle -> Base -> set` / `object` when all three
mode definitions are unique, unrecovered, same-module, no-argument,
definition-local-context-free, and source-preceding. The active pass fixtures
continue through the existing `TypedAst`, `ResolvedTypedAst`, summary-readiness,
and binder-only `CoreContext` preparation path, but do not promote new
CoreIr/ControlFlowIr/VC/proof payloads. Three-edge local-mode dependency
chains originally remained on the missing mode-expansion diagnostic for task
72. Task 73 promotes the same source-derived seam one more dependency edge:
`Outer -> Middle -> Inner -> Base -> set` / `object` may pass when all four
mode definitions satisfy the same uniqueness, same-module, no-argument,
definition-local-context-free, and source-preceding constraints. Task 74 then
replaces the temporary depth cap with a structural bare builtin-terminal rule:
any AST-bounded acyclic chain of same-module no-argument local modes may pass
when every mode definition is unique, unrecovered,
definition-local-context-free, source-preceding, argument-free, and
attribute-free, and the terminal RHS is exactly builtin `set` / `object`. The
producer carries an AST-derived traversal budget equal to the number of source
mode definitions; that budget is a resource guard, not a semantic chain-length
limit. Chains that violate those structural guards remain on the
missing-expansion / extraction-gap path.

Task 74 is the sole live owner of the structural task-creation rule across
AST-bounded chain depth, builtin `set`/`object` terminals, the existing
equality, pre-desugaring inequality, right-expected membership,
normalized-reflexive assertion, and same-symbol asserted-head consumers, and
one/two reserve bindings with shared/distinct written ranges. Completed point
matrices are regression-only guards, not owners or precedents for another
structural task. Their semantic and provenance ownership remains with Tasks
152/153, 164-169, 186/187, and their relation-specific descendants. Another
point in this product creates no task; a changed semantic dimension or guard
requires separate authority. See the [Step 5B.1 contract](../../task_contracts/en/STEP5B1-STRUCTURAL-RULE-CONSOLIDATION.md).

Task 75 fixes the forward-reference boundary for this family: if a reserve
head names a local mode before that
mode declaration item is active, lower-stage frontend/resolver processing
rejects the type expression with
`type_elaboration.lower_stage.frontend:malformed_type_expression` before any
checker handoff. The source-derived runner must not fabricate a later
`ModeExpansion` payload from the future declaration.
Task 76 mirrors that active-range boundary for same-module local structures:
if a reserve head names a local structure before the structure declaration item
is active, lower-stage frontend/resolver processing rejects the type expression
with `type_elaboration.lower_stage.frontend:malformed_type_expression` before
checker handoff. The runner must not fabricate a later structure type-head
payload, successful reserve declaration, base-shape/constructor-witness
evidence query, or downstream CoreIr/ControlFlowIr/VC/proof payload from the
future declaration.
Task 77 applies the same boundary to same-module local attributes: if a reserve
type expression such as `marked set` uses an attribute before the attribute
declaration item is active, lower-stage frontend/resolver processing rejects the
type expression with the same
`type_elaboration.lower_stage.frontend:malformed_type_expression` detail before
checker handoff. The runner must not fabricate an `AttributeInput`,
attributed-type evidence query, successful reserve declaration, or downstream
CoreIr/ControlFlowIr/VC/proof payload from the future attribute declaration.
Task 78 historically recorded the imported-structure analogue as an external
extraction-gap boundary rather than a checker payload. Task 83 supersedes that
boundary only for the documented `parser.type_fixtures` `R` reserve head by
passing the real imported `SymbolKind::Structure` as a checker type head. Task
97 applies the same narrow bridge to the documented `TypeCaseStruct` fixture.
Broader imported structures outside those task-83/task-97 fixtures remain
deferred. The bridge must not treat that imported summary as real imported
module AST extraction, must not fabricate base-shape/constructor-witness
evidence, positive structure elaboration, or downstream
CoreIr/ControlFlowIr/VC/proof payloads.
Tasks 83 and 97 record the imported-structure provenance bridge: `R` and
`TypeCaseStruct` from the documented `parser.type_fixtures` import summary
reach declaration checking as imported structure type heads, then fail closed
on `type_elaboration.checker.checker.declaration.deferred.evidence_query`
because base-shape/constructor-witness evidence is still absent. This does not
credit positive imported structure elaboration or imported module AST
extraction.
Task 79 originally recorded the imported-mode analogue as the same external
extraction-gap boundary. Task 82 supersedes that boundary only for the
documented `parser.type_fixtures` `TypeCaseMode` reserve head by passing the
real imported `SymbolKind::Mode` as a checker type head; imported modes outside
that Task82 bridge remain on
`type_elaboration.external_dependency.ast_payload_extraction`. The bridge must
not treat that imported summary as real imported module AST extraction, must
not fabricate `ModeExpansion` payloads, positive mode elaboration, or
downstream CoreIr/ControlFlowIr/VC/proof payloads.
Task 80 historically recorded the imported-attribute analogue as the same
external extraction-gap boundary. Task 84 supersedes that boundary only for the
documented `parser.type_fixtures` `TypeCaseAttr` reserve attribute by passing
the real imported `SymbolKind::Attribute` as a checker `AttributeInput`, and
task 85 supersedes it only for the existing negative `empty`/builtin-`set`
fixture by passing the real imported `empty` attribute as a negative checker
`AttributeInput`; task 116 supersedes it for the existing positive
`empty`/builtin-`set` fixture by passing the same imported attribute as a
positive checker `AttributeInput`; task 171 supersedes it for the existing
negative `empty`/builtin-`object` fixture by passing the real imported attribute
as a negative checker `AttributeInput`; broader imported attributes outside
those bridges remain deferred until source-derived fixtures and payload
producers exist. The bridge
must not treat that imported summary as real imported module AST extraction,
must not fabricate attributed-type evidence, positive attributed type
elaboration, positive `empty` on builtin `object`, imported `empty` on symbol
heads, or
downstream CoreIr/ControlFlowIr/VC/proof payloads.
Task 84 records the imported-attribute provenance bridge: `TypeCaseAttr` from
the documented `parser.type_fixtures` import summary reaches declaration
checking as an imported attribute payload on builtin `set`, then fails closed on
`type_elaboration.checker.checker.declaration.deferred.evidence_query` because
attributed-type existential/evidence payloads are still absent. This does not
credit positive imported attributed type elaboration, imported module AST
extraction, generic imported attributes such as `empty`, structure-qualified
attribute owner provenance, or attribute arguments.
Task 85 records the next imported-attribute provenance slice: the existing
`non empty set` fixture may pass the documented `parser.type_fixtures` imported
attribute `empty` as a negative checker `AttributeInput` on builtin `set`, then
fail closed on the same evidence-query diagnostic. This supersedes the broader
task-80 payload gap only for that negative `empty`/builtin-`set` source shape.
Task 116 records the matching positive imported-attribute provenance slice:
the existing `empty set` fixture may pass the documented imported `empty`
attribute as a positive checker `AttributeInput` on builtin `set`, then fail
closed on the same evidence-query diagnostic. This supersedes the broader
task-80 payload gap only for that positive `empty`/builtin-`set` source shape.
Task 171 specifies the matching negative builtin-object provenance slice: the
existing `non empty object` fixture must pass the documented imported `empty`
attribute as a negative checker `AttributeInput` on builtin `object`, retain
`ImportedSource` provenance and written polarity, and then fail closed on the
same evidence-query diagnostic. This supersedes the task-80 payload gap only
for that exact source shape. Positive `empty object` and imported attributes on
symbol heads remain extraction gaps. Tasks 85, 116, and 171 do not credit
attribute admissibility, attributed-type evidence or acceptance, imported
module AST extraction, structure-qualified owner provenance, attribute
arguments, or downstream payloads.
Task 81 records the same extraction-gap boundary for a same-module
argument-bearing local attribute surface: a declaration-site attribute written
with Chapter 6 `param_prefix` syntax, such as `attr RankedDef: x is 2-ranked`,
and a Chapter 3/6 use-site application such as `ranked(2) set`, are carried by
the real lexer/parser/frontend producer seam to the active type-elaboration
runner, with resolver declaration-symbol projection recording the suffix as the
primary spelling and lexer-visible lexical summary while preserving the
prefixed surface as notation. The runner reports
`type_elaboration.external_dependency.ast_payload_extraction` because checker
payload extraction still does not preserve real term-argument provenance or
checker-owned `AttributeInput` argument payloads. The bridge must not fabricate
attribute arguments, attributed-type evidence, positive parameterized
attribute elaboration, or downstream CoreIr/ControlFlowIr/VC/proof payloads.
Task 86 records a theorem/formula extraction-gap boundary: a source containing
only a theorem formula, for example `theorem FormulaPayloadBoundary: thesis;`,
can reach the active type-elaboration runner. Task 115 supersedes only this
exact source by passing the source-derived `thesis` formula constant site/range
to the checker as a recovery `FormulaInput`. Task 117 supersedes that recovery
marker by using a real `FormulaKind::Thesis` checker payload while keeping the
bridge fail-closed on missing formula payload. This boundary still does not
credit formula constant semantics, child-formula graph payloads, theorem
acceptance, formula facts, proof skeletons, local proof contexts,
`formula_statement`, CoreIr, ControlFlowIr, VC, or proof payloads.
Task 106 supersedes the task 87 generic boundary for the narrow builtin
equality theorem formula `theorem TermFormulaPayloadBoundary: 1 = 1;`. The
active runner now extracts real source-derived checker `TermInput` payloads for
the two Chapter 13 numeral operands and a real checker `FormulaInput` payload
for the Chapter 14 equality formula under the module binding context, then
fails closed on `type_elaboration.checker.checker.term.external.numeric_type_payload`
and `type_elaboration.checker.checker.formula.term.partial` because numeric
type payloads, equality checking, recorded facts, theorem acceptance, the
dedicated `formula_statement` runner, CoreIr, ControlFlowIr, VC, and proof
payloads are still absent.
Task 98 originally recorded the imported predicate/functor variant of that same
boundary:
`theorem ImportedPredicateFunctorPayloadBoundary: 1 divides (1 ++ 2);` reaches
parser and resolver execution through the documented `parser.type_fixtures`
surface. Task 110 supersedes that exact source by extracting real
source-derived numeral `TermInput`s, a functor-application `TermInput` carrying
the imported `++` symbol reference, and a predicate-application `FormulaInput`.
The runner validates `divides`/`++` imported provenance, then fails closed on
missing numeric type payload, missing functor signature payload, missing
predicate signature payload, and partial formula checking. This does not credit
imported module AST extraction, semantic predicate/functor signature payloads,
term inference, formula checking, recorded facts, theorem acceptance, the
dedicated `formula_statement` runner, CoreIr, ControlFlowIr, VC, or proof
payloads.
Task 108 supersedes the task 100 builtin membership generic boundary for the
exact formula `theorem BuiltinMembershipPayloadBoundary: 1 in 1;`. The active
runner now extracts real source-derived checker `TermInput` payloads for the
two Chapter 13 numeral operands and a real checker `FormulaInput` payload for
the Chapter 14 membership formula under the module binding context, then fails
closed on `type_elaboration.checker.checker.term.external.numeric_type_payload`
and `type_elaboration.checker.checker.formula.term.partial`. Numeric type
payloads, membership operand expected-type construction/checking, recorded
facts, theorem acceptance, the dedicated `formula_statement` runner, CoreIr,
ControlFlowIr, VC, and proof payloads are still absent.
Task 107 supersedes the task 101 generic boundary for the exact builtin
inequality theorem formula `theorem BuiltinInequalityPayloadBoundary: 1 <> 2;`.
The active runner now extracts real source-derived checker `TermInput` payloads
for the two Chapter 13 numeral operands and a real checker `FormulaInput`
payload for the Chapter 14 inequality formula under the module binding context,
then fails closed on
`type_elaboration.checker.checker.term.external.numeric_type_payload` and
`type_elaboration.checker.checker.formula.term.partial` because numeric type
payloads, inequality desugaring or equality semantic checking, recorded facts,
theorem acceptance, the dedicated `formula_statement` runner, CoreIr,
ControlFlowIr, VC, and proof payloads are still absent.
Task 118 tightens the shared task 106/107/108 builtin-binary theorem producer:
equality, membership, and inequality configs are selected only when the direct
theorem tokens are exactly `theorem <label> : ;`. Status-prefixed or otherwise
extra-token theorem shapes remain on
`type_elaboration.external_dependency.ast_payload_extraction`. This guard-only
repair adds no new `.miz` sidecar coverage or spec coverage credit.
Task 119 adds the first no-diagnostic source-derived identifier-term/equality
slice for the exact source
`reserve x for set; theorem ReservedVariableEqualityPayloadBoundary: x = x;`.
The runner reuses the real reserve `BindingEnv`, resolves both identifier-term
sites through independent `BindingEnv::lookup` calls. Their lookup ordinals
are assigned by sorting the source binding and the two use ranges as one
binding/use event stream, so the exact fixture derives ordinals 1 and 2 after
the reserve binding at ordinal 0 instead of supplying a shared synthetic use
ordinal. The runner projects the written reserve type's
range, spelling, and builtin `set` head into four distinct checker role sites:
the two term result types and the two equality expected-type constraints.
`TermFormulaChecker` records both variable terms as `Inferred` and the equality
formula as `Checked` with no diagnostics or facts. The active producer validates
the complete checker payload before reporting a pass: declaration/binding
identity, both lookup results, term/formula sites and statuses, expected-type
ranges, all four role owners, normalized source spelling/range/head, and empty
candidate/fact/deferred/diagnostic tables must agree. Any mismatch reports the
stable `type_elaboration.checker.reserved_variable_equality.invalid_payload`
detail key. Here `Checked` means only
that the source-derived term/type/formula payload is well formed; task 119 does
not materialize implicit universal-closure nodes, prove or accept the theorem,
record equality facts, activate `formula_statement`, or produce proof,
CoreIr, ControlFlowIr, or VC payloads. Non-exact labels, operands, reserve
bindings/types, attributed types, operators, status/extra tokens, additional
reserve or theorem items, source-order reversal, recovery, or numeral-term shapes
remain on `type_elaboration.external_dependency.ast_payload_extraction`.
Task 123 adds the exact distinct-binding sibling
`reserve x, y for set; theorem DistinctReservedVariableEqualityPayloadBoundary: x = y;`.
The real multi-reserve handoff owns two checker bindings even though both
source bindings point to the same written builtin `set` type range. Source
binding/use ordering derives lookup ordinals 2 and 3 after binding ordinals 0
and 1, and independent `BindingEnv::lookup` calls resolve the operands to
`BindingId(0)` and `BindingId(1)` rather than collapsing them. Operand-specific
result and expected roles retain the corresponding source binding provenance;
the checker records two `Inferred` variable terms and one fact-free `Checked`
equality. Production invariants validate the distinct identities, shared type
range, exact source shape, role ownership, and empty
candidate/fact/deferred/diagnostic output. Drift reports
`type_elaboration.checker.distinct_reserved_variable_equality.invalid_payload`,
and a near-miss matrix plus real frontend/resolver sidecar keep separate
reserve items, reversed/same operands, wrong labels/operators/types, extra
bindings/items, status/recovery, and numeral operands on the extraction gap.
This is type/well-formedness only: implicit universal closure and quantifier
order, equality truth/facts, theorem acceptance, `formula_statement`, proof,
CoreIr, ControlFlowIr, and VC remain deferred.
Task 124 adds the exact multiple-declaration sibling
`reserve x for set; reserve y for set; theorem MultipleReserveDeclarationEqualityPayloadBoundary: x = y;`.
The reserve producer retains two binding identities and two distinct written
type ranges. Four operand-specific pre-normalization result/expected inputs
retain those respective ranges before the checker interns their identical
builtin `set` semantics to one normalized type with the earliest deterministic
source representative. Validation checks the original inputs independently,
so normalized interning neither fabricates a duplicate type nor erases written
provenance. Exact shape guards, a task-specific invalid-payload key, near misses,
and a real frontend/resolver sidecar cover the seam. Implicit closure/order,
truth/facts, theorem acceptance, `formula_statement`, proof, CoreIr,
ControlFlowIr, and VC remain deferred.
Task 125 adds the exact heterogeneous membership sibling
`reserve x for object; reserve y for set; theorem HeterogeneousReserveMembershipPayloadBoundary: x in y;`.
The generalized binary bridge retains binding-specific builtin shapes rather
than assuming every reserved operand is `set`: the left result input is
source-derived `object`, while the right result and sole expected input are
source-derived `set`. Production validation requires two normalized identities,
with the right result/expected roles sharing the `set` identity and the left
`object` identity remaining distinct; each identity keeps the deterministic
canonical source from its written declaration. Exact guards, a task-specific
invalid-payload key, near misses, and a real frontend/resolver sidecar cover the
seam. This is type/well-formedness only: membership truth/facts, object/set
coercion evidence, implicit closure/order, theorem acceptance,
`formula_statement`, proof, CoreIr, ControlFlowIr, and VC remain deferred.
Task 126 adds the exact direct-local-mode equality sibling. Four raw
result/expected inputs retain the reserve's `LocalModeFormula` symbol and range,
while `TermFormulaChecker` receives the exact AST-derived direct bare-`set`
`ModeExpansion` and normalizes all roles to one builtin-set identity. The
normalized canonical source is the expansion RHS; original mode provenance
remains reviewable in the raw inputs. Exact guards, an invalid key, withheld-
family near misses, and a real sidecar guard the bridge. Mode declaration
checking/acceptance, inhabitation evidence, broader modes, closure/order,
truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 127 adds the exact one-edge bare local-mode-chain equality sibling. The
active source has two separate definition blocks for
`BaseModeFormula -> set` and `ChainModeFormula -> BaseModeFormula`, then one
outer-mode reserve and `ChainedLocalModeReservedVariableEqualityPayloadBoundary:
x = x;`. The runner preserves four raw outer-mode inputs while the existing
recursive `TypeNormalizer` consumes both real task-56 expansions and keeps the
terminal `set` RHS as the one normalized identity's canonical source. Exact
labels/block structure/chain links, invalid-link corruption, and withheld-family
near misses guard the route. Mode declaration acceptance/inhabitation, object terminals, longer
chain formulas, closure/order, truth/facts, theorem acceptance, proof, CoreIr,
ControlFlowIr, and VC remain deferred.
Task 128 is limited to the exact direct local-object-mode equality sibling.
The source reuses the task-55 `LocalObjectMode -> object` definition,
adds one reserve and `LocalObjectModeReservedVariableEqualityPayloadBoundary:
x = x;`, preserves four raw object-mode inputs, and requires the existing
`TypeNormalizer` to anchor one builtin-object identity at the real expansion
RHS. Exact block/label guards, an invalid key, withheld-family near misses, and
a real sidecar protect the route. Mode declaration acceptance/inhabitation,
closure/order, truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr,
and VC remain deferred.
Task 129 is limited to the exact one-edge local-object-mode-chain equality
sibling. The source reuses task 56's
`ChainObjectMode -> BaseObjectMode -> object` producer, adds the exact outer-mode
reserve and `ChainedLocalObjectModeReservedVariableEqualityPayloadBoundary:
z = z;`, preserves four raw outer-mode inputs, and requires recursive
`TypeNormalizer` consumption of both real expansions with terminal object-RHS
provenance. Exact labels/block order/chain links, invalid-link corruption,
withheld-family near misses, and a real sidecar protect the route. Mode
declaration acceptance/inhabitation, longer-chain formulas, closure/order,
truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 130 is limited to exact direct bare-set local-mode inequality. It preserves
four raw `LocalModeInequality` inputs, consumes the real expansion, and anchors
one builtin-set identity at the RHS before recording a fact-free
pre-desugaring `Checked` inequality. Non-exact shapes fail closed; declaration
acceptance, desugaring, truth/facts, theorem/proof/Core/VC remain deferred.
Task 131 applies that exact inequality consumer to the direct bare-object
`LocalObjectModeInequality -> object` producer. Four raw object-mode inputs
retain their written provenance while one real expansion normalizes them to a
single RHS-anchored builtin-object identity before two `Inferred` variable terms
and one fact-free pre-desugaring `Checked` inequality are recorded. Non-exact
shapes fail closed; mode declaration acceptance/inhabitation, desugaring,
closure/order, truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr,
and VC remain deferred.
Task 132 applies the same pre-desugaring inequality consumer to the exact
one-edge bare-set chain `ChainModeInequality -> BaseModeInequality -> set`.
Four raw outer-mode inputs retain their written provenance while both real
AST-derived expansions normalize them to one terminal-RHS builtin-set identity
before two `Inferred` variable terms and one fact-free `Checked` inequality are
recorded. Missing or non-exact links and object-terminal, direct, or longer
shapes fail closed; mode declaration acceptance/inhabitation, desugaring,
closure/order, truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr,
and VC remain deferred.
Task 133 applies that consumer to the exact one-edge bare-object chain
`ChainObjectModeInequality -> BaseObjectModeInequality -> object`. Four raw
outer-mode inputs retain written provenance while both real AST-derived
expansions normalize them to one terminal-RHS builtin-object identity before
two `Inferred` variable terms and one fact-free `Checked` inequality are
recorded. Missing/non-exact links and set-terminal, direct, or longer shapes
fail closed; declaration acceptance/inhabitation, desugaring, closure/order,
truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 134 applies the equality consumer to the exact two-edge bare-set chain
`OuterTwoEdgeModeEquality -> MiddleTwoEdgeModeEquality -> BaseTwoEdgeModeEquality -> set`.
Four raw outer-mode inputs retain written provenance while all three real
AST-derived expansions normalize them to one terminal-RHS builtin-set identity
before two `Inferred` variable terms and one fact-free `Checked` equality are
recorded. Missing/non-exact links and object-terminal, direct, one-edge, or
longer shapes fail closed; declaration acceptance/inhabitation, implicit
closure/order, truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr,
and VC remain deferred.
Task 135 applies the same equality consumer to the exact two-edge bare-object
chain
`OuterTwoEdgeObjectModeEquality -> MiddleTwoEdgeObjectModeEquality -> BaseTwoEdgeObjectModeEquality -> object`.
Four raw outer-mode inputs retain written provenance while all three real
AST-derived expansions normalize them to one terminal-RHS builtin-object
identity before two `Inferred` variable terms and one fact-free `Checked`
equality are recorded. Missing/non-exact links and set-terminal, direct,
one-edge, or longer shapes fail closed; declaration acceptance/inhabitation,
implicit closure/order, truth/facts, theorem acceptance, proof, CoreIr,
ControlFlowIr, and VC remain deferred.
Task 136 applies the pre-desugaring inequality consumer to the exact two-edge
bare-set chain
`OuterTwoEdgeModeInequality -> MiddleTwoEdgeModeInequality -> BaseTwoEdgeModeInequality -> set`.
Four raw outer-mode inputs retain written provenance while all three real
AST-derived expansions normalize them to one terminal-RHS builtin-set identity
before two `Inferred` variable terms and one fact-free pre-desugaring `Checked`
inequality are recorded. Missing/non-exact links and object-terminal, direct,
one-edge, or longer shapes fail closed; mode declaration
acceptance/inhabitation, inequality desugaring, implicit closure/order,
truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 137 applies the builtin-object pre-desugaring inequality consumer to the
exact two-edge bare-object chain
`OuterTwoEdgeObjectModeInequality -> MiddleTwoEdgeObjectModeInequality -> BaseTwoEdgeObjectModeInequality -> object`.
Four raw outer-mode inputs retain written provenance while all three real
AST-derived expansions normalize them to one terminal-RHS builtin-object
identity before two `Inferred` variable terms and one fact-free pre-desugaring
`Checked` inequality are recorded. Missing/non-exact links and set-terminal,
direct, one-edge, or longer shapes fail closed; declaration
acceptance/inhabitation, inequality desugaring, implicit closure/order,
truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 138 applies the normalized-reflexive type-assertion consumer to the exact
direct bare-set mode source
`LocalModeTypeAssertion -> set; reserve x for LocalModeTypeAssertion; theorem ...: x is set;`.
The raw subject result retains its written local-mode symbol and range, the
asserted builtin `set` retains its independent formula source node, and the one
real AST-derived expansion reaches `TermFormulaChecker`. Both inputs normalize
to one builtin-set identity canonically anchored at the definition RHS before
one `Inferred` variable term and one fact-free `Checked` type assertion are
recorded. Missing/non-exact expansions and formula-side local-mode asserted
heads fail closed; mode declaration acceptance/inhabitation, general
reachability/widening/`qua`, truth/facts, theorem acceptance, proof, CoreIr,
ControlFlowIr, and VC remain deferred.
Task 139 exact direct-local-mode left reserved-variable membership checker
bridge applies the right-only expected-`set` membership consumer to
`LocalModeMembership -> set; reserve x for LocalModeMembership; reserve y for set; theorem ...: x in y;`.
The raw left result retains its written local-mode symbol/range, while the right
result and sole expected-`set` input retain their independent explicit reserve
range. The one real AST-derived expansion normalizes the left result; the two
right builtin-set roles normalize directly, and all three intern to one
builtin-set identity canonically anchored at the earlier definition RHS.
Production validation requires `BindingId(0/1)`, two `Inferred` variables, one
fact-free `Checked` membership, exactly one right-owned expected constraint,
and no left expected input. Independent expansion and right expected-`set`
corruption tests report the task-specific invalid-payload key. Missing/non-
exact modes, reserves, or formulas fail closed; mode declaration
acceptance/inhabitation, membership truth/facts, implicit closure/order,
theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred.
Task 140 exact direct local-object-mode left reserved-variable membership
checker bridge applies Task 125's right-only expected-`set`, two-binding
membership consumer to
`LocalObjectModeMembership -> object; reserve x for LocalObjectModeMembership; reserve y for set; theorem ...: x in y;`.
The raw left result retains its written local object-mode symbol/range, while
the right result and sole expected-`set` input retain their independent
explicit reserve range. The one real AST-derived expansion normalizes the left
result to a builtin-object identity canonically anchored at the definition
RHS; the two right roles normalize directly to one distinct builtin-set
identity anchored at their explicit reserve. Production validation requires
`BindingId(0/1)`, two `Inferred` variables, one fact-free `Checked` membership,
exactly one right-owned expected constraint, no left expected input, and no
object/set coercion. Independent expansion and right expected-`set` corruption
tests report the task-specific invalid-payload key. Missing/non-exact modes,
reserves, or formulas fail closed; mode declaration acceptance/inhabitation,
membership truth/facts, implicit closure/order, theorem acceptance, proof,
CoreIr, ControlFlowIr, and VC remain deferred.
Task 141 exact one-edge local-mode-chain left reserved-variable membership
checker bridge applies Task 139's right-only expected-`set`, two-binding
membership consumer to
`ChainModeMembership -> BaseModeMembership -> set; reserve x for ChainModeMembership; reserve y for set; theorem ...: x in y;`.
The raw left result retains its written outer-mode symbol/range, while the
right result and sole expected-`set` input retain their independent explicit
reserve range. Both real AST-derived expansions recursively normalize the left
result to one builtin-set identity canonically anchored at the terminal `set`
RHS; the two right roles normalize directly and intern to that identity.
Production validation requires `BindingId(0/1)`, two `Inferred` variables, one
fact-free `Checked` membership, exactly one right-owned expected constraint,
and no left expected input. Independent corruption of either chain link and
the right expected-`set` projection reports the task-specific invalid-payload
key. Missing/non-exact modes, reserves, or formulas fail closed; mode
declaration acceptance/inhabitation, membership truth/facts, implicit
closure/order, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 142 exact one-edge local-object-mode-chain left reserved-variable
membership checker bridge applies the same right-only expected-`set`,
two-binding membership consumer to
`ChainObjectModeMembership -> BaseObjectModeMembership -> object; reserve x for ChainObjectModeMembership; reserve y for set; theorem ...: x in y;`.
The raw left result retains its written outer-mode symbol/range, while the
right result and sole expected-`set` input retain their independent explicit
reserve range. Both real AST-derived expansions recursively normalize the left
result to one builtin-object identity canonically anchored at the terminal
`object` RHS; the two right roles normalize directly to one distinct
explicit-reserve-anchored builtin-set identity. Production validation requires
`BindingId(0/1)`, two `Inferred` variables, one fact-free `Checked` membership,
exactly one right-owned expected constraint, no left expected input, and no
object/set coercion. Independent corruption of either chain link and the right
expected-`set` projection must report the task-specific invalid-payload key.
Missing/non-exact modes, reserves, or formulas fail closed; mode declaration
acceptance/inhabitation, membership truth/facts, implicit closure/order,
theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred.
Task 143 specifies the exact two-edge set-terminal local-mode-chain left
reserved-variable membership bridge. The source contains three unique,
unrecovered, source-preceding, no-argument/attribute definitions
`OuterTwoEdgeModeMembership -> MiddleTwoEdgeModeMembership -> BaseTwoEdgeModeMembership -> set`,
then ordered reserves `x` for the outer mode and `y` for explicit `set`, and
`TwoEdgeLocalModeReservedVariableMembershipPayloadBoundary: x in y;`. The raw
left result retains the outer symbol/range, while the right result and sole
expected-set input retain the independent explicit reserve range. All three
real Task 72 expansions must recursively normalize the left role; the right
builtin-set roles normalize directly, and all three intern to one
terminal-RHS-anchored builtin-set identity. The exact contract requires
`BindingId(0/1)`, two `Inferred` terms, one fact-free `Checked` membership,
exactly one right-owned expected constraint, and no left expected type. Each
definition label, both chain radices, all three expansion entries, and the
right expected-set projection are guarded independently. Missing or non-exact
definitions, reserves, or formulas fail closed. Mode declaration
acceptance/inhabitation, membership truth/facts, implicit closure/order,
theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred.
Task 144 specifies the exact two-edge object-terminal local-mode-chain left
reserved-variable membership bridge. The source contains three unique,
unrecovered, source-preceding, no-argument/attribute definitions
`OuterTwoEdgeObjectModeMembership -> MiddleTwoEdgeObjectModeMembership -> BaseTwoEdgeObjectModeMembership -> object`,
then ordered reserves `x` for the outer mode and `y` for explicit `set`, and
`TwoEdgeLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;`.
The raw left result retains the outer symbol/range, while the right result and
sole expected-set input retain the independent explicit reserve range. All
three real Task 72 expansions must recursively normalize the left role to one
terminal-RHS-anchored builtin-object identity; the right builtin-set roles
normalize directly to one distinct explicit-reserve-anchored identity. The
exact contract requires `BindingId(0/1)`, two `Inferred` terms, one fact-free
`Checked` membership, exactly one right-owned expected constraint, no left
expected type, and no object/set coercion. Each definition label, both chain
radices, all three expansion entries, and the right expected-set projection
are guarded independently. Missing or non-exact definitions, reserves, or
formulas fail closed. Mode declaration acceptance/inhabitation, membership
truth/facts, implicit closure/order, theorem acceptance, proof, CoreIr,
ControlFlowIr, and VC remain deferred.
Task 145 specifies the exact direct bare-object local-mode reserved-variable
normalized-reflexive type assertion bridge
`LocalObjectModeTypeAssertion -> object; reserve x for LocalObjectModeTypeAssertion; theorem ...: x is object;`.
The raw subject result retains its written local-mode symbol/range, while the
asserted builtin `object` retains its independent formula source node. The one
real Task 55 expansion must reach `TermFormulaChecker`; both inputs normalize
to one builtin-object identity canonically anchored at the definition RHS
before one `Inferred` variable term and one fact-free `Checked` type assertion
are recorded. The exact contract requires `BindingId(0)` and source-order use
ordinal 1. The definition label and expansion entry are guarded independently;
missing or non-exact definitions, reserves, and formulas fail closed. Mode
declaration acceptance/inhabitation, formula-side local-mode asserted-head
extraction, general reachability/widening/`qua`, object/set coercion,
truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred.
Task 146 specifies the exact one-edge bare-set local-mode-chain reserved-
variable normalized-reflexive type assertion bridge
`BaseModeTypeAssertion -> set; ChainModeTypeAssertion -> BaseModeTypeAssertion; reserve x for ChainModeTypeAssertion; theorem ...: x is set;`.
The raw subject result retains its written outer-mode symbol/range, while the
asserted builtin `set` retains its independent formula source node. Both real
Task 56 expansions must reach `TermFormulaChecker`; the inputs recursively
normalize to one builtin-set identity canonically anchored at the terminal
definition RHS before one `Inferred` variable term and one fact-free `Checked`
type assertion are recorded. The exact contract requires `BindingId(0)` and
source-order use ordinal 1. Both definition labels, the chain radix, and both
expansion entries are guarded independently; missing or non-exact definitions,
reserves, and formulas fail closed. Mode declaration acceptance/inhabitation,
formula-side local-mode asserted-head extraction, general reachability/
widening/`qua`, truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr,
and VC remain deferred.
Task 147 specifies the exact one-edge bare-object local-mode-chain reserved-
variable normalized-reflexive type assertion bridge
`BaseObjectModeTypeAssertion -> object; ChainObjectModeTypeAssertion -> BaseObjectModeTypeAssertion; reserve x for ChainObjectModeTypeAssertion; theorem ...: x is object;`.
The raw subject result retains its written outer-mode symbol/range, while the
asserted builtin `object` retains its independent formula source node. Both
real Task 56 expansions must reach `TermFormulaChecker`; the inputs recursively
normalize to one builtin-object identity canonically anchored at the terminal
definition RHS before one `Inferred` variable term and one fact-free `Checked`
type assertion are recorded. The exact contract requires `BindingId(0)` and
source-order use ordinal 1. Both definition labels, the chain radix, and both
expansion entries are guarded independently; missing or non-exact definitions,
reserves, and formulas fail closed. Mode declaration acceptance/inhabitation,
formula-side local-mode asserted-head extraction, general reachability/
widening/`qua`, object/set coercion, truth/facts, theorem acceptance, proof,
CoreIr, ControlFlowIr, and VC remain deferred.
Task 148 specifies only the exact two-edge bare-set
local-mode-chain reserved-variable normalized-reflexive type assertion bridge
`BaseTwoEdgeModeTypeAssertion -> set; MiddleTwoEdgeModeTypeAssertion -> BaseTwoEdgeModeTypeAssertion; OuterTwoEdgeModeTypeAssertion -> MiddleTwoEdgeModeTypeAssertion; reserve x for OuterTwoEdgeModeTypeAssertion; theorem ...: x is set;`.
The raw subject result retains its written outer-mode symbol/range, while
the asserted builtin `set` retains its independent formula source node. All
three real Task 72 expansions reach `TermFormulaChecker`; the inputs
recursively normalize to one builtin-set identity canonically anchored at the
terminal definition RHS before one `Inferred` variable term and one fact-free
`Checked` type assertion are recorded. The exact contract requires
`BindingId(0)` and source-order use ordinal 1. All three definition labels,
both chain radices, and all three expansion entries are guarded independently;
missing or non-exact definitions, reserves, and formulas fail closed. Mode
declaration acceptance/inhabitation, formula-side local-mode asserted-head
extraction, general reachability/widening/`qua`, truth/facts, theorem
acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred.
Task 149 specifies only the exact two-edge bare-object local-mode-chain
reserved-variable normalized-reflexive type assertion bridge
`BaseTwoEdgeObjectModeTypeAssertion -> object; MiddleTwoEdgeObjectModeTypeAssertion -> BaseTwoEdgeObjectModeTypeAssertion; OuterTwoEdgeObjectModeTypeAssertion -> MiddleTwoEdgeObjectModeTypeAssertion; reserve x for OuterTwoEdgeObjectModeTypeAssertion; theorem ...: x is object;`.
The raw subject result must retain its written outer-mode symbol/range, while
the asserted builtin `object` retains its independent formula source node. All
three real Task 72 expansions must reach `TermFormulaChecker`; the inputs must
recursively normalize to one builtin-object identity canonically anchored at
the terminal definition RHS before one `Inferred` variable term and one fact-
free `Checked` type assertion are recorded. The exact contract requires
`BindingId(0)` and source-order use ordinal 1. All three definition labels,
both chain radices, and all three expansion entries require independent guards;
missing or non-exact definitions, reserves, and formulas fail closed. Mode
declaration acceptance/inhabitation, formula-side local-mode asserted-head
extraction, general reachability/widening/`qua`, object/set coercion, truth/
facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred. Exact source guards, independent definition/three-link corruption,
and the real frontend/resolver sidecar protect the production route.
Task 150 adds only the exact three-edge bare-set local-mode-chain
reserved-variable normalized-reflexive type assertion bridge
`BaseThreeEdgeModeTypeAssertion -> set; InnerThreeEdgeModeTypeAssertion -> BaseThreeEdgeModeTypeAssertion; MiddleThreeEdgeModeTypeAssertion -> InnerThreeEdgeModeTypeAssertion; OuterThreeEdgeModeTypeAssertion -> MiddleThreeEdgeModeTypeAssertion; reserve x for OuterThreeEdgeModeTypeAssertion; theorem ...: x is set;`.
The raw subject result must retain its written outer-mode symbol/range, while
the asserted builtin `set` retains its independent formula source node. All
four real Task 73 expansions must reach `TermFormulaChecker`; both inputs must
recursively normalize to one builtin-set identity canonically anchored at the
terminal definition RHS before one `Inferred` variable term and one fact-free
`Checked` type assertion are recorded. The exact contract requires
`BindingId(0)` and source-order use ordinal 1. All four definition labels,
all three chain radices, and all four expansion entries require independent
guards; missing or non-exact definitions, reserves, and formulas fail closed.
Mode declaration acceptance/inhabitation, formula-side local-mode asserted-
head extraction, general reachability/widening/`qua`, truth/facts, theorem
acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred. Exact source
guards, independent definition/four-link corruption, and the real frontend/
resolver sidecar protect the active production route.
Task 151 adds only the exact three-edge bare-object local-mode-chain
reserved-variable normalized-reflexive type assertion bridge
`BaseThreeEdgeObjectModeTypeAssertion -> object; InnerThreeEdgeObjectModeTypeAssertion -> BaseThreeEdgeObjectModeTypeAssertion; MiddleThreeEdgeObjectModeTypeAssertion -> InnerThreeEdgeObjectModeTypeAssertion; OuterThreeEdgeObjectModeTypeAssertion -> MiddleThreeEdgeObjectModeTypeAssertion; reserve x for OuterThreeEdgeObjectModeTypeAssertion; theorem ...: x is object;`.
The raw subject result must retain its written outer-mode symbol/range, while
the asserted builtin `object` retains its independent formula source node. All
four real Task 73 expansions must reach `TermFormulaChecker`; both inputs must
recursively normalize to one builtin-object identity canonically anchored at
the terminal definition RHS before one `Inferred` variable term and one fact-
free `Checked` type assertion are recorded. The exact contract requires
`BindingId(0)` and source-order use ordinal 1. All four definition labels, all
three chain radices, and all four expansion entries require independent guards;
missing or non-exact definitions, reserves, and formulas fail closed. Mode
declaration acceptance/inhabitation, formula-side local-mode asserted-head
extraction, general reachability/widening/`qua`, object/set coercion, truth/
facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred.
Exact source guards, independent definition/four-link corruption, and the real
frontend/resolver sidecar protect the active production route.
Task 152 adds only the exact four-edge bare-set local-mode-chain reserved-
variable normalized-reflexive type assertion bridge
`BaseFourEdgeModeTypeAssertion -> set; InnerFourEdgeModeTypeAssertion -> BaseFourEdgeModeTypeAssertion; MiddleFourEdgeModeTypeAssertion -> InnerFourEdgeModeTypeAssertion; OuterFourEdgeModeTypeAssertion -> MiddleFourEdgeModeTypeAssertion; TooDeepFourEdgeModeTypeAssertion -> OuterFourEdgeModeTypeAssertion; reserve x for TooDeepFourEdgeModeTypeAssertion; theorem ...: x is set;`.
The raw subject result must retain its written outermost-mode symbol/range,
while the asserted builtin `set` retains its independent formula source node.
All five real Task 74 expansions must reach `TermFormulaChecker`; both inputs
must recursively normalize to one builtin-set identity canonically anchored at
the terminal definition RHS before one `Inferred` variable term and one fact-
free `Checked` type assertion are recorded. The exact contract requires
`BindingId(0)` and source-order use ordinal 1. All five definition labels, all
four chain radices, and all five expansion entries require independent guards;
missing or non-exact definitions, reserves, and formulas fail closed. Mode
declaration acceptance/inhabitation, formula-side local-mode asserted-head
extraction, general reachability/widening/`qua`, truth/facts, theorem
acceptance, proof, CoreIr, ControlFlowIr, and VC remain deferred. Exact source
guards, independent definition/five-link corruption, and the real frontend/
resolver sidecar protect the active production route.
Task 153 adds only the exact four-edge bare-object local-mode-chain reserved-
variable normalized-reflexive type assertion bridge
`BaseFourEdgeObjectModeTypeAssertion -> object; InnerFourEdgeObjectModeTypeAssertion -> BaseFourEdgeObjectModeTypeAssertion; MiddleFourEdgeObjectModeTypeAssertion -> InnerFourEdgeObjectModeTypeAssertion; OuterFourEdgeObjectModeTypeAssertion -> MiddleFourEdgeObjectModeTypeAssertion; TooDeepFourEdgeObjectModeTypeAssertion -> OuterFourEdgeObjectModeTypeAssertion; reserve x for TooDeepFourEdgeObjectModeTypeAssertion; theorem ...: x is object;`.
The raw subject result must retain its written outermost-mode symbol/range,
while the asserted builtin `object` retains its independent formula source
node. All five real Task 74 expansions must reach `TermFormulaChecker`; both
inputs must recursively normalize to one builtin-object identity canonically
anchored at the terminal definition RHS before one `Inferred` variable term
and one fact-free `Checked` type assertion are recorded. The exact contract
requires `BindingId(0)` and source-order use ordinal 1. All five definition
labels, all four chain radices, and all five expansion entries require
independent guards; missing or non-exact definitions, reserves, and formulas
fail closed. Mode declaration acceptance/inhabitation, formula-side local-mode
asserted-head extraction, general reachability/widening/`qua`, object/set
coercion, truth/facts, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC
remain deferred. Exact source guards, independent definition/five-link
corruption, and the real frontend/resolver sidecar protect the active route.
Task 154 adds only the exact three-edge bare-set local-mode-chain reserved-
variable equality bridge
`BaseThreeEdgeModeEquality -> set; InnerThreeEdgeModeEquality -> BaseThreeEdgeModeEquality; MiddleThreeEdgeModeEquality -> InnerThreeEdgeModeEquality; OuterThreeEdgeModeEquality -> MiddleThreeEdgeModeEquality; reserve z for OuterThreeEdgeModeEquality; theorem ...: z = z;`.
All four raw result/expected inputs retain their written outer-mode source;
both identifier uses resolve independently to `BindingId(0)` at source-order
ordinals 1 and 2. The four real Task 73 expansions recursively normalize all
roles to one builtin-set identity canonically anchored at the terminal RHS
before two `Inferred` variable terms and one fact/deferred-free `Checked`
equality are recorded. Every definition label, every chain radix, and every
expansion entry requires an independent guard; non-exact definition, reserve,
formula, or withheld chain/terminal shapes fail closed. This is equality type/
well-formedness only: mode declaration acceptance/inhabitation, equality truth
or facts, implicit closure/order, theorem acceptance, proof, CoreIr,
ControlFlowIr, and VC remain deferred. The exact source guards, independent
definition/radix/expansion corruption matrix, production route, and real
frontend/resolver sidecar now protect the active bridge.
Task 155 adds only the exact three-edge bare-object local-mode-chain reserved-
variable equality bridge
`BaseThreeEdgeObjectModeEquality -> object; InnerThreeEdgeObjectModeEquality -> BaseThreeEdgeObjectModeEquality; MiddleThreeEdgeObjectModeEquality -> InnerThreeEdgeObjectModeEquality; OuterThreeEdgeObjectModeEquality -> MiddleThreeEdgeObjectModeEquality; reserve z for OuterThreeEdgeObjectModeEquality; theorem ...: z = z;`.
All four raw result/expected inputs retain their written outer-mode source;
both identifier uses resolve independently to `BindingId(0)` at source-order
ordinals 1 and 2. The four real Task 73 expansions recursively normalize all
roles to one builtin-object identity canonically anchored at the terminal RHS
before two `Inferred` variable terms and one fact/deferred-free `Checked`
equality are recorded. Every definition label, every chain radix, and every
expansion entry requires an independent guard; non-exact definition, reserve,
formula, or withheld chain/terminal shapes fail closed. This is equality type/
well-formedness only: mode declaration acceptance/inhabitation, object/set
coercion, equality truth or facts, implicit closure/order, theorem acceptance,
proof, CoreIr, ControlFlowIr, and VC remain deferred. Exact source guards, the
independent definition/radix/expansion corruption matrix, production route,
and real frontend/resolver sidecar now protect the active bridge.
Task 156 adds only the exact three-edge bare-set local-mode-chain reserved-
variable inequality bridge
`BaseThreeEdgeModeInequality -> set; InnerThreeEdgeModeInequality -> BaseThreeEdgeModeInequality; MiddleThreeEdgeModeInequality -> InnerThreeEdgeModeInequality; OuterThreeEdgeModeInequality -> MiddleThreeEdgeModeInequality; reserve z for OuterThreeEdgeModeInequality; theorem ...: z <> z;`.
All four raw result/expected inputs must retain their written outer-mode source;
both identifier uses must resolve independently to `BindingId(0)` at source-
order ordinals 1 and 2. The four real Task 73 expansions must recursively
normalize all roles to one builtin-set identity canonically anchored at the
terminal RHS before two `Inferred` variable terms and one fact/deferred-free
pre-desugaring `Checked` inequality are recorded. Every definition label,
every chain radix, and every expansion entry requires an independent guard;
non-exact definition, reserve, formula, or withheld chain/terminal shapes must
fail closed. This is inequality type/well-formedness only: mode declaration
acceptance/inhabitation, inequality desugaring, truth or facts, implicit
closure/order, theorem acceptance, proof, CoreIr, ControlFlowIr, and VC remain
deferred. Exact source guards, the independent definition/radix/expansion
corruption matrix, production route, and real frontend/resolver sidecar now
protect the active bridge.
Task 157 adds only the exact three-edge bare-object local-mode-chain reserved-
variable inequality bridge
`BaseThreeEdgeObjectModeInequality -> object; InnerThreeEdgeObjectModeInequality -> BaseThreeEdgeObjectModeInequality; MiddleThreeEdgeObjectModeInequality -> InnerThreeEdgeObjectModeInequality; OuterThreeEdgeObjectModeInequality -> MiddleThreeEdgeObjectModeInequality; reserve z for OuterThreeEdgeObjectModeInequality; theorem ...: z <> z;`.
All four raw result/expected inputs must retain their written outer-mode source;
both identifier uses must resolve independently to `BindingId(0)` at source-
order ordinals 1 and 2. The four real Task 73 expansions must recursively
normalize all roles to one builtin-object identity canonically anchored at the
terminal RHS before two `Inferred` variable terms and one fact/deferred-free
pre-desugaring `Checked` inequality are recorded. Every definition label,
every chain radix, and every expansion entry requires an independent guard;
non-exact definition, reserve, formula, or withheld chain/terminal shapes must
fail closed. This is inequality type/well-formedness only: mode declaration
acceptance/inhabitation, object/set coercion, inequality desugaring, truth or
facts, implicit closure/order, theorem acceptance, proof, CoreIr,
ControlFlowIr, and VC remain deferred. The source and trace contract,
production route, independent corruption matrix, and real frontend/resolver
sidecar now protect the active bridge.
Task 158 specifies only the exact three-edge bare-set local-mode-chain left
reserved-variable membership bridge
`BaseThreeEdgeModeMembership -> set; InnerThreeEdgeModeMembership -> BaseThreeEdgeModeMembership; MiddleThreeEdgeModeMembership -> InnerThreeEdgeModeMembership; OuterThreeEdgeModeMembership -> MiddleThreeEdgeModeMembership; reserve x for OuterThreeEdgeModeMembership; reserve y for set; theorem ...: x in y;`.
The raw left result retains the written outer-mode source, while the right
result and sole expected input retain the independent explicit-set reserve
source; no left expected input exists. The checker resolves `x/y` independently
to `BindingId(0/1)` at source-order ordinals 2/3. All four real task-73
expansions normalize those three roles to one builtin-set identity canonically
anchored at the terminal RHS before two `Inferred` variable terms and one fact/
deferred-free `Checked` membership with exactly one right-owned expected-type
constraint are recorded. Every definition label/radix and expansion entry
requires an independent guard; non-exact chain, terminal, reserve, formula, or
withheld shapes fail closed. Mode declaration acceptance/inhabitation,
membership truth/facts, implicit closure/order, theorem acceptance, proof,
CoreIr, ControlFlowIr, VC, object-terminal behavior, and broader chain depths
remain deferred. The source/trace contract, production route, independent
corruption matrix, and real frontend/resolver sidecar now protect the active
bridge.
Task 159 specifies only
`reserve x, y for set; theorem DistinctReservedVariableMembershipPayloadBoundary: x in y;`.
One reserve item creates distinct `BindingId(0/1)` values with one shared
written set range; independent lookups use ordinals 2/3. The left/right result
and sole right expected roles retain that range, no left expected role exists,
and the checker records one normalized builtin-set identity, two `Inferred`
variables, and one fact/deferred-free `Checked` membership with one right-owned
constraint. Exact source and matched-output corruption guards are required.
Membership truth/facts, closure/order, theorem acceptance, proof/Core/VC,
separate declarations, and broader shapes remain deferred. The source/trace
contract, production route, independent corruption matrix, and real frontend/
resolver sidecar now protect the active bridge.
Task 160 specifies only the source
`reserve x, y for set; theorem DistinctReservedVariableInequalityPayloadBoundary: x <> y;`.
One reserve item must create distinct `BindingId(0/1)` values with one shared
written set range and independent lookups at ordinals 2/3. Both operand results
and both operand-owned expected roles must retain that range, normalize to one
shared-source builtin-set identity, and produce two `Inferred` variables plus
one fact/deferred-free pre-desugaring `Checked` inequality with two ordered
constraints. Exact source, route-order, matched-output, and corruption guards
are required. Inequality desugaring/truth/facts, closure/order, theorem
acceptance, proof/Core/VC, separate declarations, and broader shapes remain
deferred. The source/trace contract, production route, independent corruption
coverage, and real frontend/resolver sidecar now protect the active bridge.
Task 161 specifies only the source `reserve x for set; reserve y for
set; theorem MultipleReserveDeclarationInequalityPayloadBoundary: x <> y;`.
Two reserve items must create distinct `BindingId(0/1)` values with distinct
written set ranges and independent lookups at ordinals 2/3. Each operand result
and expected role must retain its binding's range, while all four roles
normalize to one canonical builtin-set identity anchored at the earlier `x`
range before two `Inferred` variables and one fact/deferred-free pre-desugaring
`Checked` inequality with two ordered constraints. Exact source, route-order,
matched-output, and corruption guards are required. Desugaring/truth/facts,
closure/order, theorem acceptance, proof/Core/VC, shared ranges, and broader
shapes remain deferred. The source/trace contract, production route,
corruption coverage, and real sidecar now protect the active bridge.
Task 162 specifies only the active source `reserve x for set; reserve y for
set; theorem MultipleReserveDeclarationMembershipPayloadBoundary: x in y;`.
Two reserve items must create distinct `BindingId(0/1)` values with distinct
written set ranges and independent lookups at ordinals 2/3. The left result
retains the first range; the right result and sole right expected role retain
the second; no left expected role exists. All three roles normalize to one
canonical builtin-set identity anchored at the earlier `x` range before two
`Inferred` variables and one fact/deferred-free `Checked` membership with
exactly one right-owned constraint. Exact source, route-order, matched-output,
and corruption guards are required. Membership truth/facts, closure/order,
theorem acceptance, proof/Core/VC, shared ranges, and broader shapes remain
deferred. The production route, independent corruption/near-miss coverage, and
real frontend/resolver sidecar now implement and guard the contract, so the
active count is 113.
Task 163 specifies only the active source whose four unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`OuterThreeEdgeObjectModeMembership -> MiddleThreeEdgeObjectModeMembership ->
InnerThreeEdgeObjectModeMembership -> BaseThreeEdgeObjectModeMembership ->
object`, followed by `reserve x` for the outer mode, `reserve y for set`, and
`ThreeEdgeLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;`.
The implementation must resolve `x/y` to `BindingId(0/1)` at ordinals 2/3,
preserve the raw outer-mode left result and independent explicit-set right
result/sole expected input, expose no left expected input, consume all four
real AST-derived expansions, and normalize to distinct terminal-object-RHS and
explicit-set identities. It must then require two `Inferred` variables and one
fact/deferred-free `Checked` membership with exactly one right-owned
constraint. Exact route-order, near-miss, matched-output, expansion corruption,
and real frontend/resolver sidecar guards protect the active route.
Membership truth/facts, object/set coercion, closure/order, theorem acceptance,
proof/Core/VC, other chain depths, and broader shapes remain deferred. The
active runner contains 114 cases.
Task 164 specifies only the active source whose five unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`TooDeepFourEdgeModeMembership -> OuterFourEdgeModeMembership ->
MiddleFourEdgeModeMembership -> InnerFourEdgeModeMembership ->
BaseFourEdgeModeMembership -> set`, followed by `reserve x` for the outermost
mode, `reserve y for set`, and
`FourEdgeLocalModeReservedVariableMembershipPayloadBoundary: x in y;`.
The implementation must resolve `x/y` to `BindingId(0/1)` at ordinals 2/3,
preserve raw outermost-mode left provenance and independent explicit-set right
result/sole expected provenance, expose no left expected input, consume all
five real AST-derived expansions, and normalize all three type roles to one
terminal-set-RHS identity. It must require two `Inferred` variables and one
fact/deferred-free `Checked` membership with exactly one right-owned
constraint. Exact route-order, near-miss, matched-output, expansion-corruption,
and real frontend/resolver sidecar guards are required. Membership truth/facts,
closure/order, theorem acceptance, proof/Core/VC, object-terminal behavior,
other chain depths, and broader shapes remain deferred. The production route,
full corruption/near-miss coverage, and real sidecar now guard active runner
115.
Task 165 specifies only the active source whose five unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`TooDeepFourEdgeObjectModeMembership -> OuterFourEdgeObjectModeMembership ->
MiddleFourEdgeObjectModeMembership -> InnerFourEdgeObjectModeMembership ->
BaseFourEdgeObjectModeMembership -> object`, followed by `reserve x` for the
outermost mode, `reserve y for set`, and
`FourEdgeLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;`.
The implementation must resolve `x/y` to `BindingId(0/1)` at ordinals 2/3,
preserve raw outermost-mode left provenance and independent explicit-set right
result/sole expected provenance, expose no left expected input, consume all
five real AST-derived expansions, and normalize to distinct terminal-object-
RHS and explicit-set identities. It must require two `Inferred` variables and
one fact/deferred-free `Checked` membership with exactly one right-owned
constraint. Membership truth/facts, object/set coercion, closure/order, theorem
acceptance, proof/Core/VC, other chain depths, and broader shapes remain
deferred. The fixture, expectation, six trace backlinks, exact route-order,
near-miss, matched-output, expansion-corruption, and real frontend/resolver
sidecar guards now protect active runner 116.
Task 166 specifies only the active source whose five unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`TooDeepFourEdgeModeEquality -> OuterFourEdgeModeEquality ->
MiddleFourEdgeModeEquality -> InnerFourEdgeModeEquality ->
BaseFourEdgeModeEquality -> set`, followed by one outermost-mode `reserve z`
and `FourEdgeLocalModeReservedVariableEqualityPayloadBoundary: z = z;`.
The implementation must resolve both uses to `BindingId(0)` at ordinals 1/2,
preserve all four raw result/expected inputs, consume all five real expansions,
and normalize every role to one terminal-set-RHS identity. It requires two
`Inferred` variables, one fact/deferred-free `Checked` equality, and two ordered
operand-owned expected constraints. Exact route-
order, per-definition/link/depth near misses, matched-output/expansion
corruption, and a real frontend/resolver sidecar are mandatory. Declaration
acceptance/inhabitation, equality truth/facts, closure/order, theorem acceptance,
proof/Core/VC, object-terminal behavior, other depths, and broader shapes stay
deferred. The fixture, expectation, six trace backlinks, exact routing, full
near-miss/corruption matrix, and real frontend/resolver sidecar now protect
active runner 117.
Task 167 specifies only the active source whose five unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`TooDeepFourEdgeObjectModeEquality -> OuterFourEdgeObjectModeEquality ->
MiddleFourEdgeObjectModeEquality -> InnerFourEdgeObjectModeEquality ->
BaseFourEdgeObjectModeEquality -> object`, followed by one outermost-mode
`reserve z` and
`FourEdgeLocalObjectModeReservedVariableEqualityPayloadBoundary: z = z;`.
The implementation must resolve both uses to `BindingId(0)` at ordinals 1/2,
preserve all four raw result/expected inputs, consume all five real expansions,
and normalize every role to one terminal-object-RHS identity. It must require
two `Inferred` variables, one fact/deferred-free `Checked` equality, and two
ordered operand-owned expected constraints without object/set coercion. Exact
route-order, per-definition/link/depth near misses, matched-output/expansion
corruption, and a real frontend/resolver sidecar are mandatory. Declaration
acceptance/inhabitation, equality truth/facts, closure/order, theorem
acceptance, proof/Core/VC, set-terminal behavior, other depths, and broader
shapes stay deferred. The fixture, expectation, six trace backlinks, exact
routing, full near-miss/corruption matrix, and real frontend/resolver sidecar
now protect active runner 118.
Task 168 specifies the test-first source whose five unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`TooDeepFourEdgeModeInequality -> OuterFourEdgeModeInequality ->
MiddleFourEdgeModeInequality -> InnerFourEdgeModeInequality ->
BaseFourEdgeModeInequality -> set`, followed by one outermost-mode `reserve z`
and `FourEdgeLocalModeReservedVariableInequalityPayloadBoundary: z <> z;`.
The implementation must resolve both uses to `BindingId(0)` at ordinals 1/2,
preserve four raw result/expected inputs, consume five real expansions, and
normalize every role to one terminal-set-RHS identity before two `Inferred`
variables, one fact/deferred-free pre-desugaring `Checked` inequality, and two
ordered operand-owned expected constraints. Exact route-order, near-miss,
matched-output, expansion-corruption, and real sidecar guards are mandatory.
Declaration acceptance/inhabitation, inequality desugaring/truth/facts,
closure/order, theorem acceptance, proof/Core/VC, object-terminal behavior,
other depths, and broader shapes stay deferred. Fixture/expectation, six trace
backlinks, exact routing, full near-miss/corruption coverage, and the real
frontend/resolver sidecar now protect active runner 119.
Task 169 specifies the test-first source whose five unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`TooDeepFourEdgeObjectModeInequality -> OuterFourEdgeObjectModeInequality ->
MiddleFourEdgeObjectModeInequality -> InnerFourEdgeObjectModeInequality ->
BaseFourEdgeObjectModeInequality -> object`, followed by one outermost-mode
`reserve z` and
`FourEdgeLocalObjectModeReservedVariableInequalityPayloadBoundary: z <> z;`.
The implementation must resolve both uses to `BindingId(0)` at ordinals 1/2,
preserve four raw result/expected inputs, consume five real expansions, and
normalize every role to one terminal-object-RHS identity before two `Inferred`
variables, one fact/deferred-free pre-desugaring `Checked` inequality, and two
ordered operand-owned expected constraints without object/set coercion. Exact
route-order, near-miss, matched-output, expansion-corruption, and real sidecar
guards are mandatory. Declaration acceptance/inhabitation, inequality
desugaring/truth/facts, closure/order, theorem acceptance, proof/Core/VC, set-
terminal behavior, other depths, and broader shapes stay deferred. Fixture/
expectation, six trace backlinks, exact routing, full near-miss/corruption
coverage, and the real frontend/resolver sidecar now protect active runner 120.
Task 172 specifies only the test-first source whose seven unique, unrecovered,
same-module, argument-free, source-preceding mode definitions form
`ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2 ->
ChainMode1 -> BaseMode -> set`, followed by `reserve z for ChainMode6;` and
`LongLocalModeReservedVariableEqualityPayloadBoundary: z = z;`. The
implementation must consume all seven real AST-derived expansions, resolve
both uses to `BindingId(0)` at ordinals 1/2, retain four raw `ChainMode6`
result/expected inputs, and normalize every role to one identity anchored at
the terminal `BaseMode` builtin-set RHS. It must require two `Inferred`
variables, one fact/deferred-free `Checked` equality, and two ordered operand-
owned expected constraints. Exact route order, per-definition/link/order/depth/
recovery/context/parameterization near misses, matched-output and expansion
corruption, and a real frontend/resolver sidecar are mandatory. Declaration
acceptance/inhabitation, equality truth/facts, closure/order, theorem
acceptance, formula-statement/proof/Core/ControlFlow/VC payloads, imported/
attributed/argument-bearing or other chain shapes, and general unbounded
semantics remain deferred. The fixture, expectation, six trace backlinks,
production route, full near-miss/corruption matrix, and real frontend/resolver
sidecar now protect active runner 121.
Task 173 specifies the sibling exact source with the same seven definitions and
`reserve z for ChainMode6;`, followed only by
`LongLocalModeReservedVariableInequalityPayloadBoundary: z <> z;`. It must use
all seven real expansions and retain the same raw provenance, ordinal 1/2
`BindingId(0)`, terminal-`BaseMode`-RHS identity, two `Inferred` variables, and
two ordered operand-owned expected constraints before one fact/deferred-free
pre-desugaring `Checked` inequality. The Task 172 exact/near-miss/corruption/
real-sidecar guard breadth is mandatory. Inequality desugaring/truth/facts,
acceptance, closure/order, theorem/proof/Core/ControlFlow/VC, other chain shapes,
and general unbounded semantics remain deferred.
The fixture, expectation, six backlinks, exact routing, shared full guard
matrix, Task 173 corruption tests, and real sidecar now protect active runner
122.
Task 174 specifies the exact membership sibling with the same seven
definitions, followed by ordered `reserve x for ChainMode6;` and
`reserve y for set;` declarations and only
`LongLocalModeReservedVariableMembershipPayloadBoundary: x in y;`. The
production route must consume all seven real expansions while preserving the
raw `ChainMode6` left result and independent explicit-set right result and sole
right expected input. It must resolve ordinal 2/3 `BindingId(0/1)`, normalize
all three roles to one terminal-`BaseMode`-RHS builtin-set identity, leave the
left expected input absent, and record two `Inferred` variables plus one fact/
deferred-free `Checked` membership with exactly one right-owned constraint.
The Task 172 full structural guard matrix plus Task 174 membership-specific
matched-output corruption and real-sidecar tests are mandatory. Membership
truth/facts, acceptance, closure/order, theorem/proof/Core/ControlFlow/VC,
other chain shapes, and general unbounded semantics remain deferred. The
fixture, expectation, six backlinks, exact routing, shared full structural
guards, membership-specific corruption tests, and real sidecar now protect
active runner 123.
Task 175 specifies the exact normalized-reflexive type-assertion sibling with
the same seven definitions, one `reserve x for ChainMode6;`, and only
`LongLocalModeReservedVariableTypeAssertionPayloadBoundary: x is set;`. The
production route must consume all seven real expansions while preserving the
raw `ChainMode6` subject result and independent formula-side builtin-set
asserted input. It must resolve ordinal 1 `BindingId(0)`, normalize both roles
to one terminal-`BaseMode`-RHS builtin-set identity, and record one `Inferred`
variable plus one fact/deferred-free `Checked` type assertion without invoking
general reachability. The Task 172 full structural guard matrix plus Task 175
type-assertion-specific matched-output corruption and real-sidecar tests are
mandatory. Widening/`qua`, assertion truth/facts, acceptance, closure/order,
theorem/proof/Core/ControlFlow/VC, other chain shapes, and general unbounded
semantics remain deferred. The test-first fixture, expectation, and seven
backlinks plus production routing, type-assertion-specific corruption coverage,
and the real sidecar now protect active runner 124.
Task 176 specifies only the exact seven-definition builtin-object-terminal
long-chain sibling ending in
`LongLocalObjectModeReservedVariableEqualityPayloadBoundary: z = z;`. The
production route composes Task 74's AST-bounded source producer
with Task 167's equality consumer, consumes all seven real expansions, preserves
four raw `ChainObjectMode6` result/expected inputs, resolves ordinal 1/2
`BindingId(0)`, and normalizes all roles to one terminal-`BaseObjectMode`-RHS
builtin-object identity. It must record two `Inferred` terms, two ordered
operand-owned constraints, and one fact/deferred-free `Checked` equality
without object/set coercion. Task 172's shared seven-definition structural
guard pattern plus Task 176 object-terminal/matched-output corruption and real-
sidecar tests are mandatory. Truth/facts, acceptance, closure/order, theorem/
proof/Core/ControlFlow/VC, other chain shapes, and general semantics remain
deferred. The test-first fixture, expectation, and six backlinks are present;
production routing, object-specific corruption coverage, and the real sidecar
now protect active runner 125.
Task 177 specifies only the matching seven-definition builtin-object-terminal
long-chain sibling ending in
`LongLocalObjectModeReservedVariableInequalityPayloadBoundary: z <> z;`. The
production route composes Task 74's AST-bounded source producer with Task 169's
pre-desugaring inequality consumer, consumes all seven real expansions,
preserves four raw `ChainObjectMode6` result/expected inputs, resolves ordinal
1/2 `BindingId(0)`, and normalizes all roles to one terminal-
`BaseObjectMode`-RHS builtin-object identity. It records two `Inferred` terms,
two ordered operand-owned constraints, and one fact/deferred-free pre-desugaring `Checked`
inequality without object/set coercion. Task 172's shared seven-definition
structural guard pattern plus Task 177 object-terminal/matched-output corruption
and real-sidecar tests are mandatory. Inequality desugaring, truth/facts,
acceptance, closure/order, theorem/proof/Core/ControlFlow/VC, other chain shapes,
and general semantics remain deferred. The test-first fixture, expectation, and
six backlinks plus production routing, object-specific corruption coverage, and
the real sidecar now protect active runner 126.
Task 178 specifies only the matching seven-definition builtin-object-terminal
left-membership sibling ending in
`LongLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;`. The
production route must compose Task 74's AST-bounded chain producer with Task
165's object-left/set-right membership consumer, consume all seven real
expansions, preserve the raw `ChainObjectMode6` left result and independent
explicit-set right result/sole right expected input, resolve ordinal 2/3
`BindingId(0/1)`, and normalize them to distinct terminal-`BaseObjectMode`-RHS
builtin-object and explicit-set identities. It must record no left expected
input, two `Inferred` terms, exactly one right-owned constraint, and one fact/
deferred-free `Checked` membership without object/set coercion. Task 172's
shared seven-definition structural guard pattern plus Task 178 membership/
object-specific matched-output corruption and real-sidecar tests protect the route.
Truth/facts, acceptance, closure/order, theorem/proof/Core/ControlFlow/VC, other
chain shapes, and general semantics remain deferred. The fixture, expectation,
six backlinks, production routing, full guards, and real sidecar protect active
runner 127.
Task 179 specifies only the matching normalized-reflexive type-assertion sibling
ending in
`LongLocalObjectModeReservedVariableTypeAssertionPayloadBoundary: x is object;`.
The production route composes Task 74's AST-bounded chain producer with
Task 153's object-normalizing type-assertion consumer, consumes all seven real
expansions, preserves the raw `ChainObjectMode6` subject result and independent
formula-side builtin-object asserted input, resolves ordinal 1 `BindingId(0)`,
and normalizes both roles to one terminal-`BaseObjectMode`-RHS builtin-object
identity. It records one `Inferred` term and one fact/deferred-free `Checked`
type assertion without general reachability or object/set coercion. Task 172's
shared seven-definition structural guard pattern and Task 153's real object
consumer/source near misses are reused. Task 175's matched-output guards are
adapted to reject a builtin-set asserted head and corrupted raw
`ChainObjectMode6` subject provenance; a real-sidecar test protects the route.
Widening/`qua`, truth/facts, acceptance, closure/order, theorem/
proof/Core/ControlFlow/VC, other chain shapes, and general semantics remain
deferred. The fixture, expectation, seven trace references, production routing,
full guards, and real sidecar protect active runner 128.
Task 180 specifies the exact formula-leaf sibling
`theorem SourceDerivedContradictionConstantBoundary: contradiction;`. The
source route adds a standalone exact leaf extractor by reusing Task 117's
contradiction-kind mapping and Task 115's standalone theorem-shape validation
pattern, then passes this leaf to the existing `FormulaKind::Contradiction`
consumer without a synthetic missing-payload reason. The result must preserve
the exact source site/range and module-root
context and contain one `Checked` formula with no terms, asserted type,
expected constraints, candidates, facts, deferred reasons, or diagnostics.
This status means formula type/well-formedness checking only. It does not
publish falsehood or facts, accept the theorem, close a proof goal, extract an
implicit closure or child graph, activate `formula_statement`, or create
proof/CoreIr/ControlFlowIr/VC payloads. Exact-source, near-miss/corruption, and
real parser/resolver-sidecar guards must protect the route.
Task 181 is an exactness repair, not a semantic promotion. When the reserve
source bridge observes a real imported `parser.type_fixtures` attribute, it
must accept only the five already credited sources: the four single-binding
shapes positive `TypeCaseAttr set`, positive or negative `empty set`, and
negative `empty object`, plus the ordered mixed source `reserve x for set;
reserve y for non empty set;`. The exact-source gate must require one
argument-free attribute on each attributed binding and no unrelated top-level
item. Duplicate or mixed attributes, wrong polarity/head, and multiple
bindings/items outside that exact mixed source remain on the source extraction
gap. The five existing fail-closed fixtures retain their evidence-query
expectations; this repair does
not add a `.miz` case, accept attributed types, provide evidence, or promote
positive `empty object`.
Task 182 adds the first formula-side local-mode asserted head. The exact
source contains a `definition` block with `mode LocalModeAssertedHeadDef:
LocalModeAssertedHead is set;`, one `reserve x for LocalModeAssertedHead;`, and only
`LocalModeAssertedHeadPayloadBoundary: x is LocalModeAssertedHead;`. The
producer preserves two independent raw type-expression inputs: the reserve-
owned subject result and the formula-owned asserted type have distinct sites
and ranges while resolving to the same real local-mode symbol. One real AST-
derived mode expansion normalizes all three known type entries to one
builtin-set identity canonically anchored at the definition RHS. The prepared
type-assertion consumer resolves ordinal 1 to `BindingId(0)`, records one
`Inferred` variable and one fact/deferred-free normalized-reflexive `Checked`
formula, and uses no general reachability payload. Exact-source, near-miss,
corruption, production-route, and real parser/resolver-sidecar guards
reject builtin or other-mode asserted heads, attributed/argument-bearing heads,
object terminals, chains, recovery, extra items, and collapsed provenance.
This is type/well-formedness only; mode declaration acceptance/inhabitation,
widening/`qua`, truth/facts, theorem acceptance, proof/CoreIr/ControlFlowIr/VC,
other asserted-head families, and general semantics remain deferred.
Task 183 adds the direct object-terminal sibling. The exact source contains
one definition block with `mode LocalObjectModeAssertedHeadDef:
LocalObjectModeAssertedHead is object;`, one matching reserve, and only
`LocalObjectModeAssertedHeadPayloadBoundary: x is LocalObjectModeAssertedHead;`.
The producer retains independent raw reserve-subject and formula-side
asserted type-expression inputs with distinct sites/ranges and the same resolved
mode symbol. One real AST-derived expansion normalizes all three known type
entries to one builtin-object identity canonically anchored at the definition
RHS. The prepared consumer resolves ordinal 1 to `BindingId(0)`, records one
`Inferred` variable and one fact/deferred-free normalized-reflexive `Checked`
formula, and uses neither general reachability nor object/set coercion. Exact,
near-miss, corruption, route-order, and real frontend/resolver-sidecar guards
reject set terminals, builtin/other asserted heads, chains, attributes,
arguments, recovery, extra items, and collapsed provenance. Declaration
acceptance/inhabitation, truth/facts, theorem/proof/CoreIr/ControlFlowIr/VC,
other asserted-head families, and general semantics remain deferred.
Task 184 adds only the one-edge set-
terminal same-outer-mode asserted-head sibling. The exact source contains two
ordered definition blocks with `mode BaseModeAssertedHeadDef:
BaseModeAssertedHead is set;` and `mode ChainModeAssertedHeadDef:
ChainModeAssertedHead is BaseModeAssertedHead;`, one outer-mode reserve, and
only `ChainedLocalModeAssertedHeadPayloadBoundary: x is
ChainModeAssertedHead;`. The producer retains independent raw reserve-
subject and formula-side asserted type-expression inputs with distinct sites/
ranges and the same resolved outer-mode symbol. Both real AST-derived
expansions normalize all three known type entries to one builtin-set
identity canonically anchored at the base definition RHS. The prepared
consumer resolves ordinal 1 to `BindingId(0)`, records one `Inferred`
variable and one fact/deferred-free normalized-reflexive `Checked` formula, and
does not invoke general reachability, widening, or `qua`. Exact, near-miss,
corruption, route-order, and real frontend/resolver-sidecar guards reject
wrong links/terminals/order/depth, builtin/base/other asserted heads,
attributes, arguments, recovery, extra items, and collapsed provenance. This
task does not credit declaration acceptance/inhabitation, truth/facts,
closure/order, theorem/proof/CoreIr/ControlFlowIr/VC, object-terminal or deeper
asserted-head chains, or general chain semantics.
Task 185 adds only the one-edge object-terminal same-outer-mode asserted-
head sibling. The exact source contains two ordered definition blocks with
`mode BaseObjectModeAssertedHeadDef: BaseObjectModeAssertedHead is object;` and
`mode ChainObjectModeAssertedHeadDef: ChainObjectModeAssertedHead is
BaseObjectModeAssertedHead;`, one outer-mode reserve, and only
`ChainedLocalObjectModeAssertedHeadPayloadBoundary: x is
ChainObjectModeAssertedHead;`. The producer retains independent raw reserve-
subject and formula-side asserted type-expression inputs with distinct sites/
ranges and the same resolved outer-mode symbol. Both real AST-derived expansions
normalize all three known type entries to one builtin-object identity
canonically anchored at the base definition RHS. The consumer resolves ordinal
1 to `BindingId(0)`, records one `Inferred` variable and one fact/
deferred-free normalized-reflexive `Checked` formula, and invoke neither general
reachability, widening, `qua`, nor object/set coercion. Exact, near-miss,
corruption, route-order, and real frontend/resolver-sidecar guards reject
wrong links/terminals/order/depth, builtin/base/other asserted heads, attributes,
arguments, imported provenance, recovery, extra items, collapsed provenance,
and builtin-set output corruption. Five shared trace backlinks plus one
dedicated row protect active runner 133. This task
does not credit declaration or attribute acceptance, broader terms/formulas,
child graphs, truth/facts, closure/order, theorem/proof/CoreIr/ControlFlowIr/VC,
deeper/other asserted-head chains, or general chain semantics. No module layout
update is required.
Task 186 adds only the two-edge set-terminal same-outer-mode asserted-head
slice. The exact source contains three ordered definition blocks with `mode
BaseTwoEdgeModeAssertedHeadDef: BaseTwoEdgeModeAssertedHead is set;`, `mode
MiddleTwoEdgeModeAssertedHeadDef: MiddleTwoEdgeModeAssertedHead is
BaseTwoEdgeModeAssertedHead;`, and `mode OuterTwoEdgeModeAssertedHeadDef:
OuterTwoEdgeModeAssertedHead is MiddleTwoEdgeModeAssertedHead;`, one outer-mode
reserve, and only `TwoEdgeLocalModeAssertedHeadPayloadBoundary: x is
OuterTwoEdgeModeAssertedHead;`. The producer retains distinct raw reserve-
subject and formula-side asserted type-expression inputs with separate sites/
ranges and the same resolved outer-mode symbol. Three real AST-derived
expansions must normalize all three known type entries to one builtin-set
identity canonically anchored at the `BaseTwoEdgeModeAssertedHead` definition
RHS. The prepared consumer resolves ordinal 1 to `BindingId(0)`, records one
`Inferred` variable and one fact/deferred-free normalized-reflexive `Checked`
formula, and invokes neither reachability, widening, nor `qua`. Exact, near-
miss, corruption, route-order, and real frontend/resolver-sidecar guards must
reject each missing expansion, wrong links/terminal/order/depth, duplicates,
forward/recovered/contextual/parameterized/argument-bearing/attributed
definitions, direct/one-edge/deeper/object-terminal shapes, non-exact reserves/
formulas, wrong subjects, builtin/base/middle/other/attributed/argument-bearing
asserted heads, imported or ambiguous provenance, recovery, extra items,
collapsed provenance, and builtin-object output corruption. Five shared trace
backlinks plus one dedicated row protect active runner 134. This task
does not credit object-terminal/deeper/imported asserted heads, declaration or
attribute acceptance, broader terms/formulas/child graphs, truth/facts,
closure/order, theorem/proof/CoreIr/ControlFlowIr/VC, or general chain
semantics. No module layout update is required.
Task 187 adds only the two-edge object-terminal same-outer-mode asserted-head
slice. The exact source has three ordered definitions `mode
BaseTwoEdgeObjectModeAssertedHeadDef: BaseTwoEdgeObjectModeAssertedHead is
object;`, `mode MiddleTwoEdgeObjectModeAssertedHeadDef:
MiddleTwoEdgeObjectModeAssertedHead is BaseTwoEdgeObjectModeAssertedHead;`, and
`mode OuterTwoEdgeObjectModeAssertedHeadDef: OuterTwoEdgeObjectModeAssertedHead
is MiddleTwoEdgeObjectModeAssertedHead;`, one outer-mode reserve, and only
`TwoEdgeLocalObjectModeAssertedHeadPayloadBoundary: x is
OuterTwoEdgeObjectModeAssertedHead;`. The producer retains distinct raw subject
and asserted type-expression sites/ranges for the same local outer symbol.
Three real AST-derived expansions normalize all three known entries to one
builtin-object identity canonically anchored at the base definition RHS. The
consumer resolves ordinal 1 to `BindingId(0)`, records one `Inferred` variable
and one fact/deferred-free normalized-reflexive `Checked` assertion, and has no
expected constraints, reachability, widening, `qua`, or object/set coercion.
Exact, near-miss, corruption, route-order, and real frontend/resolver-sidecar
guards reject missing/wrong/duplicate/reordered/forward/recovered/contextual/
parameterized/argument-bearing/attributed links or wrong labels, set-terminal/
direct/one-edge/deeper shapes, builtin/base/middle/other asserted heads plus
attributed/argument-bearing formula-side asserted heads, imported Base/Middle/
Outer and imported/ambiguous asserted provenance, extra/collapsed provenance,
and `BuiltinSet` output corruption. Five shared backlinks plus one dedicated
trace row protect active runner 135. Positive imported semantics,
declaration/attribute acceptance, broader terms/formulas/child graphs, truth/
facts, implicit closure/order, theorem acceptance, proof/CoreIr/ControlFlowIr/
VC, deeper asserted heads, and general
chain semantics remain uncredited. Step 5 stays active; Steps 6/7 stay deferred.
No module layout update is required.

Task 188 adds only the exact builtin-object
reserved-variable equality source `reserve x for object; theorem
ReservedObjectVariableEqualityPayloadBoundary: x = x;`. The production route
must reuse the real source reserve handoff and the existing reserved-variable
binary-formula checker builder, resolve the two source-order uses at ordinals 1
and 2 to `BindingId(0)`, and retain four distinct result/expected role sites
whose type inputs all preserve the single written `object` range. The checker
output must contain one canonical known builtin-object identity anchored at
that written reserve type, two `Inferred` variable terms, two ordered operand-
owned expected constraints, and one fact/deferred-free `Checked` equality.
Exact/near-miss tests must reject another label, operand, operator, status/
recovery/extra item, multiple bindings or reserve items, `set`, mode,
structure, attributed, or argument-bearing reserve heads. Task-local negative
probes must reject binding/ordinal drift, `BuiltinSet` head corruption,
collapsed role sites, wrong source projection, and a missing expected input;
positive count/status/constraint/canonical-source assertions plus the shared
formula-output validator must pin the immutable checker output. A real
frontend/resolver sidecar must guard the active fixture. This is type and well-
formedness checking only: object/set coercion, non-reflexive or general object
equality, truth/facts, implicit closure/order, theorem acceptance, proof
execution, and CoreIr/ControlFlowIr/VC/proof payloads remain deferred.

Task 189 adds only the exact builtin-object reserved-variable type assertion
`reserve x for object; theorem
ReservedObjectVariableTypeAssertionPayloadBoundary: x is object;`. The
production route must reuse the real source reserve handoff and the existing
reserved-variable type-assertion builder, resolve the subject at source-order
ordinal 1 to `BindingId(0)`, and retain the reserve-derived subject result and
formula-side asserted builtin `object` as distinct sites and source ranges.
Both raw inputs must be argument/attribute-free `BuiltinObject` values and
normalize to one known builtin-object identity canonically anchored at the
written reserve type. The immutable checker result must contain one `Inferred`
variable, three known type entries, one known normalized type, zero expected
constraints/candidates/facts/diagnostics/deferred reasons, and one `Checked`
`TypeAssertion`. Exact/near-miss tests must reject another label or subject,
negation, status/recovery/extra items, multiple bindings or reserves, and
`set`, mode, structure, attributed, argument-bearing, imported, or ambiguous
reserve and asserted heads. Task-local corruption probes must reject binding/
ordinal drift, `BuiltinSet` substitution on either raw input, collapsed or
wrong source/site provenance; positive count/status/constraint/canonical-source
assertions plus the shared type-assertion output validator must pin the
immutable checker tables. A real frontend/resolver sidecar must guard the
active fixture. This is normalized-reflexive type/well-formedness checking only:
general reachability/widening/`qua`, object/set coercion, truth/facts, implicit
closure/order, theorem acceptance, proof execution, and CoreIr/ControlFlowIr/
VC/proof payloads remain deferred. No checker source or module-layout change is
required.

Task 190 adds only the exact builtin-object reserved-variable inequality
`reserve x for object; theorem
ReservedObjectVariableInequalityPayloadBoundary: x <> x;`. The production
route must reuse the real source reserve handoff and the existing reserved-
variable binary-formula builder, resolve both source-order uses at ordinals 1
and 2 to `BindingId(0)`, and retain four distinct result/expected role sites
whose raw type inputs preserve the single written `object` range. All raw
inputs must be argument/attribute-free `BuiltinObject` values and normalize to
one known builtin-object identity canonically anchored at the written reserve
type. The immutable checker result must contain two `Inferred` variables, six
known type entries, one known normalized type, two ordered operand-owned
expected constraints, zero candidates/facts/diagnostics/deferred reasons, and
one pre-desugaring `Checked` `Inequality`. Exact/near-miss tests must reject
another label, operand, operator, status/recovery/extra item, multiple bindings
or reserves, and `set`, mode, structure, attributed, argument-bearing,
imported, or ambiguous reserve heads. Task-local corruption probes must reject
binding/ordinal drift, `BuiltinSet` substitution, collapsed roles, wrong source
projection, and a missing expected input; positive count/status/constraint/
canonical-source assertions plus the shared binary-formula output validator
must pin immutable checker tables. A real frontend/resolver sidecar must guard
the active fixture. This is type/well-formedness checking only: inequality
desugaring/equality truth, object/set coercion, facts, implicit closure/order,
theorem acceptance, proof execution, and CoreIr/ControlFlowIr/VC/proof payloads
remain deferred. No checker source or module-layout change was required.

Task 191 adds only the exact distinct-binding shared-builtin-object
equality `reserve x, y for object; theorem
DistinctReservedObjectVariableEqualityPayloadBoundary: x = y;`. The
production route must compose the real one-item/two-binding shared-range
reserve handoff with the existing builtin-object binary-formula consumer,
resolve source-order uses at ordinals 2 and 3 to `BindingId(0)` and
`BindingId(1)`, and retain four distinct result/expected role sites whose raw
type inputs preserve the one shared written `object` range. All four raw
inputs must be argument/attribute-free `BuiltinObject` values and normalize to
one known builtin-object identity canonically anchored at the reserve range.
The immutable checker result must contain two `Inferred` variables, six known
type entries, one known normalized type, two ordered operand-owned expected
constraints, zero candidates/facts/diagnostics/deferred reasons, and one
`Checked` `Equality`. Exact/near-miss tests must reject another label, reversed,
same, or unknown operands, another operator, status/recovery/extra items,
single/extra/separate reserve bindings, and `set`, mode, structure, attributed,
argument-bearing, imported, or ambiguous reserve heads. Task-local corruption
probes must reject collapsed binding identity, ordinal drift, `BuiltinSet`
substitution, collapsed roles, wrong shared source projection, or a missing
expected input; positive count/status/constraint/canonical-source assertions
plus the shared binary-formula output validator must pin the immutable checker
tables. A real frontend/resolver sidecar must guard the active fixture. This is
type/well-formedness checking only: equality truth, object/set coercion, facts,
implicit closure/order, theorem acceptance, proof execution, and CoreIr/
ControlFlowIr/VC/proof payloads remain deferred. No checker source or module-
layout change was required.

Task 192 is limited to the exact distinct-binding shared-builtin-object
inequality `reserve x, y for object; theorem
DistinctReservedObjectVariableInequalityPayloadBoundary: x <> y;`. The
production route must compose the real one-item/two-binding shared-range
builtin-object reserve handoff with the existing pre-desugaring inequality
consumer, resolve source-order uses at ordinals 2 and 3 to `BindingId(0)` and
`BindingId(1)`, and retain four distinct result/expected role sites whose raw
type inputs preserve the one shared written `object` range. All four raw
inputs must be argument/attribute-free `BuiltinObject` values and normalize to
one known builtin-object identity canonically anchored at the reserve range.
The immutable checker result must contain two `Inferred` variables, six known
type entries, one known normalized type, two ordered operand-owned expected
constraints, zero candidates/facts/diagnostics/deferred reasons, and one
`Checked` `Inequality`. Exact/near-miss tests must reject another label,
reversed, same, isolated-left, or unknown operands, another operator, status/
recovery/extra items, single/extra/separate reserve bindings, and `set`, mode,
structure, attributed, argument-bearing, imported, or ambiguous reserve heads.
Task-local corruption probes must reject collapsed binding identity, ordinal
drift, `BuiltinSet` substitution, collapsed roles, wrong shared source
projection, or a missing expected input; positive count/status/constraint/
canonical-source assertions plus the shared binary-formula output validator
must pin the immutable checker tables. A real frontend/resolver sidecar must
guard the active fixture. This is type/well-formedness checking only:
inequality desugaring/equality truth, object/set coercion, facts, implicit
closure/order, theorem acceptance, proof execution, and CoreIr/ControlFlowIr/
VC/proof payloads remain deferred. No checker source or module-layout change
was required.

Task 193 is limited to the exact multiple-reserve-declaration builtin-object
equality `reserve x for object; reserve y for object; theorem
MultipleObjectReserveDeclarationEqualityPayloadBoundary: x = y;`. The
production route composes Task 124's real two-item/two-binding/distinct-
written-range reserve handoff with the builtin-object equality consumer,
resolves source-order uses at ordinals 2 and 3 to `BindingId(0)` and
`BindingId(1)`, and retains four distinct result/expected role sites whose raw
type inputs preserve the two binding-owned written `object` ranges. All four
raw inputs are argument/attribute-free `BuiltinObject` values and normalize
to one known builtin-object identity canonically anchored at the earlier `x`
reserve range. The immutable checker result contains two `Inferred`
variables, six known type entries, one known normalized type, two ordered
operand-owned expected constraints, zero candidates/facts/diagnostics/
deferred reasons, and one `Checked` `Equality`. Exact and near-miss tests
reject wrong labels, reversed/same/isolated-unknown operands, other operators,
status/recovery/extra theorems, shared/reordered/mixed/extra reserve items,
numeral operands, and attributed, argument-bearing, local/imported/ambiguous
mode or structure heads. Corruption probes reject binding/ordinal/range/role/
head/raw-source/canonical-source/expected-input or module drift, while
positive checker-table and canonical-source assertions plus a real frontend/
resolver sidecar guard the active fixture. This is type/well-formedness
checking only: equality truth, object/set coercion, facts, implicit closure/
order, theorem acceptance, proof execution, CoreIr/ControlFlowIr/VC/proof
payloads, shared-range shapes, and broader multiple-reserve object shapes
remain deferred. No checker source or module-layout change was required.

Task 194 is limited to the exact multiple-reserve-declaration builtin-object
inequality `reserve x for object; reserve y for object; theorem
MultipleObjectReserveDeclarationInequalityPayloadBoundary: x <> y;`. The
production route composes Task 193's real ordered two-item/two-binding/distinct-
written-object-range handoff with the pre-desugaring builtin-object inequality
consumer. It resolves source-order uses at ordinals 2 and 3 to `BindingId(0)`
and `BindingId(1)` and retains four distinct raw result/expected role sites
whose type inputs preserve the two binding-owned written `object` ranges. All
four raw inputs are argument/attribute-free `BuiltinObject` values and
normalize to one known builtin-object identity canonically anchored at the
earlier `x` reserve range. The immutable checker result contains two
`Inferred` variables, six known type entries, one known normalized type, two
operand-owned ordered expected constraints, zero candidates/facts/diagnostics/
deferred reasons, and one pre-desugaring `Checked` `Inequality`. Exact and
near-miss tests reject wrong labels, reversed/same/isolated-unknown operands,
other operators, status/recovery/extra theorems, shared/reordered/mixed/extra
reserve items, numeral operands, and attributed, argument-bearing, local/
imported/ambiguous mode or structure heads. Corruption probes reject binding/
ordinal/range/role/head/raw-source/canonical-source/expected-input or module
drift, while positive checker-table assertions, route isolation, and a real
frontend/resolver sidecar guard the active fixture. This is type/well-
formedness checking only: inequality desugaring/equality truth, object/set
coercion, facts, implicit closure/order, theorem acceptance, proof execution,
CoreIr/ControlFlowIr/VC/proof payloads, shared-range shapes, and broader
multiple-reserve object shapes remain deferred. No checker source or module-
layout change was required.

Task 195 is limited to the exact three-edge set-terminal same-outer-mode
asserted-head source with four ordered definitions `Outer -> Middle -> Inner ->
Base -> set`, one reserve of `OuterThreeEdgeModeAssertedHead`, and
`ThreeEdgeLocalModeAssertedHeadPayloadBoundary: x is
OuterThreeEdgeModeAssertedHead;`. The production route composes Task 73's real
four-expansion AST handoff with Task 186's same-symbol formula-side asserted-
head consumer. It resolves ordinal 1 to `BindingId(0)`, preserves independent
raw reserve-subject and formula asserted-type sites/ranges for the outer
symbol, and consumes exactly four local bare argument/attribute/context/
recovery-free expansions. Three known type entries normalize to one
`BuiltinSet` identity canonically anchored at the base definition RHS. The
immutable result contains one `Inferred` variable, zero expected constraints,
zero candidates/facts/diagnostics/deferred reasons, and one normalized-
reflexive `Checked` `TypeAssertion`. Exact structural and provenance guards
reject shorter, deeper, object-terminal, malformed, unrelated-local, imported,
and ambiguous asserted-head shapes; independent corruption probes, positive
output checks, route isolation, and a real frontend/resolver sidecar guard
active runner 143. This does not establish mode declaration acceptance,
reachability/widening/`qua`, assertion truth or facts, implicit closure/order,
theorem acceptance, broader term/formula/child-graph semantics, proof/CoreIr/
ControlFlowIr/VC, or general chain semantics. No checker source or module-layout
change was required.

Task 196 is limited to the exact three-edge object-terminal same-outer-mode
asserted-head source with four ordered definitions `Outer -> Middle -> Inner ->
Base -> object`, one reserve of `OuterThreeEdgeObjectModeAssertedHead`, and
`ThreeEdgeLocalObjectModeAssertedHeadPayloadBoundary: x is
OuterThreeEdgeObjectModeAssertedHead;`. The production route composes Tasks
73/151's real four-expansion object-terminal AST handoff with Task 187's same-
symbol formula-side asserted-head consumer. It resolves ordinal 1 to
`BindingId(0)`, preserves independent raw reserve-subject and formula asserted-
type sites/ranges for the outer symbol, and consumes exactly four local bare
argument/attribute/context/recovery-free expansions. Three known type entries
normalize to one `BuiltinObject` identity canonically anchored at the base
definition RHS. The immutable result contains one `Inferred` variable, zero
expected constraints, zero candidates/facts/diagnostics/deferred reasons, and
one normalized-reflexive `Checked` `TypeAssertion`, with no object/set
coercion. Exact structural and provenance guards reject shorter, deeper, set-
terminal, malformed, unrelated-local, imported, and ambiguous asserted-head
shapes; independent `BuiltinSet`/canonical-source corruption probes, positive
output checks, route isolation, and a real frontend/resolver sidecar guard
active runner 144. This does not establish mode declaration acceptance,
reachability/widening/`qua`, assertion truth or facts, implicit closure/order,
theorem acceptance, broader term/formula/child-graph semantics, proof/CoreIr/
ControlFlowIr/VC, or general chain semantics. No checker source or module-layout
change was required.

Task 197 is limited to the exact four-edge set-terminal same-outermost-mode
asserted-head source with five ordered definitions `TooDeep -> Outer -> Middle
-> Inner -> Base -> set`, one reserve of `TooDeepFourEdgeModeAssertedHead`, and
`FourEdgeLocalModeAssertedHeadPayloadBoundary: x is
TooDeepFourEdgeModeAssertedHead;`. The production route composes Tasks 74/152's
real five-expansion AST handoff with Tasks 186/195's same-symbol formula-side
asserted-head consumer. It resolves ordinal 1 to `BindingId(0)`, preserves
independent raw reserve-subject and formula asserted-type sites/ranges for the
outermost symbol, and consumes exactly five local bare argument/attribute/
context/recovery-free expansions. Three known type entries normalize to one
`BuiltinSet` identity canonically anchored at the base definition RHS. The
immutable result contains one `Inferred` variable, zero expected constraints,
zero candidates/facts/diagnostics/deferred reasons, and one normalized-
reflexive `Checked` `TypeAssertion`. Exact structural and provenance guards
reject shorter, deeper, reordered, object-terminal, malformed, unrelated-
local, imported, and ambiguous asserted-head shapes; independent
`BuiltinObject`/canonical-source corruption probes, positive output checks,
route isolation, and a real frontend/resolver sidecar guard active runner 145.
This does not establish mode declaration acceptance, reachability/widening/
`qua`, assertion truth or facts, implicit closure/order, theorem acceptance,
broader term/formula/child-graph semantics, proof/CoreIr/ControlFlowIr/VC, or
general chain semantics. No checker source or module-layout change was
required.

Task 198 is limited to the exact four-edge object-terminal same-outermost-mode
asserted-head source with five ordered definitions `TooDeep -> Outer -> Middle
-> Inner -> Base -> object`, one reserve of
`TooDeepFourEdgeObjectModeAssertedHead`, and
`FourEdgeLocalObjectModeAssertedHeadPayloadBoundary: x is
TooDeepFourEdgeObjectModeAssertedHead;`. The production route composes Tasks
74/153's real five-expansion AST handoff with Tasks 187/196's same-symbol
formula-side asserted-head consumer. It resolves ordinal 1 to `BindingId(0)`,
preserves independent raw reserve-subject and formula asserted-type sites and
ranges for the outermost symbol, and consumes exactly five local bare argument/
attribute/context/recovery-free expansions. Three known type entries normalize
to one `BuiltinObject` identity canonically anchored at the base definition
RHS. The immutable result contains one `Inferred` variable, zero expected
constraints, zero candidates/facts/diagnostics/deferred reasons, and one
normalized-reflexive `Checked` `TypeAssertion`, without object/set coercion.
Exact structural and provenance guards reject shorter, deeper, full-reordered,
set-terminal, malformed, unrelated-local, imported, and ambiguous asserted-
head shapes; independent `BuiltinSet`/canonical-source corruption probes,
positive output checks, route isolation, and a real frontend/resolver sidecar
guard active runner 146. This does not establish mode declaration acceptance,
reachability/widening/`qua`, assertion truth or facts, implicit closure/order,
theorem acceptance, broader term/formula/child-graph semantics, proof/CoreIr/
ControlFlowIr/VC, or general chain semantics. No checker source or module-
layout change was required.

Task 199 is limited to the exact seven-expansion set-terminal same-`ChainMode6`
asserted-head source with the existing ordered definitions `ChainMode6 ->
ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2 -> ChainMode1 -> BaseMode
-> set`, one reserve of `ChainMode6`, and
`LongLocalModeAssertedHeadPayloadBoundary: x is ChainMode6;`. The production
route composes Tasks 74/175's real seven-expansion AST handoff with Tasks 186/
195/197's same-symbol formula-side asserted-head consumer. It resolves ordinal
1 to `BindingId(0)`, preserves independent raw reserve-subject and formula
asserted-type sites/ranges for the same symbol, and consumes exactly seven
local bare argument/attribute/context/recovery-free expansions. Three known
type entries normalize to one `BuiltinSet` identity canonically anchored at
the `BaseModeDef` RHS. The immutable result contains one `Inferred` variable,
zero expected constraints/candidates/facts/diagnostics/deferred reasons, and
one normalized-reflexive `Checked` `TypeAssertion`. Full-reverse, connected-
eighth-edge, structural/provenance, mutable-corruption, positive-output, route-
isolation, and real frontend/resolver-sidecar guards protect active runner 147.
This does not establish mode declaration acceptance, reachability/widening/
`qua`, assertion truth or facts, implicit closure/order, theorem acceptance,
broader term/formula/child-graph semantics, proof/CoreIr/ControlFlowIr/VC, or
general unbounded chain semantics. No checker source or module-layout change
was required.

Task 200 is limited to the exact seven-expansion object-terminal same-
`ChainObjectMode6` asserted-head source with the existing ordered definitions
`ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3
-> ChainObjectMode2 -> ChainObjectMode1 -> BaseObjectMode -> object`, one
reserve of `ChainObjectMode6`, and
`LongLocalObjectModeAssertedHeadPayloadBoundary: x is ChainObjectMode6;`. The
production route composes Tasks 74/179's real seven-expansion AST handoff with
Tasks 187/196/198's same-symbol formula-side asserted-head consumer and Task
199's depth-matched set-terminal sibling. It resolves ordinal 1 to
`BindingId(0)`, preserves independent raw reserve-subject and formula asserted-
type sites/ranges for the same symbol, and consumes exactly seven local bare
argument/attribute/context/recovery-free expansions. Three known type entries
normalize to one `BuiltinObject` identity canonically anchored at the
`BaseObjectModeDef` RHS. The immutable result contains one `Inferred` variable,
zero expected constraints/candidates/facts/diagnostics/deferred reasons, and
one normalized-reflexive `Checked` `TypeAssertion` without object/set coercion.
Full-reverse, connected-eighth-edge, structural/provenance, mutable-corruption,
positive-output, route-isolation, and real frontend/resolver-sidecar guards
protect active runner 148. This does not establish mode declaration acceptance,
reachability/widening/`qua`, assertion truth or facts, implicit closure/order,
theorem acceptance, broader term/formula/child-graph semantics, proof/CoreIr/
ControlFlowIr/VC, or general unbounded chain semantics. No checker source or
module-layout change was required.

Task 120 extends that real identifier-term seam only for the exact source
`reserve x for set; theorem ReservedVariableMembershipPayloadBoundary: x in x;`.
The same source-range event ordering derives distinct lookup ordinals 1 and 2,
and two independent `BindingEnv::lookup` calls resolve both identifier terms to
the written reserve binding. The shared producer projects builtin `set` to two
result roles and, following the existing checker membership contract, one
expected-type role owned by the right operand. Production validation requires
two `Inferred` variable terms, one `Checked` `FormulaKind::Membership`, exactly
that single right expected-type constraint, the three exact role owners with
source range/spelling/head intact, and empty candidate/fact/deferred/diagnostic
output. Any matched-source construction or invariant failure reports
`type_elaboration.checker.reserved_variable_membership.invalid_payload`.
`Checked` remains type/well-formedness only: task 120 does not record membership
truth/facts, materialize implicit closure, accept the theorem, activate
`formula_statement`, or produce proof, CoreIr, ControlFlowIr, or VC payloads.
Non-exact labels, operators, operands, reserve shapes, item counts/order,
recovery/status tokens, and numeral operands remain on the extraction gap.
Task 121 adds the exact sibling
`reserve x for set; theorem ReservedVariableInequalityPayloadBoundary: x <> x;`.
The shared producer supplies two independently resolved known-`set` variables,
two result roles, and two expected roles linked to the checker outputs. One
fact-free `Checked` `FormulaKind::Inequality` records pre-desugaring
type/well-formedness only. Construction/invariant drift reports
`type_elaboration.checker.reserved_variable_inequality.invalid_payload`, and a
real frontend/resolver active-sidecar test guards the payload. The source of the
two-expected-type contract is checker-owned API coverage plus task 119's real
role producer; task 107 remains the partial numeral bridge without expected
types. Task 121 does not implement `not equality` desugaring, truth/facts,
implicit closure, theorem acceptance, proof, CoreIr, ControlFlowIr, or VC.
Task 109 supersedes the exact builtin `set` portion of task 102:
`theorem BuiltinTypeAssertionPayloadBoundary: 1 is set;` reaches parser and
resolver execution with a Chapter 13 numeral term and the Chapter 14 builtin
type-assertion form, then passes source-derived checker `TermInput`,
`FormulaInput`, and asserted builtin `set` `TypeExpressionInput` payloads before
failing on missing numeric type payloads and partial formula checking. Broader
asserted type payload extraction, term inference, type-assertion semantic
checking, formula checking beyond the partial-term diagnostic, recorded facts,
theorem acceptance, the dedicated `formula_statement` runner, CoreIr,
ControlFlowIr, VC, and proof payloads are still absent.
Task 122 combines that formula-side asserted-type producer with task 119's real
reserved-variable producer for the exact source
`reserve x for set; theorem ReservedVariableTypeAssertionPayloadBoundary: x is set;`.
It also repairs the checker-owned type-assertion admissibility gate: exactly one
ready subject and one normalized asserted type are required, semantic normalized
identity preserves `Checked`, and a known non-identical pair becomes `Partial`
with `FormulaDeferredReason::MissingTypeAssertionReachabilityPayload` and
`checker.formula.external.type_assertion_reachability_payload` instead of
inventing widening evidence. Missing asserted payload and invalid subject arity
use `checker.formula.missing_asserted_type` (`Partial`) and
`checker.formula.type_assertion.subject_arity` (`Error`) respectively. The
source runner independently retains the reserve-derived subject result input
and formula-node-derived asserted input before normalization, validates their
distinct source anchors and empty arguments/attributes, and then requires the
checker to link both to the same reflexive builtin-`set` semantic id. It records
one `Inferred` variable and one fact-free `Checked` type assertion. Task 109's
numeric subject remains partial with its exact existing two diagnostics.
General reachability/widening/`qua`, broader asserted types or attributes,
truth/facts, implicit closure, theorem acceptance, `formula_statement`, proof,
CoreIr, ControlFlowIr, and VC remain deferred.
Task 113 supersedes task 103 for the exact positive imported attribute
assertion variant of that same term/formula boundary:
`import parser.type_fixtures; theorem ImportedAttributeAssertionPayloadBoundary: 1 is empty;`
reaches parser and resolver execution with a Chapter 13 numeral term, the
documented imported `parser.type_fixtures` `empty` attribute, and the Chapter
14 attribute-assertion form, then validates imported `empty` provenance and
passes source-derived checker `TermInput` and `FormulaInput` payloads before
failing on missing numeric type payloads, missing formula/attribute semantic
payload, and partial formula checking. This does not credit imported module AST
extraction, imported attribute assertion attribute-chain semantic payload
extraction, checker `AttributeInput` payload extraction for theorem formulas,
term inference, attribute admissibility/semantic checking, formula checking,
recorded facts, theorem acceptance, the dedicated `formula_statement` runner,
CoreIr, ControlFlowIr, VC, or proof payloads.
Task 114 supersedes task 104 for the exact attribute-level `non empty`
imported attribute assertion variant of that same term/formula boundary:
`import parser.type_fixtures; theorem ImportedNonEmptyAttributeAssertionPayloadBoundary: 1 is non empty;`
reaches parser and resolver execution with a Chapter 13 numeral term, the
documented imported `parser.type_fixtures` `empty` attribute, Chapter 6
attribute negation/composition, and the Chapter 14 attribute-assertion form,
then validates the direct `non` surface and imported `empty` provenance and
passes source-derived checker `TermInput` and `FormulaInput` payloads before
failing closed on missing numeric type payload, missing formula/attribute
semantic payload, and partial formula checking. This does not credit imported
module AST extraction, negated attribute-chain semantic payload extraction,
checker `AttributeInput` payload extraction for theorem formulas, term
inference, negated attribute admissibility/semantic checking, formula checking,
recorded facts, theorem acceptance, the dedicated `formula_statement` runner,
CoreIr, ControlFlowIr, VC, or proof payloads.
Task 111 supersedes task 105 only for the exact set-enumeration theorem bridge:
`theorem SetEnumerationPayloadBoundary: {1, 2} = {1, 2};` reaches parser and
resolver execution with Chapter 13 set-enumeration term operands and Chapter 14
builtin equality, then passes real source-derived checker payloads for four
numeral item terms, two set-enumeration terms, and the equality formula before
failing closed on missing numeric type payloads, missing set-enumeration
result-type payloads, and partial formula checking. This does not claim
broader set-enumeration term extraction, term inference, equality/formula
checking, recorded facts, theorem acceptance, the dedicated `formula_statement`
runner, CoreIr, ControlFlowIr, VC, or proof payloads. Sethood is not a missing
set-enumeration payload: Chapter 13 assigns that requirement only to generator
domains of set comprehensions.
Task 112 supersedes task 99 only for the exact connective/quantifier theorem
formula bridge:
`theorem FormulaConnectiveQuantifierPayloadBoundary: contradiction implies for x being set holds not contradiction;`
reaches parser and resolver execution through the Chapter 14 implication,
universal-quantifier, and negation surfaces, then passes real source-derived
checker `FormulaInput` shells for the implication, quantified formula, and
negation. The checker must fail closed with
`FormulaDeferredReason::MissingFormulaPayload` for the implication and negation
shells and `FormulaDeferredReason::MissingQuantifierPayload` for the quantified
shell because child-formula graph payloads, quantifier binder/context payloads,
formula checking, recorded facts, theorem acceptance, the dedicated
`formula_statement` runner, CoreIr, ControlFlowIr, VC, and proof payloads are
still absent. Task 117 extends only this exact source by additionally passing
both source-derived `contradiction` constant sites/ranges as
`FormulaKind::Contradiction` checker payloads before the same missing formula
payload diagnostic. This does not credit formula constant semantic truth values,
broader formula extraction, or any accepted formula fact.
Task 88 records the matching proof-block boundary: a theorem such as
`theorem ProofSkeletonPayloadBoundary: thesis proof thus thesis; end;` reaches
parser and resolver execution with a Chapter 16 proof block and Chapter 15
conclusion statement, then stays on
`type_elaboration.external_dependency.ast_payload_extraction` because real proof
skeleton payload extraction, local proof context, formula payload extraction,
recorded facts, theorem acceptance, the dedicated `formula_statement` runner,
CoreIr, ControlFlowIr, VC, and proof payloads are still absent.
Task 89 records the statement-level proof-justification boundary: a theorem
proof containing a labeled `A: thesis proof ... end;` statement and a final
`thus thesis proof ... end;` conclusion reaches parser and resolver execution,
then stays on `type_elaboration.external_dependency.ast_payload_extraction`
because real statement proof payload extraction, nested proof skeleton payloads,
local proof context, formula payload extraction, label-reference semantic
checking, recorded facts, theorem acceptance, the dedicated
`formula_statement` runner, CoreIr, ControlFlowIr, VC, and proof payloads are
still absent.
Task 90 records the predicate/functor definition boundary: a definition block
with `pred DefinitionPredicatePayloadBoundary: x boundary_rel y means thesis;`
and `func DefinitionFunctorPayloadBoundary: boundary_func x -> set equals x;`
reaches parser and resolver execution, then stays on
`type_elaboration.external_dependency.ast_payload_extraction` because real
predicate/functor definition declaration payload extraction, definition-local
context, definiens formula/term payloads, overload payloads, recorded facts,
the dedicated `formula_statement` runner, CoreIr, ControlFlowIr, VC, and proof
payloads are still absent.
Task 91 records the attribute definition boundary: a definition block with
`attr AttributePayloadBoundary: x is marked means thesis;` reaches parser and
resolver execution, then stays on
`type_elaboration.external_dependency.ast_payload_extraction` because real
attribute definition declaration payload extraction, definition-local context,
formula-definiens payloads, attributed-type evidence, recorded facts, the
dedicated `formula_statement` runner, CoreIr, ControlFlowIr, VC, and proof
payloads are still absent.
Task 92 records the mode/structure definition boundary: a definition block
with `struct DefinitionStructPayloadBoundary where ... end;` and
`mode DefinitionModePayloadBoundaryDef: DefinitionModePayloadBoundary is set;`
reaches parser and resolver execution, then stays on
`type_elaboration.external_dependency.ast_payload_extraction` because real
mode/structure definition declaration payload extraction, mode expansion,
structure base-shape/constructor/selector evidence, definition-local context,
recorded facts, the dedicated `formula_statement` runner, CoreIr, ControlFlowIr,
VC, and proof payloads are still absent.
Task 93 records the proof-local declaration statement boundary: a theorem proof
with `let`, `given`, `consider`, `set`, and `reconsider` statements reaches
parser and resolver execution, then stays on
`type_elaboration.external_dependency.ast_payload_extraction` because real
proof-local declaration payload extraction, local proof context, formula and
term payloads, RHS term inference, reconsider coercion/obligation evidence,
recorded facts, the dedicated `formula_statement` runner, CoreIr, ControlFlowIr,
VC, and proof payloads are still absent.
Task 94 records the proof-local inline definition boundary: a theorem proof
with `deffunc` and `defpred` statements reaches parser and resolver execution,
then stays on `type_elaboration.external_dependency.ast_payload_extraction`
because real inline definition formal/body payload extraction, local
abbreviation expansion, term and formula body payloads, guard evidence,
recorded facts, theorem acceptance, the dedicated `formula_statement` runner, CoreIr,
ControlFlowIr, VC, and proof payloads are still absent.
Task 95 records the registration block boundary: a top-level registration
block with existential and conditional clusters reaches parser and resolver
execution, then stays on
`type_elaboration.external_dependency.ast_payload_extraction` because real
registration-item payload extraction, correctness-condition/proof-obligation
payloads, accepted activation/evidence status, cluster/reduction semantics,
recorded facts, the dedicated `formula_statement` or `advanced_semantics`
runners, CoreIr, ControlFlowIr, VC, and proof payloads are still absent. This
does not credit Chapter 17 semantic cluster/reduction rows.
Task 96 records the redefinition/notation boundary: top-level and
definition-local synonym/antonym aliases plus attribute, predicate, and functor
redefinition declarations reach parser and resolver execution using documented
`parser.type_fixtures` symbols, then stay on
`type_elaboration.external_dependency.ast_payload_extraction` because real
redefinition payload extraction, notation alias relation payloads, redefinition
target inference, coherence proof-obligation payloads, overload candidate
payloads, recorded facts, the dedicated `formula_statement` or
`advanced_semantics` runners, CoreIr, ControlFlowIr, VC, and proof payloads are
still absent. This does not credit Chapter 11 alias semantic resolution or
Chapter 19 overload/redefinition semantics.
Task 82 promotes only the imported-mode provenance portion of task 79: a
reserve head such as `TypeCaseMode` from the documented
`parser.type_fixtures` import summary may be passed as a checker-owned
`TypeHeadInput::Symbol` when the visible resolver symbol has
`SymbolKind::Mode` and an `ImportedSource` contribution. The runner must still
withhold `ModeExpansion` payloads because no real imported mode definition or
module-summary expansion payload is available, so the active case reaches
`checker.type.external.mode_expansion_payload` instead of the generic AST
payload extraction gap. This does not claim imported module AST extraction,
arity checking, positive imported mode elaboration, imported structures,
imported attributes, CoreIr, ControlFlowIr, VC, or proof payloads.
Task 57 additionally permits a bare same-module
no-argument local mode expansion whose RHS is a same-module local structure
head with no type arguments. The real `ModeExpansion` is consumed, so the case
must not report the missing mode-expansion payload diagnostic; however, the
expanded structure radix still fails closed with
`checker.declaration.deferred.evidence_query` until real
base-shape/constructor-witness evidence extraction exists. Task 62 additionally
permits the same structure-RHS diagnostic path through one bare local-mode
dependency edge: the unique unrecovered same-module no-argument terminal mode
definition `B is LocalStruct` and the unique unrecovered same-module
no-argument chain definition `A is B` must both precede the reserve use, the
unique unrecovered same-module structure definition must precede `B`, both mode
definitions must be free of definition-local context, and the runner must
extract both real `B -> LocalStruct` and `A -> B` expansions from the same
`SurfaceAst`. The expanded chain still fails closed with
`checker.declaration.deferred.evidence_query` until real
base-shape/constructor-witness evidence extraction exists; attributed roots,
attributed/deeper chains, imported or argument-bearing symbols, and contextual
or parameterized definitions remain outside this slice. Task 63 additionally
permits the same attributed-builtin RHS diagnostic path through one bare
local-mode dependency edge: the unique unrecovered same-module no-argument
terminal attributed-builtin mode definition (`B is marked set` or `B is marked object`) and the unique
unrecovered same-module no-argument chain definition `A is B` must both
precede the reserve use, `B` must precede `A`, both mode definitions must be
free of definition-local context, and the runner must extract both real
`B -> marked set` and `A -> B` expansions from the same `SurfaceAst`. The
expanded chain still fails closed with
`checker.declaration.deferred.evidence_query` until real attributed-type
existential evidence extraction exists; attributed roots, attributed/deeper
chains, imported or argument-bearing attributes or modes, and contextual or
parameterized definitions remain outside this slice.

Task 64 permits one attributed-root variant of the task-56 chain: an
attributed local-mode reserve head `marked A` may consume the real one-edge
chain `A -> B -> set` / `object` only when `A` is not also used as a bare
reserve head, `B` is not used as an attributed reserve head, both mode
definitions are unique, unrecovered, same-module, no-argument, and free of
definition-local context, and the source order is `B -> A -> reserve`. The
checker consumes both real expansions and the reserve-head attributes, then
fails closed with `checker.declaration.deferred.evidence_query` until real
attributed-type existential evidence extraction exists; attributed roots whose
one-edge dependency terminates in a local structure RHS remain outside task 64
but are admitted by task 65, and attributed-builtin RHS terminals remain
outside task 64 but are admitted by task 66, while deeper chains, mixed
bare/attributed uses, imports, arguments, contextual or parameterized
definitions, and positive attributed-type acceptance remain outside this
slice.

Task 65 permits the structure-RHS counterpart of the task-64 attributed-root
chain: an attributed local-mode reserve head `marked A` may consume the real
one-edge chain `A -> B -> LocalStruct` only when `A` is not also used as a bare
reserve head, `B` is not used as an attributed reserve head, `B is LocalStruct`
and `A is B` are unique, unrecovered, same-module, no-argument, and free of
definition-local context, the same-module structure definition is unique,
unrecovered, and precedes `B`, and the source order is
`LocalStruct -> B -> A -> reserve`. The checker consumes both real expansions
and the reserve-head attributes, then fails closed with
`checker.declaration.deferred.evidence_query` until real structure
base-shape/constructor-witness evidence and full attributed-type existential
evidence extraction exist; attributed-builtin RHS terminals, deeper chains,
mixed bare/attributed uses, attributed dependencies, imports, arguments,
ambiguous symbols, contextual or parameterized definitions, positive
structure/attributed-type acceptance, CoreIr, ControlFlowIr, VC, and proof
payloads remain outside this slice, except that task 66 separately admits
one-edge attributed-builtin RHS terminals.

Task 66 permits the attributed-builtin-RHS counterpart of the task-64/task-65
attributed-root chains: an attributed local-mode reserve head `marked A` may
consume the real one-edge chain `A -> B -> marked set` or
`A -> B -> marked object` only when `A` is not also used as a bare reserve
head, `B` is not used as an attributed reserve head, both mode definitions are
unique, unrecovered, same-module, no-argument, and free of definition-local
context, RHS attributes resolve to argument-free same-module attribute symbols,
and the source order is `B -> A -> reserve`. The checker consumes both real
expansions, the reserve-head attributes, and the terminal RHS attributes, then
fails closed with `checker.declaration.deferred.evidence_query` until real
full attributed-type existential evidence extraction exists; deeper chains,
mixed bare/attributed uses, attributed dependencies, imports, ambiguous
symbols, attribute or mode arguments, contextual or parameterized definitions,
positive attributed-type acceptance, CoreIr, ControlFlowIr, VC, and proof
payloads remain outside this slice.

Task 67 records the boundary for structure-qualified attribute references in
reserve type expressions. A source expression such as
`LocalStruct.marked LocalStruct` is valid type-expression syntax by Chapters 3
and 6 over a local structure declared by Chapter 5, but the current
checker-owned `AttributeInput` payload carries only the resolved attribute
symbol, polarity, arguments, range, and spelling; it has no structure-qualifier
or attribute-owner provenance. The active runner therefore
must leave structure-qualified attribute references on
`type_elaboration.external_dependency.ast_payload_extraction` instead of
rewriting them to an unqualified same-module attribute payload. This is
diagnostic boundary coverage only: it does not promote a real qualified
attribute payload, does not change the same-module no-argument unqualified
attribute slices, and does not fabricate existential evidence, CoreIr,
ControlFlowIr, VC, or proof payloads.

Task 68 records the boundary for argument-bearing mode heads in reserve type
expressions. Source such as `Element of a` is valid type-expression syntax by
Chapter 3 and can appear in a same-module mode surface, but the current
reserve source bridge admits only argument-free local mode or structure heads
and has no real term/type-argument provenance payload. The active runner
therefore must leave this source family on
`type_elaboration.external_dependency.ast_payload_extraction` before checker
mode expansion, arity matching, or positive type elaboration. This is
diagnostic boundary coverage only: it does not promote mode arguments into
`TypeExpressionInput`, does not fabricate term payloads, and does not promote
CoreIr, ControlFlowIr, VC, or proof payloads.

Task 69 records the matching boundary for argument-bearing structure heads in
reserve type expressions. Source such as `LocalStruct of a` is valid
type-expression syntax by Chapters 3 and 5 and can name a same-module
structure declaration with an `of` parameter surface, but the current reserve
source bridge still admits only argument-free local mode or structure heads and
has no real term/type-argument provenance payload. The active runner therefore
must leave this source family on
`type_elaboration.external_dependency.ast_payload_extraction` before
structure argument payload extraction, arity matching, base-shape or
constructor-witness evidence, or positive structure type elaboration. This is
diagnostic boundary coverage only: it does not promote structure arguments into
`TypeExpressionInput`, does not fabricate term payloads, and does not promote
CoreIr, ControlFlowIr, VC, or proof payloads.

Task 70 records the bracket-form counterpart for local mode heads in reserve
type expressions. Source such as `Family[set]` is valid bracket
type-argument syntax by Chapters 3 and 7 and can appear beside a same-module
bracket-parameter mode declaration, but the current reserve source bridge
still admits only argument-free local mode or structure heads and has no real
bracket `type_arg_list` or `qua`-argument provenance payload. The active runner
therefore must leave this source family on
`type_elaboration.external_dependency.ast_payload_extraction` before bracket
type-argument payload extraction, mode-head resolution, arity matching, mode
expansion, or positive type elaboration. This is diagnostic boundary coverage
only: it does not promote bracket arguments into `TypeExpressionInput`, does
not fabricate `qua` or term payloads, and does not promote CoreIr,
ControlFlowIr, VC, or proof payloads.

Task 71 records the bracket-form counterpart for local structure heads in
reserve type expressions. Source such as `LocalStruct[set]` is valid bracket
type-argument syntax by Chapters 3 and 5 and can appear beside a same-module
bracket-parameter structure declaration, but the current reserve source bridge
still admits only argument-free local mode or structure heads and has no real
bracket `type_arg_list`, `qua`-argument, or structure argument provenance
payload. The active runner therefore must leave this source family on
`type_elaboration.external_dependency.ast_payload_extraction` before bracket
type-argument payload extraction, structure-head resolution, arity matching,
base-shape or constructor-witness evidence, or positive structure type
elaboration. This is diagnostic boundary coverage only: it does not promote
bracket arguments into `TypeExpressionInput`, does not fabricate `qua`, term,
base-shape, or constructor evidence payloads, and does not promote CoreIr,
ControlFlowIr, VC, or proof payloads.

Task 60 additionally
permits that direct structure-RHS expansion for an attributed local-mode
reserve head only when the mode definition is unique, unrecovered, preceding,
no-argument, and free of definition-local context, the structure definition is
unique, unrecovered, same-module, and precedes the mode definition, and the
same mode is not also used as a bare reserve head in the same bridge input.
The expanded attributed structure type fails closed with
`checker.declaration.deferred.evidence_query` until real base-shape/
constructor-witness evidence and full attributed-type existential evidence
exist; mixed bare/attributed uses, dependencies/chains, imported or
argument-bearing symbols, and attributed structure RHSs remain outside this
slice. Task 58 additionally
permits a bare same-module no-argument local mode expansion whose RHS is an
attributed builtin `set` / `object` type. The real `ModeExpansion` is
consumed, so the case must not report the missing mode-expansion payload
diagnostic; however, the expanded attributed type still fails closed with
`checker.declaration.deferred.evidence_query` until real attributed-type
existential evidence extraction exists. Task 61 additionally permits that
direct attributed-builtin RHS expansion for an attributed local-mode reserve
head only when the mode definition is unique, unrecovered, preceding,
no-argument, and free of definition-local context, and the same mode is not
also used as a bare reserve head in the same bridge input. The expanded
attributed type fails closed with
`checker.declaration.deferred.evidence_query` until real attributed-type
existential evidence extraction exists; mixed bare/attributed uses,
dependencies/chains, imported or argument-bearing symbols, structure RHSs, and
attributed structure RHSs remain outside this slice. Task 52 additionally permits
un-attributed reserve type heads that resolve to a unique same-module
`LocalSource` `SymbolKind::Structure` entry with no type arguments. Those
local-structure reserve declarations reach declaration checking and fail
closed with `checker.declaration.deferred.evidence_query` until real
base-shape/constructor-witness evidence extraction exists. Task 53 permits
that local-structure slice to carry same-module source-derived attributes,
which still fail closed with `checker.declaration.deferred.evidence_query`
because Chapter 17 requires existential evidence for the full normalized
attributed type; bare-structure base-shape evidence would not be sufficient for
positive acceptance. The payload must include source/module identity, the
reserve item source range, each binding spelling and declaration range, and
each supported type-expression spelling/range/head plus any supported
same-module attribute symbol/range/polarity and supported same-module
local-mode expansion payloads. The seam
exposes deterministic typed-site ids for the runner to assemble the existing
`TypedAst` / `ResolvedTypedAst` readiness checks for the successful
bare-builtin and supported local-mode expansion slices, but it does not
authorize `mizar-checker` to import
`mizar-syntax`, scan raw syntax, accept non-reserve declarations, invent
imported symbols, fabricate mode expansions or existential/base-shape
evidence, attach imported or argument-bearing source attributes to local mode
heads, accept argument-bearing symbol heads, or claim CoreIr / ControlFlowIr /
VC / proof execution.

Required behavior:

- `let`, definition parameters, quantified variables, `given`, `consider`, and
  `take` binders receive `TypeEntry`s linked to their `BindingId` and
  `TypedSiteRef`;
- reserved variables use explicit default type-site payloads only when that
  payload says the occurrence is not shadowed by a local binding;
- `set` declarations attach an explicit normalized type when supplied, or record
  a deferred diagnostic for right-hand-side inference when that payload is not
  available yet;
- `deffunc` and `defpred` formals are checked as local definition parameters
  when explicit formal payloads are supplied; body checking is deferred to term
  and formula inference;
- `reconsider x as T` updates the type view of an existing binding at the
  current site, while `reconsider y = t as T` introduces a new local binding;
- declarations with attributed or constrained types are marked as requiring
  later sethood/existence handling; task 10 emits the corresponding
  `InitialObligation`s once coercion and evidence checks exist;
- `such that`, `given`, and assumption-like clauses on checked declarations add
  `Assumed` facts only to the context that introduced them. If the introducing
  declaration is partial or erroneous, task 8 drops those assumption payloads
  with an explicit diagnostic rather than publishing active evidence. Task 11
  owns the full fact query API.

Invalid declarations must produce explicit diagnostics and partial entries. They
must not fabricate known facts, silently activate registrations, or drop the
source-shaped typed site.

## Task 9: Term And Formula Type Inference

Task 9 implements this section.

Term inference records a `TypeEntry` for each typed term site. Formula inference
records well-formedness and task-9-local facts introduced by formula structure.
Task 11 keeps responsibility for the complete deterministic fact query API and
for expanding fact recording beyond the minimal inference records needed by
task 9.

Task 9 uses a checker-owned term/formula payload. The current resolver does not
yet expose an AST-wide typed term/formula table, built-in numeric type payload,
functor/predicate candidate signatures, selector and structure-field payloads,
source `qua` coercion evidence, or sethood/non-emptiness evidence queries. Task
9 must therefore not walk raw syntax to reconstruct those inputs. It consumes
explicit payloads supplied by the caller: term/formula sites, binding ids or
resolver symbols for references, explicit result/expected type expressions,
current-result type payloads for `it`, and unresolved candidate groups when a
later overload phase must finish root selection. Missing resolver/source
payloads are classified as `external_dependency_gap` or deferred diagnostics.

The implementation surface is `TermFormulaChecker`. It produces a
`TermFormulaInferenceOutput` containing normalized type expressions, checked
term and formula records, a task-local `OpenCandidateSetTable`, `TypeTable`,
`TypeFactTable`, and diagnostics. `TypedAst` already reserves
`TypeEntryActual::CandidateSet(OpenCandidateSetId)`, but task 9 owns the first
candidate-set payload table in `type_checker`; later overload and
`ResolvedTypedAst` tasks consume or project that table rather than treating the
candidate id alone as a final overload decision.

`TermFormulaInferenceOutput::known_term_types` returns only complete, unambiguous
Known types for requested nodes in that invocation. Missing, duplicate or non-Known
term/type records disable optional retrieval; this is no new typing evidence.

Formula well-formedness is recorded in checked-formula status and linked facts,
not as a fabricated successful term type. Source-written `qua`, sethood checks,
and non-emptiness checks may record deferred diagnostics and open type views in
task 9, but `CoercionTable` entries and `InitialObligation`s are emitted only by
task 10.

Task 9 classification:

- `external_dependency_gap`: missing resolver/source payloads for AST-wide
  term/formula extraction, numeric built-ins, functor/predicate signatures,
  selector/structure signatures, or source `qua` evidence. These are recorded
  as degraded diagnostics and partial/skipped checked terms or formulas.
- `deferred`: sethood, non-emptiness, and source-`qua` coercion/obligation
  emission that is intentionally owned by task 10. These are recorded as
  deferred requirement markers or diagnostics, not as `CoercionTable` or
  `InitialObligationTable` entries.

Term rules:

- variable references consume `BindingEnv` lookup results and attach the
  selected binding or resolver symbol to the typed site;
- `it` is valid only in definition/property contexts that provide a current
  result type;
- numerals receive the built-in numeric type payload exposed by resolver or a
  degraded external-gap type when that payload is absent;
- functor applications may keep candidate groups when final overload root
  selection is not phase-6-deterministic;
- selector access records supplied result or candidate payloads and degrades
  missing selector/signature payloads as MC-G017; field/property visibility
  validation waits for resolver-exposed selector signatures;
- structure constructors record supplied result payloads and degrade missing
  structure-field payloads as MC-G017; field coverage and value-type checking
  wait for resolver-exposed structure signatures;
- set enumeration records a supplied set-like result type, or degrades on a
  missing result-type payload; Chapter 13 imposes no generator-domain sethood
  requirement on enumeration;
- set comprehension likewise records a supplied result type, while missing
  externally owned generator-domain evidence may be represented only by the
  current coarse deferred sethood marker, not a per-generator payload;
- `the T` records a choice-like typed term and a deferred non-emptiness
  requirement for `T` without assigning a proof-owned id;
- source-written `qua` records the source view needed by later checking and a
  deferred source-`qua` requirement; task 10 creates the `SourceQua` coercion
  candidate.

Formula rules:

- predicate applications check candidate argument types but keep unresolved
  candidate groups for phase 8 when final root selection is ambiguous;
- built-in `=`, `<>`, and `in` forms check term well-formedness and add
  appropriate expected-type constraints;
- type assertions require exactly one ready subject and a normalized asserted
  type; normalized identity is reflexively admissible, while non-identical
  known types remain partial on the explicit external reachability payload gap
  until widening/`qua` evidence exists; attribute-assertion admissibility remains
  deferred until real radix/parameter and attribute-chain semantic payloads
  exist;
- logical connectives preserve formula type/well-formedness state and combine
  facts only through explicit assumption/conclusion rules owned by statements;
- quantified formulas create binder contexts through `BindingEnv` and check the
  body under those contexts.

If enough local payload is present to know that a site has no matching typed
candidate, the checker records `Unknown` or `Error` status instead of inventing a
successful type.

## Task 10: Coercion Candidates And Initial Obligations

Task 10 implements this section.

Coercion entries are checker-discovered candidates, not final inserted views.

Task 10 uses checker-owned coercion and initial-obligation payloads. The current
resolver/checker boundary still does not expose an AST-wide coercion request
table, active dependency-summary fact database, structure inheritance graph,
cluster-closure evidence, sethood evidence, non-emptiness evidence, or
proof-query results. Task 10 consumes explicit source sites, normalized source
and target type payloads, supporting fact ids, and obligation request payloads.
Missing resolver/dependency payloads are `external_dependency_gap`s and produce
blocked or rejected entries with diagnostics; they must not be repaired by raw
syntax walking, registration closure, proof search, or invented facts.

The implementation surface is `CoercionObligationChecker`. It produces a
`CoercionCheckingOutput` containing normalized type expressions, `TypeEntry`s,
`CoercionTable`, `InitialObligationTable`, optional obligation-backed facts,
and diagnostics. Supporting facts are accepted only when explicitly supplied
and present with a consumable status in the input fact table. The output
preserves the input facts and appends local obligation facts so coercion support
ids remain valid for handoff. Built-in radix widening may append a
checker-local builtin fact; structure-inheritance and activated-summary
evidence require supplied consumable supporting fact ids and are not accepted
from an enum marker alone. Task 11 still owns the full fact query API.

Required behavior:

- widening candidates are proof-free only when supported by known type facts,
  built-in radix widening recorded as a local builtin fact, structure
  inheritance payload represented by supplied facts, or already activated
  dependency summaries represented by supplied facts through a task-scoped seam;
- source-written `qua` is valid only for statically checkable upcasts or
  compatible views; it must not be used as narrowing proof;
- explicit narrowing to a more specific type creates an `InitialObligation`
  unless the task-10 input supplies `KnownFacts` evidence with consumable
  supporting fact ids that already support the target type;
- task 47 distinguishes explicit and omitted `reconsider` payloads.
  `CoercionJustification::Explicit` preserves the task-10 obligation path.
  `CoercionJustification::Omitted` is accepted only when a consumable fact
  backs proof-free evidence from known local facts, built-in radix widening,
  structure inheritance, activated summaries/cluster closure, static upcast, or
  compatible view. Evidence markers alone do not discharge the omitted form;
- omitted `reconsider` with missing or non-consumable proof-free evidence emits
  `type.narrowing_requires_proof`, records a rejected/degraded coercion, and
  creates no implicit obligation, proof search, or hidden `by`;
- sethood and non-emptiness requirements create `InitialObligation`s with source
  assumptions and deterministic local ids;
- failed or unsupported coercions remain as `Blocked` or `Rejected` entries with
  diagnostics.

`InitialObligationId` is the phase-6 boundary. Task 10 must not assign `VcId`,
`ObligationAnchor`, prover status, proof witness, or accepted verifier status.
Context-sensitive `Assumed` facts are not queried directly by the omitted
`reconsider` helper; an upstream producer must first use the fact-query/context
boundary to supply a consumable supporting fact id. Source-derived
reconsider/coercion extraction beyond the bounded qua profile above remains deferred under MC-G019/MC-G020.

## Task 11: Type Facts And Queries

Task 11 implements this section.

Type facts are the local currency shared by declaration checking, inference,
coercion checking, and later registration/overload phases.

Task 11 uses the facts already recorded by declaration checking, term/formula
inference, and coercion checking. It does not add a source walker or infer new
registration facts. The current resolver/checker boundary still does not expose
an AST-wide statement/proof assumption table, theorem acceptance payload, or
phase-7 `ResolutionTrace` facts; those remain `external_dependency_gap`s for
later tasks.

The implementation surface is `TypeFactQueryEngine`. It consumes a
`TypeFactTable` plus an optional `LocalTypeContextTable` and answers
deterministic point queries through `TypeFactQuery` /
`TypeFactQueryOutput`. Query output carries explicit `Satisfied`, `Missing`, or
`Contradicted` status, matched fact ids in canonical order, and query-local
diagnostics for contradictions. It may list active visible facts for a context,
but it must not derive new facts or rewrite table entries.

`TypeFactQuery` matches by subject, predicate, polarity, and an optional local
context id. Provenance does not participate in point-query matching; it is kept
for canonical output ordering, traceability, and later explanation. A positive
query is `Satisfied` when at least one active positive fact for the
subject/predicate is visible and no active negative fact for the same
subject/predicate is visible. A negative query is symmetric. A query is
`Missing` when no active matching-polarity fact is visible and no active
opposite-polarity fact is visible.

Contradiction means active visible facts for the same subject and predicate with
opposite polarity, ignoring provenance after visibility/status filtering. A
contradicted query returns all active same subject/predicate fact ids for both
polarities in canonical order and emits a query-local diagnostic; it does not
mutate the underlying fact table.

Assumed facts are visible only when the query supplies a context id and the
engine has a `LocalTypeContextTable` where that context can consume the fact.
If the engine has no context table, the query omits a context, the context id is
missing, or the fact is outside that context's visibility chain, `Assumed` facts
are inactive for that query. This prevents assumption leakage into
registration, overload, or dependency-summary consumers that have not selected a
local context.

Fact sources:

- `Declared`: binding declarations and type-expression sites;
- `Assumed`: local assumptions, `such that`, `given`, and proof-context
  assumptions;
- `Inferred`: direct checker rules such as built-in widening or selector result
  typing;
- `Obligation`: facts whose claim is represented by an `InitialObligationId`;
- `Builtin`: built-in facts about `object`, `set`, equality, and membership;
- `Registration`: reserved for later phase-7 closure with a `ResolutionTrace`
  step.

Query rules:

- only `Known` facts are unconditionally consumable;
- `Assumed` facts are consumable only in the introducing context or visible
  descendants recorded in `LocalTypeContextTable`;
- `PendingObligation`, `Degraded`, and `Rejected` facts are not active evidence;
- `TypeFactTable` semantic keys include subject, predicate, polarity, and
  provenance. Assumption visibility is controlled by `LocalTypeContextTable`
  `introduced_assumptions` / `visible_facts`, not by insertion order;
- contradictory active facts produce query diagnostics and explicit
  `Contradicted` status instead of being resolved by insertion order.

Phase 6 may record facts needed by later registration resolution, but it must not
create `Registration` provenance or trace steps before phase 7 owns the
corresponding derivation.

## Partial Typing And Recovery

Recoverable errors must leave explicit partial state:

- unresolved or ambiguous type heads create degraded `NormalizedType`s and
  `TypeEntry` diagnostics;
- unresolved terms, missing binding payloads, missing signature payloads, and
  impossible candidate groups produce `Unknown`, `Error`, or `Skipped` entries;
- facts and coercions derived from degraded sites carry `Degraded`, `Blocked`,
  or `Rejected` status;
- diagnostics retain primary source ranges and stable secondary keys;
- later phases must check status predicates before consuming type, fact,
  coercion, or obligation entries.

Recovery is an under-approximation policy. The checker may omit facts and emit
diagnostics, but it must not invent verified facts, activate registrations, or
mark an obligation as accepted.

## Diagnostics

Task-local diagnostics use stable message keys until the public checker
diagnostic code-space is allocated.

Required diagnostic classes include:

- unknown or ambiguous type head;
- unsupported or missing resolver signature payload;
- wrong type-argument arity or kind;
- contradictory attributes;
- uninhabited or unsupported attributed declaration;
- illegal declaration or local-binding type;
- invalid `qua` target or narrowing without an obligation;
- failed sethood or non-emptiness requirement;
- term/formula kind mismatch;
- ambiguous or impossible candidate group;
- partial-typing recovery boundary.

Diagnostics are not proof evidence. They may explain degraded table entries, but
they must not be used as supporting facts.

## Determinism

Task 7-11 implementations must preserve deterministic output:

- normalized type ids are allocated by canonical type key;
- declaration, term, formula, coercion, obligation, fact, and diagnostic
  iteration order is independent of hash-map iteration;
- candidate groups are sorted by resolver candidate identity, mandatory type
  constraints, source range, then stable local id;
- debug rendering extends `typed-ast-debug-v1` without host paths, memory
  addresses, or nondeterministic map order;
- equivalent `ResolvedAst`, `SymbolEnv`, `BindingEnv`, dependency summaries, and
  checker configuration produce equivalent `TypedAst` tables.

## Public Enum Policy

Task 31 applies the frontend task-25 public-enum decision procedure to this
module. All public checker-owned enums in `type_checker` are forward-compatible
API surfaces and must remain `#[non_exhaustive]`; downstream consumers must
keep wildcard or fallback arms. Checker-internal matches may remain exhaustive
over the currently represented variants when implementing the specified
behavior.

| enum | decision |
|---|---|
| `CoercionRequestKind` | Forward-compatible; coercion request categories may grow with later view and obligation forms. |
| `CoercionJustification` | Forward-compatible; justification classes may grow as proof-block and artifact-backed evidence payloads land. |
| `CoercionEvidence` | Forward-compatible; coercion evidence may grow with proof, registration, and artifact sources. |
| `CoercionDeferredReason` | Forward-compatible; deferred coercion reasons may grow as external payload gaps close. |
| `InitialRequirementKind` | Forward-compatible; initial requirement categories may grow with VC/proof integration. |
| `TypeFactQueryStatus` | Forward-compatible; fact query outcomes may grow as contradiction and evidence policy matures. |
| `TermKind` | Forward-compatible; term categories may grow with source-to-checker extraction. |
| `TermReference` | Forward-compatible; term references may gain additional checker-owned identity anchors. |
| `TermDeferredReason` | Forward-compatible; deferred term reasons may grow as source payloads land. |
| `FormulaKind` | Forward-compatible; formula categories may grow with statement/proof extraction. |
| `FormulaDeferredReason` | Forward-compatible; deferred formula reasons may grow as source payloads land. |
| `CandidateIdentity` | Forward-compatible; open candidate identities may grow with richer overload extraction. |
| `CandidateSetKind` | Forward-compatible; candidate-set categories may grow with later overload phases. |
| `CandidateSetStatus` | Forward-compatible; candidate-set states may grow with deferred and failed-site handling. |
| `CandidateStatus` | Forward-compatible; candidate states may grow with evidence and recovery handling. |
| `TermStatus` | Forward-compatible; checked-term states may grow with partial inference policy. |
| `FormulaStatus` | Forward-compatible; checked-formula states may grow with partial inference policy. |
| `TermFormulaInferenceError` | Forward-compatible; final handoff validation may add further syntax-free predecessor mismatch classes. |
| `StatementOwnerError` | Forward-compatible; theorem-owner validation may add further provenance and ownership rejection classes. |
| `DeclarationKind` | Forward-compatible; declaration kinds may grow with more Mizar binding forms. |
| `DeclarationDeferredReason` | Forward-compatible; deferred declaration reasons may grow as extraction gaps close. |
| `DeclarationStatus` | Forward-compatible; declaration states may grow with local recovery and handoff policy. |
| `TypeHeadInput` | Forward-compatible; input type heads may grow with resolver and built-in payloads. |
| `AttributePolarity` | Forward-compatible; attribute polarity may grow if type predicates gain richer qualifiers. |
| `NormalizedTypeArgument` | Forward-compatible; ordered type, value and explicit-view actuals are non-exhaustive. |
| `TypeHeadRef` | Forward-compatible; normalized type heads may grow with structures, modes, and built-ins. |
| `TypeHeadErrorKind` | Forward-compatible; type-head error categories may grow with resolver diagnostics. |
| `NormalizedTypeStatus` | Forward-compatible; normalized type states may grow with recovery and artifact handoff policy. |

No exhaustive public enum exceptions are owned by this module.

## Planned Tests For Tasks 7-11

Task 7 must add Rust tests for:

- attribute sorting, deduplication, polarity, and contradiction diagnostics;
- built-in singleton heads, structure heads that remain radix heads, and
  recursive type-argument normalization;
- mode unfolding idempotence when the explicit mode-expansion provider supplies
  payload;
- degraded mode/type entries when signature payload is missing;
- unknown or ambiguous heads, wrong arity/kind diagnostics, and source-range
  preservation;
- deterministic normalized type ids;
- the guard that type normalization does not use cluster closure to repair
  degraded types.

Task 8 must add Rust tests for:

- binding type attachment for `let`, quantified binders, definition parameters,
  reserved variables, `set`, `deffunc`, `defpred`, and `reconsider`;
- explicit reserved-variable default payload handling and deferred diagnostics
  when reserve/source payload is missing;
- `set`, `deffunc`, and `defpred` deferred diagnostics when RHS or body payloads
  are not yet available;
- both `reconsider` forms and deferred obligation diagnostics for constrained
  declarations;
- local assumption visibility and context snapshot updates;
- partial entries after invalid declarations;
- deterministic local-context, type-entry, diagnostic, and debug-rendering
  order.

Task 9 must add Rust tests for:

- variable, numeral, selector, structure, set-expression, choice, `qua`, and
  parenthesized term sites;
- `it` validity and built-in `=`, `<>`, and `in` expected-type constraints;
- predicate applications, type assertions, attribute assertions, connectives,
  and quantified formulas;
- candidate groups that remain open for overload resolution;
- sorted candidate groups and deterministic term/formula/diagnostic rendering;
- unknown/error/skipped partial typing, including the rule that recovery does
  not fabricate successful types.

Task 10 must add Rust tests for:

- widening, source `qua`, and narrowing coercion candidates;
- invalid `qua` targets that do not become narrowing proof;
- failed or unsupported coercions that remain `Blocked` or `Rejected`;
- sethood and non-emptiness initial obligations;
- `reconsider` obligation source ranges and assumption lists;
- deterministic coercion, obligation, diagnostic, and debug-rendering order;
- boundary guards that no `VcId` or proof-owned status is assigned.

Task 11 must add Rust tests for:

- fact deduplication and canonical query order;
- consumability rules for `Known`, `Assumed`, `PendingObligation`, `Degraded`,
  and `Rejected`;
- contradiction diagnostics;
- absence of `Registration` provenance before phase 7 trace ownership.

No `.miz` checker-stage fixtures are required by task 6 because it is
documentation-only. Task 12 still owns the first active `type_elaboration`
corpus runner and traceability metadata.

## Task 6 Classification

| Class | Finding | Action |
|---|---|---|
| `spec_gap` | No task-6 blocking spec gap remains for the named phase-6 sections. Chapters 03, 08, and 13 plus architecture 04 provide enough authority for normalization, declaration checking, term-expression inference, coercion candidates, facts, and recovery. | Continue to task 7 after task-6 review, verification, and commit. |
| `test_gap` | Active checker-stage `.miz` coverage and `type_elaboration` runner remain absent. | Tasks 7-11 add task-local Rust tests. Task 12 owns active corpus coverage and traceability metadata. |
| `design_drift` | Architecture 04 examples use broad `TypeContext` and `CoercionCandidateTable` names, while existing checker docs use `BindingEnv`, immutable `LocalTypeContextTable`, and `CoercionTable`. | This spec preserves the refined checker module split and treats `CoercionTable` entries as candidates until later phases resolve them. |
| `source_drift` | At task 6 time `src/type_checker.rs` did not exist yet. | Resolved by task 7, which creates the module and exports it from `lib.rs`; no source repair belonged to task 6. |
| `external_dependency_gap` | Several implementation seams depend on resolver-exposed signature payloads for mode unfolding, structure fields, attributes, functor/predicate candidates, built-ins, and dependency activated summaries. Public checker diagnostic codes are also not allocated. | Implementation tasks must consume only exposed resolver/artifact payloads. Missing payloads become external dependency gaps or degraded diagnostics; do not add direct raw-syntax reconstruction. |
| `deferred` | Registration closure, reduction normalization, final overload selection, inserted overload-disambiguating `qua` views, VC generation, proof acceptance, kernel replay, and artifact publication remain outside task 6 and phase 6. | Later checker and downstream crate tasks own these boundaries. |


## Task 201 Exact One-Edge Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 201 covers only the exact source with `BaseModeRadixAssertedHeadDef` defining `BaseModeRadixAssertedHead` as builtin `set`, `OuterModeRadixAssertedHeadDef` defining `OuterModeRadixAssertedHead` as that base mode, one `x` reserve of the outer mode, and `ChainedLocalModeRadixAssertedHeadPayloadBoundary: x is BaseModeRadixAssertedHead;`. The runner composes Tasks 56/146's two real AST-derived expansions with Task 184's formula-side local asserted-type consumer. A closed `Builtin` / `SameMode` / `BindingImmediateRadix` relation preserves every existing route and admits only the resolved base symbol that is the outer binding expansion's real immediate radix.

The route preserves distinct raw Outer/Base symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly two expansions; and normalizes three known entries to one `BaseModeRadixAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion`. Exact structural/provenance, independent payload corruption, Task 146/184 isolation, and real frontend/resolver-sidecar guards protect active runner 149. Object-terminal, deeper, unrelated, imported, attributed, and argument-bearing asserted heads, general reachability/widening/`qua`, declaration or theorem acceptance, truth/facts, closure/order, broader child-graph semantics, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.


## Task 202 Exact One-Edge Object-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 202 covers only `BaseObjectModeRadixAssertedHead -> object`, `OuterObjectModeRadixAssertedHead -> BaseObjectModeRadixAssertedHead`, one outer-mode `x` reserve, and `ChainedLocalObjectModeRadixAssertedHeadPayloadBoundary: x is BaseObjectModeRadixAssertedHead;`. It composes Tasks 56/147's real two-expansion object normalization, Task 185's object formula consumer, and Task 201's closed `BindingImmediateRadix` relation without changing that relation or any existing route.

The route preserves distinct Outer/Base resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly two expansions; and normalizes three known entries to one `BaseObjectModeRadixAssertedHeadDef` RHS-anchored `BuiltinObject`. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one `Checked` `TypeAssertion` without object/set coercion. Exact structural/provenance/corruption, real Tasks 147/185/201 bidirectional isolation, and frontend/resolver-sidecar guards protect active runner 150. Additional set-terminal/deeper/unrelated/imported/attributed/argument-bearing heads, reachability/widening/`qua`, acceptance/truth/facts, child graphs, proof/CoreIr/ControlFlowIr/VC, and general chains remain deferred. No checker source or module-layout change was required.


## Task 203 Exact Two-Edge Set-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 203 covers only three exact local definitions, `BaseTwoEdgeModeRadixAssertedHead -> set`, `MiddleTwoEdgeModeRadixAssertedHead -> BaseTwoEdgeModeRadixAssertedHead`, and `OuterTwoEdgeModeRadixAssertedHead -> MiddleTwoEdgeModeRadixAssertedHead`, one outer-mode `x` reserve, and `TwoEdgeLocalModeRadixAssertedHeadPayloadBoundary: x is MiddleTwoEdgeModeRadixAssertedHead;`. It composes Task 72's real three-expansion set producer, Task 186's formula consumer, and Tasks 201/202's unchanged closed `BindingImmediateRadix` relation. Only the real immediate Outer-to-Middle edge is accepted; no two-hop reachability is introduced.

The route preserves distinct Outer-subject and Middle-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly three expansions; and normalizes three known entries to the `BaseTwoEdgeModeRadixAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion`. Exact structural/provenance/corruption checks, all nonidentity definition reorderings, duplicate/spelling/imported/ambiguous/deeper near misses, real Tasks 122/148/149/186/187/201/202 bidirectional isolation, and a frontend/resolver sidecar protect active runner 151. Assertion of Base across both links, the object-terminal sibling, broader heads and semantics, proof/CoreIr/ControlFlowIr/VC, and general chain behavior remain deferred. No checker source or module-layout change was required.


## Task 204 Exact Two-Edge Object-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 204 covers only three exact local definitions, `BaseTwoEdgeObjectModeRadixAssertedHead -> object`, `MiddleTwoEdgeObjectModeRadixAssertedHead -> BaseTwoEdgeObjectModeRadixAssertedHead`, and `OuterTwoEdgeObjectModeRadixAssertedHead -> MiddleTwoEdgeObjectModeRadixAssertedHead`, one outer-mode `x` reserve, and `TwoEdgeLocalObjectModeRadixAssertedHeadPayloadBoundary: x is MiddleTwoEdgeObjectModeRadixAssertedHead;`. It composes Task 72's real three-expansion object producer, Task 187's formula consumer, and Tasks 202/203's unchanged closed `BindingImmediateRadix` relation. Only the real immediate Outer-to-Middle edge is accepted; no two-hop reachability is introduced.

The route preserves distinct Outer-subject and Middle-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly three expansions; and normalizes three known entries to the `BaseTwoEdgeObjectModeRadixAssertedHeadDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion` without object/set coercion. Exact structural/provenance/corruption checks, every nonidentity definition order, duplicate/spelling/imported/ambiguous/deeper near misses, real Tasks 189/145/147/149/187/202 and set-terminal Tasks 148/186/203 bidirectional isolation, and a frontend/resolver sidecar protect active runner 152. Assertion of Base across both links, broader heads and semantics, proof/CoreIr/ControlFlowIr/VC, and general chain behavior remain deferred. No checker source or module-layout change was required.

## Task 205 Exact Three-Edge Set-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 205 covers only four exact local definitions, `BaseThreeEdgeModeRadixAssertedHead -> set`, `InnerThreeEdgeModeRadixAssertedHead -> BaseThreeEdgeModeRadixAssertedHead`, `MiddleThreeEdgeModeRadixAssertedHead -> InnerThreeEdgeModeRadixAssertedHead`, and `OuterThreeEdgeModeRadixAssertedHead -> MiddleThreeEdgeModeRadixAssertedHead`, one outer-mode `x` reserve, and `ThreeEdgeLocalModeRadixAssertedHeadPayloadBoundary: x is MiddleThreeEdgeModeRadixAssertedHead;`. It composes Task 73's real four-expansion set-terminal producer, Task 195's formula consumer, and Tasks 201/203/204's unchanged closed `BindingImmediateRadix` relation. Only the real immediate Outer-to-Middle edge is accepted; no multi-hop Inner/Base reachability is introduced.

The route preserves distinct Outer-subject and Middle-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly four expansions; and normalizes three known entries to the `BaseThreeEdgeModeRadixAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion`. Exact structural/provenance/corruption checks, all 23 nonidentity definition orders, missing/duplicate/label/spelling/radix and imported/ambiguous/deeper/multi-hop near misses, bidirectional isolation against set Tasks 122/138/146/148/150/195/201/203 and object Tasks 189/145/147/149/151/196/202/204, and a frontend/resolver sidecar protect active runner 153. Multi-hop Inner/Base assertion, the matching object sibling, broader heads and semantics, proof/CoreIr/ControlFlowIr/VC, and general chain behavior remain deferred. No checker source or module-layout change was required.

## Task 206 Exact Three-Edge Object-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 206 covers only four exact local definitions, `BaseThreeEdgeObjectModeRadixAssertedHead -> object`, `InnerThreeEdgeObjectModeRadixAssertedHead -> BaseThreeEdgeObjectModeRadixAssertedHead`, `MiddleThreeEdgeObjectModeRadixAssertedHead -> InnerThreeEdgeObjectModeRadixAssertedHead`, and `OuterThreeEdgeObjectModeRadixAssertedHead -> MiddleThreeEdgeObjectModeRadixAssertedHead`, one outer-mode `x` reserve, and `ThreeEdgeLocalObjectModeRadixAssertedHeadPayloadBoundary: x is MiddleThreeEdgeObjectModeRadixAssertedHead;`. It composes Task 73's real four-expansion object-terminal producer, Task 196's formula consumer, and Tasks 201/204/205's unchanged closed `BindingImmediateRadix` relation. Only the real immediate Outer-to-Middle edge is accepted; no multi-hop Inner/Base reachability or object/set coercion is introduced.

The route preserves distinct Outer-subject and Middle-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly four expansions; and normalizes three known entries to the `BaseThreeEdgeObjectModeRadixAssertedHeadDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion`. Exact structural/provenance/corruption checks, all 23 nonidentity definition orders, per-definition missing/duplicate/label/spelling/radix and imported/ambiguous/deeper/multi-hop/local-other near misses, bidirectional isolation against set Tasks 122/138/146/148/150/195/201/203/205 and object Tasks 189/145/147/149/151/196/202/204, and a frontend/resolver sidecar protect active runner 154. Multi-hop Inner/Base assertion, broader heads and semantics, proof/CoreIr/ControlFlowIr/VC, and general chain behavior remain deferred. No checker source or module-layout change was required.

## Task 207 Exact Four-Edge Set-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 207 covers only five ordered local definitions, `BaseFourEdgeModeRadixAssertedHead -> set`, `InnerFourEdgeModeRadixAssertedHead -> BaseFourEdgeModeRadixAssertedHead`, `MiddleFourEdgeModeRadixAssertedHead -> InnerFourEdgeModeRadixAssertedHead`, `OuterFourEdgeModeRadixAssertedHead -> MiddleFourEdgeModeRadixAssertedHead`, and `TooDeepFourEdgeModeRadixAssertedHead -> OuterFourEdgeModeRadixAssertedHead`, one TooDeep-mode `x` reserve, and `FourEdgeLocalModeRadixAssertedHeadPayloadBoundary: x is OuterFourEdgeModeRadixAssertedHead;`. It composes Task 74's real five-expansion set-terminal producer, Task 197's formula consumer, and Tasks 201/203/205/206's unchanged closed `BindingImmediateRadix` relation. Only the real immediate TooDeep-to-Outer edge is accepted; no multi-hop Middle/Inner/Base reachability is introduced.

The route preserves distinct TooDeep-subject and Outer-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly five expansions; and normalizes three known entries to the `BaseFourEdgeModeRadixAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion`. Exact structural/provenance/corruption checks, all 119 nonidentity definition orders, every per-definition and asserted-head near miss, imported/ambiguous checks for all five symbols, bidirectional isolation against the 20 declared set/object owner routes, and a frontend/resolver sidecar protect active runner 155. Multi-hop Middle/Inner/Base assertions, the matching object sibling, broader heads and semantics, proof/CoreIr/ControlFlowIr/VC, and general chain behavior remain deferred. No checker source or module-layout change was required.

## Task 208 Exact Four-Edge Object-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 208 covers only five ordered local definitions, `BaseFourEdgeObjectModeRadixAssertedHead -> object`, `InnerFourEdgeObjectModeRadixAssertedHead -> BaseFourEdgeObjectModeRadixAssertedHead`, `MiddleFourEdgeObjectModeRadixAssertedHead -> InnerFourEdgeObjectModeRadixAssertedHead`, `OuterFourEdgeObjectModeRadixAssertedHead -> MiddleFourEdgeObjectModeRadixAssertedHead`, and `TooDeepFourEdgeObjectModeRadixAssertedHead -> OuterFourEdgeObjectModeRadixAssertedHead`, one TooDeep-mode `x` reserve, and `FourEdgeLocalObjectModeRadixAssertedHeadPayloadBoundary: x is OuterFourEdgeObjectModeRadixAssertedHead;`. It composes Task 74/153's real five-expansion object-terminal producer, Task 198's formula consumer, and Tasks 202/204/206/207's unchanged closed `BindingImmediateRadix` relation. Only the real immediate TooDeep-to-Outer edge is accepted; no multi-hop Middle/Inner/Base reachability or object/set coercion is introduced.

The route preserves distinct TooDeep-subject and Outer-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes exactly five expansions; and normalizes three known entries to the `BaseFourEdgeObjectModeRadixAssertedHeadDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, zero expected constraints/candidates/facts/diagnostics/deferred reasons, and one normalized-reflexive `Checked` `TypeAssertion`. Exact/corruption/all-119-orders/per-definition/reserve/formula/asserted-head/deeper/provenance guards, an unrelated-import positive, imported/ambiguous checks for all five symbols, expansion removal/corruption checks, bidirectional isolation against the 21 declared owner routes, immutable output, and a frontend/resolver sidecar protect active runner 156. Multi-hop Middle/Inner/Base assertions, broader heads and semantics, proof/CoreIr/ControlFlowIr/VC, and general chain behavior remain deferred. No checker source or module-layout change was required.

## Task 209 Exact Seven-Expansion Set-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 209 covers only the ordered `BaseMode -> set`, `ChainMode1 -> BaseMode`, through `ChainMode6 -> ChainMode5` definitions, one `ChainMode6` reserve, and `LongLocalModeRadixAssertedHeadPayloadBoundary: x is ChainMode5;`. Task 74 supplies the seven real AST-derived expansions, Task 199 the formula consumer, and Task 175 the builtin asserted-type sibling and reusable output guards. The unchanged closed `BindingImmediateRadix` relation accepts only the real bare `ChainMode6 -> ChainMode5` immediate edge; it does not add multi-hop reachability.

The route preserves distinct ChainMode6-subject and ChainMode5-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes seven expansions; and normalizes three known entries to one `BaseModeDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons. All 5,039 nonidentity orders, the declared finite source/provenance/corruption matrix, bidirectional isolation against all 34 pre-existing owners, immutable output, and a real frontend/resolver sidecar protect active runner 157. Multi-hop ChainMode4 through BaseMode assertions, the object sibling, imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 210 Exact Seven-Expansion Object-Terminal Formula-Side Immediate-Radix Local-Mode Asserted-Head Checker Bridge

Task 210 covers only the ordered `BaseObjectMode -> object`, `ChainObjectMode1 -> BaseObjectMode`, through `ChainObjectMode6 -> ChainObjectMode5` definitions, one `ChainObjectMode6` reserve, and `LongLocalObjectModeRadixAssertedHeadPayloadBoundary: x is ChainObjectMode5;`. Task 74 supplies the seven real AST-derived object-terminal expansions, Task 200 the formula consumer, Task 179 the builtin-object asserted-type sibling and reusable output guards, and Task 209 the matching set-terminal immediate-radix sibling. The unchanged closed `BindingImmediateRadix` relation accepts only the real bare `ChainObjectMode6 -> ChainObjectMode5` immediate edge; it adds neither multi-hop reachability nor object/set coercion.

The route preserves distinct ChainObjectMode6-subject and ChainObjectMode5-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes seven expansions; and normalizes three known entries to one `BaseObjectModeDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons. All 5,039 nonidentity orders, the declared finite source/provenance/corruption matrix, bidirectional isolation against all 35 pre-existing owners, immutable output, and a real frontend/resolver sidecar protect active runner 158. Multi-hop ChainObjectMode4 through BaseObjectMode assertions, imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, object/set coercion, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 211 Exact Two-Edge Set-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 211 covers only `BaseTwoHopModeAssertedHead -> set`, `MiddleTwoHopModeAssertedHead -> BaseTwoHopModeAssertedHead`, `OuterTwoHopModeAssertedHead -> MiddleTwoHopModeAssertedHead`, one Outer reserve, and `TwoEdgeLocalModeTwoHopAssertedHeadPayloadBoundary: x is BaseTwoHopModeAssertedHead;`. Task 72 supplies three real AST-derived expansions, and the existing reserved-variable formula bridge passes the raw Outer subject and independently resolved Base asserted type to the checker. A separate closed `BindingTwoHopRadix` relation validates both actual bare links with pairwise-distinct symbols and the exact Base-to-set terminal; generic terminal traversal alone is not relation evidence.

The route preserves distinct Outer-subject and Base-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes three expansions; and normalizes three known entries to one `BaseTwoHopModeAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons. All five nonidentity definition orders, the finite structural/provenance/corruption matrix, bidirectional isolation against all 36 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 159. The object sibling, other distances, imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, general reachability, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 212 Exact Two-Edge Object-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 212 covers only `BaseTwoHopObjectModeAssertedHead -> object`, `MiddleTwoHopObjectModeAssertedHead -> BaseTwoHopObjectModeAssertedHead`, `OuterTwoHopObjectModeAssertedHead -> MiddleTwoHopObjectModeAssertedHead`, one Outer reserve, and `TwoEdgeLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is BaseTwoHopObjectModeAssertedHead;`. Task 72 supplies three real AST-derived object expansions, and the existing reserved-variable formula bridge passes the raw Outer subject and independently resolved Base asserted type to the checker. Task 211's closed `BindingTwoHopRadix` relation validates both actual bare links with pairwise-distinct symbols and the exact Base-to-object terminal; generic terminal traversal alone is not relation evidence.

The route preserves distinct Outer-subject and Base-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes three expansions; and normalizes three known entries to one `BaseTwoHopObjectModeAssertedHeadDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons without object/set coercion. All five nonidentity definition orders, the finite structural/provenance/corruption matrix, bidirectional isolation against all 37 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 160. Other distances, imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, general reachability, object/set coercion, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 213 Exact Three-Edge Set-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 213 covers only `BaseThreeEdgeModeTwoHopAssertedHead -> set`, `InnerThreeEdgeModeTwoHopAssertedHead -> BaseThreeEdgeModeTwoHopAssertedHead`, `MiddleThreeEdgeModeTwoHopAssertedHead -> InnerThreeEdgeModeTwoHopAssertedHead`, `OuterThreeEdgeModeTwoHopAssertedHead -> MiddleThreeEdgeModeTwoHopAssertedHead`, one Outer reserve, and `ThreeEdgeLocalModeTwoHopAssertedHeadPayloadBoundary: x is InnerThreeEdgeModeTwoHopAssertedHead;`. Task 73 supplies four real AST-derived expansions, and Task 195's reserved-variable formula bridge passes the raw Outer subject and independently resolved Inner asserted type to the checker. The refined `BindingTwoHopRadix` relation still validates the actual bare Outer-to-Middle and Middle-to-Inner links with pairwise-distinct symbols; only the remaining Inner-to-Base-to-set tail uses cycle-safe terminal traversal, which is not relation evidence.

The route preserves distinct Outer-subject and Inner-asserted resolved symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes four expansions; and normalizes three known entries to one `BaseThreeEdgeModeTwoHopAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons. All 23 nonidentity definition orders, the finite structural/provenance/corruption matrix, focused Task 211/212 regressions, bidirectional isolation against all 38 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 161. The object sibling, Base/full-distance assertion, deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, general reachability, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 214 Exact Three-Edge Object-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 214 covers only `BaseThreeEdgeObjectModeTwoHopAssertedHead -> object`, `InnerThreeEdgeObjectModeTwoHopAssertedHead -> BaseThreeEdgeObjectModeTwoHopAssertedHead`, `MiddleThreeEdgeObjectModeTwoHopAssertedHead -> InnerThreeEdgeObjectModeTwoHopAssertedHead`, `OuterThreeEdgeObjectModeTwoHopAssertedHead -> MiddleThreeEdgeObjectModeTwoHopAssertedHead`, one Outer reserve, and `ThreeEdgeLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is InnerThreeEdgeObjectModeTwoHopAssertedHead;`. Task 73 supplies four real AST-derived object expansions, and Task 196's formula bridge passes the raw Outer subject and independently resolved Inner asserted type to the checker. The unchanged `BindingTwoHopRadix` relation directly validates the pairwise-distinct Outer-to-Middle and Middle-to-Inner bare links; the remaining Inner-to-Base-to-object tail uses cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct Outer-subject and Inner-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes four expansions; and normalizes three known entries to one `BaseThreeEdgeObjectModeTwoHopAssertedHeadDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons without object/set coercion. All 23 nonidentity definition orders, the finite structural/provenance/corruption matrix, focused Task 211/212/213 regressions, bidirectional isolation against all 39 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 162. Base/full-distance assertion, deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, general reachability, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, object/set coercion, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 215 Exact Four-Edge Set-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 215 covers only `BaseFourEdgeModeTwoHopAssertedHead -> set`, `InnerFourEdgeModeTwoHopAssertedHead -> BaseFourEdgeModeTwoHopAssertedHead`, `MiddleFourEdgeModeTwoHopAssertedHead -> InnerFourEdgeModeTwoHopAssertedHead`, `OuterFourEdgeModeTwoHopAssertedHead -> MiddleFourEdgeModeTwoHopAssertedHead`, `TooDeepFourEdgeModeTwoHopAssertedHead -> OuterFourEdgeModeTwoHopAssertedHead`, one TooDeep reserve, and `FourEdgeLocalModeTwoHopAssertedHeadPayloadBoundary: x is MiddleFourEdgeModeTwoHopAssertedHead;`. Task 74 supplies five real AST-derived set expansions, and Task 197's formula bridge passes the raw TooDeep subject and independently resolved Middle asserted type to the checker. The byte-for-byte unchanged `BindingTwoHopRadix` relation directly validates the pairwise-distinct TooDeep-to-Outer and Outer-to-Middle bare links; the remaining Middle-to-Inner-to-Base-to-set tail uses cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct TooDeep-subject and Middle-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes five expansions; and normalizes three known entries to one `BaseFourEdgeModeTwoHopAssertedHeadDef` RHS-anchored `BuiltinSet` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons without object/set coercion. All 119 nonidentity definition orders, the finite structural/provenance/corruption matrix, focused Tasks 211-214 regressions, bidirectional isolation against all 40 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 163. One test-first fixture with five shared plus one dedicated backlink accounts for 378 cases, 342 requirements, type-elaboration coverage 210/198, and pass/fail 194/184 without changing existing expectations. The object sibling, Inner three-hop/Base full-distance assertions, deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, general reachability, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, object/set coercion, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 216 Exact Four-Edge Object-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 216 covers only `BaseFourEdgeObjectModeTwoHopAssertedHead -> object`, `InnerFourEdgeObjectModeTwoHopAssertedHead -> BaseFourEdgeObjectModeTwoHopAssertedHead`, `MiddleFourEdgeObjectModeTwoHopAssertedHead -> InnerFourEdgeObjectModeTwoHopAssertedHead`, `OuterFourEdgeObjectModeTwoHopAssertedHead -> MiddleFourEdgeObjectModeTwoHopAssertedHead`, `TooDeepFourEdgeObjectModeTwoHopAssertedHead -> OuterFourEdgeObjectModeTwoHopAssertedHead`, one TooDeep reserve, and `FourEdgeLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is MiddleFourEdgeObjectModeTwoHopAssertedHead;`. Task 74 supplies five real AST-derived object expansions, and Task 198's formula bridge passes the raw TooDeep subject and independently resolved Middle asserted type to the checker. The byte-for-byte unchanged `BindingTwoHopRadix` relation directly validates the pairwise-distinct TooDeep-to-Outer and Outer-to-Middle bare links; the remaining Middle-to-Inner-to-Base-to-object tail uses cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct TooDeep-subject and Middle-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes five expansions; and normalizes three known entries to one `BaseFourEdgeObjectModeTwoHopAssertedHeadDef` RHS-anchored `BuiltinObject` identity. Its immutable output has one `Inferred` variable, one normalized-reflexive `Checked` `TypeAssertion`, and zero constraints/candidates/facts/diagnostics/deferred reasons without object/set coercion. All 119 nonidentity definition orders, the finite structural/provenance/corruption matrix, focused Tasks 211-215 regressions, bidirectional isolation against all 41 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 164. One test-first fixture with five shared plus one dedicated backlink accounts for 379 cases, 343 requirements, type-elaboration coverage 211/199, and pass/fail 195/184 without changing existing expectations. Inner three-hop/Base full-distance assertions, deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shapes, widening/`qua`, general reachability, acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, object/set coercion, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 217 Exact Three-Edge Set-Terminal Formula-Side Three-Hop Local-Mode Asserted-Head Checker Bridge

Task 217 is limited to `BaseThreeEdgeModeThreeHopAssertedHead -> set`, `InnerThreeEdgeModeThreeHopAssertedHead -> BaseThreeEdgeModeThreeHopAssertedHead`, `MiddleThreeEdgeModeThreeHopAssertedHead -> InnerThreeEdgeModeThreeHopAssertedHead`, `OuterThreeEdgeModeThreeHopAssertedHead -> MiddleThreeEdgeModeThreeHopAssertedHead`, one Outer reserve, and `ThreeEdgeLocalModeThreeHopAssertedHeadPayloadBoundary: x is BaseThreeEdgeModeThreeHopAssertedHead;`. Task 73 supplies four real AST-derived set expansions and Task 195 supplies the real formula/checker consumer. The new closed `BindingThreeHopRadix` relation directly validates pairwise-distinct Outer-to-Middle, Middle-to-Inner, and Inner-to-Base bare links; Base-to-set is cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct Outer-subject and Base-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes four expansions; and normalizes three known entries to one `BaseThreeEdgeModeThreeHopAssertedHeadDef` RHS-anchored `BuiltinSet` identity before one inferred variable and one zero-constraint/fact/candidate/diagnostic/deferred checked type assertion. All 23 nonidentity definition orders, the finite structural/provenance/corruption matrix, focused Tasks 211-216 regressions, bidirectional isolation against all 42 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 165. One test-first fixture with five shared plus one dedicated backlink accounts for 380 cases, 344 requirements, type-elaboration coverage 212/200, and pass/fail 196/184 without changing existing expectations. The object sibling, other depths, generic reachability/widening/`qua`, declaration/theorem acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 218 Exact Three-Edge Object-Terminal Formula-Side Three-Hop Local-Mode Asserted-Head Checker Bridge

Task 218 is limited to `BaseThreeEdgeObjectModeThreeHopAssertedHead -> object`, `InnerThreeEdgeObjectModeThreeHopAssertedHead -> BaseThreeEdgeObjectModeThreeHopAssertedHead`, `MiddleThreeEdgeObjectModeThreeHopAssertedHead -> InnerThreeEdgeObjectModeThreeHopAssertedHead`, `OuterThreeEdgeObjectModeThreeHopAssertedHead -> MiddleThreeEdgeObjectModeThreeHopAssertedHead`, one Outer reserve, and `ThreeEdgeLocalObjectModeThreeHopAssertedHeadPayloadBoundary: x is BaseThreeEdgeObjectModeThreeHopAssertedHead;`. Task 73 supplies four real AST-derived object expansions and Task 196 supplies the real formula/checker consumer. The byte-for-byte unchanged `BindingThreeHopRadix` relation directly validates pairwise-distinct Outer-to-Middle, Middle-to-Inner, and Inner-to-Base bare links; Base-to-object is cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct Outer-subject and Base-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes four expansions; and normalizes three known entries to one `BaseThreeEdgeObjectModeThreeHopAssertedHeadDef` RHS-anchored `BuiltinObject` identity before one inferred variable and one zero-constraint/fact/candidate/diagnostic/deferred checked type assertion without object/set coercion. All 23 nonidentity definition orders, the finite structural/provenance/corruption matrix, focused Tasks 211-217 regressions, bidirectional isolation against all 43 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 166. One test-first fixture with five shared plus one dedicated backlink accounts for 381 cases, 345 requirements, type-elaboration coverage 213/201, and pass/fail 197/184 without changing existing expectations. Other depths, generic reachability/widening/`qua`, declaration/theorem acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, object/set coercion, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 219 Exact Four-Edge Set-Terminal Formula-Side Three-Hop Local-Mode Asserted-Head Checker Bridge

Task 219 is limited to `BaseFourEdgeModeThreeHopAssertedHead -> set`, `InnerFourEdgeModeThreeHopAssertedHead -> BaseFourEdgeModeThreeHopAssertedHead`, `MiddleFourEdgeModeThreeHopAssertedHead -> InnerFourEdgeModeThreeHopAssertedHead`, `OuterFourEdgeModeThreeHopAssertedHead -> MiddleFourEdgeModeThreeHopAssertedHead`, `TooDeepFourEdgeModeThreeHopAssertedHead -> OuterFourEdgeModeThreeHopAssertedHead`, one TooDeep reserve, and `FourEdgeLocalModeThreeHopAssertedHeadPayloadBoundary: x is InnerFourEdgeModeThreeHopAssertedHead;`. Task 74 supplies five real AST-derived set expansions and Task 197 supplies the real formula/checker consumer. The byte-for-byte unchanged `BindingThreeHopRadix` relation directly validates pairwise-distinct TooDeep-to-Outer, Outer-to-Middle, and Middle-to-Inner bare links; the Inner-to-Base-to-set tail is cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct TooDeep-subject and Inner-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes five expansions; and normalizes three known entries to one `BaseFourEdgeModeThreeHopAssertedHeadDef` RHS-anchored `BuiltinSet` identity before one inferred variable and one zero-constraint/fact/candidate/diagnostic/deferred checked type assertion. All 119 nonidentity definition orders, the finite structural/provenance/corruption matrix with independent guards for an unconnected unsupported deeper asserted head and an actual connected sixth-definition/sixth-edge asserted head, focused Task 207 and Tasks 211-218 regressions, bidirectional isolation against all 44 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 167. One active fixture with five shared plus one dedicated backlink accounts for 382 cases, 346 requirements, type-elaboration coverage 214/202, and pass/fail 198/184 without changing existing expectations. The object sibling, Base full-distance assertion, generic reachability/widening/`qua`, declaration/theorem acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 220 Exact Four-Edge Object-Terminal Formula-Side Three-Hop Local-Mode Asserted-Head Checker Bridge

Task 220 is limited to `BaseFourEdgeObjectModeThreeHopAssertedHead -> object`, `InnerFourEdgeObjectModeThreeHopAssertedHead -> BaseFourEdgeObjectModeThreeHopAssertedHead`, `MiddleFourEdgeObjectModeThreeHopAssertedHead -> InnerFourEdgeObjectModeThreeHopAssertedHead`, `OuterFourEdgeObjectModeThreeHopAssertedHead -> MiddleFourEdgeObjectModeThreeHopAssertedHead`, `TooDeepFourEdgeObjectModeThreeHopAssertedHead -> OuterFourEdgeObjectModeThreeHopAssertedHead`, one TooDeep reserve, and `FourEdgeLocalObjectModeThreeHopAssertedHeadPayloadBoundary: x is InnerFourEdgeObjectModeThreeHopAssertedHead;`. Task 74 supplies five real AST-derived object expansions and Task 198 supplies the real formula/checker consumer; Task 208 guards the immediate-edge sibling. The byte-for-byte unchanged `BindingThreeHopRadix` relation directly validates pairwise-distinct TooDeep-to-Outer, Outer-to-Middle, and Middle-to-Inner bare links; the Inner-to-Base-to-object tail is cycle-safe terminal normalization only and is never relation evidence.

The route preserves distinct TooDeep-subject and Inner-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes five expansions; and normalizes three known entries to one `BaseFourEdgeObjectModeThreeHopAssertedHeadDef` RHS-anchored `BuiltinObject` identity before one inferred variable and one zero-constraint/fact/candidate/diagnostic/deferred checked type assertion without object/set coercion. All 119 nonidentity definition orders, the finite structural/provenance/corruption matrix with independent guards for an unconnected unsupported deeper asserted head and an actual connected sixth-definition/sixth-edge asserted head, focused Tasks 208 and 211-219 regressions, bidirectional isolation against all 45 prior owners, immutable output, and a real frontend/resolver sidecar protect active runner 168. One active fixture with five shared plus one dedicated backlink accounts for 383 cases, 347 requirements, type-elaboration coverage 215/203, and pass/fail 199/184 without changing existing expectations. The Base full-distance assertion, generic reachability/widening/`qua`, declaration/theorem acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, object/set coercion, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 221 Exact Four-Edge Set-Terminal Formula-Side Four-Hop Local-Mode Asserted-Head Checker Bridge

Task 221 is limited to `BaseFourEdgeModeFourHopAssertedHead -> set`, `InnerFourEdgeModeFourHopAssertedHead -> BaseFourEdgeModeFourHopAssertedHead`, `MiddleFourEdgeModeFourHopAssertedHead -> InnerFourEdgeModeFourHopAssertedHead`, `OuterFourEdgeModeFourHopAssertedHead -> MiddleFourEdgeModeFourHopAssertedHead`, `TooDeepFourEdgeModeFourHopAssertedHead -> OuterFourEdgeModeFourHopAssertedHead`, one TooDeep reserve, and `FourEdgeLocalModeFourHopAssertedHeadPayloadBoundary: x is BaseFourEdgeModeFourHopAssertedHead;`. Task 74 supplies five real AST-derived set expansions and Task 197 supplies the real formula/checker consumer. The active closed `BindingFourHopRadix` relation directly validates pairwise-distinct TooDeep-to-Outer, Outer-to-Middle, Middle-to-Inner, and Inner-to-Base bare links; Base-to-set is cycle-safe terminal normalization only and is never relation evidence.

The active route preserves distinct TooDeep-subject and Base-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes five expansions; and normalizes three known entries to one `BaseFourEdgeModeFourHopAssertedHeadDef` RHS-anchored `BuiltinSet` identity before one inferred variable and one zero-constraint/fact/candidate/diagnostic/deferred checked type assertion. The finite contract covers all 119 nonidentity definition orders, every definition's structural variants, the complete reserve/formula/head/provenance/removal/corruption matrix including all four relation links and terminal corruption, independent unconnected-deeper and actual connected fifth-link guards, focused Task 207 and Tasks 211-220 regressions, bidirectional isolation against all 46 prior owners, immutable output, and a real frontend/resolver sidecar. One active fixture with five shared plus one dedicated backlink accounts for active runner 169 within 384 cases and 348 requirements, type-elaboration coverage 216/204, and pass/fail 200/184 without changing existing expectations. The object sibling, longer chains, imported-positive definitions, attributed/argument-bearing shapes, generic reachability/widening/`qua`, declaration/theorem acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. Checker source and module layout were unchanged.

## Task 222 Exact Four-Edge Object-Terminal Formula-Side Four-Hop Local-Mode Asserted-Head Checker Bridge

Task 222 is limited to `BaseFourEdgeObjectModeFourHopAssertedHead -> object`, `InnerFourEdgeObjectModeFourHopAssertedHead -> BaseFourEdgeObjectModeFourHopAssertedHead`, `MiddleFourEdgeObjectModeFourHopAssertedHead -> InnerFourEdgeObjectModeFourHopAssertedHead`, `OuterFourEdgeObjectModeFourHopAssertedHead -> MiddleFourEdgeObjectModeFourHopAssertedHead`, `TooDeepFourEdgeObjectModeFourHopAssertedHead -> OuterFourEdgeObjectModeFourHopAssertedHead`, one TooDeep reserve, and `FourEdgeLocalObjectModeFourHopAssertedHeadPayloadBoundary: x is BaseFourEdgeObjectModeFourHopAssertedHead;`. Task 74 supplies five real AST-derived object expansions and Task 198 supplies the real formula/checker consumer. The unchanged closed `BindingFourHopRadix` relation directly validates pairwise-distinct TooDeep-to-Outer, Outer-to-Middle, Middle-to-Inner, and Inner-to-Base bare links; Base-to-object is cycle-safe terminal normalization only and is never relation evidence.

The active route preserves distinct TooDeep-subject and Base-asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; consumes five expansions; and normalizes three known entries to one `BaseFourEdgeObjectModeFourHopAssertedHeadDef` RHS-anchored `BuiltinObject` identity before one inferred variable and one zero-constraint/fact/candidate/diagnostic/deferred checked type assertion without object/set coercion. The finite contract covers all 119 nonidentity definition orders, every definition's structural variants, the complete reserve/formula/head/provenance/removal/corruption matrix including all four relation links and `BuiltinSet` terminal corruption, independent unconnected-deeper and actual connected fifth-link guards, focused Task 208 and Tasks 211-221 regressions, bidirectional isolation against all 47 prior owners, immutable output, and a real frontend/resolver sidecar. One active fixture with five shared plus one dedicated backlink accounts for active runner 170 within 385 cases and 349 requirements, type-elaboration coverage 217/205, and pass/fail 201/184 without changing existing expectations. Relevant-crate and workspace verification passed. Longer chains, imported-positive definitions, attributed/argument-bearing shapes, generic reachability/widening/`qua`, object/set coercion, declaration/theorem acceptance, truth/facts, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source or module-layout change was required.

## Task 223 Exact Transparent Parenthesized Reserved-Variable Equality Checker Bridge

Task 223 is limited to `reserve x for set;` followed by `ParenthesizedReservedVariableEqualityPayloadBoundary: (x) = x;`. Chapter 13 requires the parenthesized expression to preserve the inner expression's type and contribute no change to FOL encoding. The active route consumes one real unrecovered `ParenthesizedTerm` with direct `(` / `)` tokens, exactly one nested `TermExpression`, and exactly one identifier `TermReference`. Task 119 supplies the real reserve extraction, `BindingEnv`, builtin-set type projection, and equality consumer.

The active route preserves independent wrapper, inner-reference, and direct-right sites/ranges in source payload metadata; resolves the inner and right `x` uses at source-order ordinals 1/2 to `BindingId(0)`; and transparently lowers the wrapper by reusing the inner reference's reserve-derived builtin-set type and value in the existing equality path. No separate parenthesis type, axiom, fact, FOL node, or synthetic child payload is permitted. The finite contract rejects direct/right/both/nested/empty/non-identifier/recovered/malformed variants and non-exact reserve/theorem/formula shapes; covers independent provenance, lookup, type-input, matched-output, and immutable-output corruption; and isolates all 52 prior reserved-variable binary-formula owners bidirectionally with a real frontend/resolver sidecar. One active fixture with four shared plus one dedicated backlink accounts for active runner 171 within 386 cases and 350 requirements, type-elaboration coverage 218/206, and pass/fail 202/184 without changing existing expectations. Focused, relevant-crate, and workspace verification passed. Arbitrary nesting/operands/precedence, formula grouping, implicit-closure materialization, equality truth/facts, theorem acceptance, proof/CoreIr/ControlFlowIr/VC, general child graphs, and broader term/formula semantics remain deferred. No checker source or module-layout change was required.

## Task 224 Exact Seven-Expansion Set-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 224 is limited to the seven ordered bare definitions `BaseMode -> set`, `ChainMode1 -> BaseMode`, through `ChainMode6 -> ChainMode5`, one `ChainMode6` reserve, and `LongLocalModeTwoHopAssertedHeadPayloadBoundary: x is ChainMode4`. Task 74 supplies real AST-derived expansions, Task 199 the real formula/checker consumer, and Task 211 the byte-for-byte unchanged closed `BindingTwoHopRadix`; Task 209 is an immediate-edge sibling guard only.

The active route preserves distinct `ChainMode6` subject and `ChainMode4` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4` links. The remaining tail is cycle-safe terminal normalization only. Three known entries normalize to the BaseModeDef-RHS `BuiltinSet` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 48 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 225 Exact Seven-Expansion Object-Terminal Formula-Side Two-Hop Local-Mode Asserted-Head Checker Bridge

Task 225 is limited to the seven ordered bare definitions `BaseObjectMode -> object`, `ChainObjectMode1 -> BaseObjectMode`, through `ChainObjectMode6 -> ChainObjectMode5`, one `ChainObjectMode6` reserve, and `LongLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is ChainObjectMode4`. Task 74 supplies real AST-derived object expansions, Task 200 the real formula/checker consumer, and Task 211 the byte-for-byte unchanged closed `BindingTwoHopRadix`; Task 210 is an immediate-edge sibling and Task 224 the set-terminal two-hop sibling.

The active route preserves distinct `ChainObjectMode6` subject and `ChainObjectMode4` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4` links. The remaining tail is cycle-safe object-terminal normalization only. Three known entries normalize to the BaseObjectModeDef-RHS `BuiltinObject` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons and no object/set coercion. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 49 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 226 Exact Seven-Expansion Set-Terminal Formula-Side Three-Hop Local-Mode Asserted-Head Checker Bridge

Task 226 is limited to the seven ordered bare definitions `BaseMode -> set`, `ChainMode1 -> BaseMode`, through `ChainMode6 -> ChainMode5`, one `ChainMode6` reserve, and `LongLocalModeThreeHopAssertedHeadPayloadBoundary: x is ChainMode3`. Task 74 supplies real AST-derived set expansions, Task 199 the real formula/checker consumer, and Task 217 the byte-for-byte unchanged closed `BindingThreeHopRadix`; Task 219 is the set-terminal three-hop longer-tail sibling, while Tasks 209/224 are the immediate/two-hop long-chain guards.

The active route preserves distinct `ChainMode6` subject and `ChainMode3` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3` links. The remaining tail is cycle-safe set-terminal normalization only. Three known entries normalize to the BaseModeDef-RHS `BuiltinSet` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 50 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, object-terminal and broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 227 Active Exact Seven-Expansion Object-Terminal Formula-Side Three-Hop Local-Mode Asserted-Head Checker Bridge

Task 227 is limited to the seven ordered bare definitions `BaseObjectMode -> object`, `ChainObjectMode1 -> BaseObjectMode`, through `ChainObjectMode6 -> ChainObjectMode5`, one `ChainObjectMode6` reserve, and `LongLocalObjectModeThreeHopAssertedHeadPayloadBoundary: x is ChainObjectMode3`. Task 74 supplies real AST-derived object expansions, Task 200 the real formula/checker consumer, and Task 217 the byte-for-byte unchanged closed `BindingThreeHopRadix`; Task 220 is the object-terminal three-hop longer-tail sibling, Task 226 the depth-matched set sibling, and Tasks 210/225 the immediate/two-hop object long-chain guards.

The active route preserves distinct `ChainObjectMode6` subject and `ChainObjectMode3` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3` links. The remaining tail is cycle-safe object-terminal normalization only. Three known entries normalize to the BaseObjectModeDef-RHS `BuiltinObject` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons and no object/set coercion. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 51 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, set-terminal and broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 228 Exact Seven-Expansion Set-Terminal Formula-Side Four-Hop Local-Mode Asserted-Head Checker Bridge

Task 228 is limited to the seven ordered bare definitions `BaseMode -> set`, `ChainMode1 -> BaseMode`, through `ChainMode6 -> ChainMode5`, one `ChainMode6` reserve, and `LongLocalModeFourHopAssertedHeadPayloadBoundary: x is ChainMode2`. Task 74 supplies real AST-derived set expansions, Task 199 the real formula/checker consumer, and Task 221 the byte-for-byte unchanged closed `BindingFourHopRadix`; Tasks 224/226 are the two/three-hop long-chain guards, Task 222 the object-terminal relation guard, and Task 227 the latest terminal guard.

The active route preserves distinct `ChainMode6` subject and `ChainMode2` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2` links. The remaining tail is cycle-safe set-terminal normalization only. Three known entries normalize to the BaseModeDef-RHS `BuiltinSet` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 52 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, object-terminal and broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 229 Active Exact Seven-Expansion Object-Terminal Formula-Side Four-Hop Local-Mode Asserted-Head Checker Bridge

Task 229 is limited to the seven ordered bare definitions `BaseObjectMode -> object`, `ChainObjectMode1 -> BaseObjectMode`, through `ChainObjectMode6 -> ChainObjectMode5`, one `ChainObjectMode6` reserve, and `LongLocalObjectModeFourHopAssertedHeadPayloadBoundary: x is ChainObjectMode2`. Task 74 supplies real AST-derived object expansions, Task 200 the real formula/checker consumer, and Task 221 the byte-for-byte unchanged closed `BindingFourHopRadix`; Tasks 225/227 are the two/three-hop object long-chain guards, Task 222 the object-terminal relation guard, and Task 228 the depth-matched set guard.

The active route preserves distinct `ChainObjectMode6` subject and `ChainObjectMode2` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2` links. The remaining tail is cycle-safe object-terminal normalization only. Three known entries normalize to the BaseObjectModeDef-RHS `BuiltinObject` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons and no object/set coercion. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 53 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, set-terminal and broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 230 Active Exact Seven-Expansion Set-Terminal Formula-Side Five-Hop Local-Mode Asserted-Head Checker Bridge

Task 230 is limited to the seven ordered bare definitions `BaseMode -> set`, `ChainMode1 -> BaseMode`, through `ChainMode6 -> ChainMode5`, one `ChainMode6` reserve, and `LongLocalModeFiveHopAssertedHeadPayloadBoundary: x is ChainMode1`. Task 74 supplies real AST-derived set expansions and Task 199 the real formula/checker consumer. The new closed `BindingFiveHopRadix` validates the exact five written links; Tasks 224/226/228 remain shorter-distance guards and Task 229 remains the latest terminal sibling.

The active route preserves distinct `ChainMode6` subject and `ChainMode1` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2 -> ChainMode1` links. `ChainMode1 -> BaseMode -> set` is cycle-safe terminal normalization only. Three known entries normalize to the BaseModeDef-RHS `BuiltinSet` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 54 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, object-terminal five-hop, broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 231 Active Exact Seven-Expansion Object-Terminal Formula-Side Five-Hop Local-Mode Asserted-Head Checker Bridge

Task 231 is limited to the seven ordered bare definitions `BaseObjectMode -> object`, `ChainObjectMode1 -> BaseObjectMode`, through `ChainObjectMode6 -> ChainObjectMode5`, one `ChainObjectMode6` reserve, and `LongLocalObjectModeFiveHopAssertedHeadPayloadBoundary: x is ChainObjectMode1`. Task 74 supplies real AST-derived object expansions, Task 200 the real formula/checker consumer, and Task 230 the byte-for-byte unchanged closed `BindingFiveHopRadix`; Task 229 remains the shorter-distance object sibling and Task 230 the depth-matched set sibling.

The active route preserves distinct `ChainObjectMode6` subject and `ChainObjectMode1` asserted symbols/sites/ranges, resolves ordinal 1 to `BindingId(0)`, consumes exactly seven expansions, and directly validates pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2 -> ChainObjectMode1` links. `ChainObjectMode1 -> BaseObjectMode -> object` is cycle-safe terminal normalization only. Three known entries normalize to the BaseObjectModeDef-RHS `BuiltinObject` identity before one inferred variable and one checked type assertion with zero constraints/candidates/facts/diagnostics/deferred reasons and no object/set coercion. All 5,039 nonidentity orders, finite structural/provenance/corruption coverage, all 55 prior owners, immutable output, focused siblings, and a real sidecar protect the route. Focused, relevant-crate, and workspace verification passed. Generic reachability, imported-positive definitions, broader chains, proof/CoreIr/ControlFlowIr/VC, and other downstream payloads remain deferred. No checker source or module-layout change was required.

## Task 233 Active Exact Transparent Parenthesized Builtin-Object Reserved-Variable Equality Checker Bridge

Task 233 is limited to `reserve x for object;` followed by `ParenthesizedReservedObjectVariableEqualityPayloadBoundary: (x) = x;`. Chapter 13 requires the real unrecovered `ParenthesizedTerm` to preserve its inner identifier's type and add no FOL meaning. Task 223 supplies the exact single-left-wrapper producer; Task 188 supplies real object reserve extraction, `BindingEnv`, builtin-object projection, and equality consumption. The active implementation parameterizes only the private parenthesized extraction/output assertion path by an exact static config. Task 223 continues rejecting object reserves, Task 188 continues rejecting parenthesized operands, and the new public route owns only their exact intersection.

The route preserves independent wrapper, inner-reference, and direct-right sites/ranges; resolves the two `x` uses at source-order ordinals 1/2 to `BindingId(0)`; and transparently reuses one canonical `BuiltinObject` identity for two inferred variables, two ordered expected constraints, and one fact/candidate/diagnostic/deferred-free checked equality. It creates no independent wrapper type/value, object/set coercion, axiom, fact, FOL node, or child payload. The finite contract rejects non-exact wrapper/reserve/theorem/formula shapes, covers provenance/lookup/type/matched-output corruption, proves immutable output, isolates all 53 prior binary-formula owners bidirectionally, and uses a real frontend/resolver sidecar. Arbitrary parentheses/operands/precedence, formula grouping, closure/order materialization, equality truth/facts, theorem acceptance, proof/CoreIr/ControlFlowIr/VC, child graphs, and broader semantics remain deferred. No checker source or module-layout change was required.

## Task 234 Active Exact Seven-Expansion Set-Terminal Formula-Side Six-Hop Local-Mode Asserted-Head Checker Bridge

Task 234 is limited to the seven ordered bare definitions from `BaseMode -> set` through `ChainMode6 -> ChainMode5`, one `ChainMode6` reserve, and `LongLocalModeSixHopAssertedHeadPayloadBoundary: x is BaseMode`. Specs 03/04/07/13/14/16 directly require mode unfolding, reserved theorem-variable typing, and static admissibility of the asserted type. Task 74 supplies all seven real AST-derived expansions and Task 199 supplies the real reserve/BindingEnv/type-assertion checker consumer.

The active implementation adds a closed `BindingSixHopRadix` relation that directly validates the six pairwise-distinct bare links `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2 -> ChainMode1 -> BaseMode`; `BaseMode -> set` remains terminal-normalization evidence only. It preserves distinct raw subject/asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; normalizes all three known type entries to one BaseModeDef-RHS `BuiltinSet`; and records one inferred variable plus one zero-constraint/fact/candidate/diagnostic/deferred checked assertion. The contract covers all 5,039 nonidentity expansion orders, finite structural/provenance/removal/corruption cases, immutable output, all 56 prior owner routes bidirectionally, focused siblings, and a real frontend/resolver sidecar. Generic reachability/widening/`qua`, object-terminal/imported-positive/attributed/argument-bearing heads, acceptance, truth/facts, child graphs, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source/API/module-layout change was required.

## Task 236 Active Exact Seven-Expansion Object-Terminal Formula-Side Six-Hop Local-Mode Asserted-Head Checker Bridge

Task 236 is limited to the seven ordered bare definitions from `BaseObjectMode -> object` through `ChainObjectMode6 -> ChainObjectMode5`, one `ChainObjectMode6` reserve, and `LongLocalObjectModeSixHopAssertedHeadPayloadBoundary: x is BaseObjectMode`. Specs 03/04/07/13/14/16 directly require mode unfolding, reserved theorem-variable typing, and static admissibility of the asserted type. Task 74 supplies all seven real AST-derived object expansions and Task 200 supplies the real reserve/BindingEnv/type-assertion checker consumer.

The active implementation reuses the closed `BindingSixHopRadix` byte-for-byte and directly validates the six pairwise-distinct bare links `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2 -> ChainObjectMode1 -> BaseObjectMode`; `BaseObjectMode -> object` is terminal-normalization evidence only. It preserves distinct raw subject/asserted symbols, sites, and ranges; resolves ordinal 1 to `BindingId(0)`; normalizes all three known type entries to one BaseObjectModeDef-RHS `BuiltinObject`; and records one inferred variable plus one zero-constraint/fact/candidate/diagnostic/deferred checked assertion without object/set coercion. The contract covers all 5,039 nonidentity expansion orders, finite structural/provenance/removal/corruption cases, immutable output, all 57 prior owner routes bidirectionally, focused siblings, and a real frontend/resolver sidecar. Generic reachability/widening/`qua`, imported-positive/attributed/argument-bearing heads, acceptance, truth/facts, child graphs, proof/CoreIr/ControlFlowIr/VC, and general chain semantics remain deferred. No checker source/API/module-layout change was required.

## Task 241 Active Exact Transparent Parenthesized Reserved-Variable Inequality Checker Bridge

The active source is exactly `reserve x for set; theorem
ParenthesizedReservedVariableInequalityPayloadBoundary: (x) <> x;`. Chapters 04,
13, 14, and 16 derive the complete intent: the reserved theorem variable has its
written builtin-set type, parentheses preserve that type without adding FOL
meaning, `<>` is one builtin atomic inequality, and the formula is a theorem
statement. Task 223 supplies the real unrecovered one-child `ParenthesizedTerm`;
Task 121 supplies the existing real inequality consumer.

The route validates one wrapper with one inner identifier `x` and one direct
right `x`, resolves the inner/right references at ordinals 1/2 to `BindingId(0)`,
and transparently reuses one canonical reserve-derived `BuiltinSet`. Only the
inner/right sites produce two inferred variable terms and two ordered expected
constraints; the wrapper produces no independent term/type/formula node. The
result is one fact/candidate/diagnostic/deferred-free `Checked Inequality` before
desugaring. Distinct Task 241 key/config/roles call private binary-formula-generic
parenthesis helpers; the Task 223/233 equality wrappers/configs/routes remain
closed and unchanged.

The executable contract rejects direct/right/both/nested/empty/nonidentifier/
recovered/malformed operands, wrong labels/operators/reserves/types/status/items,
exact parenthesized membership, and exact builtin-object `<>`; independently
corrupts wrapper/inner/right provenance, binding/ordinal, roles/expected input,
canonical source, and matched config; proves output immutability; retains
focused Task 223/233 behavior; isolates all 52 direct plus both parenthesized
equality owners bidirectionally; and uses the real frontend/resolver sidecar.
Parenthesized membership, imported or other parenthesized variants, arbitrary
parentheses/precedence, formula grouping, closure/order, inequality desugaring/
truth, acceptance, proof/CoreIr/ControlFlowIr/VC, child graphs, and downstream
payloads receive no Task 241 credit. No checker source/API/module-layout change
was required.

## Task 242 Active Exact Transparent Parenthesized Builtin-Object Reserved-Variable Inequality Checker Bridge

The active source is exactly `reserve x for object; theorem
ParenthesizedReservedObjectVariableInequalityPayloadBoundary: (x) <> x;`.
Chapters 03, 04, 13, 14, and 16 derive builtin-object typing, reserved theorem-
variable typing, type/FOL-transparent parenthesization, atomic inequality, and
the theorem formula. Task 233 supplies the real unrecovered one-child object
`ParenthesizedTerm`; Task 190 supplies the existing real builtin-object
inequality consumer.

The route validates one wrapper with one inner identifier `x` and one direct
right `x`, resolves the inner/right references at ordinals 1/2 to `BindingId(0)`,
and transparently reuses one written-`object`-anchored canonical `BuiltinObject`.
Only the inner/right sites produce two inferred terms, six type entries, and two
ordered expected constraints; the wrapper produces no independent term/type/
formula node. The result is one fact/candidate/diagnostic/deferred-free
`Checked Inequality` before desugaring, without object/set coercion. A distinct
Task 242 key/config/roles calls the unchanged private binary-formula parenthesis
helpers. The preceding Task 188 route and Tasks 190/223/233/241 routes remain
closed and unchanged.

The executable contract rejects direct/right/both/nested/empty/nonidentifier/
recovered/malformed operands, wrong labels/operators/reserves/types/status/items,
exact parenthesized membership, and builtin-set variants; independently corrupts
wrapper/source-wrapper, inner/right provenance, binding/ordinal, builtin head,
roles/source ranges/canonical bridge, expected input, and matched Task 233/241
configs; proves immutable output and mismatched-module rejection; isolates all
52 direct plus three parenthesized prior owners bidirectionally; retains focused
Tasks 190/223/233/241 behavior; and uses the real frontend/resolver sidecar.
Parenthesized membership, imported or other parenthesized variants, arbitrary
parentheses/precedence, formula grouping, inequality desugaring/truth,
acceptance, child graphs, and downstream payloads receive no Task 242 credit.
Missing imported expansion/evidence/signature payloads and proof/CoreIr/
ControlFlowIr/VC remain deferred. No checker source/API/module-layout change was
required.

## Task 243 Active Exact Transparent Parenthesized Reserved-Variable Membership Checker Bridge

The active source is exactly `reserve x for set; theorem
ParenthesizedReservedVariableMembershipPayloadBoundary: (x) in x;`. Chapters
04, 13, 14, and 16 derive reserved theorem-variable typing, type/FOL-transparent
parenthesization, atomic membership, and the theorem formula. Task 223 supplies
the real unrecovered one-child `ParenthesizedTerm`; Task 120 supplies the
existing real membership consumer and its direct-right expected-set producer.

The route validates one wrapper with one inner identifier `x` and one direct
right `x`, resolves those references at ordinals 1/2 to `BindingId(0)`, and
transparently reuses one written-`set`-anchored canonical `BuiltinSet`. Only the
inner/right sites produce two inferred terms. The exact membership contract has
five type entries and one right-owned expected-set constraint, with no left
expected input; the wrapper produces no independent term/type/formula node. The
result is one fact/candidate/diagnostic/deferred-free `Checked Membership`.

The executable contract rejects direct/right/both/nested/empty/nonidentifier/
recovered/malformed operands, wrong labels/operators/reserves/types/status/items,
object reserve and prior parenthesized equality/inequality shapes; independently
corrupts wrapper/inner/right/formula provenance, binding/ordinal, result head,
roles/source ranges/canonical bridge, unexpected left expected input, wrong or
missing right expected input, and matched prior configs; proves immutable output
and mismatched-module rejection; isolates all 52 direct plus four parenthesized
prior owners bidirectionally; retains focused Tasks 120/223/233/241/242 behavior;
and uses the real frontend/resolver sidecar. This discharges the old extraction
gap only for the exact source above. Object-left/set-right parenthesized
membership, active imported provenance, arbitrary parentheses/precedence,
formula grouping, truth/facts, acceptance, child graphs, and downstream payloads
receive no Task 243 credit. Missing imported expansion/evidence/signature
payloads and proof/CoreIr/ControlFlowIr/VC remain deferred. No checker source/
API/module-layout change was required.

## Task 244 Active Exact Transparent Parenthesized Heterogeneous Reserved-Variable Membership Checker Bridge

The active route is intentionally exact:

```mizar
reserve x for object;
reserve y for set;
theorem ParenthesizedHeterogeneousReserveMembershipPayloadBoundary: (x) in y;
```

The real Task 233 object `ParenthesizedTerm` producer supplies the wrapper/inner
provenance and the real Task 125 heterogeneous membership consumer supplies the
two-binding formula path and direct-right expected-set input. The private helper
accepts a finite config containing the exact reserve count, ordered binding
spellings and type heads, left/right binding indices, and shared/distinct type-
range requirements. It rejects missing, reordered, merged, repeated,
attributed, or extra reserves and collapsed or reversed type ranges. The five
earlier parenthesized routes retain their previous configs and output contracts.

The inner `x` and direct-right `y` resolve over the complete source-ordered
environment at ordinals 2 and 3 to `BindingId(0)` and `BindingId(1)`. Transparent
lowering emits no wrapper value/type/formula reference. The checker output has
two inferred operands, exactly five type entries, separate normalized
`BuiltinObject` and `BuiltinSet` identities anchored to their written reserve
ranges, no left expected input, exactly one right-owned expected-set constraint,
and one fact/candidate/diagnostic/deferred-free checked membership. It performs
no object/set coercion.

The finite positive and near-miss matrix, payload-corruption and immutable-
output probes, all 57 prior owners in both directions, focused Tasks
120/125/223/233/241/242/243 regressions, the real active imported-mode-gap
fixture with its existing two diagnostic keys, and a real frontend/resolver
sidecar define the boundary. The active runner is 186, with metadata 401/365,
type 233/221, and pass/fail 217/184; five shared references and one dedicated
requirement trace the fixture. Only this exact source discharges the extraction
gap. Other parenthesized operands/shapes, imported-positive provenance,
precedence and formula grouping, implicit closure materialization, membership
truth/facts, theorem acceptance, child graphs, and downstream payloads receive
no Task 244 credit. Missing imported expansion/evidence/signature payloads and
proof/CoreIr/ControlFlowIr/VC remain deferred. No checker source/API/module-
layout change is required.

## Task 245 Active Exact Transparent Right-Parenthesized Reserved-Variable Membership Checker Bridge

The active route accepts only:

```mizar
reserve x for set;
theorem RightParenthesizedReservedVariableMembershipPayloadBoundary: x in (x);
```

The parser produces exactly one unrecovered one-child `ParenthesizedTerm` on
the right operand. A Task-245-only config, stable invalid-payload key, and
left-result/right-result/right-expected roles retain an explicit `Right` side in
the extracted and built payload. The direct-left range precedes the wrapper;
the wrapper strictly contains only the right-inner range; the formula contains
both operands; and wrapper, left, right-inner, and formula sites remain distinct.

Both semantic identifiers resolve through the complete reserve `BindingEnv` at
ordinals 1/2 to `BindingId(0)`. Transparent lowering produces two inferred
variables and exactly five type entries sharing one written-range-anchored
`BuiltinSet`. There is no left expected input; the sole expected-set constraint
is owned by the right-inner site. The result is one checked membership without
facts, candidates, diagnostics, deferred work, coercion, or wrapper-owned term,
type, formula, or expected input.

The executable boundary covers exact and finite near misses, independent side/
config/range/provenance/role/expected-input corruptions, matched Task-243-vs-
Task-245 rejection, immutable output, mismatched modules, all 58 prior binary
owners in both directions, all six earlier `Left` configs, Task 120, and a real
frontend/resolver sidecar. Active runner 187 is traced by four shared references
and one dedicated row within plan 402/366, type 234/222, pass/fail 218/184.
Other operands, nesting, formula grouping, truth/facts, acceptance, imported-
positive provenance, child graphs, and downstream payloads receive no credit;
missing imported expansion/evidence/signature and proof/CoreIr/ControlFlowIr/VC
remain deferred. No checker source/API/module-layout change was required.

## Task 246 Active Exact Transparent Parenthesized Two-Edge Local-Mode Reserved-Variable Equality Checker Bridge

The route accepts only the exact ordered Base-to-set, Middle-to-Base, and Outer-
to-Middle bare definitions followed by an Outer reserve and `(z) = z`. A
Task-246-only config conditionally extends the private parenthesized node guard
only when mode definitions are expected. It keeps the wrapper, formula, inner-
left, and direct-right sites distinct, resolves ordinals 1/2 to `BindingId(0)`,
and passes three real `ModeExpansion`s with four raw Outer role inputs into the
unchanged equality checker. The output has one Base-RHS `BuiltinSet`, two
inferred variables, six type entries, two ordered expected constraints, and one
checked equality with no facts, candidates, diagnostics, deferred work, or
wrapper-owned semantic entry. Finite order/shape/provenance/corruption,
immutable/module, Tasks 134/223, all 59 prior owners, and the real sidecar bound
the route. Active runner 188 is traced in plan 403/367, type 235/223, pass/fail
219/184. Broader semantics and downstream payloads remain outside credit.

## Task 266 Exact Task-180 Final Statement Handoff

Task 266 preserves the already checked Task-180 contradiction leaf through the
final checker boundary. `TermFormulaInferenceOutput` now retains its source and
module identities; `try_infer` rejects a resolver/binding module mismatch.
`FormulaInput` and `CheckedFormula` retain the formula source range and recovery
state. `CheckedStatementOwner::validate_exact_local_theorem` is the only
resolver-environment seam for this task: it accepts exactly one unrecovered,
same-source local theorem whose symbol, theorem definition, contribution,
range, module, and semantic origin agree.

The supported source remains exactly
`SourceDerivedContradictionConstantBoundary: contradiction`. The checker
consumer must produce one normal `Checked` `FormulaKind::Contradiction` with no
terms, asserted type, expected constraints, candidates, facts, deferred
reasons, or diagnostics. Missing, duplicate, recovered, imported, conflicting,
cross-module, or otherwise mismatched theorem owners fail before final
projection. This contract publishes neither truth nor facts, does not accept
the theorem, and creates no proof status, skeleton, terminal goal, CoreIr,
ControlFlowIr, or VC payload. Task 267 owns the omitted-justification proof
contract; Task 268 owns its later implementation.

### Task 267 Authenticated Owner Visibility Target

Task 267 requires Task 268 to extend `CheckedStatementOwner`, not to trust
literal proof-intent values. `validate_exact_local_theorem` must independently
validate that the exact resolver `SymbolEntry` is `Visibility::Public` with
`ExportStatus::Exported`, that its theorem definition has matching public
visibility and the already validated origin/contribution, and then preserve
those two resolver facts on `CheckedStatementOwner`. Public/exported remains a
name-visibility property, not theorem acceptance.
Task 268 exposes public `visibility()` and `export_status()` getters while
keeping the stored fields private.

The Task-268 proof bundle receives that authenticated owner by reference.
`ResolvedTypedAst` assembly compares the proof-intent row's owner visibility
and export status to the preserved owner fields before publishing any proof
table. Tests must mutate the authenticated owner independently from the row,
and mutate each row field independently from the owner; every mismatch returns
an error with no proof/proof-node/terminal table. This exact extension changes
no formula checking, facts, acceptance, broader owner kind, or raw-syntax
boundary.

### Task 268 Authenticated Owner Visibility Completion

`validate_exact_local_theorem` now independently rejects a non-public or
non-exported resolver symbol and a theorem definition whose visibility is not
public. `CheckedStatementOwner` stores the validated visibility/export facts
privately and exposes read-only getters. Unit tests corrupt the symbol
visibility, export status, and definition visibility independently; proof
assembly separately rejects an authenticated-owner/intent-row mismatch. These
facts remain resolver name-visibility evidence only and confer no theorem
acceptance.

### Task 258A Frozen Owner Reuse

Task 258A reuses `CheckedStatementOwner::validate_exact_local_theorem` as
one part of a stricter source-statement transaction. The new producer also
cross-checks the exact resolver theorem `LabelEntry` and contribution
identity; it does not add another owner constructor or relax the validator's
single-local-theorem, normal-origin, public/exported contract. The checked
owner is provenance evidence only. No formula checking, fact recording,
proof intent, or theorem acceptance enters `type_checker`.

## Step 5C.1 variable semantics

The checker owns a syntax-free transaction over resolver-authenticated bindings. It
owns explicit/reserved types, builtin widening and proof-required narrowing,
identity-projects them through `BindingEnv`, then owns transparent local
definitions and bounded `let`/`take` thesis transitions. Discharge is limited to
facts, reflexivity, widening, and definitional reduction; proof search and
theorem acceptance remain downstream. Implicit `let` inherits only an
authenticated prior root reservation, local aliases reduce by binding identity,
and recursive inline definitions fail closed through a cycle guard.

## Unbounded template type checking

`check_source_unbounded_template_types(&SurfaceResolvedArena, &SymbolEnv) -> Result<(), String>` authenticates local source/environment provenance before checking the explicit identity-functor and predicate-formal theorem profiles. Resolver declaration IDs distinguish abstract type, predicate and term formals; abstract types never become builtin set or fabricated symbols. Identity signatures, bracket loci, result types and bodies must share the actual declared type/binding identities before concrete substitution. Each theorem and proof-local call is checked independently through existing concrete type/term machinery after the actual set substitution.
The predicate profile checks each quantified argument against its actual `pred(T)` domain and checks connective/quantifier typing; no truth or proof credit follows. Explicit bracket count mismatch alone yields `templates.argument.arity_mismatch`; omitted-argument inference remains unsupported and cannot yield that key. Unsupported signatures, bodies, scopes, bounds and actuals fail closed. The checker owns this resolved-shape reader: only the exact `use mizar_syntax::ast::{SurfaceNodeKind as K, SurfaceTokenKind};` import is permitted here alongside registration intake; other syntax imports and dependency restrictions remain unchanged. No accepted facts, sethood, Core/VC outputs or Task277B credit are produced.
Tests cover source-derived symbolic and concrete judgments, both call sites, renaming, foreign/duplicate/recovered owners, formal/body/domain mutations and omitted versus explicit arguments.

The same operation admits one preceding bare structure with a required builtin-set field, a type formal bounded by that actual structure, and a selector-valued set-result functor. Existing definition-only structure checking authenticates the real constructor/member and required-field witness; source formal identities remain distinct from global symbols.
The actual T token supplies a definition-parameter binding for the schema structure object. Its T.carrier selector references the actual member and must have the declared set result; x:T and the functor locus remain symbolic element-type identities, never normalized as the structure itself. No fake SymbolId(T), generated object identity or sethood fact is introduced.
Both theorem/proof calls are authenticated before a supported builtin actual lacking the real structure bound produces templates.argument.bound_violation. Valid declaration-only bodies pass without fabricated instantiation. Other actual/view/inheritance/attribute profiles remain unsupported, not bound negatives; no proof, coherence acceptance or Task277B credit follows.

## Source functor property typing

`TermFormulaChecker::check_source_functor_property(&SurfaceResolvedArena, &SymbolEnv, &TypedArena)` returns existing `(BindingEnv, TermFormulaInferenceOutput, InitialObligationTable)` in `Result<_, String>`. It authenticates complete source/environment/neutral-typed correspondence and the binary builtin-set functor, ordered bound loci, operator declaration, actual two-element set-enumeration body, declared set result and commutativity owner/justification. Actual bindings and every body occurrence are checked before success; property arity alone cannot bypass the body.
The sole initial obligation is Pending FunctorPropertyCorrectness, tied to the actual functor/property and ordered loci through existing goal/provenance keys. This checker-local request is not a canonical formula or proof: nonsymmetric well-typed bodies still owe the obligation. Generic TypedAst installation rejects this kind without its owning source path; no acceptance, rewrite rule, Core/VC handoff or Task260 profile expansion follows.

## Ordinary predicate application checking

The single-candidate profile of `check_source_distinct_loci_overloads` also checks one binary predicate over a bare local structure with a required builtin-set field. It authenticates ordered loci, actual bindings, selector-equality body, segment polarity and both calls; predicate candidates have no term result.
Only actual Known set-to-structure viability rejections at authenticated argument indices yield `predicates.application.argument_type_mismatch`; coarse MissingEvidence/NoMatch or unrelated diagnostics cannot. No proof, unfolding or acceptance follows; C13/C3 profiles and atomic-formula transport stay bounded.

`TermFormulaChecker::check_source_predicate_statements(&SurfaceResolvedArena, &SymbolEnv, &TypedArena)` returns existing `(BindingEnv, TermFormulaInferenceOutput, TypedAst)` after authenticating one local binary builtin-set predicate and its theorem/header and proof-local calls.
It replays source/environment identity, checks the real declaration, ordered loci, body equality or negated equality, and distinct quantified/proof bindings; existing inference must establish Known actual and expected argument types with identical normalized identities. Open predicate candidates are never treated as complete checking.
The returned AST installs existing primary and atomic handoffs for finite local binary chains in either call context: each physical operand occurs once, adjacent segments share its actual boundary edge, and each segment retains the actual predicate identity and positive/`does not`/`do not` polarity sites. Authenticate both formal positions of shared operands through their genuine written formal type. The body polarity cannot cancel call polarity; header/proof agreement or theorem truth is not checked here.
Only the direct operation grants this bounded statement-check result; transport requests stay unresolved data. No unfolding, facts, proof acceptance, Task274, Core/VC or new source-family installation authority follows.

## Source functor synonym typing

`check_source_functor_synonym_types(&SurfaceResolvedArena, &SymbolEnv, &TypedArena, RelationKind)` returns existing `(TypeNormalizationOutput, OverloadCollectionOutput, CandidateViabilityOutput)` in `Result<_, String>`. It authenticates a two-locus builtin-set functor returning a parameter, actual synonym-target relation and locus bijection, then checks both theorem/proof-local calls, arguments, return and equality operand types.
Collection arguments are the actual occurrence sites in original-constructor order; source spelling and binding identities remain intact. Every actual viability decision must succeed before results are returned. The direct checker operation grants no unfolding, theorem/coherence proof, registration acceptance or general overload selection; C3/C13 profiles and source-application transport are unchanged.

The explicit Synonym profile preserves the functor behavior above. Antonym instead authenticates a binary builtin-set predicate with its actual negated-equality body and two positive predicate segments; candidates have result=None and retain original-root ordered arguments. Existing RelationMetadata(Antonym, target) preserves inversion separately from body negation; no inverse fact or canonical formula is invented. Other relation kinds and signed/chained segments fail closed.

## Distinct-loci overload source checking

`check_source_distinct_loci_overloads(&SurfaceResolvedArena, &SymbolEnv, &TypedArena, single_structure_candidate: bool, registrations: Option<&RegistrationDatabase>)` returns the existing `(TypeNormalizationOutput, OverloadCollectionOutput, TemplateExpansionOutput, CandidateViabilityOutput, SpecificityGraphOutput, OverloadSelectionOutput, Option<(ExistentialGateOutput, CoercionCheckingOutput)>)` in `Result<_, String>`. It authenticates complete source/environment/typed correspondence, resolves ordinary parameters and theorem/proof binders, checks the set identity and structure selector definitions, and normalizes all signatures and actual types in one table. Definition-only structure checking authenticates members; the source intake checks the required field is builtin set and applies §17.3.4’s constructor-witness rule. It invents neither variable symbols nor accepted registrations.
In the strict profile, both source applications collect both visible ordinary roots and consume the unchanged overload stages. Viability follows actual argument types; exposed result types follow selected declarations. Expected theorem types and citations cannot choose a root. Unsupported profiles, attributed actuals, templates, redefinitions and ambiguity inputs fail closed; no proof, registration acceptance, views or Core/VC credit follows. Existing explicit-payload overload boundaries and syntax-import restrictions remain intact. Tests inspect all existing outputs, both roots/sites, the other-root structure-argument variation, renaming, owner/binder/member/type/order corruption and complete source provenance.

The positive C13 profile passes `(false, None)`, preserving its two roots and successful selection requirement. C3 passes
`true` only for one ordinary structure-selector functor and both theorem/proof-local calls, without
requiring a citation. This profile retains all declaration/member/binder/type authentication and
builtin-field constructor inhabitation, and permits genuine `NoMatch` in the existing output tables.
Only a viability rejection whose actual type is known builtin set and whose parameter is the
actual authenticated structure may yield `types.application.argument_type_mismatch`; generic
`MissingEvidence`, empty graphs or unrelated diagnostics are insufficient. Every call is accounted
for, including valid controls; no selected root or exposed result is fabricated for rejected calls.
Neither profile admits attributed/inherited/imported targets, synthetic accepted facts or proof credit.

### Attributed-set overload consumer

The implemented `(false, Some(registrations))` profile admits the same two-attribute/three-registration source authenticated by [registration intake](./registration_resolution.md#three-registration-source-proof-extension); other profiles pass `None` and retain their behavior.
The caller must run the [fresh proof facade](../../mizar-proof/en/status.md#three-registration-source-proof-extension) immediately before this call on the same immutable source, typed arena and environment. Database/source matching is structural validation, never proof authentication or a transferable receipt.
Authenticate both actual ordinary declarations, separate parameters/header/proof bindings, every term/type owner and complete-registration-before-use order. Normalize all signatures and actuals in one table; compare attribute identities and arguments independently of spelling and source ranges.
Evaluate each attributed binder's exact full-pattern gate against its genuine same-source registration: both functor parameters and the theorem/proof-local binders. No bare-set witness or union of singleton registrations may license a conjunction binder.
Check both written identity bodies against their bare-set returns and each call against each parameter using the actual shared radix, normalized arguments and attribute inclusion. Only successful source-derived relations may enter existing widening/coercion checking; generic BuiltinRadix evidence alone does not establish compatibility. Retain actual sites, source/target types, available coercions and Known support facts; no pending, degraded or assumed evidence is consumable.
This profile has no conditional registrations, so the declared attribute sets are their closures. Derive each parameter comparison from those sets, then consume collection, expansion, viability, specificity and selection without changing their explicit-payload boundary. Missing comparisons are blocked, not incomparable.
The unchanged ambiguity source yields both viable distinct roots, their actual incomparability and `Ambiguous` at both calls. Singleton-actual controls yield real rejection and unique selection. Expected result types, equal bodies/returns, names and source order cannot break the tie; ambiguous calls expose no selected result.
The appended output is `Some((ExistentialGateOutput, CoercionCheckingOutput))` for this profile and `None` otherwise; all coercion/type references use the returned normalization's table. No theorem/coherence acceptance, general closure/imports, C3 widening or Step6/MVM follows.

## Static source algorithm checking

Before bounded block/arity checks, `check_source_algorithm_types` rejects a
clean typed, physically semicolon-terminated bodyless declaration's direct
`AlgorithmDecreasingClause` with internal reason
`algorithms.external_decreasing:<start>..<end>` at that clause's byte range
(§20.1.1; #252 R2 / #245 D3). Source/typed authentication and recovery refusals
keep priority. Body-local/sibling clauses do not attach to another declaration.
No type/arity acceptance, public diagnostic, Native Binding or proof authority changes.

A structural range/collection profile admits one top-level loop then return, variable operands and equality invariants/assertions. Bounds/domain/step use the outer context; the immutable implicit binder and its uses have a distinct loop context/scope and no written type guard. Object is only the universal top type: no Nat/positive-step, finite/set/sequence or termination fact follows. Binder escape/mutation, processed, nesting and declarations refuse; Core transports the shell without computational authority.

### Selected direct-call dependencies
`check_source_algorithm_call_targets(source, symbols, typed)` authenticates the complete neutral source projection and returns separate maps for ordinary definiens references, algorithm-body applications and original synonym declarations. Each `SymbolRef` retains its actual use or declaration range.
Resolver owns names, scope, declaration identities and dependency/group graphs; the private `source_overload` operation owns checked selection through the existing normalization, collection, expansion, viability, specificity and selection stages. A sole candidate still requires actual argument-type evidence.
The original variable-actual profile covers unary same-module direct calls with builtin set/object signatures and definition-parameter actuals, including exact direct synonym chains with a checked locus bijection. For multi-argument object Algorithm calls, match the original operand paths and arity before selecting direct caller parameters. Repeated variable reads retain separate sites. This selects a dependency only. The [ground profile](#typed-ground-invocations) additionally selects ordered numeral actuals for explicit plain object algorithm signatures. Overloads, local binders, reserve/import-alias lookup, templates, attributed types, conversions and qualified/imported callees remain unselected. Invalid source/environment/typed associations refuse atomically.
The test consumer passes the distinct reference/application maps and original links to the existing Resolver dependency and recursive-group APIs. Missing body selections keep groups incomplete. The maps establish dependency identity only; the algorithm typing seal below, general call lowering and proof/termination/promotion/cycle acceptance remain separate.

`check_source_algorithm_types(&SurfaceResolvedArena, &TypedArena, &SymbolEnv)` returns opaque borrowed `SourceAlgorithmCheck` after complete source/environment/neutral-typed and algorithm-owner authentication. A unary set signature requires one direct variable return and a set result. Existing BindingEnv and term/formula inference preserve the parameter, sequential initialized var/const/ghost-var bindings, declaration/use identity, inferred types and expected return type. The flat contract profile additionally admits direct-variable assignment, equality or single prefix-negated equality assertions and a final return; destination references carry actual BindingIds without reading their values, and result is visible only in optional equality ensures. Declaration ordinals govern shadowing and forward references; formula ownership distinguishes assertions from ensures without assuming either. Prefix negation is supported for assertions, bounded if conditions and the bounded while guard: retain its real node, equality child and separately checked operand occurrences; no negated ensures/requires or formula shortcut is admitted. The seal exposes immutable typed/binding/inference/owner data, never raw resolver authority. Dotted destinations, annotations beyond the supported loop invariants, justifications, other contracts, control flow beyond the documented bounded shells, nested snapshots, calls and literals other than the nullary object numeral `0` remain unsupported. A separate empty-interface profile authenticates an earlier zero-parameter void algorithm with bare return and the later claim target through the actual local algorithm symbol; its empty binding/inference tables describe only that algorithm. The nested theorem remains owned by `check_theorem_skeletons`; no proof, totality or registration approval follows.

The A-BOOL entry `check_source_boolean_algorithm_types` delegates to the same checker with the actual library Mode symbol/environment. It retains `TypeHeadRef::Mode`, complete source/typed correspondence, the explicit base.boolean import, immutable input/result identities and false/true term sites. Its private inference path preserves only that exact nominal Mode with no arguments or attributes; ordinary normalization is unchanged. This provisional typing profile requires a complete normal return or explicit failure on each final branch, rejects executable choice and grants no foundation or E2/E4 credit; the VC consumer authenticates the selected library before admission. For terminating Boolean Algorithms, check the optional label and colon separately from the actual public name.

Following public theorems retain exact Boolean literal equations, earlier local citations and ordered applications of that same resolved Algorithm. Each computation has its own evidence, timeout and nest options after its calls. Invalid, repeated, retired and misplaced options refuse admission. The checked projection supplies no facts.


The object profile authenticates nested return/fail/if statements and equality conditions through existing binding inference. Failure requires `fail("literal");` and is runtime-only in a nonterminating object algorithm; branch declarations/snapshots remain refused.

### Bounded unary child-call request

`check_source_unary_child_call(source, symbols, typed)` separately authenticates two public same-module unary object algorithms in distinct definition blocks: the earlier callee returns its formal and the later caller returns one selected direct application to its own parameter. The borrowed opaque seal retains actual source/declaration, scoped BindingEnv and normalized type associations; existing checked call selection owns the callee choice. One optional caller `ensures result = <caller parameter>` authenticates the implicit result separately from the scoped parameter in existing binding/inference tables; callee contracts, other clauses and a clause-bearing parameter named `result` remain refused. Optional terminating flags retain declaration intent only. Unsupported syntax, recursion, incomplete selection, foreign/recovered source or mismatched neutral typed/environment associations refuse atomically. This profile grants no substitution, normal-return evidence, VC admission, promotion or execution and leaves the static algorithm seal unchanged.

### Algorithm ordinary occurrence intake

After existing symbol/source/neutral authentication, the object-result branch consumes [Resolver ordinary occurrences](../../mizar-resolve/en/names.md#algorithm-ordinary-variable-occurrences). Actual binder node/range/kind/scope maps each source declaration to the Checker BindingId at its existing insertion point; generated result remains separate. Complete reference coverage and role/identity checks make Resolver targets determine ordinary uses, with no BindingEnv name lookup fallback or id/ordinal cast.
The local object profile accepts grouped or separate enclosing lets and selects every declaration exactly once in header order, including unused inputs. Each header occurrence has its own inference row and resolved BindingId; declarations retain their own type sites and declaration-order IDs. Validate the declared result type independently of slots. An explicit empty header with no lets admits only the closed numeral `0` as an additional object term, using existing numeral/object inference. Snapshot selection still uses BindingEnv visibility, with initial captures ordered by the header. Set, Boolean and runtime choice profiles retain their unary limits; object requires and dependent types remain refused. Multiple plain ensures are limited to a single conditional body. Only exact ensures-special-result sites use the separate generated binding. The legacy zero-parameter void/claim branch is unchanged. New scope failures retain algorithms.unsupported_source_types; existing initial SymbolEnv errors keep priority. Current-API baseline tests and real-source lower tables check shadowed initializers, all admitted reference roles, result scoping and same-output preservation.

The Boolean profile also supports repeated requires/ensures and negated equality, initialized top-level ordinary and ghost var/const, nested branch assignments and literal failure. Unsafe ensures are only typed, and unsafe terminating leaves `declared_terminating()` false; neither grants proof authority. Every path is shape-checked, including unselected branches. Inputs and const bindings are immutable. A ghost var uses ordinary assignment. Reject a ghost assignment prefix, executable choice and incomplete final branch returns. One optional local automatic structure has exactly two Boolean stored fields. Its actual constructor and owning selectors are authenticated against the source symbol environment; `field_index(site)` supplies declaration order for FieldArgument, field Lvalue and SelectorAccess sites. Selector reads/writes carry the aggregate root Binding reference, while constructor arguments and saved scalar reads use ordinary inference. Whole-aggregate access is refused. Simultaneous scalar assignments accept only two distinct mutable non-ghost destinations and the ordinary Kuratowski set enumeration of pure Boolean variables, checking all three references and the repeated component's binding identity. Core owns component lowering, frozen reads and proof obligations.

`check_importing_boolean_algorithm_types` uses the locked entry and original Algorithm symbols. Each unary application in an ordinary or ghost body term has a distinct `AlgorithmApplication` site and an explicit Boolean operand. VC joins those references to current, independently checked bodies with the same Base Mode. The local entry still refuses additional imports. No mathematical application or proof step follows from typing.

Attached Boolean recipes share ordinary timeout, nest and evidence option typing and retain ordered roots, clause identity and explicit run mode. Missing run, unsafe mandatory and invalid options refuse admission. Contract conjunction, negation and parentheses retain whole formulas. Bare and options-only ordinary references become scoped `BooleanTheorem.primitives: Vec<BooleanOptions>` entries with site, timeout_ms, nest and evidence; they supply no facts.

## Source attributed argument widening

`check_source_attribute_widening_types(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, &RegistrationDatabase)` returns existing `(ExistentialGateOutput, CoercionCheckingOutput, OverloadCollectionOutput, CandidateViabilityOutput)` in `Result<_, String>`; no new payload or proof receipt is introduced.
Authority is Chapters 3 §§3.5/3.7, 6 §§6.1–2/6.8 and 17 §§17.1/17.3.4. Authenticate the complete local attribute/registration/functor/theorem profile, neutral nodes, source ranges, recovery, actual identity body/result/coherence wrapper and citations. Resolve the four same-spelling declarations by their distinct resolver binding identities.
The database is an established typing premise, not evidence of its own kernel authenticity. The admitted runner must freshly obtain it from [proof status](../../mizar-proof/en/status.md#source-existential-registration-proof) on the same immutable source, nodes and symbols and immediately invoke this operation; externally supplied, reused or fabricated databases cannot authorize that route. Reject structurally foreign, pending or mismatched databases.
At both actual quantifier/proof-let attributed type sites, derive the complete normalized attribute-symbol/builtin-set pattern and require its matching activated entry after the complete registration block. Both gates must be Satisfied with that entry, not bare-set base evidence; theorem and proof-local contexts/bindings stay separate.
Authenticate both actual `wbox X` applications and their one local functor candidate, real bare-set locus/result and equality RHS. Before deriving support, require each actual singleton-attribute set to differ from its target only by dropping that attribute, with the same radix/arguments. Existing coercion checking supplies Known builtin support and obligation/diagnostic-free Candidate coercions; candidate status is not accepted proof evidence.
Use those support facts as `ArgumentViabilityEvidence::FactWidening`, retaining both non-Exact views. All actual/target/candidate IDs use the coercion output's normalized table; any separate inference table is compared by authenticated structure/site, never coincident IDs. Existing expansion/viability and ordinary term/formula inference must cover both calls/results/equality operands without proving either equality or coherence.
Controls inspect complete outputs, both actual gates/calls, renames, separate binder/type/callee mutations, source/recovery/owner corruption, missing/pending/wrong-pattern registrations, source order and missing/degraded/wrong-type support. Positive source controls always run fresh proof status; preserve its kernel/policy rejection controls. Reject extra/unaccounted calls, declarations, candidates and unsupported conversions. Keep C13/negative-C3 profiles, general Task274/import, cluster/reduction, final overload selection and theorem acceptance outside this operation.

## Source dependent functor return typing

`TermFormulaChecker::check_source_dependent_functor_types(&SurfaceResolvedArena, &SymbolEnv, &TypedArena)` returns existing `(BindingEnv, TermFormulaInferenceOutput, InitialObligationTable)` in `Result<_, String>`.
It authenticates complete source/environment/neutral-typed correspondence for two ordered definition blocks:
a unary builtin-set mode with constant plain-set RHS, then a unary `means` functor returning that mode applied to its own formal.
Separate definition contexts retain both actual declaration identities even when their spellings agree.
Resolve the mode/formal and functor/formal owners, each return argument and each body occurrence independently;
check the ordered mode-formal BindingId to functor-actual BindingId substitution before instantiating the formal-free RHS.
The actual argument is a Variable TermInput whose Known type must explicitly satisfy the mode-formal guard;
term-valued arguments never become TypeExpressionInput.args or fabricated SymbolIds. The instantiated full RHS
normalizes to builtin set and obtains declaration inhabitation only from the existing builtin rule.
The actual `it` uses TermKind::It with this authenticated current return type, never a synthetic binder;
existing inference checks the actual ordered equality operands, including an independently sourced `it = it` body.
Exactly two source-owned FunctorExistence/FunctorUniqueness requests remain Pending at the actual clauses.
Their existing goal/provenance keys retain the functor, guarded formal, return application/substitution and body owner;
empty assumptions publish no accepted facts. No canonical goal, proof, Task260 installation, Task274 acceptance,
call-site result, rewrite, Core/VC or Step6/MVM behavior follows.
Attributed/nonconstant RHS, multiple parameters and general dependent substitution remain unsupported.

## Flat snapshot capture

The implemented flat snapshot extension authenticates `snapshot name;` and unique algorithm-local names; source order and BindingEnv lookup determine every visible declaration, including ghost bindings and parameter shadowing, excluding result and future declarations.
`SourceAlgorithmCheck::snapshots()` borrows `BTreeMap<TypedNodeId, (String, Vec<BindingId>)>` retained privately in the existing seal. Ordered captures are actual declaration identities, not inferred values or accepted facts; the Core consumer translates them through its existing variable mapping.
Malformed owners, duplicate names, recovery and unsupported nested snapshots fail closed; existing ghost-to-runtime restrictions remain.

## Source phrase predicate theorem checking

The bounded phrase route reuses `check_source_predicate_statements` for the actual binary set-parameter equality definition and both positive self-applications.
`SourceVariableSemanticsChecker::check_theorem_skeletons` replays that producer from its borrowed neutral source and resolver environment before sealing the complete matching TypedAst; no receipt field or signature is added.
Only that exact replay permits the producer-owned predicate/formula/head/segment kind mappings, with all node, edge, anchor, recovery and token checks retained.
Definition formals, quantified variable and proof-local variable remain four distinct bindings; source occurrence/declaration identity links the theorem scope to producer bindings, never equal numeric indices.
The profile has one completed predicate definition, one universally quantified set theorem and one local set binder with an uncited positive terminal call; properties, other bodies/guards, citations and algorithm wrappers are excluded.
The [Core consumer](../../mizar-core/en/elaborator.md#source-phrase-predicate-theorem) owns guarded definition encoding and open obligations; this seal grants no proof or global accepted-definition effects.

**Bounded symbolic extension.** Extend the existing predicate producer and theorem-seal replay for a binary set predicate whose body is one object quantifier with membership antecedent and consequent. Authenticate the actual symbolic head, nested binder and formal references, quantifier/st/holds structure, object/set operand inference and both positive self-applications. The nested context inherits both definition formals; theorem and proof binders remain independent. Derive body bindings from declaration/occurrence correspondence, not operand order or equal numeric IDs. Extra quantifiers, connectives, properties, citations and foreign references remain unsupported; no seal field or public API is added.

## Bounded while checking

The while extension of `check_source_algorithm_types` admits one initialized runtime local, one while, one equality invariant, a negated-equality guard, one direct local assignment and final return. Authenticate actual annotation/body ownership, complete nested statement coverage, occurrence scopes and BindingIds; result remains ensures-only. Existing inference checks both operands and write types. No new seal field is needed: immutable typed nodes retain nesting. Nested loops, extra annotations, decreasing, break/continue, ghost operands and additional body statements fail closed.

## Bounded means-prefix functor theorem checking

Extend the existing source-statement producer and theorem replay for one unary set functor with `means it = X`, explicit empty existence/uniqueness clauses, and quantified/proof-local prefix applications. Authenticate the actual symbol, declaration/occurrence identities, `it` role, return type, clause owners and application argument/result types; retain both unproved correctness clauses in the sealed source tree for Core obligation lowering. Replay the complete primary/application/equality graph and ordered clause ownership; keep the raw typed obligation table empty and its public constructor guard unchanged. This grants source typing and pending goals only; neither clause is an accepted proof and the defining equation is unavailable as a theorem premise.

## Bounded executable set choice

The return-only object algorithm may use `return the set` with an equality ensures. Authenticate the actual ChoiceExpression and bare builtin target, its return-statement ownership and complete source/environment/typed correspondence. Existing Choice typing and the builtin-set existential gate establish inhabited-set admission; check the actual set-to-object return compatibility. Preserve the choice occurrence in the existing seal, without inventing a parameter reference, registration or stable-choice origin. Other choice targets, executable choice sites and extra contracts/statements remain outside this profile.

## Bounded equals-infix functor theorem checking

Extend the existing statement producer and theorem replay for one fresh binary set functor with a formal-reference equals RHS, one empty coherence clause, its actual left-associative precedence-80 infix declaration and two binary applications. Authenticate declaration/occurrence correspondence, ordered arguments, result typing, operator spelling/tokens, the existing infix association payload against the left declaration, and six separate formal/theorem/local bindings. Replay the complete term/application/equality graph and clause ownership. The existing seal carries the clause to Core; do not misclassify it as a registration/narrowing obligation or add a public initial-obligation kind. Static RHS typing grants no coherence proof, defining-equation premise or accepted definition.

## Narrower-loci predicate declaration checking

The bounded source producer consumes the same-call registration database from [proof status](../../mizar-proof/en/status.md#source-existential-registration-proof), authenticates its full source-local pattern and checks the actual attributed type site shared by both grouped formals through the existing inhabitation gate. Normalize the original and narrower ordered signatures under the existing radix/attribute-closure relation; infer the unique visible earlier ordinary root of the same predicate head/arity only when both loci are no wider and at least one is strict. Type-check both actual equality bodies with independent declaration bindings and retain one Pending PredicateRedefinitionCoherence request for their equivalence under the actual narrower guards, linked to the root, new declaration and complete coherence clause. A written `thus thesis` supplies no acceptance. No use-site refinement, defining axiom, theorem/Core/VC credit or general Task274 import follows.

## Original-source theorem equality producer

`TermFormulaChecker::check_source_theorem_equalities(&SurfaceResolvedArena, &SymbolEnv, &ResolvedVariableScope) -> Result<(BindingEnv, TermFormulaInferenceOutput, TypedAst), String>` owns source extraction and actual inference for import-free proof-bearing theorem/lemma items with unmodified status, either default-public direct items or exact explicit public/private wrappers, universal bare Set/Object variables, explicit proof-local Set/Object `let`, variable equality and existing simple earlier module-local citation. A separate complete-source slice admits one top-level single-identifier bare-set reserve followed by one default-public unmodified theorem with direct equality of that reserved identifier and omitted justification. This remains bounded type production, not implicit closure, theorem acceptance or a complete semantic phase.
Authenticate the entire neutral source, unaugmented original collector environment and all ordered occurrence bindings/references through existing validate_source_proof_occurrences before extraction. Propagate its original environment error first and its internal occurrence-mismatch String; an enriched resolver candidate environment is not interchangeable. Syntax reconstruction and occurrence replay stay private to Resolver; this method uses only the original neutral arena, retaining exact Universal kind and grouped/nested binder grammar. Check every declaration/reference, including unused bindings, against original sites and written bare Set/Object types. Use the existing occurrence_binding_env projection; primary row IDs and source binding IDs remain distinct, joined through actual sites and recorded producer order.
Census the whole input and reject unsupported or recovered batches as a whole with internal String errors. Require the actual Root → CompilationUnit → nonempty ItemList chain; token or expression roots are unsupported. VisibilityMarker contains exactly its public/private token and VisibleItem exactly that marker plus one theorem/lemma; retain both wrapper nodes. Outside that disjoint reserved slice, keep the original universal/proof grammar and admit exact naked `open`/`assumed`/`draft theorem` headers with genuine binder/equality typing, preserving modifier tokens and the distinct Draft origin. These headers carry no proof or justification and grant no Core/VC/Kernel acceptance. No imports, justified modified or conditional status, definitions, other reserve shapes, attributes, numeral/computation, membership, arbitrary term applications, general connectives or implicit source filtering. Existing broader routes and their errors remain unchanged; this API does not allocate public diagnostics or modify proof-skeleton admission.
Build the TypedArena from every original neutral node, preserving root, children/order, anchors, recovery and resolver links. Only the actual variable-reference and equality sites receive their existing source-term/atomic tags. Build existing SourcePrimaryTermProducer::build_from_occurrences and SourceAtomicFormulaProducer payloads, then actual TermFormulaChecker::infer inputs from those genuine bindings/operands. Require complete, non-deferred successful builtin Set/Object term/equality inference with no diagnostics, candidate/fact/obligation invention, and retain its complete output in the returned tuple. Refuse any non-Inferred or deferred term and any non-Checked or deferred formula, preserving every intended site.
The existing TypedAst carries the actual immutable source/primary/atomic transport, using existing constructors/installers; any empty transport tables do not stand for the separately returned inferred types or a complete TypedAst phase. Add no result holder, field, helper, adapter, dependency or parallel term/formula representation. Preserve all earlier source producers, theorem seal, Core/VC/proof policy, profiles and guards.

For the reserved slice require a complete connected source/identifier/declaration/reference census, one genuine Reserve binder joined to its direct segment identifier and written bare-set type, and two distinct actual references to that winner. Reuse actual sites and native reference ordinals; construct no implicit-closure node or later semantic receipt. The existing typed-table and expression-metadata wrappers inherit actual lower types/links and two term/one formula records. The shared lexical binding projection rejects Reserve immediately after base authentication/inference with `theorems.equality.unsupported_source_types`, retaining its higher context/type/declaration/metadata boundary; the [original Proof entry](../../mizar-proof/en/status.md#original-source-witness-draft-acquisition) separately retains its refusal. Original environment/occurrence errors still precede these refusals.

### Producer tests and consumers
Add reserved-source typing/metadata and refusal-boundary tests in the same existing term_proof_tests leaf, with local imports and no new helper; use the unchanged reserved-equality fixture plus arbitrary variable/theorem renames and layout/comment variants. Genuine parsed/Frontend source, original collectors and resolver occurrence/label producers supply all positive inputs; use the unchanged [lemma citation source](../../../../tests/miz/pass/theorems/pass_proof_verification_lemma_reference_001.miz), renames and captured Disk/OpenBuffer controls where available.
Independently assert whole original node topology/ranges/links, actual ordered declaration/use relationships, full primary/atomic payloads and actual inferred set types/checked equality operands; distinguish quantified, proof-local and reserved bindings by real occurrence identity. Compare unchanged harness products where applicable without treating optional resolver links as absent source identity. Replay and preserve all supplied source/env/scope values. The original profile also retains well-typed distinct-variable equality: typing supplies no truth or accepted result.
For the original universal/proof profile, construct unchanged check_theorem_skeletons from its transport and genuine labels/scope, then consume its real seal through existing Core lowering and VC generation. Compare actual pending obligations, normalized goal/context/citation outputs and preserved source ownership against genuine existing consumers; never substitute a test-built TypedAst/VC or accepted proof. Malformed roots, unsupported/recovered/foreign source/env/scope, altered declared types/operands and real justified-modified/import/numeral sources refuse at the owning stage; all existing fixture intent, status gates and original tests stay intact.
No full resolver/checker/VC service registration, Complete phase, published artifact, proof/witness token, acceptance, complete footprint or cache Hit follows. Coverage/owner/deferral umbrella records stay unchanged. The existing mechanical source inventory changes only the actual type_checker.rs line-count cell after formatting; its boundary/public-item decisions are unchanged.

## Original-source theorem typed inference
`TermFormulaChecker::check_source_theorem_equalities_with_typed_tables` accepts the same borrowed SurfaceResolvedArena, SymbolEnv and ResolvedVariableScope as [original equality inference](#original-source-theorem-equality-producer), returning the existing owned `(BindingEnv, TermFormulaInferenceOutput, TypedAst)` or String. First call the unchanged original method exactly once and propagate its error unchanged; no caller-made inference, table or status is accepted. Preserve its whole bindings and inference, including normalized types and original type-entry owners/ids.
Rebuild only its owned TypedAst with the actual same-call inference type_entries, facts and diagnostics, retaining the original source identity/root, every node kind/anchor/resolved link/child/order/recovery, contexts, coercions, initial obligations and source context/type/attribute values. Retain the exact genuine primary/atomic handoffs through existing validating constructors/installers. No other source handoff, table or semantic profile is introduced.
For each actual Inferred term, preserve its exact typed site and link that source node to the existing term.type_entry; mark only that node Successful. The referenced Known result entry is already owned by the term's actual Node site; preserve its owner/id and every separate written-type Role entry unchanged. Never confuse TypeEntryId with NormalizedTypeId, reassign either owner, or manufacture a replacement entry. Mark each actual Checked formula node Successful without inventing a term type. All other node typing/links stay unchanged. Never convert BindingContextId to an absent LocalTypeContextId, invent context/thesis/coercion/facts, or mark structural/declaration nodes checked by assumption. Missing internal node/type associations fail closed with an internal String after the original call.
The separate returned inference continues to own its normalized-type/checked-term/formula tables; TypedAst table links do not claim a complete standalone typed phase or source expression census/renderer. The original source-only API and all existing Proof consumers remain unchanged. Genuine typing of distinct variables does not prove their equality or create Accepted/Complete/Hit/publication authority.
### Typed inference tests
Append only source_theorem_typed_inference_retains_real_site_types_and_consumers and source_theorem_typed_inference_preserves_upstream_errors in existing term_proof_tests. Before each new success independently obtain unchanged original equality inference from genuine original collectors/occurrences; compare whole bindings/inference, actual complete installed tables and source handoffs, every original node and exact term-site/type-id/owner joins. Resolve actual normalized builtin-set types rather than infer them from a label. Retain grouped/nested/unused binders, proof-local renames and well-typed distinct-variable equality controls, repeated whole results and input purity; include native Disk/OpenBuffer capture and the unchanged lemma-reference fixture.
Run the genuine new TypedAst through unchanged theorem-skeleton sealing, Core lowering and VC generation with original labels/scope. Compare complete original/new generated products and their original pending/Open obligations, goals and contexts; never synthesize TypedAst/VC/token/Accepted for positive coverage. Negative unsupported/recovered/foreign source/env/scope and combined upstream-error precedence first obtain the unchanged producer's error, then compare the new error on identical inputs. Do not duplicate lower parser/type matrices or weaken existing fixture/test intent; impossible private-association corruption guards receive static review.

## Original-source theorem expression metadata
`TermFormulaChecker::check_source_theorem_equalities_with_expression_metadata` takes the same borrowed SurfaceResolvedArena, SymbolEnv and ResolvedVariableScope as [typed-table binding](#original-source-theorem-typed-inference), returning the existing owned `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` or String. First call that method exactly once, propagate its error unchanged, and retain its entire three outputs. No caller-provided inference, TypedAst, expression rows or status is accepted.
Produce only the genuine primary variable-reference and atomic equality sites already checked by that call. Assign existing ExprId strings `source.theorem.term.{source_ordinal}` and `source.theorem.formula.{source_ordinal}` using the respective validated handoff source ordinals; terms precede formulas, each in original ordinal order. IDs are opaque, unique and deterministic within this source-file version, independent of capture SourceId and dense type/metadata IDs; they promise neither cross-version identity nor reuse authority.
Each existing ExpressionMetadataInput retains its exact handoff TypedSiteRef, with local_context None and no cluster-fact references. Do not convert binding contexts or type facts to unrelated ID namespaces, invent facts or infer global cluster closure. Auxiliary written-type Role rows are not extra expression sites. Preserve all original Node/Role type rows, normalized types, source handoffs and node fields unchanged; missing private handoffs fail closed with an internal String after the upstream call.
This source producer supplies [existing assembly inputs](resolved_typed_ast.md#data-shape); the assembler still accepts and validates caller rows without scanning syntax. All other AST expression classes, surface/type/symbol rendering, position-sensitive thesis, complete expression census, full phases and artifact/acceptance/currentness/reuse remain deferred. Equality has no invented result type, and typing distinct variables does not prove their equality.
### Expression metadata tests
Append only source_theorem_expression_metadata_retains_genuine_sites_and_consumers and source_theorem_expression_metadata_preserves_upstream_errors in term_proof_tests. Before each success independently obtain the genuine typed-table producer baseline. Compare its entire three outputs, complete new row set, exact original node/range/ordinal/binding relationships, uniqueness and stable ExprId lookup across replay and native Disk/OpenBuffer captures of the same text; include the unchanged lemma fixture, renames, grouped/nested/unused binders and distinct variables. Preserve whole inputs and source identity; dense row order is not expression identity.
Consume the actual returned rows and TypedAst through unchanged metadata assembly, using existing engines with genuinely zero overload requests for this variable/builtin-equality profile. Compare every resulting site/range/final normalized type/context/fact reference with actual source/inference; retain separate written Role entries and the equality's absent result type. No synthetic positive TypedAst, stage payload, VC or accepted token; no complete-phase credit from empty request sets. For admitted lemma/rename cases compare genuine unchanged theorem seals/Core/VC products and pending/Open state; wider typing controls retain original theorem refusal.
Unsupported/recovered/foreign source/environment/scope and combined error precedence first obtain the existing typed-table method's error on identical inputs and compare the new error; replay and retain purity. Missing private associations are static-only guards when unconstructible. Do not duplicate lower-stage matrices or alter existing fixtures, expectations, source profile or proof policy.

## Original-source theorem binding contexts
Binder lexical projection consumes the authenticated Resolver candidate root/body/head order and incoming scope, plus each head's immediate outer binding and ultimate physical type node. It retains Missing type sites; correspondence does not certify carriers or formation.
`SourceVariableSemanticsChecker::source_pattern_binding_env` consumes authenticated construction positions before head interpretation. It projects pending pattern names into actual MatchCase-owned Block contexts with structural branch parents and source-local identities; repeated spellings in a pattern share a name. It supplies no captured UID or type. The theorem intake selects Mathematical candidates before committing fresh heads; algorithm type checking consumes position intake but continues to refuse Binder patterns and unsupported modes.
`SourceVariableSemanticsChecker::source_theorem_binding_env` borrows the original SurfaceResolvedArena, SymbolEnv and ResolvedVariableScope, returning owned BindingEnv or String. Without FunctionBinder or Comprehension declarations retain the existing equality-inference call, binding rows, default overlays and error precedence. For Binder receipts authenticate through the existing [resolver lexical maps](../../mizar-resolve/en/symbols.md#original-source-proof-lexical-maps) first, then project the actual flat rows as lexical metadata without inference, preserving all Missing type sites. The FunctionBinder branch admits only Reserve/Quantifier/Let/FunctionBinder declarations with distinct Reserve spellings. Accept no caller contexts/maps and never reconstruct resolver declaration/type selection from syntax.
The Comprehension metadata profile admits explicit Quantifier/Let and ComprehensionGenerator declarations, excluding Reserve/default acquisition, Witness syntax and FunctionBinder mixtures. It authenticates the same original lexical maps without inference; actual Comprehension scope boundaries own SourceComprehension/Expression at their source ranges. Existing declaration rows and Missing type sites remain intact. One earlier normal definition block may contain exactly one grouped Let of two distinct bare Set/Object formals and one labeled identifier-infix binary predicate using them in order, with their direct Equality body; other definition shapes and mixed/later blocks are refused after original collector/map authentication. Its actual range/scope/parent owns an empty SourceStatement/Declaration context. Resolver intentionally excludes definition formals and body references, so this theorem/proof receipt adds no definition parameters or definition-body environment. The complete scoped Primary prefix authenticates generator mapper references before written declarations against the original resolver winner and scope, preserving declaration and reference clocks; Generic and flat Primary retain source-order refusal. This grants no generator-domain, Set/Atomic/C2, type, fact or proof evidence.
Create normal module context 0 with no parent/lexical scope. A real node whose scope differs from its actual parent's scope introduces one context: actual quantified-formula range owns SourceFormula/Expression, actual proof-block range owns SourceStatement/Proof. A Binder's genuine final TermExpression body owns SourceFunctionBinder/Expression using its actual parent Binder range; authenticate ordered head membership and that body scope instead of equating head-token scope with declaration scope. Other boundaries fail closed after upstream admission. Order nonroot contexts by (scope path length, scope path), with exact map-derived parent context and Some(actual lexical scope); retain unused boundaries. All source/module/range identities remain genuine.
Preserve the original binding IDs/order and every binding field except owner_context, which joins its authenticated declaration scope to that actual context. Own lists contain exactly those rows; visible snapshots contain own and ancestor rows only, sorted/deduplicated, without sibling leakage. Preserve original diagnostics/type-site/status/identity/captures/recovery and validate through existing BindingEnv construction; add no facts, types, diagnostics or generated owners.
Resolver reference ordinals and declaration visibility ordinals are different clocks. Lookup requests use the actual count of declarations ending by the occurrence start, never the reference ordinal; authenticated generator mappers use the private visibility adjustment owned by [scoped Primary](source_term.md#original-source-theorem-scoped-primary-references). Existing non-Binder occurrence_binding_env, primary/atomic constructors, TypedAst local contexts and original inference/Proof/Core/VC consumers remain unchanged; this new env is not installed into module-context-only handoffs or converted to LocalTypeContextId. Complete context/type phases, composite/composition admission, Artifact and acceptance/currentness/reuse remain deferred.
### Lexical context tests
Obtain original equality outputs and original resolver authentication first from genuine native Disk/OpenBuffer captures, unchanged lemma fixture, rename, grouped/nested/unused binders and lexical shadowing. Verify whole original outputs/input purity, complete raw maps and actual structural parent/boundary joins, every context/parent/range/scope/own/visible row and every preserved binding field, replay and capture-independent local graph shape. Distinguish the two ordinal clocks and check existing BindingEnv.lookup selects every actual resolver winner with the declaration clock; retain sibling/proof/thesis isolation and unused declarations. No synthetic positive AST/env/map/VC/token.
For admitted fixture/rename compare unchanged genuine theorem/Core/VC products and pending/Open state; wider typing controls retain original theorem refusal. Non-Binder resolver-only controls retain original raw-map admission and equality refusal; Binder metadata acquisition separately retains genuine lower/typing/formation refusal. Foreign source/environment/scope, recovered/unsupported and combined faults obtain each relevant original error first and compare new errors/replay/purity. Private impossible associations receive static review; do not duplicate lower matrices or alter existing fixtures, expectations, proof policy or source profiles.

## Original-source theorem local type contexts
`TermFormulaChecker::check_source_theorem_equalities_with_local_contexts` takes the same borrowed SurfaceResolvedArena, SymbolEnv and ResolvedVariableScope as [expression metadata](#original-source-theorem-expression-metadata), returning the same owned `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` or String. First call that unchanged method once and propagate its error unchanged. Accept no caller tables, nodes, contexts or status. Then obtain the existing genuine [binding contexts](#original-source-theorem-binding-contexts) and [resolver maps](../../mizar-resolve/en/symbols.md#original-source-proof-lexical-maps).
Construct one existing LocalTypeContext per genuine BindingEnv context in its parent-before-child order. Module owner is the actual typed root; nonroot owners join the exact source boundary kind/range/lexical scope to its existing typed node through the real resolver link. Preserve Module/Expression/Proof layers and exact ancestry. Map BindingContextId to the actual LocalTypeContextId returned by insert; never cast or equate their indices. Keep unused quantified/proof boundaries.
Each context's bindings are exactly its own original binding rows, in original order, represented as BindingTypeRef::Site(Node(actual declaration typed node)). Authenticate each declaration by the existing resolver binding's scope/range/ordinal and real source-to-typed link; do not redo lookup or create declaration nodes/roles. Assumption and visible-fact lists stay empty and recovery Normal; no type guard, thesis, fact or truth is invented.
Join every original typed node's resolved link to the complete actual resolver scope map and its constructed local context, setting only links.context. Set each original expression row's local_context from its actual typed-site node's link; preserve ExprId/site/order/cluster references. Preserve all other node fields, the entire original returned BindingEnv/inference, all typed tables and primary/atomic handoffs. Reconstruct through existing TypedArena/TypedAst constructors and reinstall the identical genuine handoffs. Missing private associations fail closed with internal String after the upstream call.
The original returned BindingEnv and source primary/atomic/inference contexts remain their existing flat projection. These local typed snapshots and expression links do not install SourceBindingContextHandoff, adopt the scoped BindingEnv in old consumers, or authenticate a general binding-to-typed handoff. Existing source-context roles/validation, all earlier producers, theorem admission and proof policy stay unchanged. Complete context/type phases, composite/composition, Artifact, publication/currentness/reuse and acceptance remain deferred.
### Local type context tests
Append only source_theorem_local_type_contexts_retain_real_sites_and_consumers and source_theorem_local_type_contexts_preserve_upstream_errors in existing term_proof_tests. Obtain the unchanged expression-metadata baseline first from genuine native Disk/OpenBuffer inputs, original collectors/occurrences, the unchanged lemma fixture, renames, grouped/nested/unused binders, shadowing and empty proof boundaries. Independently join every actual context owner/parent/layer/own declaration site and every original node's real scope to returned local IDs; check complete coverage, source identity, empty fact lists, preserved original fields/tables/handoffs/inference/bindings, exact expression-row deltas, replay/input purity and capture-independent graph shape without assuming numeric ID equality.
For admitted lemma/rename sources compare genuine original and newly enriched theorem seals/Core/VC products and pending/Open states; broader typing controls retain original theorem refusal. Unsupported/recovered/foreign and combined-fault inputs first obtain the unchanged expression-metadata error and compare the new error. Use original broader resolver/equality controls where relevant; do not duplicate lower-stage matrices or invent positive AST/context/phase/VC/token payloads. Impossible private associations receive static review. Existing fixtures, expectations and proof policy remain intact.

## Original-source theorem scoped inference
`TermFormulaChecker::check_source_theorem_equalities_with_scoped_inference(source, symbols, scope)` takes the existing borrowed SurfaceResolvedArena, SymbolEnv and ResolvedVariableScope and returns owned `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` or String. First call the unchanged [local-context variant](#original-source-theorem-local-type-contexts) once and propagate its error unchanged; accept no caller nodes, tables or contexts. Then obtain the genuine lexical BindingEnv and resolver scope maps.
Copy the original primary inputs with only contexts derived from their genuine use scopes, and call the [authenticated scoped-primary entry](source_term.md#original-source-theorem-scoped-primary-references). Retain every other term field and the whole original reference/numeric-request payload; use existing IDs within their own tables, never cast between binding, typed-context, type-entry, normalized-type or source/typed-node namespaces.
Reconstruct raw variable TermInput from each actual original reference and declaration. Join the real declaration's TypeExpression child to its actual typed node and reuse the original normalization TypeEntry's Role site `theorem.equality.use:<original term source_ordinal>`. Raw range and the Set/Object spelling/head come from that actual written declaration type and its reserved keyword; arguments/attributes remain empty. Do not substitute the variable-use range/spelling or recover raw inputs from canonical NormalizedType.Source; it is not a per-input archive.
Derive each actual equality formula context from the resolver scope map through its real typed resolved link. Copy all original atomic formula fields except context and preserve exact original edges/requests; require the original other atomic families empty rather than discard unsupported payload. Rebuild through existing SourceAtomicFormulaProducer::build with genuine symbols/env/new primary/arena, retaining its exact operand-context and primary-fingerprint guards. Reconstruct corresponding actual ordered FormulaInput operands without invented facts, candidates or constraints.
Run real default infer under the lexical environment. Require complete matching term/formula counts, Known type entries, Inferred terms/Checked formulas without deferred reasons, and empty diagnostics/candidate/fact tables; otherwise return an internal String and publish nothing. Impossible private associations likewise fail closed after the upstream call, without new public diagnostics or error variants.
Reconstruct through existing TypedArena/TypedAst constructors using returned inference type/fact/diagnostic tables and actual inferred term TypeEntry IDs after checking owner sites. Preserve all other node fields, the genuine local-context table and node context links, expression metadata, other source handoffs and remaining typed tables; reinstall the newly built genuine primary/atomic handoffs. Return the lexical env and actual new inference, with source identity, replay and input purity retained.
All earlier flat producers, original theorem consumers and proof policy remain unchanged. This separate construction does not install a general SourceBindingContextHandoff or adopt scoped theorem/Core/VC/proof intake. Complete context/type phases, composition, Artifact/publication/currentness/reuse and acceptance remain deferred.
### Scoped inference tests
Append only source_theorem_scoped_inference_retains_real_types_and_contexts and source_theorem_scoped_inference_preserves_upstream_errors in existing term_proof_tests. Obtain the unchanged local-context baseline first from genuine native Disk/OpenBuffer captures, original collectors/occurrences, unchanged lemma/rename, grouped/nested/unused/shadowed binders and empty proof boundaries. Independently join actual term/formula use scopes and declaration type-role sites; compare whole normalized/type/fact/diagnostic payloads and original term/reference/atomic fields except actual contexts, exact typed table/link/metadata deltas, complete ancestry, source identity, installation, replay/purity and capture-independent graph shape. Normalization's lost per-input ranges are not claimed observable; review their actual source construction directly.
Unsupported/recovered/foreign and combined faults first obtain the unchanged local-context variant's error, then compare the new error and replay/purity. Retain genuine wider-source upstream refusals and empty unused boundaries; private impossible associations receive static review. Reuse lower guard matrices, preserve old flat outputs and do not fabricate positive AST/env/phase/VC/accepted payloads, alter fixtures/expectations or claim downstream acceptance.

## Original-source theorem declaration checking
`DeclarationChecker::check_source_theorem_equalities(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope)` returns `Result<((BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>), DeclarationCheckingOutput), String>`. First call the genuine [written-type producer](source_type.md#original-source-theorem-written-types) once and propagate its exact error. Return that entire original owned tuple unchanged beside the actual declaration-checker output; accept no caller rows, contexts, types or results.
Derive one existing DeclarationContextInput per genuine source-context link using its real binding context and typed local-context owner site/range. Derive one DeclarationInput per original declaration, with its actual binding/context/declaration site/range, QuantifiedVariable for QuantifierBinder and Let for ProofLet. Use its already authenticated source-type application/root to obtain the actual written type node/range/spelling and corresponding builtin Set/Object head, never canonical NormalizedType.Source or variable-use metadata.
For each declaration's TypeExpressionInput use the existing Role site on that same real written-type node, with TypeRole `theorem.declaration.type:<actual BindingId.index()>`. This distinguishes grouped logical normalization uses without duplicating AST nodes or changing the shared raw expression. Arguments, attributes, reserved defaults, deferrals and explicit assumptions stay empty for the inherited closed profile. No binding type-site overlay or new type/field/helper is introduced.
Run the existing default DeclarationChecker::check on those genuine inputs. Require complete declaration/context coverage, Checked declarations without deferred reasons or facts, Known declaration type entries resolving to Known corresponding BuiltinSet/BuiltinObject normalized rows without arguments/attributes, and empty diagnostics/facts; otherwise return internal `theorems.equality.invalid_source_declaration_association` without a partial result. Declaration order, contexts and IDs remain the existing checker's result; join them to source rows by actual binding/site/owner/parent, never by cross-table index casts.
Keep this output's entire normalized/type/declaration/context/fact/diagnostic tables in its existing owner. Its NormalizedTypeIds and TypeEntryIds belong to its own tables, separately from the unchanged term/formula inference and TypedAst. Do not merge, reinterpret or install them into the lower tuple; complete phase assembly and proof/acceptance remain separate. Generic declaration checking and all lower producers remain independently callable and unchanged.
### Declaration checking tests
Append only `source_theorem_declaration_checking_retains_real_types` and `source_theorem_declaration_checking_preserves_upstream_errors` in existing term_proof_tests. Use genuine Frontend/resolver inputs for unchanged lemma/label rename, grouped distinct and unused binders, nested same-spelling quantifiers and empty proof through disk/open-buffer capture. Obtain the written-type baseline and independent original AST/scope binding/type/site/context oracle first. Compare the entire returned lower tuple, replay and input/capture purity; verify every checked declaration field and type-entry owner/provenance/status, exact logical type site on the original node, real normalized target/head/source, complete table coverage and context owner/parent/layer/binding-site associations without numeric namespace assumptions. Grouped raw roots stay shared while logical sites are distinct; unused declarations still receive genuine checked types. Verify empty facts/diagnostics/deferred data and canonical normalization through its own table; do not pretend normalization retains every input range.
For foreign source/module/scope, empty env, recovered/unsupported types and combined-invalid inputs obtain each exact genuine lower error first, then compare the new error/replay/purity. Existing generic normalization's lost per-input ranges and impossible private postconditions receive direct static source review; do not add test-only capture seams, fabricate positive outputs or duplicate lower full guard matrices. Broader type forms and downstream consumers remain deferred.

## Original-source theorem typed declarations
`DeclarationChecker::check_source_theorem_equalities_with_typed_declarations(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope)` returns `Result<(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>), String>`. First call the genuine [declaration-checking route](#original-source-theorem-declaration-checking) once and propagate its exact error; accept no caller results. Keep BindingEnv and expression metadata unchanged; inference changes only by the canonical declaration-type union and corresponding normalized-ID remap.
For bare Set/Object declarations, union their genuine checked builtin normalizations with the reference-inference universe through existing interning, then canonicalize by type key. Reuse matching inference rows with their canonical source and status unchanged; intern only missing checked heads. Map declaration IDs through union and canonical remaps; do not compare foreign numeric IDs or manufacture variable uses for unused types. Remap inference type entries, term expected types, formula asserted/expected constraints and the original TypedAst TypeTable, retaining their owners, type-entry IDs and provenance. Candidates and facts remain absent; normalized canonical sources are not raw-input archives.
Preserve the original TypeTable entry order and IDs with normalized references remapped. Copy genuine declaration-checker entries through TypeEntryDraft/TypeTable::insert, retaining owner/status/provenance and mapping expected/actual normalized targets explicitly. Keep the actual inserted TypeEntryId map; no fallback or namespace cast is permitted.
For each actual checked declaration, use its real site and mapped type-entry link to set only that original declaration node's typing to Successful and links.type_entry. Preserve all other node fields and nodes, including written type roots and existing term/formula links. Preserve the exact original contexts/source-context handoff, raw source types, remaining tables and genuine primary/atomic handoffs; reconstruct through existing TypedArena/TypedAst constructors and reinstall those handoffs. Other optional handoffs remain their inherited absent state; no new payload or parallel AST is built.
Private mapping/installation failures return internal `theorems.equality.invalid_typed_declaration_association` without a partial result. Generic methods, BindingEnv type-site state, proof policy and existing consumer rules stay unchanged. This separate callable construction installs declaration typing only; full type phases, registration/overloads, Core/VC/Artifact/publication/currentness/reuse and acceptance remain deferred.
### Typed declaration tests
The existing typed-declaration tests retain their native baseline; additional Object cases use the same genuine source path. Obtain the genuine declaration-checking baseline and independent original AST/scope binding/site oracle before the new entry, using unchanged lemma/label rename, grouped distinct/unused binders, nested shadowing and empty proof from Disk/OpenBuffer with stale disk. Include an unused separately written type before the used type so declaration and inference canonical sources differ; do not fabricate normalized rows to manufacture ID differences.
Verify unchanged BindingEnv/metadata and all inference fields after the explicit canonical-ID remap, original type-entry identities and node/link fields, complete appended declaration entries and exact declaration-node typing/link deltas. Test unused Object with only Set uses and the inverse, every equality expected constraint, grouped raw sharing, source/input purity and replay. No normalized row or variable use is fabricated to force differing IDs.
For foreign source/module/scope, empty env, recovered/unsupported and combined faults, obtain the exact genuine declaration-checking error first, then compare the new error/replay/purity. Reuse lower-stage full guard matrices; no caller-built positive outputs, new fixture/expectation change, extra helpers or downstream acceptance claim.

## Original-source theorem registration closure
`check_source_theorem_registration_closure(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope, typed: &crate::typed_ast::TypedAst) -> Result<crate::cluster_trace::ClusterClosureOutput, String>` exposes the existing bounded closure as an owned result. Insert before check_source_theorem_metadata, leaving that entry and all lower owners unchanged; add only this function's name and actual formatted line count to its existing source-inventory row.
First call actual DeclarationChecker::check_source_theorem_equalities_with_typed_declarations once and preserve its exact String before inspecting the supplied typed value. Inherit its whole-source admitted native variable/builtin-equality theorem admission and whole source/environment/scope authentication without copying admission logic. Require its whole TypedAst equal to the supplied value, otherwise internal String `theorems.equality.invalid_registration_closure_association`.
Establish the actual inherited empty registration input census: TypedAst facts/coercions/initial obligations and the returned inference facts/ordinary candidate sets must be empty. Build real RegistrationDatabase::from_symbol_env(symbols, []) and require actual pending, activated, rejected, diagnostics and initial-obligation tables empty. Any failed census returns internal String `theorems.equality.unsupported_registration_closure_inputs`; empty activation arguments or an empty closure are not evidence of absence. The existing authenticated source has no imports/dependency/source registrations, attributes or registration-rule requests. Nonempty atomic OperandExpectedType requests remain retained source intent and are not ordinary candidates or registration rules.
Invoke real ClusterTraceBuilder::default().close with that actual database, actual source/module identity and the authenticated empty fact/rule inputs. Require its computed status Complete, otherwise preserve existing `theorems.equality.incomplete_metadata_closure`; return the entire computed output, including trace/profile, facts and diagnostics. Fixed existing default traversal ordering/cache-key material and bounds are actual inputs preserved in the trace. Never construct default outputs, assign a status, filter registrations or invent accepted evidence.
This pure owner call allocates no SourceId, publishes no phase/artifact and mutates no input. It provides no general RegistrationResolution, nonempty registration/fact/rule support, configurable traversal, codec/hash, service, runtime lease, footprint/cache/reuse or proof/acceptance authority. Later producers must authenticate source/typed association before encoding; equality of two empty closures cannot replace that authentication.
Insert only source_theorem_registration_closure_retains_native_inputs and source_theorem_registration_closure_preserves_upstream_errors in existing term_proof_tests before source_theorem_typed_declarations_retain_real_types, using existing real Frontend/collection/arena/scope owners and local imports, no new helper/holder. Positive Disk/OpenBuffer with stale disk uses unchanged lemma, coherent name/binder variants and representative grouped/unused/nested or empty-proof metadata shapes from existing typed-declaration tests. Before the call obtain whole genuine typed/inference and actual DB/real closure oracle; assert actual empty census, literal computed Complete, trace source/module/profile, facts/diagnostics and whole output equality. Retain unresolved atomic requests, input/source purity, repeat determinism and real SourceId rebinding/frozen source controls; do not duplicate the old type-field matrix or imply proof success.
For real unsupported/foreign source/env/scope and combined failures, obtain the existing typed-declaration error first and compare exact propagation even with an unrelated supplied TypedAst. For the genuine private fixture, require successful typed declarations and then reject its association with the unrelated supplied TypedAst. Cover whole supplied-Typed mismatch beyond SourceId using another genuine source reconstructed with the existing actual SourceId and actual lower owners; no test-made positive semantic rows. Source containing a registration must fail whole-source authentication rather than be silently filtered. Census/incomplete branches unreachable after genuine admission receive static review, not fabricated positive stages, forceful mutation or configuration seams. Existing source, tests/helpers/imports and semantic/coverage boundaries remain exact.

## Original-source theorem final metadata
`mizar_checker::type_checker::check_source_theorem_metadata(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope)` returns `Result<(BindingEnv, TermFormulaInferenceOutput, TypedAst, ResolvedTypedAst), String>`. This source entry delegates each stage to its existing owner without moving extraction into the final assembler. First call the genuine [typed-declaration producer](#original-source-theorem-typed-declarations) once, propagate its exact error and preserve its entire first three outputs; accept no caller-made stage results.
Inherit that producer's whole-source admitted native variable/builtin-equality theorem profile and its actual empty fact/coercion/obligation/candidate outputs. Its resolver authentication compares the whole supplied SymbolEnv with actual source recollection; the admitted source has no registrations, so the actual registration census is empty. Do not duplicate that admission check, discard pending registrations or infer emptiness from absent activation inputs. This profile has no attribute, registration-rule or ordinary definition-choice requests; its nonempty atomic operand requests are a separate retained source intent.
Invoke actual `RegistrationDatabase::from_symbol_env(symbols, [])` and `ClusterTraceBuilder::default().close` with original source/module and the genuinely empty fact/rule inputs. Require its computed status Complete, otherwise return internal String `theorems.equality.incomplete_metadata_closure`; pass only its actual `closure_facts()`. Invoke actual collection, template expansion, viability, specificity and selection in order on the inherited zero ordinary-overload inputs. Never substitute default stage outputs, an empty fact-table constructor or a fabricated status/receipt.
Pass the genuine TypedAst, expression rows and actual stage outputs to unchanged `ResolvedTypedAst::assemble`, without node hints or optional statement/proof bundles; propagate assembly errors as their existing String rendering. Keep normalized inference beside metadata because its IDs remain owned there. Atomic OperandExpectedType requests remain unchanged and unresolved: this entry supplies no target constraint, compatibility answer, equality truth, statement/proof acceptance, full-phase completion or publication/reuse authority.
### Final metadata tests
Append only `source_theorem_final_metadata_retains_native_inputs` and `source_theorem_final_metadata_preserves_upstream_errors` to existing `term_proof_tests`. Use genuine Frontend/resolver Disk and OpenBuffer captures, stale disk, unchanged lemma fixture and a compact grouped/unused/shadowed/distinct-variable/empty-proof matrix. Independently obtain source/scope sites and the genuine typed-declaration baseline before the entry; compare whole bindings/inference/TypedAst, complete source-shaped node/site/range/type/context metadata, retained source handoffs and unresolved request rows, empty actual downstream tables, stable ExprIds across replay/captures and input purity. Use the retained inference's own normalized table, never cast namespaces or construct positive stage/AST/proof payloads.
For unsupported/recovered/foreign source/environment/scope and combined failures first obtain the unchanged lower error, then compare exact entry error and purity. Include genuine source containing a registration to show the whole call refuses unsupported items rather than filtering them; an altered environment remains subject to unchanged whole-environment authentication. No invented success fixture or lower-stage matrix duplication.

## Scoped source theorem skeleton intake
The existing `SourceVariableSemanticsChecker::check_theorem_skeletons` also consumes the genuine lexical-context representation of [original-source metadata](#original-source-theorem-final-metadata), without changing its public signature or opaque borrowed result. In its existing ordinary non-definition/non-computation formula branch, `source_context == None` retains the original flat behavior. For Some, call actual `SourceBindingContextProducer::build_source_theorem_equalities(source, symbols, scope)` once and preserve its String error; require its whole source_context, source_term and source_atomic_formula handoffs to equal the supplied TypedAst handoffs, otherwise return existing internal `theorems.source.invalid`.
Only this authenticated ordinary scoped route unwraps exact VisibleItem children for owner intake; use the inner item site/range and actual symbol/definition visibility, retaining wrappers in TypedAst. Flat, definition, computation, algorithm and public formula/organization profiles gain no visibility intake.
Pass only that producer's genuine returned BindingEnv by optional shared borrow to the existing private formula replay. Its absent case keeps occurrence_binding_env(scope); the public check_formula_statements and check_proof_organization callers pass None. Do not infer contexts from numeric IDs, blindly trust a generic handoff, flatten the new TypedAst or substitute the older transport. The environment lives only through checking; SourceTheoremCheck retains its existing typed/scope/label borrows, with no holder or new semantic representation.
Keep every existing source/scope/node/recovery, theorem role/status/visibility, generalization/thesis/conclusion and actual label/citation rule unchanged, including exact semantic errors. Definitions, computation, algorithms and the two public formula/organization entry profiles gain no new intake. Empty proof and let-only proof remain refusals; pending Core/VC work never becomes accepted proof. Retain original normalized ownership and unresolved atomic intent; no target, discharge, service, Complete, publication/reuse/LSP or Steps6–8 completion authority.
### Scoped skeleton intake tests
Append exactly `source_theorem_scoped_skeleton_intake_preserves_genuine_consumers` and `source_theorem_scoped_skeleton_intake_preserves_refusals` inside existing term_proof_tests. Use genuine native Frontend Disk/OpenBuffer captures with stale disk under OpenBuffer, original arena/env and actual source_proof_inputs. Before scoped intake, obtain actual metadata and independently obtain the older genuine flat skeleton/Core/VC baseline from the same original source; use the unchanged lemma fixture, alpha rename and existing singleton let/thus equality. Consume the real opaque scoped check through unchanged Core/VC owners, compare whole products and literal nonempty source-backed owners/binders/goals/citations/Pending/Open state, retain actual argument/source purity and replay. No test-built positive TypedAst/stage/check/Core/VC or duplicated metadata-field matrix.
The unchanged [incomplete-proof fixture](../../../../tests/miz/fail/theorems/fail_formula_statement_incomplete_proof_001.miz), metadata-valid empty proof and compact wider-shape controls must preserve actual older skeleton errors after genuine metadata production, rather than pretend metadata implies proof admission. Preserve real foreign source/env/scope/label refusals and validation priority using existing authentic controls; obtain lower/legacy outcomes before the new call. Unconstructible private handoff mismatches receive direct source review, not fake positive receipts or test-only seams. All old tests/helpers/imports remain exact; update only the mechanical source-inventory line-count cell after formatting, without changing its public-item list or boundary policy.

## Original-source reserved statement inputs
`TermFormulaChecker::check_source_reserved_statement_inputs` is the crate-private source reader for proofless reserved equality, the bounded B1 compact-proof/local citation, B2 single-assumption transport, B3 unnamed-witness transport, B3N unused named-witness syntax, B3M1 mixed named/unnamed witness syntax and B5A ancestor-label/descendant citation. It returns existing statement input, whole binding environment, canonical base and optional ordinary tuple of reference input, label-only resolver AST, complete proof-label collection and resolution, plus optional existing witness input. Syntax stays under this module's existing intake boundary.
Authenticate every original occurrence/equality; for B1/B5A, also authenticate the earlier owned proof-label winner from complete original proof inputs. B1 has an outer proof with one child proof and a direct cited conclusion; B5A has two child proofs, with the citation in the later child's conclusion. Derive all proof-context parents/ranges/scopes from genuine maps, including sibling association; the reservation stays module-owned and merely visible through proof contexts. No logical binder or proof-local closure is introduced. Existing public scoped binding/primary APIs retain their Reserve refusal and nonreserved behavior.
Derive the citing statement from its actual source ancestry and the citation's label scope from the actual reference candidate. The complete existing Resolver result authenticates declaration-to-use ancestor visibility and earlier ordering; do not recreate its scope policy or substitute variable scopes for label scopes. Unresolved/nonowned targets and unsupported/recovered source remain outside native base admission.
Typed-table intake refuses nested reserve-proof profiles after actual base success; expression-metadata intake inherits refusal. Proofless reserve/quantified typing and metadata, higher Reserve guards, Proof acquisition, Driver activation and original lower-error priority remain unchanged.
The reference snapshot preserves every original structural node and attaches only actual label-reference IDs/resolution states. Name/import tables are empty by bounded identifier-role census and builtin-set typing, not a complete ordinary-name phase. Shared candidate/AST APIs remain unchanged. Spelling is source-token order joined by one ASCII space; validate all node correspondence and only existing term/equality retags and actual citation metadata.
Native B2 admits exactly one bare-set reserve and one default-public, unmodified theorem containing three direct equalities over its sole reserved identifier: the theorem proposition, then one unlabeled single assumption and one direct conclusion without explicit justification inside one proof. Authenticate the complete connected grammar and identifier-role census from actual source/symbols/scope, accepting coherent names/layout while refusing recovered, reordered, extra or unsupported syntax without fixture names, offsets or node IDs. Derive the module and single proof context, parent and visibility from actual Resolver maps; this profile returns no reference tuple. Higher typed-table/expression-metadata and Proof refusals still follow genuine base success.
The original B2 `SymbolEnv` has no legacy enriched label rows; `source_proof_inputs` supplies the separate owner-label collection.
Native B3 admits one bare-set reserve and one default-public unmodified direct-equality theorem with one unnamed `take` of its sole reserved identifier, then one direct equality conclusion without explicit justification. Authenticate the complete connected grammar and identifier-role census, including both equality operand pairs and the distinct witness operand in actual source order; reject named/multiple/reordered/recovered/extra syntax without fixture names, offsets or IDs. Extend only the existing private input tuple with optional existing witness input; retain the original environment and separate owner-label ownership above.
Native B3N authenticates one unused name token distinct from the reservation, its ordered identifier/equals/RHS Witness structure, the complete identifier-role census and all five original reserved references. Alias use and shadowing refuse even if the current resolver could reuse the outer reservation; return only existing name/witness syntax input, without a local binding or activation clock.
Native mixed B3M1 input admits exactly one Take whose ordered children are a named witness then an unnamed witness, both with the sole reserved identifier as RHS. Authenticate the full connected grammar, unused/distinct name role, all six original reserved references, actual scope joins and Resolver clocks; return two rows through the existing witness input. Preserve original `SymbolEnv` equality and the separate owner-label collection; no new intake tuple or binding/use authority is introduced.
Native B3M2B1 admits one unnamed witness whose RHS is exactly one `ParenthesizedTerm` around the sole bare-set reserved identifier, with unparenthesized reflexive theorem and conclusion equalities. Authenticate the wrapper-to-child edge from actual nodes, retain six primary sites and five actual reference occurrences, and keep wrapper 2 reference-free; all reference scopes/clocks come from resolver occurrences, not primary ordinals. Derive the wrapper term's `Parenthesized` input from its verified child's actual reservation TypeExpression node/range using a unique existing TypeRole, so both separate typed sites normalize to the same actual type. Require complete `Known`/`Inferred` terms, checked formulas, and empty diagnostics/candidates/facts/deferred data; no default type or inference relaxation.
For any finite parsed grouping depth on the sole unnamed reserved-variable witness, authenticate every wrapper/expression edge and delimiter from its actual Take/Witness root down to the genuine bare-set reservation reference. The complete group census must equal this single chain; use finite-input iteration without a literal depth cap. Preserve every source node, five real Resolver references/clocks and two Checked equalities. Type all distinct term sites from the same actual written Reserve TypeExpression node/range, using five actual-use roles and a unique existing role per wrapper; preserve distinct checked owners sharing normalized set. Complete inference and higher Reserve/Proof refusals remain unchanged; no default type or inference relaxation.

## Original-source empty-enumeration lower acquisition
The original equality lower separately authenticates one bare empty SetEnumeration under the sole unnamed witness in the existing bare-set reserved direct-reflexive shell. Require its actual Take/Witness/TermExpression ancestry, two brace tokens, empty element census, complete grammar/identifier/scope ownership and four genuine variable uses. The independent reserved-binding reader excludes only this authenticated nonreference operand; primary construction retains actual Resolver clocks and creates no set primary or synthetic reference.
Build the existing source-set row/request from its real typed site/range and proof context, then retain it through existing primary/set/atomic installers. Supply TermKind::SetEnumeration with its own TypeExpressionInput at that actual site/range and intrinsic BuiltinSet, as in source functor enumeration typing. The reservation type is not a written type of the empty set. Variable-use roles keep their actual Reserve TypeExpression; semantic set interning may share the normalized ID and select earlier canonical provenance without changing each input/checked owner. Completeness includes all primary and set sites with Known/Inferred terms and Checked equalities, retaining every existing empty diagnostic/candidate/fact/deferred requirement. Canonical node hints and semantic tables remain syntax-only; original statement-pair installation and higher Reserve/Proof refusals stay separate.

## Original-source empty-enumeration statement input
For the already-authenticated sole bare unnamed empty-set witness, the existing private original statement intake selects the existing SetTerm target from its actual typed witness site and proof context. Keep all four genuine primary/reference occurrences and direct atomic equality joins; the empty set introduces no primary/reference/name. Return the same private tuple and preserve its genuine canonical base/set dependency. Statement and final owners separately validate the target/fingerprints; complete lower typing and higher Reserve/Proof refusal policy are unchanged.

## Original-source singleton-enumeration lower acquisition
The original equality lower also authenticates one bare unnamed singleton witness whose element is the sole reserved identifier. Keep the complete grammar/identifier census and five genuine occurrences; the independent reserved-binding reader includes the actual inner reference rather than the enumeration as an operand. Construct one SourceSet Enumeration with its actual Primary element edge and intrinsic BuiltinSet at the enumeration site/range; variable-use types retain the written Reserve site. Preserve complete inference and existing canonical syntax-only tables. Original statement-pair, higher Reserve/Proof admission and raw-profile retirement remain separate.

## Original-source builtin-set choice lower acquisition
The original equality lower and independent reserved-binding reader authenticate one bare unnamed `the set` witness and retain its four actual reserved-variable occurrences, without a choice primary or binding. Retag only the actual ChoiceTerm and its written target expression/head for SourceSet; preserve the complete original graph, source/scope census and syntax-only base. Derive the Choice result input from that actual written target site/range, independently of Reserve-use typing and canonical normalized provenance. Evaluate the existing builtin-set existential gate from the actual SymbolEnv database with exact BuiltinSet/Builtin evidence and a satisfied singleton result without registration, facts or diagnostics before complete inference. SourceSet ChoiceNonempty/ResultType retain request intent; stable Core identity, local semantic facts, Core obligations, native pair/final admission and proof/Driver acceptance remain separate.

## Original-source universal composition intake
Native quantified intake admits distinct-name bare Set/Object reserves at module level when the module has an actual quantifier, including explicit-only quantifiers and unused hints. Authenticate the unique prior same-spelling Reserve identifier/segment/type from original source and Resolver declarations; do not infer provenance from equal types or invent an omitted TypeExpression. Apply prior defaults to omitted quantifier and proof-Let types; explicit types override independently. Reject free reserved references, implicit closure and repeated reserves. Old reserve-only routes retain their admission and errors.
Explicit Set/Object universal/existential roots and nested bodies preserve actual st/holds condition/body ownership, lexical contexts and source-type evidence. Each primitive binder head joins its actual declaration/application and written type/head/token; equal normalizations do not identify its owner. SourceContext and Typed compatibility retain exact quantifier-kind/opening-token joins; complete original replay authenticates coherent source correspondence.
Genuine lower admission and fresh original replay admit fixed And/Or/Implies/Iff/Not at the header root or within it, explicit Set/Object quantifiers and finite transparent grouping. Preserve atomic wrapper tags, source ownership and recontextualized metadata through scoped re-inference; proof conclusion grammar stays separate. Connectives/groups create no context or checked composite result, and bound-use clocks remain independent of edge allocation.
The native universal intake interprets the retained original node graph against genuine theorem-equality source context/type/BindingEnv and primary/atomic results. It derives the existing composite/composition rows and authenticates complete owner/header/proof structure, shared written types, actual lexical scopes and declaration/reference clocks for construction and fresh replay. It preserves primitive typing and the old raw-family intake; it does not normalize proof goals or establish universal truth.
The canonical entrance preserves the genuine TypeTable exactly. Final source replay checks its owner/status and structural source-type joins; semantic interpretation of opaque Known normalized IDs remains with the existing lower ABI, whose normalized universe and SymbolEnv are not retained by Resolved inputs. Source transport does not add a normalized-type certificate.

## Native quantified statement inputs
The statement interpreter consumes the native input family narrowed to one ordinary default-public universal-root theorem, proof Let declarations followed by one direct equality conclusion and no citation. Derive statement shells, actual source ordinals, incoming/proof contexts and LetTypeGuard inputs from the original nodes, genuine declaration/type applications and actual primary references. Header binder guards stay inside the quantified formula; no proof-local identity is substituted for them. Fresh joint validation shares this interpretation without normalizing opaque types or accepting a theorem.
Owner authentication transiently reconstructs the existing original SurfaceAst from the fully validated original graph and reruns the real resolver declaration/signature collectors; compare the resulting genuine seal and contribution instead of interpreting opaque symbol identities. No parallel AST is retained.

## Typed ground invocations

`check_source_ground_invocations(source, symbols, typed)` returns opaque borrowed `SourceGroundInvocationCheck` for direct same-module algorithm-body calls with nonempty numeral actuals and explicit plain object formals/results. The existing selection engines check every actual in formal order; source/environment/neutral-typed authentication precedes output. Original source/typed data, exact target/application/caller identities, ordered numeral sites and BindingEnv/inference remain immutable. Numerals infer Known object under §3.4. Caller-body contexts retain provenance only: no name lookup, UID or C authority follows.
Unsupported/ambiguous/mismatched sites remain absent; malformed associations refuse atomically. Numeral payloads stay in the original arena. Callers own physical currentness and R4 loader joins; no execution, precondition discharge, Core lowering, SourceAlgorithmCheck extension or acceptance follows.


## Ordered dependent actuals

The same normalized owner supports [fixed structure views](./source_structure_semantics.md): Formal heads retain lexical type-parameter identity; Select/Field arguments retain resolved selector/dependency ownership; StructuralView retains its complete child-to-ancestor edge path. Semantic encoding, structural ordering and remapping cover every role. The original M-ACT wrapper and refusals remain bounded as above.

`check_source_actual_spine(source, typed, symbols)` authenticates the whole original
arena, neutral typed nodes and unaugmented resolver environment. It consumes the
[resolved interface](../../mizar-resolve/en/symbols.md#constructor-actual-roles)
for a local explicit type formal, dependent value formal and object value formal.
The supported declaration has one builtin-set field; its theorem wrapper contains
explicit builtin quantifiers, one dependent application and a reflexive equality.
Earlier quantified bindings supply actual values; reserve defaults supply none.
Unsupported/recovered shapes refuse without changing diagnostics or parser recovery.

The existing `NormalizedType.args` uses `NormalizedTypeArgument::{Type, Value, View}`.
Type references stay in the existing normalized table. Values retain module, semantic
lexical path and within-group ordinal with their declared type. Paths follow theorem
item/formula/body roles, never allocated node IDs. A View retains its original value
and target. Legacy type-only inputs and unsupported-arity checks stay intact.
Interning, structural ordering and remapping preserve every role; Core refuses mixed
arguments until it has an interpretation. `NormalizedTypeArgument` is non-exhaustive.

Instantiate the supplied plain builtin type before checking the dependent value.
Exact types and builtin Set-to-Object widening are compatible; values retain their
original declared type, and Object-to-Set remains refused.
Only authenticated plain Set/Object use the foundation inhabitation rule of §17.3.4;
only the builtin Set-to-Object explicit view is supported. Output reuses BindingEnv,
DeclarationCheckingOutput, CoercionTable and ordered original formal/actual node pairs.
Checked declarations are quantifier formation. Their assumed guard facts contain the
complete `mizar-type:` hexadecimal semantic key. SourceQua separately retains original
site/range, source/target types and the original supporting guard. No Structure
constructor, inhabitant, declaration-admission or proof receipt is produced.
`validate_source_actual_spine` replays the whole current output including local
associations; matching semantic keys cannot replace original-source correspondence.

`NormalizedTypeTable::semantic_key` encodes complete known recursive types with explicit
versioned binary framing: approved builtin keys, full symbol identity, ordered role
tags and canonical attribute content. Metadata and allocated IDs are absent.
`resolve_semantic_key` matches complete bytes against current checked entries;
unknown/malformed/noncanonical content cannot create types or correspondence.
Source tests cover independent key framing, dependent roles, fresh reconstruction,
shadowing/currentness and directed-view refusals. General constructors, compound terms,
view admission, Template deduction and complete type-phase installation remain deferred.
