# Module: problem

> Canonical language: English. Japanese companion:
> [../ja/problem.md](../ja/problem.md).

## Purpose

The `problem` module owns the backend-neutral ATP problem data model for
pipeline phase 13. It describes the immutable `AtpProblem` shape produced from
validated VC inputs before any concrete TPTP, SMT-LIB, backend process, or
portfolio policy is involved.

`AtpProblem` is untrusted candidate-production input. It is not kernel evidence,
not a proof witness, not a SAT problem, and not accepted proof material. The
kernel remains the only component that can check formula/substitution evidence,
derive instantiated formulas, build deterministic SAT material, and accept a VC.

## Boundary Rules

The problem layer may describe formulas, declarations, type context, encoded
properties, provenance, and target binding needed by ATP backends. It must not:

- run ATP backends, SAT solvers, or `mizar-kernel`;
- select additional premises, invent substitutions, repair binders, resolve
  overloads, search clusters, insert implicit coercions, or perform fallback
  inference;
- contain TPTP text, SMT-LIB text, DIMACS, SAT clauses, caller-supplied
  instantiated formulas, backend proof methods, backend logs, backend
  `used_axioms`, SMT proof objects, MiniSAT-compatible resolution traces, or
  legacy certificates as trusted fields;
- classify a backend result as accepted proof status;
- publish proof witnesses, cache entries, or artifact proof status.

Backend proof traces and backend success reports are diagnostic or extraction
inputs for later untrusted candidate production only. They do not become
trusted acceptance material through `AtpProblem`.

## Conceptual Shape

Task 3 exposes concrete Rust names for the backend-neutral data model, and the
module represents this conceptual shape:

```text
AtpProblem
  problem_id
  vc_id
  target_binding
  logic_profile
  expected_result
  declarations
  axioms
  conjecture
  type_context
  properties
  symbol_map
  provenance
  diagnostics?
```

`diagnostics` are optional producer-side notes and never participate in proof
acceptance. They may be included in deterministic debug rendering only when the
rendering explicitly labels them non-semantic.

## Field Requirements

| Field | Requirement |
|---|---|
| `problem_id` | Deterministic identity for the problem content, selected backend-neutral profile, and snapshot-local `vc_id` collation component. It is not a proof-reuse identity across source edits and is not kernel evidence. |
| `vc_id` | Snapshot-local VC ordering and collation id. Task-3 semantic identity includes it to distinguish same-content problems within a snapshot, but it must not be used as a stable target binding by itself. |
| `target_binding` | Stable target fingerprint and producer binding derived from validated `VcIr` / VC handoff inputs. Task 3 rejects missing or structurally invalid target bindings; mismatch comparison against a VC handoff input belongs to the translator/handoff task that has both sides of the binding. |
| `logic_profile` | Backend-neutral capability profile: first-order fragment, equality support, quantifier policy, sort/type strategy, property-native capability, and concrete-format eligibility. It must not record backend proof methods. |
| `expected_result` | Validity-checking polarity. The current trusted success contract is `Unsat`: premises plus the negated goal are unsatisfiable under the chosen encoding. `Sat`, `Unknown`, timeout, crash, or backend error does not prove the VC. |
| `declarations` | Symbol, sort, function, predicate, and generated-binder declarations needed by the formula layer. Each backend-visible declaration must have provenance, a unique symbol, and the kind/arity required by every formula, property, or type-guard reference that can affect candidate evidence. Each such reference must resolve through both a declaration and a `symbol_map` row. `symbol_map` bindings support encoding and diagnostics, but they are not a provenance substitute. |
| `axioms` | Deterministically ordered premise formulas already materialized by prior VC phases. Axioms are candidate-search input, not trusted `used_axioms`. |
| `conjecture` | The target goal formula. It is not an axiom and never becomes a `used_axioms` source. |
| `type_context` | Soft-type and sort context needed for sound backend encoding. Sort encoding must not erase required mode, attribute, subtype, coercion, guard, or intersection-like facts. |
| `properties` | Encoded definitional properties, either as explicit axiom formulas or as backend-native declarations selected by `logic_profile`. Native property declarations still need encoded ids and provenance. |
| `symbol_map` | Deterministic map between backend-safe symbols and canonical Mizar/core/generated identities. It is for encoding and diagnostics, not proof acceptance. |
| `provenance` | Complete source binding for every backend-visible formula, native property declaration, type guard, and generated declaration that can affect candidate evidence. |

