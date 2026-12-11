# Phase 1 — Batch E: final semantic precision and type aliases

**Date:** 2026-12-10 (JST); owner clarification added 2026-12-11 (JST), §2.3. **Authority:** owner-approved design directions following A–D. Start from the [final decision index](spec_semantics_phase1_decision_index.md). This is not normative grammar, a soundness proof, implementation completion or merge/restart authorization. Preserve all earlier nonconflicting decisions; only the refinements below supersede them. Examples are schematic.

## 1. Reflection: complete, statically bound semantic interfaces

### 1.1 Hidden arguments and context (E-D1a)

Keep bare `expr` raw and `expr of T` semantic; `as expr` remains the accepted semantic construction annotation. Model the latter as a type family given by a definitional schema (not a Chapter 7 Mode; its guard may be empty) with complete type parameter T and mathematical value dependencies I and G. Reuse B §5's dependency-closed declared-type reconstruction and identity rules. T is a static type formal, not a first-order value denoting an arbitrary host formula. Hidden parameters are not fresh existential witnesses or a universal truth predicate. No explicit expr[T,I,G] surface syntax. Expand the family into the fixed elaborated type guard of A §16.2; maintain raw structural identity and independent semantic indices.

For the supported set-context case, determine G from resolved free-variable declarations and fixed dependent/capture information at the construction or interface site, not from arbitrary local hypotheses, later proof goals or runtime AST inspection. Symbolic variables range over their declared guards in dependency order; a frozen captured value is fixed, not a variable ranging over its entire type. Record complete UID and activation/valuation correspondence. A closed context uses the singleton empty environment. A proof can justify an explicit type introduction or an explicit mathematical context; it cannot retroactively change G. If the prescribed environment family is not a set or non-vacuity/coverage cannot be established, use a separately justified fixed-formula context schema or reject semantic admission; retain raw syntax and explicit mathematical library operations. Do not imply general support for class contexts.

Use a deterministic sufficient interpretation, not a minimum-table search. Fixed TG-definable basic operations may have fixed Eval clauses (e.g. set union or power set); ordinary resolved host functors/predicates use fixed-formula restrictions to justified sets of required tuples or declared bounds. Real operations may use either an approved fixed clause or a set restriction. Object-language models use explicit interpretations. No unbounded registration of arbitrary host evaluator clauses. A syntactically determined restriction/union/extension must be chosen before proof admission; missing coverage, agreement or guard evidence fails, never triggers alternative interpretation search. The same resolved host key has its fixed meaning; arbitrary object-model interpretations do not establish host correspondence.

For unchanged T, fixed relevant guard and interpretation, a justified restriction to a nonempty compatible G' subset of G preserves Typed, provided WF_supported is preserved. This is a separate same-value view lemma, not arbitrary context transfer. Interpretation extension is subject to A §13.2, including fixed guard and monotone support; no implicit weakening across different captures or inner guards.

### 1.2 Algorithm signatures and logical declarations (E-D1b)

**Later owner clarification:** §§6.1–6.2 control quantifier/parameter-declaration group binding and open semantic aliases. The following earlier discussion is read under those refinements.

Determine a dependency-closed semantic interface before body/contract verification. An input semantic slot can bind an abstract I,G group reconstructed from its supplied argument's complete declared type. A related output can share that group or use a declaration-fixed, justified extension computed from the bound inputs and fixed operations. No runtime dispatch or selection by expected call result or proof success. Reconstruct ordinary Template slots by B §5/C §5 without relaxing their exact-identity requirement. Multiple independent semantic inputs may have separately bound groups; a declaration-fixed common-view construction may use compatible union/extension and justified context alignment, before binding the shared view. Distinguish that proved same-value view operation from Template actual reconstruction: do not guess common actuals, silently equate distinct declared actuals, or retry a different group after a proof failure. If an interface, role, group or extension is not statically determined, reject implicit use or use explicit mathematical parameters and library predicates. No arbitrary inference of all possible semantic contracts.

| Schematic declaration/use | Required elaborated interface |
|---|---|
| algorithm expr_identity(p: expr of Real) -> expr of Real | Input/output share I,G; returning p preserves code and complete view. |
| algorithm expr_square(p: expr of Real) -> expr of Real; return p*p | Fix the real multiplication root and correspondence; output uses I or its predetermined compatible extension J(I), same G. |
| algorithm expr_add(p,q: expr of Real) -> expr of Real; return p+q | Same group, or distinct input groups with a statically prescribed common-view extension and compatible G; incompatible interpretations or unaligned contexts fail. |
| algorithm expr_differentiate(f: expr of RealFunction) -> expr of RealFunction | Fix represented function domain/range and operation laws; only supported normal returns, with output existence and derivative law under compatible valuations. RealFunction is illustrative. |
| for p being expr of Real holds ... | Preserve a fixed complete context; otherwise bind an admissible group at this source quantifier under §6.2, with required hidden indices and guards. No per-witness selection or unrestricted model quantification. |
| for I being Interpretation, G being EnvironmentSet, p being expr st typed_real(p,I,G) holds ... | Ordinary explicit mathematical parameters and library guard (illustrative names); e.g. evaluation functionality for every compatible valuation. |

