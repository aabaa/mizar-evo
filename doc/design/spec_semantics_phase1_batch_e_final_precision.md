# Phase 1 — Batch E: final semantic precision and type aliases

**Date:** 2026-12-10 (JST). **Authority:** owner-approved design directions following A–D. Start from the [final decision index](spec_semantics_phase1_decision_index.md). This is not normative grammar, a soundness proof, implementation completion or merge/restart authorization. Preserve all earlier nonconflicting decisions; only the refinements below supersede them. Examples are schematic.

## 1. Reflection: complete, statically bound semantic interfaces

### 1.1 Hidden arguments and context (E-D1a)

Keep bare `expr` raw and `expr of T` semantic; `as expr` remains the accepted semantic construction annotation. Model the latter as a type family given by a definitional schema (not a Chapter 7 Mode; its guard may be empty) with complete type parameter T and mathematical value dependencies I and G. Reuse B §5's dependency-closed declared-type reconstruction and identity rules. T is a static type formal, not a first-order value denoting an arbitrary host formula. Hidden parameters are not fresh existential witnesses or a universal truth predicate. No explicit expr[T,I,G] surface syntax. Expand the family into the fixed elaborated type guard of A §16.2; maintain raw structural identity and independent semantic indices.

For the supported set-context case, determine G from resolved free-variable declarations and fixed dependent/capture information at the construction or interface site, not from arbitrary local hypotheses, later proof goals or runtime AST inspection. Symbolic variables range over their declared guards in dependency order; a frozen captured value is fixed, not a variable ranging over its entire type. Record complete UID and activation/valuation correspondence. A closed context uses the singleton empty environment. A proof can justify an explicit type introduction or an explicit mathematical context; it cannot retroactively change G. If the prescribed environment family is not a set or non-vacuity/coverage cannot be established, use a separately justified fixed-formula context schema or reject semantic admission; retain raw syntax and explicit mathematical library operations. Do not imply general support for class contexts.

Use a deterministic sufficient interpretation, not a minimum-table search. Fixed TG-definable basic operations may have fixed Eval clauses (e.g. set union or power set); ordinary resolved host functors/predicates use fixed-formula restrictions to justified sets of required tuples or declared bounds. Real operations may use either an approved fixed clause or a set restriction. Object-language models use explicit interpretations. No unbounded registration of arbitrary host evaluator clauses. A syntactically determined restriction/union/extension must be chosen before proof admission; missing coverage, agreement or guard evidence fails, never triggers alternative interpretation search. The same resolved host key has its fixed meaning; arbitrary object-model interpretations do not establish host correspondence.

For unchanged T, fixed relevant guard and interpretation, a justified restriction to a nonempty compatible G' subset of G preserves Typed, provided WF_supported is preserved. This is a separate same-value view lemma, not arbitrary context transfer. Interpretation extension is subject to A §13.2, including fixed guard and monotone support; no implicit weakening across different captures or inner guards.

### 1.2 Algorithm signatures and logical declarations (E-D1b)

Determine a dependency-closed semantic interface before body/contract verification. An input semantic slot can bind an abstract I,G group reconstructed from its supplied argument's complete declared type. A related output can share that group or use a declaration-fixed, justified extension computed from the bound inputs and fixed operations. No runtime dispatch or selection by expected call result or proof success. Reconstruct ordinary Template slots by B §5/C §5 without relaxing their exact-identity requirement. Multiple independent semantic inputs may have separately bound groups; a declaration-fixed common-view construction may use compatible union/extension and justified context alignment, before binding the shared view. Distinguish that proved same-value view operation from Template actual reconstruction: do not guess common actuals, silently equate distinct declared actuals, or retry a different group after a proof failure. If an interface, role, group or extension is not statically determined, reject implicit use or use explicit mathematical parameters and library predicates. No arbitrary inference of all possible semantic contracts.

| Schematic declaration/use | Required elaborated interface |
|---|---|
| algorithm expr_identity(p: expr of Real) -> expr of Real | Input/output share I,G; returning p preserves code and complete view. |
| algorithm expr_square(p: expr of Real) -> expr of Real; return p*p | Fix the real multiplication root and correspondence; output uses I or its predetermined compatible extension J(I), same G. |
| algorithm expr_add(p,q: expr of Real) -> expr of Real; return p+q | Same group, or distinct input groups with a statically prescribed common-view extension and compatible G; incompatible interpretations or unaligned contexts fail. |
| algorithm expr_differentiate(f: expr of RealFunction) -> expr of RealFunction | Fix represented function domain/range and operation laws; only supported normal returns, with output existence and derivative law under compatible valuations. RealFunction is illustrative. |
| for p being expr of Real holds ... | Use an already bound complete semantic context; without one reject ambiguous formation, rather than implicitly quantify over all I,G or pick per witness. |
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