## Logic Profile

The `LogicProfile::source_sequent` constructor fixes the same scoped guards,
first-order quantifiers, equality and FOF/TPTP format for export and search.

`logic_profile` is selected before concrete encoding and records only Mizar-side
translation capabilities. It may state:

- whether the problem uses FOF, TFF-like typed first-order structure, SMT-LIB
  with uninterpreted symbols, or a later explicitly specified fragment;
- whether equality, quantifiers, finite sort encodings, or native property
  declarations are allowed;
- whether soft types are represented as backend sorts, explicit guard
  predicates, or both;
- which concrete encoders may consume the problem.

It must not encode backend success policy, portfolio priority, proof method,
solver seed, timeout, command-line flags, or process environment. Those belong
to backend and portfolio specs.

## Formula And Declaration Model

The problem model is backend-neutral. Formulas must be represented as structured
terms, atoms, equality, connectives, and quantifiers within the selected
`logic_profile`, not as backend text. A concrete encoder may later lower the
same problem to TPTP or SMT-LIB without changing the source problem identity.

Declarations are ordered by deterministic keys derived from canonical source
identity and generated-binder identity, never by map iteration, pointer address,
source range alone, display spelling alone, or backend output order.

The Rust data model uses caller-supplied dense identifiers for declarations,
formulas, properties, provenance rows, and type guards. These dense ids are
already-canonical keys: producers and later translator tasks must derive them
deterministically from the canonical source identity, generated-binder identity,
or stable generated-fact identity for the item. The problem layer validates
uniqueness and sorts by these ids, but it does not bless traversal-order,
backend-order, map-iteration, or display-spelling ids as canonical.

Formulas that cannot be represented in the selected profile are classified as
unsupported for that profile. The translator may try another explicit profile
in a later task, but the problem layer must not silently approximate the
formula or drop required facts.

## Provenance

Every backend-visible item that can influence a candidate must have provenance.
Allowed source classes are:

- local hypotheses from validated `VcIr`;
- explicitly materialized cited premises;
- generated VC facts with stable payloads;
- imported axioms or theorems only when stable package/module/item identity,
  statement fingerprint, required proof-status requirement, and kernel context
  requirements are available;
- checker-owned facts only when an explicit formula payload and source binding
  already exist;
- type facts and encoded definitional properties.

Trace-only records, backend logs, backend proof traces, backend-reported used
axioms, and legacy certificate objects are not provenance for trusted
acceptance. A Mizar-side trace may explain why a fact exists only after that
fact has already been materialized as explicit formula/provenance input; the
trace itself is not the formula.

## Expected Result And Failure Semantics

All task-2 problem shapes use `ExpectedBackendResult::Unsat` as the successful
validity contract. The problem may be consumed by profiles that present the
goal as a conjecture, a negated conjecture, or an SMT assertion of the negated
goal, but the recorded contract remains that backend success must correspond to
unsatisfiability of premises plus the negated goal.

Construction fails closed when required target binding, formula payload,
provenance, symbol mapping, declaration, type context, or the `logic_profile`
field itself is missing or invalid. Target-binding mismatch against VC handoff
input is deferred to the translator/handoff task because the problem data shape
does not carry a second expected binding to compare. Formula features that are
valid Mizar-side inputs but not supported by the selected profile are classified
as unsupported/open-status outcomes for that profile. ATP unavailability,
unsupported profiles, timeout, unknown, crash, and backend error leave the VC
open or produce diagnostics; they do not create accepted proof status.

## Determinism

Equivalent validated inputs must produce byte-identical deterministic debug
rendering and stable problem identities. Deterministic ordering applies to:

- declarations;
- axioms;
- generated type guards;
- encoded properties;
- symbol-map rows;
- provenance rows;
- diagnostic rows when diagnostics are rendered.

Backend completion order, wall-clock time, random state, process ids, stdout,
stderr, and backend-reported proof order are excluded from semantic identity.

## Structured local ranking