The square/add/derivative contracts must justify new symbols, their coverage and correspondence before verifying the contract. The output group is part of the declaration's interface, not inferred from a particular return path or proof search. Expose complete effective indices and unresolved obligations in diagnostics, elaborated signatures, theorem/proof reports and exported interfaces. Generic interpreted syntax and concrete host lowering are distinct routes. A proof-only index cannot select a different runtime AST or executable dispatch; ordinary raw traversal has no semantic admission cost.

### 1.3 Kernel, local Binder formation and raw encoding (E-D1c)

Reflection adds no axioms or dedicated Kernel inference rules. Eval, Typed, raw encoding, graph restrictions and correspondence lemmas are ordinary TG definitions/theorems (or fixed definitional schemas). Elaborate supported source forms to ordinary terms/formulas and generate ordinary proofs checked by the existing logical rules under the applicable evidence policy. Concrete lowering does not assert truth or manufacture semantic admission. Keep proof import exact-claim and dependency-aware. Establish definition admissibility, existence/functionality, substitution/coverage and source-to-formula fidelity; a proof of the translated formula alone does not verify the elaborator's fidelity to the source. Keep formal conservativity/translation work as research and validation, not a new trusted inference mechanism.

Distinguish local Binder formation from an independent semantic witness. Local body formation uses its bound-variable scope and conditional evaluation/typing for each compatible extended environment; the extension family may be empty. Static syntax/scope checks still apply. A Binder over an empty domain can denote the empty function in a nonempty outer context; no detached public Typed witness from an empty body environment. A public semantic witness requires the complete nonempty environment guard of A §16.2. Retain D §2's independent inhabitation gate for proof let and other designated positions; guarded universal quantification over an empty guard remains allowed (use object-level generalization followed by assumption and justified explicit type introduction when appropriate).

Use a set-sized alphabet of finite encodings of tags, UIDs, resolved symbol IDs and supported literals, and finite raw trees; no arbitrary set-valued literal payload in the initial raw encoding. Represent such values through variables/captures and their context. Establish sethood, structural recursion, injectivity and scope-safe substitution. A raw code is not by itself an admissible semantic value.

### 1.4 Construction and pattern roles (E-D1d)

Retain A §16/D §4, no new quotation/splice keyword, no proof-failure fallback. Resolve roles and heads statically:

| Expected role and operand/head | Interpretation |
|---|---|
| Ordinary expr slot, existing p:expr | Existing syntax value, not Var(p). |
| Ordinary expr slot, uniquely resolved syntax-valued mathematical call or Algorithm call | Ordinary application/result; executable call only where admitted. |
| Raw structural construction, fixed not/or/& head, syntax-data child role | Construct raw node with child code; no meaning guarantee. A child f(p) uniquely resolved as ordinary syntax-returning call supplies its result code (e.g. not f(p)). |
| Raw structural construction with unresolved overloaded +/* | Reject; use explicit resolved-head structural operations. |
| Semantic construction, fixed mathematical head requesting represented T | One-layer embedding of compatible semantic operand, quote resolved mathematical application; prove exact guard. |
| Semantic construction, role requesting syntax value | Keep data value; no implicit repeated unwrapping. |
| Multiple viable distinct roles or heads | Static ambiguity, no proof-dependent disambiguation. |

A fixed pattern head denotes a unique resolved ordinary root and complete Template instance. Restrict candidates using arity/role and statically declared supported signature/view constraints, including known symbol keys of a fixed interpretation where justified. Do not inspect the runtime table or actual AST to select a root, infer from printed spelling alone, or use scrutinee result type alone. Fresh captures have no pre-existing ordinary type. Example: case p * q is permitted only if the fixed supported signature and other static constraints identify multiplication uniquely; otherwise use public resolved-head/children operations, not a match-all spelling. Defer extra pattern disambiguation syntax until a concrete need. Retain structural value/repeated capture tests and full Binder correspondence; same-root refinement is ignored only in the head test. Chapter rewrite must provide a complete deterministic role/grammar table and accepted/rejected nested controls.

Stage normative/implementation validation in order: (1) raw expr, public structural operations, substitution/matching and explicit interpreted Eval; (2) semantic expr, complete parameter binding, as expr, one-layer embedding, indexed proof-only val and meaning contracts; (3) nested semantic views, more general contexts and Binder controls. This is sequencing, not removal of the accepted design targets or blanket permission to implement an unsound partial version. Mark unsupported cases explicitly.

### 1.5 Semantic group adaptation (f-6; owner clarification, 2026-12-11)

**Status.** Owner approved the following basic policy after Batch 10. This refines E-D1a/b for the semantic stage, not the raw stage, and does not reopen the earlier decisions.

- Permit multiple independent complete semantic groups within a signature. A related result shares a bound group or uses a declaration-fixed, justified common view/extension of the bound inputs.
- Use an identical interpretation I directly. Permit implicit adaptation to a compatible interpretation extension or union when the construction is determined by the declared interface, approved fixed Eval clauses and declared bounds/restrictions, with the full agreement, coverage and guard-preservation evidence required by §§1.1–1.2. Fix the construction before admitting its proof. No choice of interpretation by proof success, expected result, runtime tree inspection, or minimum-table search.
- Use an identical environment G directly, including its complete UID, capture, guard and valuation correspondence. Initially require explicit justified context correspondence for different environments; do not infer a join merely from display names, result types, shared raw codes or some equal valuations. Preserve nonempty compatible environments, scope and frozen captures. Identical printed types alone do not establish identical semantic indices.
- Common-view adaptation is a proved same-code semantic view operation, not equality of distinct ordinary Template actuals and not a change to the raw AST, ordinary overload ranking or runtime target. No automatic promotion from raw to semantic, no unrestricted context transfer, no hidden proof-dependent runtime input, and no new surface syntax expr[T,I,G].
- If a required construction is not statically determined, or its proof cannot be admitted, reject the semantic use without retrying alternative groups. Ordinary explicit mathematical parameters and library relations/operations remain available.

In Batch 12 specify the concrete dependency-closed interface and construction roles, including how a caller invokes a declared common-view extension and how explicit environment correspondence is expressed using admitted mathematical operations. Do not infer new public syntax or a general algorithm for merging contexts from this policy. Validate identity, square, addition, symbolic differentiation, polynomial manipulation and first-order raw CNF transformations as design controls; test conflicting interpretations, absent coverage, different UID/capture environments, nested syntax-valued inputs and unresolved groups. These are planned validation cases, not executed results or a soundness proof. f-1 open semantic aliases and other Reflection correspondence obligations remain.

## 2. Storage, dependent signatures and transparent aliases

### 2.1 Storage boundaries (E-D2a)

Retain B-D2/D3/D4 and B-Q1/Q2. At Algorithm storage/transfer boundaries, perform the resolved S_T in dependency order after static selection; no new implicit conversion search or overload fallback. Maintain implicit slicing on admitted paths, including recursive struct/Seq/Array/Tuple storage; Set/Map cross-type conversion remains explicit. Provide conversion details in elaborated/diagnostic views and optional lint for potentially value-changing conversions, not mandatory warnings or explicit forgetting at every call. Invalid target guard or contract is an error. Preserve be/being as exact declaration-type synonyms and diagnose migration from ordinary as T; do not change as expr or mathematical reconsider.

For a dependent signature, substitute the actual normalized preceding bindings into later guards and the result type. E.g. pow(M: MulMagma, x: Element of M) -> Element of M called with R:Ring binds M=S_MulMagma(R); result type is Element of that normalized M. Use only proved, declaration-admitted selector correspondence as static normalization rules, e.g. carrier(S_MulMagma(R))=carrier(R) when it really holds, to identify the full dependent guard with Element of R. Do not promote arbitrary logical equations, assume a nested component is unchanged, or lose complete dependent/view identities. Use explicit type introduction if correspondence is not available statically. Preserve logical equality/congruence for ordinary value actuals of the same fixed type family; separate it from exact static instance identity. Type actuals are not first-order terms.

Provide ordinary library predicate/attribute definitions (working notation Normalized_T(x)) for the full guard, defined storage construction and S_T(x)=x. No public strict, new keyword or new logical axiom. Normalized-storage facts follow from established constructor/storage/image laws including nested components. Mathematical func results are not automatically normalized; at const/var binding the stored value is S_T(f(q)). impl must prove correspondence on its original entire domain to the Algorithm on converted inputs and result; restrict the mathematical domain by a justified ordinary predicate/wrapper or choose an adequate implementation if equality fails. Native representation and E2/E4/E5 include conversions.

The forgetful term x.T or the T of x is a value, not an lvalue or reference. Reject R.MulMagma := some_isomorphism(R); an isomorphic replacement of the multiplication alone need not preserve the Ring guard (e.g. distributivity). To update R, construct a whole Ring and establish its complete guards and update obligations. Preserve ordinary owning field writes with full post-update guards; no detached-reduct write.

### 2.2 Transparent type aliases (E-D2b)

**Later clarification (2026-12-11):** §2.3 controls the scope and publication of aliases and the namespace ownership of mathematical synonyms. In particular a definition-block alias is local unless explicitly published with a dependency-closed formal interface. The examples below are read under that rule.

Adopt the existing keyword type for a new Mizar-evo type-alias declaration, schematic syntax `type Name = TypeExpression;`. Support module-level and scoped local aliases (including definition-local dependent aliases; exact proof/Algorithm declaration sites and scope productions in coordinated rewrite), and Template aliases with existing type/value parameter binding and reconstruction rules. Examples:

```mizar
type Point2D = Tuple[Real,Real];
type Polygon = Seq[Point2D];

definition
  let G be Group;
  type E = Element of G;
  algorithm multiply(x: E, y: E) -> E
  do
    return x * y;
  end;
end;

definition
  let T be type;
  let N be Nat;
  public type Matrix[T,N] = Array[Array[T,N],N];
end;
```

This is a transparent type-expression abbreviation, not a new Mode, Struct, Attribute, nominal identity or logical predicate; do not change existing mode or synonym semantics. Resolve the RHS and dependencies lexically at declaration with capture-safe expansion under its bound parameters, retain complete type/Template/value/context/view actuals; same expanded type has same static identity, overload viability and representation mapping. No new registration, independent inhabitation obligation merely for declaring an alias, runtime operation or dedicated Kernel rule. Ordinary well-formedness applies to RHS and ordinary use-site inhabitation, guard, storage and representation obligations still apply. Local dependent values use the established frozen dependency semantics, not rebinding after assignment or shadowing. For expr aliases preserve complete semantic inputs or their explicitly bound dependency schema; do not existentially forget them or select them per use. Reject recursive/cyclic alias expansion, unresolved dependencies and invalid roles; no proof search to find aliases. Alias spelling may be retained for display only; expansion is not arbitrary mathematical guard equivalence or cross-instance equality. For example type R=Real does not distinguish overloads f(R) and f(Real). No alias-specific native mapping. Template aliases instantiate/expand before comparing canonical target identity; no independent nominal specialization. No new alias or typedef keyword.

The previously considered bare value-formal return notation `algorithm f(M: MulMagma) -> M` is **withdrawn**. Do not interpret a value identifier as its declared type, carrier type or singleton merely because it occurs after ->. Ordinary type formals remain legal in type positions. Use explicit type expressions, a type alias or existing bounded Template as appropriate. Exact EBNF, name/role/scope, public/private/import and Template integration and tests are Phase 2/3 obligations.

### 2.3 Notation ownership and type-alias visibility (owner clarification, 2026-12-11)

**Status:** Owner-approved clarification after Phase 2 Batch 9 and before Batch 10. This refines E-D2b, the notation/name-resolution rules of B2 §2.1 and the f-4 scope/visibility obligation. Where the earlier examples or draft chapter wording do not specify the distinction below, this section controls. Preserve all nonconflicting Phase 1 decisions. This is a decision record, not a new Phase 1 batch, normative grammar, verified implementation, or restart/merge authorization. Source examples are schematic.

#### 2.3.1 Mathematical notation and transparent type abbreviations

Retain both mechanisms rather than generalizing synonym to arbitrary type expressions or eliminating Mode synonyms. Their intended roles differ:

| Mechanism | Target and meaning | Scope |
|---|---|---|
| `synonym` | Alternative mathematical notation for an existing resolved declaration (Mode, functor, predicate or attribute), with the admitted locus/argument correspondence; may change spelling and argument order | Module notation, public by default; existing private visibility remains module-local |
| `type` | Capture-avoiding abbreviation of an admitted type expression, including attributed, dependent and composite types | Primarily lexical/local; a closed, explicit interface may also be published |

A mathematical synonym adds no independent logical root, while a type alias adds neither a Mode nor a new nominal type, logical predicate, independent existence registration or representation mapping. The overlap for simple Mode names is intentional. No proof-local or Algorithm-local synonym, arbitrary type-expression RHS for synonym, or synonym-specific local capture mechanism is introduced. Keep existing synonym categories, applicability/guard conditions, and notation grammar subject to coordinated reconciliation. Do not turn an ordinary type alias into a constructor, Attribute, Mode-synonym target or forgetful-selector head. Both mechanisms resolve their targets/RHS at declaration; neither performs name resolution again in the caller's environment.

#### 2.3.2 Ownership of a synonym spelling versus mathematical identity

The qualified name of an alternative notation belongs to the module declaring that notation, not to the module declaring the mathematical root. Its unqualified visibility follows the existing import, re-export, activation, role and scope rules. A declaration in one module cannot add a name to a different module's namespace merely by naming its existing functor, predicate, Mode or attribute. An explicit re-export follows the ordinary module interface rules and does not create a new mathematical root or change the original declaration's identity. Keep the distinction between resolved package identity (name/version/source), module ownership and source spelling; a Cargo dependency alias or a source module alias is a reference path, not a fresh identity.

For example, suppose `math.arithmetic` declares the mathematical functor subtract, and `math.notation` imports it and declares a synonym:

```mizar
import math.arithmetic;

definition
  let x, y be Real;
  synonym minus(x,y) for subtract(x,y);
end;
```

Under the applicable imports, `math.notation.minus(x,y)` is the qualified alternative spelling; `math.arithmetic.subtract(x,y)` is the original spelling. `math.arithmetic.minus(x,y)` is not provided by that synonym (absent a separate declaration or admitted re-export). Resolve minus to the previously resolved root of subtract and its complete argument/actual correspondence. A synonym which reverses its operands, e.g. `synonym rminus(x,y) for subtract(y,x);`, instead denotes the original application with those operands reversed.

Maintain separately (i) the notation declaration's own resolved identity and defining-module visibility, (ii) the underlying mathematical root and instance identity, and (iii) the admitted ordered operand/Template correspondence and application interface. Resolution and ordinary candidate comparison must preserve the latter two; do not deduplicate by root identity or displayed spelling alone. Multiple import/re-export paths to the same admitted candidate with the same root/instance, operand correspondence and applicability interface must not create a spurious ambiguity. Distinct operand mappings are not identical candidates merely because they target the same root, nor may a proof of a mathematical symmetry serve as a name-resolution tiebreaker. Apply existing overload, tie, static guard and no-proof-fallback rules; no new ranking rule. Once an application is resolved, encode the original mathematical application under its recorded correspondence (and use that identity for any applicable impl lookup). The exact qualified symbolic-pattern and notation-metadata grammar remains a Phase 2/3 task; check the corresponding ownership treatment for antonym while preserving its existing negation semantics.

#### 2.3.3 Lexical scope and publication of type aliases

Use the following scope distinction. A local alias is not a module-qualified name, even when its declaration occurs in a module-level definition block.

| Declaration site and form | Scope / visibility |
|---|---|
| Module-level `type A = T;` | Public module interface by default |
| Module-level `private type A = T;` | Defining module only |
| Unqualified `type A = T;` inside a definition block | Local to that definition block |
| `public type A[... ] = T;` inside a definition block (formal list omitted if no external formal dependencies) | Explicit publication to the defining module's interface, subject to the closed-interface rule below |
| `type A = T;` inside a proof or Algorithm lexical block | Local to that block; no publication |

Only completed declarations are active; use the existing lexical shadowing rules, reject competing declarations of the same type name within the same scope (not a new alias overloading mechanism), and use module qualification to resolve distinct module-level names. Local aliases cannot be accessed through a module path. A definition-local alias may capture its enclosing type/value bindings, including actual frozen declaration dependencies, without publishing them as a separate alias interface. Later assignment, shadowing or repeated activation must not retarget a previously captured binding. Exact syntax for eligible modifiers/declaration sites and lexical shadowing is to be reconciled; in particular do not silently promote a definition-local alias to module scope through a modifier whose placement has not been specified.

```mizar
definition
  let G be Group;
  type E = Element of G;

  algorithm multiply(x: E, y: E) -> E
  do
    return x * y;
  end;
end;
```

Here E is local. If the Algorithm is published, its external signature contains the canonical expanded type Element of G with all necessary bound/admitted dependencies. The Algorithm's own formal-interface rules (including explicit required declaration actuals) govern G; an alias cannot hide or add a free parameter, waive its guard, or turn a private/local name into a public name. The example illustrates alias scope, not completion of the Algorithm's full formal interface or a checked program.

#### 2.3.4 Public alias interfaces are explicit and dependency-closed

Every externally supplied type/value formal on which a public alias depends must occur in its declared formal list; include transitive dependencies of parameter types, bounds, constraints and the expanded RHS. An inferred/reconstructible dependency still belongs in the declared public interface; declaration-time omission is not use-site actual inference. Retain the existing admissible Template formal kinds, ordering, formation and actual-reconstruction rules. Fixed global mathematical declarations/values are resolved dependencies, not caller-supplied formal parameters; retain their identity, required guards, visibility/interface and trust dependencies. Do not silently capture enclosing local/formal bindings in a published alias, or export a free local witness. This does not disallow bound variables internal to an admissible type expression. A nonparameterized closed public alias remains valid.

```mizar
definition
  let G be Group;
  public type E[G] = Element of G;
end;

definition
  let T be type;
  let N be Nat;
  public type Matrix[T,N] = Array[Array[T,N],N];
end;

type Point2D = Tuple[Real,Real];
type Polygon = Seq[Point2D];
```

Here the public E exposes G explicitly, and Matrix exposes T and N. At an admitted use, E[G] denotes the expansion with that actual G; no independent Mode is defined. By contrast:

```mizar
definition
  let G be Group;
  public type E = Element of G;  :: REJECT: missing public dependency G
end;
```

Reject the declaration rather than capture G, introduce an implicit universal/existential parameter, or infer G from a later use. If G were itself dependent on an earlier formal, the public interface would also have to name that dependency. Ordinary Template actual omission at the use site is permitted only where existing deterministic reconstruction from the declared interface and canonical expansion establishes the exact missing actuals; no relaxation of f-2, no proof-driven inference, no implicit value-to-type shorthand. Do not require a separate existence proof merely for alias formation; use-site inhabitation/guards and complete actual formation remain mandatory. Cyclic expansion and escaping dependencies remain errors. Complete Reflection I/G indices and semantic alias schemas follow E-D1 and f-1/f-6; this clarification grants no permission for hidden arbitrary local captures, erased indices, or per-use choice of semantic context.

#### 2.3.5 Integration and validation controls

Update paired normative Ch.2–5, 7, 10–13, 15–16, 18–20 and Appendix A where affected, with Ch.23 interface/artifact identity reconciliation as needed; distinguish a public notation's declaring module from its logical root and an alias's scope from the public interface of its consumers. Batch 10 must apply this decision to Template and overload rules; reconcile already drafted chapters before final specification review. Preserve all staged alias/Reflection and proof/evidence validation gates.

| Schematic control | Required disposition |
|---|---|
| Notation in module B referring to root in A | B owns the alias spelling; A is unchanged; normalized term uses A's root and mapped operands |
| Same root/instance and identical admitted correspondence via multiple paths | No spurious duplicate candidate |
| Same root with different operand permutations | Not deduplicated by root identity; apply ordinary resolution |
| Private module notation; local E in two definition blocks | Notation not exported; each local E remains lexical and does not conflict with the other |
| Definition-local E captures G; public consumer uses E | Expand its public signature, explicitly bind/admit G under the consumer's own interface |
| `public type E[G] = Element of G;` versus `public type E = Element of G;` with enclosing formal G | First can be admitted subject to formation; second rejected for omitted dependency |
| Public Matrix with explicit type/value formals; closed module Polygon | Eligible for public interface, with transparent identity |
| Public alias omits a transitive required formal; escaping witness or cyclic alias | Reject |
| Caller omits a deterministically reconstructible actual versus declaration omits its required formal | Only the former may be admitted under the existing reconstruction rules |
| Alias expansion equals existing type | No new overload root or native mapping |

These are acceptance/rejection targets, not executed tests. Do not change Algorithm formal visibility, theorem closure, impl semantics, ordinary overload ranking, or Reflection's unresolved interface policies through this clarification.

## 3. Evidence scope and independent SAT (E-D3)

Retain dev/publish/release as separate named verification profiles; publish/release share the initial strict policy, not deployed execution settings. No interim weaker standard profile, no trusted BatSat exception. Until independent UNSAT acceptance (or another adequate independent proof path) exists, SAT-dependent claims lacking it fail strict verification, including standard publish/release; this is not a gate on ordinary dev or unrelated implementation. A strict consumer checks the actual relied-on dependency closure and reuses only policy-adequate exact evidence. Retain C §2.3 solver-independent exact-CNF witness validation, LRAT checker before standard strict practical use, CaDiCaL candidate and isolation qualification. Distinguish a Kernel-accepted derivation relying on a trusted SAT answer from an independently validated one; a label such as kernel_verified alone cannot imply strict compliance.

| Requirement source | Scope |
|---|---|
| Local evidence:true | Exact computation, nested operations and evidence steps used to accept that local claim, including newly required SAT/evidence validation; previously accepted external premises retain their tracked evidence/assumption status. |
| Applicable package/workspace/consumer proof_evidence=true | Target verification and its actual relied-on dependency closure. |
| publish/release | Selected publication/release targets and their actual relied-on dependency closure. |

OR the applicable minimums within their stated scopes. A local false cannot weaken an applicable true; a locally checked computation relative to premises is not a claim that the whole theorem or imported closure has independent evidence. Do not disguise an unchecked local step as an external premise or drop inherited dependencies. Separate proof and ordinary runtime optional_checks. Retain all seven admitted ensures forms and explicit run rules; no default or legacy spelling. Initial assumption allowance identity can use exact resolved package/declaration/guarantee identity plus content/meaning and dependency-sensitive fingerprint, rather than a separate approval/version workflow; changes that alter meaning invalidate approval. Preserve consumer control, explicit disclosure, no waiver of unfinished obligations or evidence, and no weakening of native/safety obligations.

## 4. Finite static Cluster episodes and selection (E-D4)

Refine D §3 and B §6: determine each static episode per occurrence from resolved strict subterms and their completed static facts, fixed in-scope declaration/registration facts and admissible dependencies/views/actual spines, not unrelated siblings or arbitrary locals. Use a finite acyclic static dependency order (normally subterm depth, including dependent actual/view prerequisites). For an application, complete child resolution and closure, select the greatest viable root once under B §6, then close facts for that resolved application with the child facts frozen as inputs. Parent closure cannot create new static facts on already resolved children, reselect a root, or depend on an unrelated sibling's addition/removal. For the parent application itself, relevant facts of its actual arguments are available. A future explicit type introduction/state version is a new episode. Disallow registration uses that would require reverse flow; a mathematically valid implication can still be used in ordinary proof inference. Define the subject vs ordered locus/argument roles explicitly, including multi-place Attribute registrations; preserve guards, matched-source-only substitutions, no new terms, seeded benign cycles and finite-key worklist semantics. Prove finite admission and dependency stratification for the actual grammar; report unsupported cases rather than truncate or broaden. Preserve proof-time equality-class work as optional research, no feedback into frozen static typing.

Trace each accepted registration instance with exact resolved registration/root/view/actual identities, concrete ordered locus substitution and authentication against the registration pattern, complete guard/premise receipts and derived signed fact. Verify correctness and scope/dependency evidence, not a rerun of the search. Any linear replay bound must account for actual encoded trace/substitution/term size and validation, not just number of steps. Retain D's resource-incomplete distinction and source bridge reconciliation.

Greatest-root reference remains individually justified comparison against every viable root, with restricted ties. Optimize by safe elimination of a candidate only when a required comparison is known unavailable/false; retain mutually comparable candidates where needed to avoid assuming transitivity or equivalence of all comparisons. Verify remaining candidates against the full original viable set and retain every possible greatest candidate for tie handling. Linear comparisons are achievable in simple cases, worst-case quadratic remains; no speed claim relative to C++. Unlike C++ implicit conversion-sequence ranking, storage conversion is not a ranking criterion and there is no general user-defined conversion or numeric-promotion search. Static Cluster facts, not arbitrary proof assumptions, provide the additional type information.

## 5. Handoff and controls

Retain D §2 inhabitation, both forgetting spellings and be/being, recursive ordered-container normalization, distinct publish/release purposes and all admitted ensures forms. Do not reinstate obsolete rules listed in the index. Preserve the owner hold and all prior nonconflicting directions. Phase 2 specifies exact rules chapter by chapter under the existing owner-authorization boundary and the residual obligations in the final decision index: Ch.3/16 pilot; Ch.3/4/5/7/11/15/16/18/19/20 and Appendix A type alias integration; Ch.13/20 Reflection in the staged order in §1.4; Ch.17/19 static Cluster episodes, Ch.21/23 evidence scopes and TCB. Later Phase 3 validation includes parser, positive/reject and proof cases; Phase 4 actual implementation/task reconciliation and benchmarks.

Key controls: same-index diagonal and opaque/Template/guard routes; identity/square/add with incompatible indices and theorem with absent context; empty Binder local versus standalone witness; nested raw/semantic roles, ambiguous overloaded head, ordinary call under raw connective; dependency-correct normalized result, changed nested selector, impl mismatch, detached reduct assignment; aliases in dependent/Template/scoped contexts, shadowing/cycle rejection and same expanded overload identity; local versus closure evidence and strict SAT refusal; parent-to-child/sibling leakage, locus matching, trace authentication and greatest-root ties. These are validation obligations, not test results. Exact normative grammar and mathematical correspondence remain to be established. No implementation, task ledger, Formal repository, merge or restart changes.

## 6. Owner-approved Batch 3B semantic decisions (2026-12-11 JST)

The owner approves Q1–Q5 of the [Batch 3B audit](spec_phase3_batch3b_semantic_audit.md#4-owner-review-and-remaining-design-decisions-not-adopted-here), with Q2 revised as follows. This is a controlling Phase 1 refinement, not a full validation result. It supersedes the single-group default and the blanket refusal of unbound semantic quantifier contexts in §1.2 and the Phase 2 drafts, only in the stated scope. Preserve all other admitted guard, scope, evidence, representation and trust requirements.

### 6.1 Q1 — Open semantic aliases (f-1)

Resolve the alias RHS, actuals and fixed dependencies at declaration time. A still-unbound semantic group is a dependency schema: after transparent expansion, bind it under the same deterministic rule as a directly written type expression in that use position (§6.2). Preserve already bound groups, complete indices, frozen values and UID/activation correspondence. Neither alias spelling nor its declaration alone allocates a fresh group at every use or shares one globally. Reject escaping or required-but-undetermined dependencies; public interfaces remain dependency-closed. Stage after semantic admission; no new alias or group syntax.

### 6.2 Q2 — Group binding by quantifier or declaration

For otherwise unbound outer semantic positions, introduce one abstract environment-group binder per source quantifier (`for` or `ex`) or parameter-declaring `let` statement. Within that unit the newly bound positions share G even if their represented types differ. Distinct quantifiers or distinct parameter-declaring let statements introduce independent abstract binders: they impose no equality and no inequality between the actual G values. Preserve the original binder boundary before any normalization, desugaring, alias expansion or proof-skeleton extraction that could erase it. Resolve type aliases transparently and retain existing fixed group references; neither join distinct fixed groups nor rebind them merely because they occur together. This rule binds G, not an identical I; each interpretation may have its own indices, and declared compatible I union/extension still follows §1.5. Different G requires explicit justified correspondence, not an implicit merge.

Schematic controls (P is an admitted proposition with the relevant interface):

```mizar
for p,q being expr of Real holds P(p,q)
for p being expr of Real for q being expr of Real holds P(p,q)
```

The first quantifies a shared admissible G and the two typed values under that group; the second quantifies independent admissible groups and typed values. The corresponding proof introductions are respectively `let p,q be expr of Real;` and `let p be expr of Real; let q be expr of Real;`. Proof let inherits the theorem's elaborated binder identities; it cannot change a shared group into independent ones or vice versa. A diffuse proof exporting a generalization preserves the same binder structure. Ordinary non-semantic binders do not acquire a group restriction. All independent inhabitation gates still apply where prescribed; the formation of a guarded quantifier itself does not prove or require inhabitation. Hidden group binders/guards must be dependency-closed, scoped and translated into ordinary TG formulas, not chosen per value, proof success, or runtime AST. The exact elaboration and source-to-formula correspondence are validation obligations.

The same rule applies to mathematical and Algorithm declaration interfaces (including Template interfaces): `let p,q be expr of Real;` shares G; two separate let statements do not require equal G. A single declaration with mixed represented types may share G. Nested semantic layers retain their own already specified indices/role and are not implicitly identified with the outer group. Output groups must be fixed by the declared input correspondence or admitted deterministic extension before body/contract verification. No fresh existential result group, new grouping syntax, ordinary Template identity relaxation, or runtime group dispatch. Where the existing surface cannot express a needed fixed correspondence, use explicit ordinary mathematical parameters and raw guards/relations.

### 6.3 Q3 — val operand

Adopt the existing primary-operand grammar `val_expression ::= "val" term_primary`. Parenthesize a compound operand, e.g. `val (p.x)`; `(val p).x` applies the selector to the mathematical value. Do not greedily absorb an infix expression. Retain contextual proof/ghost-only indexed meaning, complete guards and compatible valuation; no runtime evaluator or splice. Combined parser and precedence/role validation remain required.

### 6.4 Q4 — Mixed computation references

Retain ordinary reference-list syntax, including `by A1, computation(f(x)), A2;` and multiple computation references. Each explicitly supplied computation reference must be admitted separately with its own scoped options, exact claim, guards and required evidence. An explicitly requested computation that fails or is incomplete, or a required evidence check that fails, rejects that explicit justification even if ordinary cited premises would independently suffice. Never silently discard or downgrade it. A separate ordinary justification may omit the failed computation. Existing exact-claim independent direct-proof and checker routes remain available where applicable; they establish E5 only if they prove the exact return judgment under the admitted rules; they cannot turn an actual failed/incomplete execution into successful evidence. A valid admitted reference may be unused by the final derivation, like any other valid citation. Establish the final exact goal by ordinary logic from admitted facts. Local evidence:true remains local to the computation and its relied-on/newly required steps; applicable stricter closure policy still applies. No attached-recipe or option syntax change.

### 6.5 Q5 — Resolution diagnostic target

`@show_resolution` remains an advisory attachment, not a term or standalone expression. For an admitted following target item/statement, report all eligible resolved application occurrences in deterministic source occurrence order, with source locations and resolved identities (including applicable actuals, views and refinements). Do not choose only one occurrence, use evaluation/proof order, or change resolution. No new occurrence-selector syntax or attachment placement is authorized. Exact diagnostic ordering for equal spans and allowed target contexts remains a tooling/validation detail; no additional proof authority.

### 6.6 Handoff

Update the paired normative chapters and explanatory examples under these decisions. Preserve the Phase 3A grammar and owner decisions, proof-let inhabitation, raw/semantic staging, independent evidence requirements and full validation gates. Test shared/split quantifiers and proof binders, mixed represented types, fixed aliases, same G with different compatible I, independent groups instantiated to the same G, incompatible context, unresolved result groups, nested roles, primary val grouping, failed versus unused explicit computations and multi-occurrence diagnostics. These are planned controls, not results. No implementation/task/ledger change, merge or restart authorization.

## 7. Owner-approved Batch 3C tooling decisions (2026-12-11 JST)

These decisions settle Batch 3C Q1–Q3; they supersede its initial recommendations where different. They do not change source-language syntax, proof admission or the Chapter 19 resolver.

- **Q1:** Adopt deletion of redundant ordinary and computation references alike. Admitted proof-time Algorithm computations are side-effect-free; no special preservation of an otherwise redundant computation is needed. This is explicit source rewriting by a user-invoked tool, not silent omission during verification. The original justification must have been accepted; all remaining explicit computations retain their exact actuals, options and relative order, with no evidence downgrade. Refine may remove a computation only with adequate accepted dependency evidence that establishes redundancy for the exact snapshot and target (not mere absence from an ordinary used_axioms list); otherwise retain it or use minimize. Minimize may test deletion by ordinary re-verification under the applicable policy. Preserve required evidence and trust minima on the rewritten justification. No change to §6.4, attached ensures recipes, or external host effects.
- **Q2.1:** Seek resource-relative single-deletion irreducibility, not minimum cardinality or mathematical inclusion-minimality. Start with an accepted justification; accept a deletion only on normal re-verification under the applicable policy. Restart the scan after every accepted deletion, ending only after a complete pass over the current remaining references with no accepted single deletion. Delta/group deletion may accelerate the search but does not replace the final single-deletion pass. Distinguish timeout, unknown, unsupported checks and budget exhaustion from established rejection; none justifies removal or a claim of non-derivability. Report incomplete search separately. The final output is accepted; a completed pass only establishes that the specified trials did not succeed, not that no proof exists.
- **Q2.2:** Refine uses current accepted evidence without running ATP or verifier. It proposes/applies a source rewrite; normal verification of the changed source is required for final acceptance, not a guarantee or rollback obligation of refine. Missing/stale/inadequate evidence must not authorize removal. Minimize performs ordinary re-verification during its search.
- **Q3:** Follow Chapter 19's viable set, justified greatest candidate, admitted ties and same-root refinement join. No incomparable-minimal/path-ranking criterion. Local compatibility warnings remain heuristic, neither sound nor complete. Re-resolve and compare in complete baseline and candidate call-site contexts when available; exact results are limited to current, fully covered sites and resolved outcomes, not unknown clients. Missing, stale or incomplete contexts and inconclusive results do not establish compatibility.

Record in Chapters 22–23 EN/JA, preserving diagnostic identifiers, existing CLI syntax and the implementation hold. No new implementation, merge, freeze or restart authorization.