## 2. Storage, dependent signatures and transparent aliases

### 2.1 Storage boundaries (E-D2a)

Retain B-D2/D3/D4 and B-Q1/Q2. At Algorithm storage/transfer boundaries, perform the resolved S_T in dependency order after static selection; no new implicit conversion search or overload fallback. Maintain implicit slicing on admitted paths, including recursive struct/Seq/Array/Tuple storage; Set/Map cross-type conversion remains explicit. Provide conversion details in elaborated/diagnostic views and optional lint for potentially value-changing conversions, not mandatory warnings or explicit forgetting at every call. Invalid target guard or contract is an error. Preserve be/being as exact declaration-type synonyms and diagnose migration from ordinary as T; do not change as expr or mathematical reconsider.

For a dependent signature, substitute the actual normalized preceding bindings into later guards and the result type. E.g. pow(M: MulMagma, x: Element of M) -> Element of M called with R:Ring binds M=S_MulMagma(R); result type is Element of that normalized M. Use only proved, declaration-admitted selector correspondence as static normalization rules, e.g. carrier(S_MulMagma(R))=carrier(R) when it really holds, to identify the full dependent guard with Element of R. Do not promote arbitrary logical equations, assume a nested component is unchanged, or lose complete dependent/view identities. Use explicit type introduction if correspondence is not available statically. Preserve logical equality/congruence for ordinary value actuals of the same fixed type family; separate it from exact static instance identity. Type actuals are not first-order terms.

Provide ordinary library predicate/attribute definitions (working notation Normalized_T(x)) for the full guard, defined storage construction and S_T(x)=x. No public strict, new keyword or new logical axiom. Normalized-storage facts follow from established constructor/storage/image laws including nested components. Mathematical func results are not automatically normalized; at const/var binding the stored value is S_T(f(q)). impl must prove correspondence on its original entire domain to the Algorithm on converted inputs and result; restrict the mathematical domain by a justified ordinary predicate/wrapper or choose an adequate implementation if equality fails. Native representation and E2/E4/E5 include conversions.

The forgetful term x.T or the T of x is a value, not an lvalue or reference. Reject R.MulMagma := some_isomorphism(R); an isomorphic replacement of the multiplication alone need not preserve the Ring guard (e.g. distributivity). To update R, construct a whole Ring and establish its complete guards and update obligations. Preserve ordinary owning field writes with full post-update guards; no detached-reduct write.

### 2.2 Transparent type aliases (E-D2b)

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
  type Matrix[T,N] = Array[Array[T,N],N];
end;
```

This is a transparent type-expression abbreviation, not a new Mode, Struct, Attribute, nominal identity or logical predicate; do not change existing mode or synonym semantics. Resolve the RHS and dependencies lexically at declaration with capture-safe expansion under its bound parameters, retain complete type/Template/value/context/view actuals; same expanded type has same static identity, overload viability and representation mapping. No new registration, independent inhabitation obligation merely for declaring an alias, runtime operation or dedicated Kernel rule. Ordinary well-formedness applies to RHS and ordinary use-site inhabitation, guard, storage and representation obligations still apply. Local dependent values use the established frozen dependency semantics, not rebinding after assignment or shadowing. For expr aliases preserve complete semantic inputs or their explicitly bound dependency schema; do not existentially forget them or select them per use. Reject recursive/cyclic alias expansion, unresolved dependencies and invalid roles; no proof search to find aliases. Alias spelling may be retained for display only; expansion is not arbitrary mathematical guard equivalence or cross-instance equality. For example type R=Real does not distinguish overloads f(R) and f(Real). No alias-specific native mapping. Template aliases instantiate/expand before comparing canonical target identity; no independent nominal specialization. No new alias or typedef keyword.

The previously considered bare value-formal return notation `algorithm f(M: MulMagma) -> M` is **withdrawn**. Do not interpret a value identifier as its declared type, carrier type or singleton merely because it occurs after ->. Ordinary type formals remain legal in type positions. Use explicit type expressions, a type alias or existing bounded Template as appropriate. Exact EBNF, name/role/scope, public/private/import and Template integration and tests are Phase 2/3 obligations.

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