`AtpProblem::rank_axioms()` returns `Result<(&'static str, Vec<&AtpFormula>), String>`: configuration `symbol-overlap-v1` and every original axiom in ranked order. Collect distinct named predicates and functions from structured goal/candidate trees, including nested/zero-argument functions; variables, binders, sorts, equality and logical operators are excluded. Missing trees return an error without text/hash recovery.
For N supplied axioms, each shared symbol contributes N-df(s)+1, where df(s) counts candidate axioms containing it once. Sum in u128, sort descending score then ascending unique formula ID. Repetition never increases overlap; rarity describes only the supplied set. Returned rows retain their exact provenance and immutable input binding; no conjecture is added or premise dropped.
This ordering is an untrusted candidate-production prerequisite. Source projection uses existing authenticated inputs; library fact production, effective budget/citation assembly, unresolved labels, publication and proof acceptance remain with their owners. No library-wide rarity or source-currentness receipt follows.

### Premise budget and suggestions

`prune_axioms` retains its compatibility signature. Validate the ranking configuration and any supplied result against the whole problem. Above the explicit `max_axioms` or default 128, return E0321 without producing a problem. Otherwise return the unchanged clone and no diagnostic. Translation uses the same `AxiomBudgetExceeded` check before backend work.
`suggest_axioms(&self, attempted: &Self, configuration: &str, outcome: Option<&BackendRunResult>, retry: Option<&BackendRunResult>)` returns configuration, ranked absent original axiom references, and an optional resolving reference. The original pool and attempted subset must match every non-axiom field and each attempted row exactly. A supplied initial outcome must be failed; omission represents an open goal. An optional retry must add precisely the first-ranked absent candidate; success returns that original reference as a suggestion, failure leaves hints.
Every supplied outcome must equal a fresh complete `EncodedBackendProblem::encode` result for the selected immutable input in its recorded format. A successful classification also requires an Unsat observation and matching formula/substitution candidate metadata. Missing trees, changed candidate/provenance bindings and unknown configurations fail closed. These values neither execute backends nor accept proofs; the suggested citation still must enter source. Visible-fact production, VC/live-attempt wiring, artifacts and unresolved-label producers remain deferred under `ATPK-PREMISE-RANKING`.

## Observed Ground Terms
`AtpProblem::observed_ground_terms(&self) -> Result<BTreeSet<&AtpTerm>, AtpProblemError>` returns borrowed references to existing closed term subtrees, deduplicated and ordered by existing AtpTerm Ord (function name then recursive arguments); no new type, field, clone, identity, normalization or profile is added.
Visit existing axioms, type-context guards, axiom-form properties and conjecture. Traverse every logical/quantifier body, atom argument and equality side; a Function is closed exactly when all descendants are Functions. Variables and variable-containing compounds are excluded, but visit all siblings and retain their closed descendants. Repeated equal subtrees collapse by value; references must point into the original immutable problem, with no pointer-address ordering or promised duplicate representative.
Do not collect binder/sort/predicate names or unused declarations as terms, substitute variables, construct a default constant, generate fresh combinations or parse/debug-render text. Empty observations return an empty set. Missing axiom/conjecture trees propagate existing MissingFormulaPayload; any NativeDeclaration property returns existing UnsupportedProfileFeature { feature: "native property ground-term input" }, with no partial result or fallback. Current concrete encoders reject that native property route too.
Three added families cover independently fixed all-section/logical/groundness/dedup/order/borrow relations; empty observations and valid native-property refusal without mutating old tests; original/renamed/negative genuine single/aggregate source-registration projections with original choice-term expectations and unchanged inputs/encodings. Reuse existing validated fixture builders and genuine pipeline helpers; do not reproduce whole constructor/encoder matrices.
This finite input query is only an ATP30 prerequisite. Search-term generation, substitutions, equality names, policy search limits, SAT/backend work, candidate/evidence production, proof acceptance/publication/cache and Steps6–8 remain with later owners. At most two private recursive walkers are justified only by three or more actual call sites each; preserve every existing method/helper body.

## Public Enum Forward Compatibility

Task 22 applies the frontend task-25 policy to the `problem` module. All public
enums owned here are `#[non_exhaustive]` for downstream crates:
`LogicFragment`, `EqualitySupport`, `QuantifierPolicy`, `SoftTypeStrategy`,
`NativePropertySupport`, `ConcreteFormat`, `ExpectedBackendResult`,
`AtpDeclarationKind`, `AtpFormulaTree`, `AtpTerm`, `PropertyEncoding`,
`AtpSymbolSource`, `AtpSourceRef`, and `AtpProblemError`.

Public enum inventory: `LogicFragment`, `EqualitySupport`, `QuantifierPolicy`, `SoftTypeStrategy`, `NativePropertySupport`, `ConcreteFormat`, `ExpectedBackendResult`, `AtpDeclarationKind`, `AtpFormulaTree`, `AtpTerm`, `PropertyEncoding`, `AtpSymbolSource`, `AtpSourceRef`, `AtpProblemError`.

Future variants must be specified before source uses them. Inside `mizar-atp`,
matches that affect problem identity, evidence provenance, backend-visible
syntax, or proof status must be explicit and fail closed unless a paired spec
documents an intentional fallback. `ExpectedBackendResult` remains externally
non-exhaustive even though `Unsat` is the only task-3 success contract; any
future success contract needs a paired spec, tests, and acceptance-boundary
review.

## Relation To Kernel Evidence

`AtpProblem` can help later ATP tasks produce formula/substitution evidence
candidates, but it is not itself the evidence accepted by the kernel. Candidate
evidence must be built from formula, substitution, provenance, and target
binding records compatible with `mizar-kernel` schema. Instantiated formulas and
SAT problems are derived only by the kernel during checking.

## Gap Classification

- resolved `source_drift`: task 3 implements the Rust data shapes,
  deterministic debug rendering, fail-closed validation, and construction tests
  for this spec.
- `deferred`: translator, property encoding, concrete encoders, backend runner,
  and portfolio behavior require their own module specs.
- `external_dependency_gap`: full imported-fact context and downstream
  proof/cache/artifact policy remain outside this crate until their owner
  crates exist and define stable contracts.

## Task-3 Test Coverage

Task 3 adds Rust coverage for:

- construction of minimal and populated `AtpProblem` values;
- deterministic debug rendering and stable ordering under shuffled inputs;
- provenance completeness for every declaration, axiom, property, type guard,
  and conjecture;
- fail-closed construction rejection for missing target binding, missing formula
  payloads, missing provenance, missing symbol-map rows, missing declarations,
  missing type-context bindings, and duplicate ids;
- unsupported classification for profile limitations without silently
  approximating or dropping required facts;
- `ExpectedBackendResult::Unsat` as the only task-3 polarity, including
  rejection or unrepresentability of non-`Unsat` success contracts and stable
  rendering/identity coverage for the polarity field;
- absence of backend text, SAT clauses, instantiated formulas, proof methods,
  backend logs, legacy certificates, and accepted-proof status fields from the
  public problem API.

## Scoped guard problems

SoftTypeStrategy::ScopedGuardPredicates is an explicit initial representation for a closed local sequent, separate from global GuardPredicates. Preserve all old modes, their validation and MissingTypeContextBinding behavior.
For the initial reflexivity branch, after ordinary declaration/provenance/formula validation and before type-context validation, require FirstOrder quantifiers, Supported equality, zero axioms/properties/type-context guards and exactly one unsorted Forall binder. Its body must be Implies(unary Atom(Variable(binder)), Equality(Variable(binder),Variable(binder))); no other variable/term/connective shape is admitted. Later structural failures use existing UnsupportedProfileFeature with feature scoped-guard sequent; earlier validation retains its errors.
This bounded syntax rule needs no Core/source-role/predicate-name inspection, source proof seal or new visitor. Correct declaration signatures remain required; concrete encoders retain generated-binder source-kind and free-variable checks. The antecedent carries the local guard under the same binder as the goal; do not assert a global guard, ground the parameter or simplify away the guard.
The [source theorem](./translator.md#source-theorem-scoped-sequent) and
[local subset-sequent](./translator.md#local-subset-sequent) producers supply the
two bounded genuine integrations. Broader guarded profiles remain deferred; direct problem data and successful construction confer no acceptance, origin or currentness authority.


The scoped representation also supports closed predicate-only sequents:
all universal binders are distinct within their scope and have exactly one
explicit unary guard in the immediate antecedent; no free or shadowed variable,
sort, equality, existential, global type-context guard or property is admitted.
The conjecture has at least two binders; each axiom is likewise closed and
guarded. Existing single-binder reflexivity retains its original validation
and one local-premise budget. The predicate route counts its complete axiom
set, including zero when no definition is cited; bound goal guards are not
additional premises. These structural checks confer no source or proof authority.
