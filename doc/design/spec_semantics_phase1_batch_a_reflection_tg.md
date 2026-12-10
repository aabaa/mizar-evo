# Mizar-evo reflection and conservativity over Tarski–Grothendieck set theory

**Phase 1 final authority (2026-12-10):** Start from [the final decision index](spec_semantics_phase1_decision_index.md) and [response Batch D](spec_semantics_phase1_batch_d_final_review.md). All response A–D owner directions are agreed; earlier alternatives, pending statuses and handoffs below are historical where superseded. Combined independent re-review is next before merge or Phase 2. No normative or implementation restart authorization. [Batch D §§2,4,6–7](spec_semantics_phase1_batch_d_final_review.md) records the witness and static fixed-head decisions, remaining grammar/meaning obligations, benchmarks and combined review. C-1/M-2/M-3 are not verified closure.

**Date:** 2026-12-09  
**Status:** owner-approved Batch A design directions (2026-12-09), recorded in §16 after the final simplification discussion. §§1–15 retain the mathematical research and development of the proposals; §16 is authoritative for the accepted public interface and supersedes incompatible earlier wording. This is a non-normative research/design note for later transfer to `mizar-evo-formal`, not a mechanized proof, implemented grammar/API, or authorization to resume implementation. C-1, M-2 and M-3 remain subject to exact rule derivation and independent review.  
**Context:** `aabaa/mizar-evo` PR #24, Batch 4 and independent review items C-1, M-2, M-3, m-6 and m-9. Review baseline: `011c05fddc1f162d229dab4de1d158eff84a4e3e`.

## 1. Objective and design principles

Mizar-evo should make set-theoretically expressible mathematics, including metamathematics, natural to write. Raw syntax, proof objects, substitution, diagonalization, model theory, and the syntax of other logical systems should be ordinary mathematical objects. Neither self-reference nor finite nesting of syntax values is intrinsically prohibited. The introduction of syntax as data must not silently strengthen the foundational logic.

Keep classical first-order logic and TG set theory. Do not introduce a general truth predicate for the ambient language, unrestricted reflection from provability to truth, or a new logical universe hierarchy merely to support syntax manipulation. Distinguish an object language represented as data from the host language interpreting that data. A dependency restriction on a particular evaluator is not a hierarchy of host-language types or universes.

Let T be the base theory (TG, with the precise non-reflective Core IR translation and mathematical definitions fixed). Let R be the safe reflection extension. The desired theorem is that for every sentence φ of the base language, T+R ⊢ φ implies T ⊢ φ. Explicit additional assumptions, unchecked native contracts, and trusted computations without sufficient base-theory evidence are outside this unconditional theorem; a relative version should preserve their assumption dependencies. It is not the goal to prove the absolute consistency of T inside T.

A sufficient method is an elimination translation: all new predicates and operations have explicit definitions in the same base language; total functors have provable existence and uniqueness, partial operations have their specified domains, and every extra proof rule translates to a derivation of its translated conclusion from its translated premises. The translation is identity on the base language (up to ordinary definitional expansions). It must also cover substitutions, dependent types, definitions, schemes and comprehension, and the introduction and elimination of proof/context evidence. Induction on a derivation then establishes conservativity. It is not enough that every operation has some separately chosen model.

## 2. Origin of the defect (C-1)

The review distinguishes raw structure from certified typing but notes that the existing public guard `expr of T` may reveal truth. Let F denote `Function of {0},{true}`. Let mk(t) be a raw Binder with singleton domain {0}, codomain {true}, and a Boolean body t independent of the bound variable. Define G(t) := Expr_F(mk(t)), equivalently existence of a typed expression equal to that raw tree, assuming the public equality and representation laws.

If a formula P can be reflected into t and interpreted as its ambient truth, the proposed semantics of typed Binder formation and elimination give both:

- P ⇒ G(t): prove the range condition and construct the typed Binder;
- G(t) ⇒ P: the interpreted function has range contained in {true}, so its body is true at the singleton input.

If this equivalence is available for arbitrary P including formulas that refer to G, diagonalization gives a sentence or appropriately contextualized expression P equivalent to ¬G(t), with t its representation. The result is G(t) ↔ ¬G(t). No direct source occurrence of `val` is required. Hiding G under a user predicate or in an opaque node does not remove the semantic dependency.

This is a conditional incompatibility of the specified capabilities, not an executed counterexample. The review's particular construction uses free-variable UIDs, substitution and a compatible valuation, and presupposes the corresponding raw constructors and semantic introduction/elimination rules. Those concrete obligations remain to be checked against the revised encoding. A failure of that particular encoding would not justify a general self-applicable truth predicate: Tarski's theorem supplies the general obstruction when the usual diagonalization and truth equivalences are admitted.

The defect is not that finite combinations of genuinely set-theoretically justified operations become unsound. It is that the ambient interpretation required by these rules has not been defined, and the unrestricted truth equivalences cannot all hold in a consistent base theory.

## 3. Stage 1 — Finite raw syntax and primitive set operations

### 3.1 Representation

Choose a set of syntactic tags, finite identifiers/UID descriptors, and finite ordered rooted trees with labelled nodes. Each tree is a set, using tagged tuples, finite sequences or an equivalent injective encoding. For a fixed set alphabet, the set of finite trees exists (e.g. code finite trees by finite sequences of tags and arities); if a later extension admits arbitrary set-valued payloads, individual trees are still sets but the collection of all such trees need not be a set. Do not assume a set of all objects.

An initial proof fragment has the following abstract term constructors (not surface grammar):

```
Var(d) | Empty | Pair(p,q) | Union(p) | Power(p)
```

`Union(p)` means the union of a set of sets; binary union is a derived operation `Union(Pair(p,q))`. An environment ρ is a finite function from free variable identifiers to sets. A valuation may contain any sets; it is not confined to a common fixed universe of values.

Structural equality is equality of canonical encodings. Constructing/decomposing trees, size, free-variable extraction, alpha-equivalence, and capture-avoiding substitution have ordinary set-theoretic definitions. The chosen encoding must preserve exact resolved identities, ordered arguments, scope, and the distinction between alpha-equivalence and structural equality. These statements establish feasibility, not certification of the existing raw API or UID scheme.

### 3.2 Explicit evaluation relation

Define a *fixed* local predicate `TraceOK(t,ρ,h,v)` in the base language. Here h is a canonical evaluation trace (a set encoding the tree of subevaluations and their results). It records exactly the children required by the corresponding constructor. The local checks use ordinary set-theoretic formulas for:

```
Var(d):      v = ρ(d)
Empty:       v = ∅
Pair(p,q):   v = {v_p,v_q}
Union(p):    v = ⋃v_p
Power(p):    v = P(v_p)
```

All intermediate records are sets. `TraceOK` checks the root and all records using set quantification and a finite disjunction of these fixed local clauses. In particular it does not call an ambient truth predicate or evaluate an arbitrary formula supplied as data. Define

`Eval(t,ρ,v) :⇔ ∃h TraceOK(t,ρ,h,v)`.

For well-formed t and ρ covering its free variables, a structural induction proves existence of a canonical trace and uniqueness of the value: variables and constants have unique values; for each constructor apply the induction hypotheses and the existence/uniqueness of the corresponding set operation. Conversely any admitted trace satisfies those same clauses. The finite records can be combined using elementary set constructions.

This gives an informal derivation of a uniform evaluator for this restricted language, without choosing a set containing all possible outputs of all possible inputs. It is not an effective evaluation procedure for arbitrary sets. A mathematical evaluation relation is different from an executable algorithm. Use of actual Mizar-evo functions requires separately checked correspondences with their resolved definitions.

## 4. Stage 2 — Equality, membership and Boolean connectives

Extend the fixed grammar with formula constructors `Eq(p,q)`, `Mem(p,q)`, `Not(p)`, `And(p,q)`, and optionally derived connectives. Distinguish term and formula sorts in raw data. One can use two distinct set codes as Boolean results; their correspondence to Mizar-evo's Boolean library is a separate obligation.

Add local trace conditions: `Eq` is true exactly when its evaluated terms are equal; `Mem` is true exactly when membership holds; `Not` and `And` implement their fixed Boolean tables. The same induction proves existence and uniqueness of the truth value on well-formed inputs. There is no arbitrary `True(code)` primitive: this evaluator covers the explicitly given constructors only.

For each *fixed* formula p in this grammar, an induction outside the object theory constructs a base-theory proof of its compositional correspondence with `Eval(p,ρ,true)`. No single rule asserting that every ambient formula is in this grammar is supplied.

## 5. Stage 3 — Set-bounded quantifiers and Binder

### 5.1 Set-bounded quantification

Extend with `ForallIn(d,A,p)`, `ExistsIn(d,A,p)` where A is a term in the outer scope and p is a formula with d bound. Let S = Eval(A,ρ). The local semantic clause is

`Eval(ForallIn(d,A,p),ρ,true) ↔ ∀a∈S Eval(p,ρ[d↦a],true)`

on the admitted total fragment; the existential clause is analogous.

A finite syntax tree need not have a finite evaluation trace: a quantifier over an infinite set has infinitely many branch valuations. This does not invalidate the set construction. Represent the trace at this node by the domain trace together with a function indexed by S, mapping each a to the canonical subtrace of p under the extended valuation. A trace verifier is a single fixed base-theory formula checking the set-coded records, child links, ranks decreasing with syntax size, branch coverage, and local truth clauses. For the initial grammar one can impose canonical records (no irrelevant extra nodes). By the induction hypothesis, for every a∈S a unique canonical child trace exists; apply Replacement to the fixed trace predicate to collect them into a set, form the function, and compute the Boolean result by an ordinary bounded quantifier. This proves existence and uniqueness inductively, with no evaluation over a proper class of branches. The empty-domain cases are true for `ForallIn` and false for `ExistsIn`.

This argument is an informal proof construction that must be formalized with the chosen encoding. It is related to the familiar definable satisfaction for bounded formulas of set theory, but our added term constructors and Binder require their own proof. It does not require the evaluation to terminate on a computer; arbitrary domains may be infinite or noncomputable.

### 5.2 Binder

For a unary `Abs(d,A,B,p)`, evaluate A and B in the outer environment to sets S and K. Require a well-scoped supported body, and for every a∈S require a unique body value v(a) with v(a)∈K under ρ[d↦a]. Replacement constructs the graph

`g = { ⟨a,v(a)⟩ | a∈S }`.

It is a function with domain S and range contained in K, unique by extensionality. If S is empty the graph is empty, independently of K; this does not excuse malformed syntax or invent a bound value. If S is nonempty and K is empty the required condition is impossible. If a body value is absent or the range condition fails, no successful evaluation is defined for this typed construction; no arbitrary default result is inferred. This is a partial semantic relation, not a total functor on arbitrary raw trees.

The existing multi-head packed-domain convention can be treated with the corresponding finite products and simultaneous coordinate extension. Its exact encoding and product-library correspondence remain obligations.

Do not conflate set membership with a Mizar mode. In particular the legacy `Element of {}` behavior in the Batch 1 design is not the same as a quantifier over the empty set; any lowering must preserve the actual mode guard, not silently substitute membership.

### 5.3 Why this Binder is not a truth oracle

For the restricted evaluator, the singleton-domain/codomain test really is equivalent to the evaluated body's truth for an admitted body. But that truth is `Eval` in a fixed grammar, not arbitrary host truth. If the raw body mentions a new predicate not provided with an interpretation, evaluation is undefined/not admitted. Raw construction remains possible. A complete typed-formation rule cannot assert membership merely from a proof of an unsupported host formula. Adding the same evaluator's derived guard as an unrestricted new reflective primitive without an independent definition would reintroduce C-1.

## 6. Stage 4 — Dependent types and contextual guards (M-2)

### 6.1 A definition family, not universal type-code evaluation

For a *fixed* TG-definable type predicate τ(v,ρ), and a *fixed* TG-definable context admissibility predicate Adm_Γ(ρ), propose the following family of predicates on raw trees:

```
Expr[τ,Γ](t) :⇔ SupportedWF(t,Γ)
  ∧ ∀ρ (Adm_Γ(ρ) ⇒ ∃v (Eval(t,ρ,v) ∧ τ(v,ρ))).
```

Evaluation functionality has to be proved separately. If the predicate is exposed for public witness existence, a non-vacuity policy is also needed: a context with no admissible valuation cannot supply an unconditional denotation merely from this implication. A candidate stronger public guard adds `∃ρ Adm_Γ(ρ)`; whether to use this or separate context-existence evidence is not settled. Syntactic well-formedness is separate even for an empty hypothetical Binder domain.

This is an abbreviation/schema indexed by fixed host formulas or explicit set interpretations, not a claim that a single evaluator can decide/evaluate any Mizar type represented by a code. A fixed type predicate may contain unbounded host quantifiers; using that particular formula in a definition does not evaluate arbitrary coded formulas. For example `prime Nat`, or a group condition, is an ordinary guard on v if its definition has already been translated. If Γ is supplied as *data* containing arbitrary type/condition formulas, it also needs a restricted evaluator, explicit set interpretations, or a fixed formula family; do not hide unrestricted truth in `SupportedWF` or `Adm`.

With the above conditions, same-value covariance follows from a proof of pointwise inclusion of guards under the *same* compatible context and evaluator. It is not valid for a conversion that changes the represented value. A witness such as `(the T) as expr of T` is justified only if the choice expression itself is admitted and its semantics and witness obligations are proved. Inhabitation of T alone does not add unsupported syntax to the evaluated fragment.

### 6.2 Free variables and declaration-time captures

Preserve the Batch 4 structural identity k: static UIDs and resolved symbol identities, not runtime values, proof IDs, store addresses or activation IDs. An immutable hidden capture receives its own static UID. For a declaration `var x := a as Element of S`, use an internal declaration-time capture `S_cap` and a symbolic guard `Element of S_cap`. The runtime instance correspondence β and state s determine ρ from the original logical bindings.

For two invocations h({0},0) and h({1},1), `Var(d)` may have identical structural encoding, while ρ1(d)=0 and ρ2(d)=1, and the corresponding capture values differ. There is no context-free inference from equal k to equal values. Neither may a guard about one context/valuation be reused in a different one without a correspondence proof.

A mathematical type guard that needs Γ, τ, interpretation or concrete captures must include those as actual parameters (or use a scoped judgment). Existentially forgetting the context does not justify subsequent evaluation in an arbitrary context. Data may escape an activation; semantic use needs original compatible context or an explicit closing/substitution operation. State changes preserve old equations only at the old state unless a frame theorem applies. Do not change public structural equality to fix semantic context issues.

The exact logical/public ABI remains open: type parameters and context-indexed quantification must not be resolved from hidden metadata in a way that violates congruence. A single ordinary logical function on k cannot return different results for identical complete arguments. Decide how fixed contexts, symbolic context families, caller-supplied interpretations and closed syntax are represented before freezing the source type syntax.

## 7. Stage 5 — User-defined symbols and the actual semantic boundary

Three mechanisms must be separated.

1. **Fixed definable primitive palette.** A fixed finite number of operations/relations can be interpreted by a finite disjunction of already established TG formulas. The individual formulas may themselves contain unbounded quantifiers. Their fixed meanings, not their syntax codes, occur in the evaluator definition. Prove functionality/definedness as required and extend the trace proof. A conservative extension can add a new, separately defined evaluator after earlier definitions have been established; do not make an already defined evaluator retroactively acquire its own semantics.
2. **Set-coded interpretations.** For an arbitrary set-coded signature, use explicit sets and relations/function graphs to interpret its symbols. A finite syntax tree can use those interpretations uniformly. Require suitable domains, arity and definedness. This accommodates arbitrary user-defined functions on set-bounded domains once their graphs and their correspondence with the host definitions have been proved. It also supplies ordinary model theory (including unbounded quantifiers *of the object language* over a specified set carrier). It does not provide a set graph for every class function on the whole host universe.
3. **Concrete source translation.** A known finite syntax tree with a resolved user-defined symbol or arbitrary ambient quantifier can be translated syntactically into an ordinary first-order formula/term, with hygiene and typing checks. No proof of that formula is obtained by translation alone. An independently checked derivation, or a base-theory-proved correspondence for the supported evaluator, is needed. A dynamic value cannot become a uniformly evaluable host formula merely because its raw shape is known at runtime.

A fixed palette may contain a previously defined evaluator or type guard as a primitive of a *different* definition, provided the complete dependency graph is acyclic (or an independently justified well-founded recursive definition exists) and the interpretation is explicit. This is the same requirement as for ordinary mathematical definitions. It is not an arbitrary host-language ban on mentioning syntax or a user-facing type hierarchy. A blanket promise to interpret any future user symbol, including the evaluator that interprets it, is not a definition.

Open: choose between a small fixed primitive palette, explicit mathematical interpretation parameters, and generated finite interpretation families; decide their source ergonomics and whether common interpretations can be inferred without ambiguity. Avoid claiming that every MML symbol is already supported.

## 8. Stage 6 — Nested expressions and metatheory

If p is a raw syntax value for `1+2`, then the tree `Var(d_p)` has a value ρ(d_p)=p, itself a set. No implicit recursive evaluation is required to represent that fact. For a fixed inner guard Expr[Real,Γ], the outer guard can use this already defined predicate in place of τ. Hence finite nested syntax types are feasible in the definitional setting; their depth does not imply a new logical universe. An outer `val` yields a syntax value; a separate inner evaluation, with its own compatible context, is required for a numerical result.

This observation does not establish arbitrary reflective occurrences of type tests, `val`, or user-defined predicates that themselves depend on the same evaluator. The type predicate used in the result condition and the interpretation of syntax nodes are different. For a nested expression whose node directly represents an evaluator-dependent predicate, require an independently justified interpretation. Do not infer a general self-applicable evaluator from finite nesting.

Second-order logic is a different issue. Native reflection of Mizar-evo source follows the host grammar; an object-language AST with predicate/function binders can instead be defined as ordinary data. In standard set-based second-order semantics over D, n-ary relation variables range over P(D^n), and function variables range over the appropriate function sets. Such structures, substitution and satisfaction can be studied using TG without making the host proof logic second-order. Neither `expr of expr` nor arbitrary host truth is needed. Similar reasoning applies to raw syntaxes of other formal systems; their exact semantics and metatheorems require their own definitions and proofs.

Proof codes and provability of a sufficiently specified effective formal system can likewise be represented as mathematical objects, including the base theory's proof system. Do not infer an unconditional ambient reflection principle from that fact. The goal of improving readability of metamathematics includes diagonalization and capture-safe substitution, not bypassing incompleteness.

## 9. Stage 7 — Unbounded quantification and the bridge to host proofs (M-3)

Tarski's undefinability result excludes a single host-definable truth predicate satisfying every ambient truth equivalence in a consistent sufficiently expressive theory. It does not exclude finite source expansion, satisfaction in set structures, or restricted definable truth predicates. In particular, fixed unbounded-quantifier formulas can occur in ordinary TG definitions. Unrestricted interpretation of their arbitrary *codes* across the entire host universe is different. Fixed complexity partial truth predicates are another possible restricted extension, not needed for the initial proof fragment.

A Grothendieck universe U, if appropriately defined and available, is a set. Satisfaction for the structure (U,∈) is definable. The assertion U ⊨ P must not silently be identified with ambient P: an absoluteness/elementarity result for the exact formula/structure is required. Tarski's axiom does not grant unrestricted ambient truth.

### 9.1 Proposed meaning interfaces

- Raw syntax: ordinary data, including unsupported formulas; no truth guarantee.
- Evaluated syntax: `Eval` with fixed palette or explicit interpretation and context; a successful `val` use is eliminable into its base-theory graph and a proof of existence and uniqueness. `val` is proof/ghost notation, not a runtime oracle. Under compatible semantics the graph can support quantified contracts on unknown trees.
- Concrete expansion: metalevel syntactic lowering of a known resolved tree, without asserting truth. Do not manufacture a public semantic type guard from arbitrary concrete syntax as a fallback. A concrete expansion of an unsupported formula is not evidence that it has a value under `Eval`.

For ordinary host statements, retain T1–T8 only to the extent that their proof rules can be validated. The finite-translation path and the symbolic-evaluation path must not be treated as interchangeable without a proved correspondence on their common domain. If a single public spelling is retained, specify when it denotes each mechanism and reject ambiguous or unsupported uses; surface decisions are open.

### 9.2 Contracts and proof import

For a verified transformation on interpreted syntax, a contract can assert a relationship between the input/output graphs under explicitly compatible valuations. E.g. CNF conversion may prove equivalence for every assignment of abstract Boolean atoms; each concrete substitution into host propositions is justified by the corresponding propositional derivation, not by an ambient truth oracle. Symbolic differentiation can interpret its signature using real functions/relations and prove pointwise mathematical derivative laws; include only admitted operators, with normal-return conditions and required domains/correspondence. General differentiation of arbitrary reflected host symbols is not promised.

For `by computation`, distinguish a proof of the exact host proposition from a semantic assertion about an interpreted AST and from evidence that a program returned a result. A checker may receive arbitrary raw syntax and produce a concrete base-logic derivation (or supported certificate validated by sound rules). The kernel can check the actual derivation; it need not assert a universal theorem `Provable(code(P)) ⇒ P`. A verified semantic checker for a restricted interpretation also needs the concrete correspondence and its exact acceptance evidence. Runtime trust, external attestation, unsafe contracts and assumed theorems remain explicit dependencies. The full Batch 5 bridge is not certified here.

## 10. Status, counterexample controls and research tasks

| Item | Status of this note |
|---|---|
| Set-coded raw trees and fixed basic constructors | Standard set constructions; informal feasibility argument |
| Fixed evaluator, terms and Boolean formulas | Explicit trace-relation proof sketch of existence/uniqueness |
| Set-bounded quantifiers | Replacement-based trace construction proof sketch |
| Binder | Conditional graph existence/uniqueness proof sketch |
| Fixed type predicates, contexts, finite nesting | Candidate definitional schema; context ABI and vacuity unresolved |
| Arbitrary user definitions | Set interpretations or fixed definable families are possible; full host coverage not established |
| Arbitrary ambient truth | Excluded by Tarski obstruction under its assumptions |
| C-1 closure | Candidate safe boundary identified; all source rules and alternative paths must be checked |
| M-2 closure | Capture/valuation approach proposed; public guard and escape contracts open |
| M-3 closure | Two proof paths distinguished; full translation/conservativity not proved |

Future `mizar-evo-formal` milestones (research tasks, not assigned implementation work):

- R0: fix the foundational theory, host translation boundary, raw encodings, and exact public operations. Establish representation injectivity, well-formedness, structural recursion and substitution/hygiene lemmas.
- R1: implement the fixed trace predicate in the formalization and prove existence/functionality for well-formed terms and formulas (Stages 1–2).
- R2: prove the set-branch trace construction with Replacement, bounded quantifier correspondence, and conditional Binder graph/empty-domain laws.
- R3: give fixed guard-family definitions, exact context parameters and capture correspondence; prove covariance, frame and substitution theorems and decide inhabitation/non-vacuity.
- R4: prove sound extension of interpreted signatures and finite nesting, including dependency closure across types, templates, opaque payloads and implicit arguments. Verify explicit set interpretation of arbitrary object signatures; prove no hidden ambient truth is needed.
- R5: verify concrete source lowering and certificate/proof import rules. Establish normal return/evidence distinctions and premise-dependency preservation with the Trust Model.
- R6: prove the elimination translation for all admitted reflection rules and base-theory schemes; re-run independent review. This is a relative conservativity theorem, not an absolute consistency assertion or a claim about every existing implementation component.

Minimum positive controls: (a) evaluate arbitrary finite Pair/Union/Power trees; (b) set-bounded quantification with empty and infinite domains; (c) singleton Binder with a supported true body; (d) ordinary raw self-reference and diagonalization; (e) same raw Var across two activations; (f) nested syntax variable evaluated to syntax data; (g) interpreted real differentiation and propositional CNF; (h) explicit first-/second-order set model satisfaction.

Minimum negative controls: (a) C-1 through the singleton Binder guard; (b) same guard hidden in user predicate, opaque payload, type alias, implicit argument or template substitution; (c) unsupported concrete formula cannot acquire a public semantic guard by source expansion; (d) escaped syntax cannot silently rebind a capture; (e) identical raw tree under different context cannot yield unconditional same value; (f) no ambient truth from `U ⊨ P`; (g) proof checker cannot return host truth merely from the predicate `Provable`; (h) no forward/recursive dependency admitted solely because each declaration individually looks plausible. These are design controls, not executed tests.

## 11. Scope and references

This note is a proposed mathematical foundation for the reflection fragment, not a redesign of the entire language. The formalization may start with a small definable fragment and grow only with verified correspondence. Preserve user-facing `as expr`, structural embedding, pattern matching and `val` where the proof obligations can be met; grammar and complete API remain to be decided. The initial discussion and note involved no parser, prover, or tests. This version is tracked on PR #24 as a research note; no normative or implementation files are changed by this note.

Primary project sources:

- [PR #24](https://github.com/aabaa/mizar-evo/pull/24), [Batch 4 at review baseline](https://github.com/aabaa/mizar-evo/blob/011c05fddc1f162d229dab4de1d158eff84a4e3e/doc/design/spec_semantics_phase1_batch4.md), especially §§2, 4, 6–8, 13.2 and 16.
- Fable, *PR #24 independent review — Phase 1: semantic precision of the language specification*, 2026-12-09, shared file `mizar-pr24-fable-review-2026-12-09.md`, C-1, M-2, M-3, m-6 and m-9; scope and limitations in §9. The supplied report is not a mechanical proof.

External foundations consulted:

- Andrzej Trybulec, [TARSKI_0](https://mizar.uwb.edu.pl/version/current/esx_html/tarski_0.html), especially the Replacement scheme; [TARSKI_A](https://mizar.uwb.edu.pl/version/current/esx_html/tarski_a.html), Tarski's axiom A. These are current public MML references, not verification of the repository's pinned MML version.
- [Tarski’s Truth Definitions](https://plato.stanford.edu/entries/tarski-truth/), Stanford Encyclopedia of Philosophy (consulted for truth definitions, set-theoretic satisfaction, and restricted truth; see §§1–3). 
- [Gödel’s Incompleteness Theorems](https://plato.stanford.edu/entries/goedel-incompleteness/index.html), Stanford Encyclopedia of Philosophy, §4.1 (Tarski's undefinability and diagonalization).

The concrete trace encoding, guard schema, controls and milestone plan in this note are design proposals derived in the present discussion, not existing Mizar features or claims attributed to these external references.

## 12. Continuation — restricting fixed host functors and predicates to sets (2026-12-09)

**Status.** The owner supports deriving operations from TG definitions before freezing surface rules, preserving raw syntax/metatheory and finite nesting in principle. This section develops the unresolved Stage 5 of §7 and sharpens the proposed boundary of §§6–9. It is a paper-level proposal, not final approval of a semantic ABI, syntax, or implementation restart. It also records the user's question about bounded quantification of functor/predicate meanings.

### 12.1 Distinguish three forms of quantification

1. Individual variables range over a set, or a host-definable class (the latter is not necessarily a set). In the interpreted fragment, the quantifier's complete domain must be justified as a set, unless a separately established evaluator clause covers the case. Host quantifiers in ordinary formulas remain unrestricted. Do not confuse actual set membership with the empty-set convention of the MML mode Element; the approved Batch 1 guard semantics must be preserved.
2. Set-valued function and relation variables can be quantified over existing sets of graphs, e.g. B^A and P(A^n). This is ordinary first-order set theory; it suffices for standard second-order semantics over a set carrier. A variable denoting a graph is not a host functor/predicate symbol.
3. A variable ranging over raw codes of host functor/predicate definitions is a syntax-data variable. It is not an automatically interpreted host symbol. Template/scheme instantiation with a fixed resolved symbol is metalevel substitution, not object-level quantification over all definable classes.

### 12.2 Restriction lemmas (paper-level derivations)

Let Q(x,c) be a fixed translated TG formula, with complete parameters c, and let A be a set. Separation gives the unique set

    R_Q(A,c) = { x in A | Q(x,c) }.

For x in A, x in R_Q(A,c) iff Q(x,c). Q may contain unbounded host quantifiers; there is no uniform evaluation of formula codes here. For n arguments use a set of admissible tuples D, e.g. a subset of the product of fixed set domains. With a fixed ambient family of parameters, the lemma applies pointwise in those parameters.

Let F(x,y,c) be a fixed translated relation defining a functor on a set D. Assume forall x in D exists exactly one y F(x,y,c). Replacement applied to the functional relation sending x to the ordered pair (x,y) gives the unique graph

    G_F(D,c) = { (x,y) | x in D and F(x,y,c) }.

It has domain D and is functional. Its range is a set; no prior global output bound is needed. For a partial functor with a fixed applicable guard, first form D' by Separation and prove functionality and existence on D'. Lookup outside D' is not an admitted application. A particular partial function may also have an explicit codomain contract; prove that contract separately. For dependent argument types, prove sethood of the actual admissible tuple family (e.g. collect each set-valued dependent fiber by Replacement and take unions). An unbounded class parameter is not silently included in a set product.

These lemmas are schemas indexed by fixed formulas, not by arbitrary formula codes. They can be proved with ordinary TG Separation, Replacement and Extensionality. In particular, for a finite list of known resolved symbols one can construct their restrictions one by one and assemble a finite interpretation table. This does NOT imply a uniform construction of the host meaning of every symbol in an arbitrary set of definition codes, nor a set containing the whole ambient universe. Graph construction is mathematical; there is no requirement to materialize infinite relations or compute the truth of the defining formula at runtime.

Examples:
- Q(x) iff exists y (x = Power(y)) is a fixed host predicate containing an unbounded quantifier. Its restriction to A is a set by Separation; evaluating an application through that set does not execute the existential search.
- F(x) = Power(x) is a globally definable class function. Its graph restricted to A is a set by Replacement. No set containing every possible input or output of F is required.
- Real arithmetic, sin/cos and a fixed user function on REAL admit restrictions to their proved argument domains. Their precise pinned MML correspondences and domains still need certification.
- The full function space B^A and relation set P(A^n) are sets; applying a graph-valued variable is ordinary set lookup. Quantifying over such data does not make the host logic second-order.

### 12.3 A common evaluator with explicit interpretation data

Recommend investigating the following common mathematical core rather than generating a distinct interpreter for every user function as the only mechanism:

- A fixed, justified primitive term/formula palette (Stages 1–3), including the basic class operations where the trace relation is already definable.
- Resolved symbol applications interpreted by a set-coded table I mapping stable symbol/instance identities to arity, argument domain D, and graph G or relation R. Include all semantic actual arguments, including implicit actuals and dependent parameters, or index I explicitly by those parameters. A predicate lookup requires that the tuple is in D; absence from R outside D is not evidence of falsity. A functor lookup requires a unique value on the admitted domain.
- The context-indexed evaluation relation Eval(I,t,rho,v) uses only fixed local clauses and table lookups. For bounded quantifiers and Binder, carry the same interpretation through the subevaluations. Domain adequacy for all required actuals and compatible valuations is a proof obligation, not guaranteed merely by AST shape or the name of its represented type. Unsupported symbols, arity mismatches and missing domain coverage fail closed for semantic use; raw manipulation remains available.
- Prove the trace existence/uniqueness theorem on the adequate fragment. Use the restriction lemmas plus per-symbol correspondence theorems to relate a concrete host application to the lookup. In particular, the Boolean result is defined by relation membership only within its admitted domain. Arbitrary explicitly interpreted object-language signatures can use the same evaluator; they need not correspond to any host definitions.
- The table I is a mathematical parameter. It can be an explicit set-valued argument or be uniquely reconstructed by elaboration from fixed certified definitions and domain parameters. It is not a physical runtime pointer, an oracle or a certificate that asserts its own correctness. Quantified contracts on unknown trees need a fixed supported signature/interpretation, or explicitly quantified I with appropriate adequacy/correspondence premises. A dynamically encountered symbol cannot install its own ambient meaning.
- A fixed finite definable class-operation palette is a complementary mechanism (§7.1), not a need to bound every expression by a single carrier. Different fixed evaluator definitions can be introduced by ordinary noncircular definitions; no old predicate or type guard is reinterpreted after later declarations. Any recursive semantic dependency needs an independent well-founded definition and proof. The exact selection, propagation and public representation of I remain open.

For example, use graph entries for real multiplication and sin, and evaluate a term Mul(Sin(Var(x)),Var(x)) for x in REAL. The graph/relations allow symbolic evaluation and contracts for arbitrary adequate trees over the selected real signature. The correspondence theorem for the concrete tree is an ordinary proof applying the fixed graph laws to the resolved applications. The original symbolic differentiation design can then be tested against the actual admitted fragment. Binder evaluation uses all-input range proof and a Replacement-constructed function graph; no numerical execution on all real inputs is involved.

Not all terms can be interpreted with a single fixed set-bound graph. There is no set containing every set, and a particular fixed graph need not cover all possible inputs. A concrete example of an impossible full closure condition is P(U) subseteq U for any set U, by Cantor; do not confuse this with closure of a set under the unary operation x -> Power(x), which can hold (e.g. at a suitable limit rank). For an expression family with an unbounded host input domain, use a justified fixed definable primitive/class evaluator clause, a pointwise parameterized family of restrictions where adequate, or concrete lowering. Do not silently postulate a global graph. Even a set of potential trees does not by itself supply set-bounded evaluation domains or host symbol correspondence.

### 12.4 Consequence for typed syntax and C-1

For fixed host formulas tau(v,rho,...) and Adm_Gamma(rho,...), define the candidate public guard using the common evaluator with its complete interpretation and context inputs:

    Expr[I,tau,Gamma](t) iff SupportedWF(I,t,Gamma)
       and forall rho (Adm_Gamma(rho) implies
           exists v (Eval(I,t,rho,v) and tau(v,rho,...))).

Require separately the non-vacuity/context-existence policy when claiming a public inhabited witness or an actual meaning. This is still a family of fixed definitional predicates, not a generic truth evaluator for tau and Gamma codes. If they are passed as data instead, they need an explicit supported interpretation. The interface must represent fixed or quantified I and all context parameters without violating congruence and structural equality (M-2); a context-free existential over interpretations cannot imply an arbitrary later val. A result predicate may mention a previously defined guard without implying that this guard is an interpreted AST head. Finite nesting is therefore not intrinsically excluded.

For Fable's singleton Binder construction, the interpreted type guard implies that its body is true **in the specified interpretation**, for compatible valuation and applicable formation. It does not identify that result with ambient truth for arbitrary host formula codes. A host predicate Q that mentions a previously defined evaluator may itself be restricted to a set and interpreted as a graph in a later, independently justified definition; that fact is not permission for the table to assert a circular correspondence to the same ambient typed guard it is used to define. The two directions P iff G(code(P)) require independently proved exact correspondences for the same complete interpretation/context; arbitrary self-applicable equivalences cannot be admitted. This replaces a keyword blacklist with explicit mathematical definitions and proof obligations. It does not establish that the current source rules satisfy these obligations.

### 12.5 Implications for source usability and next decisions

Retain as expr, structural embedding and pattern matching where possible. Aim for automatic elaboration of the ordinary set-interpretation arguments when unambiguous, especially standard Real/Nat/Boolean signatures; do not require the user to materialize a graph. The meaning of a fixed known user-defined symbol may be justified by a restriction lemma without an executable impl. Conversely a runtime implementation is not proof of the graph correspondence. For unknown trees an interpretation and adequacy contract must be fixed before asserting semantic val facts. Concrete source expansion for an unsupported formula is still separate, and never manufactures a general semantic type witness or proof of truth.

Remaining owner-visible work before normative specification:
- Decide the exact default interpretation for expr of T; how declared variable domains, implicit symbol/Template actuals, partial domains, and open return/capture contexts determine it. A type T alone generally does not determine the symbol signature.
- Decide whether expression values can carry unsupported raw syntax through a typed data view distinct from the semantic guarantee; what raw/semantic guard each operation consumes; how to express a restricted signature/domain in public Algorithm contracts. Avoid changing equality or letting the same unindexed type denote different predicates at different uses.
- Decide how to compose/extend compatible interpretations, including overlapping resolved symbols and different domain restrictions; prove agreement on needed applications and frame/substitution properties. Proofs for a fixed symbol are not a universal correspondence theorem over arbitrary codes.
- Define the actual finite primitive palette and bridge between restricted symbolic Eval and concrete source lowering, Binder and opaque forms, by computation and evidence. Do not assume arbitrary source formula interpretation or a general decision procedure.
- Carry the restriction and adequacy lemmas, as well as positive/negative controls below, to formalization milestone R4. No mechanical proof or implementation test has been performed.

Positive controls: fixed predicate with unbounded quantifier restricted to a set; fixed total class functor with no preselected output bound restricted to a set; partial domain and dependent tuple family; user-defined graph interpreted in symbolic differentiation; graph-valued quantification over B^A; nested syntax as a set value. Negative controls: missing table entry; out-of-domain predicate must not be false by default; conflicting symbol interpretation without proof of agreement; same raw tree under two distinct interpretations; arbitrary host symbol codes do not yield their graphs automatically; unsupported source formula concrete expansion does not imply semantic admission; C-1 and wrapper/opaque/template variants with exact same guard/interpretation. These are paper-level controls, not executed tests.


## 13. Continuation — synthesis, composition and parametric contracts (2026-12-09)

**Status.** Paper-level analysis continuing §12; proposed design direction, not a completed formalization, normative type syntax or owner approval of the new interface. This section addresses the three remaining questions of §12.5: automatic construction of interpretations, composition, and Algorithm contracts for symbolic trees. All semantic arguments, including implicit ones, must be complete mathematical inputs; syntax equality remains equality of the structural code. No new unrestricted host truth predicate or axiom is proposed.

### 13.1 Synthesis for known resolved source (A-7)

For a finite statically known source tree, collect the resolved nonprimitive symbol instances in its full classified syntax (including opaque payloads when supported, hidden actuals, relevant annotations and Binder domains). A spelling alone is not a resolved symbol. For a functor instance s with fixed host-definable meaning F_s and a justified set of applicable tuples D_s, use §12.2 to construct its graph on D_s; for a predicate use Separation to construct its relation on D_s. The finite list of fixed-formula restriction instances gives an interpretation table by ordinary finite set construction. Prove coverage, unique values and correspondence for each entry; do not assert these as axioms. A logical graph may be infinite or noncomputable. It is not a runtime materialization requirement, and an executable impl is neither necessary nor sufficient for the mathematical correspondence.

Three sources of coverage are complementary:
- A fixed set-sized declared input domain or verified set upper bound (e.g. REAL^2 for multiplication).
- A fixed primitive class-operation evaluation clause justified separately in the base theory (e.g. Power).
- A set of actually needed argument tuples for a concrete syntax and a justified set of compatible environments, rather than the whole declared class domain.

For the third route, the following is a useful stronger paper-level lemma schema. Fix a resolved finite source tree t, with a finite list of fixed host definitions and their established formation/totality conditions on the intended uses. Let S be a set of input environments. Use ordinary finite source translation and induction on the known syntax (not a truth predicate taking arbitrary codes). At each ordinary application, after obtaining set-valued argument images, Replacement gives the set of actual ordered tuples over the environment family (or use a proved set upper bound). Then construct the relevant graph/relation on those tuples. For a bounded quantifier or Binder, the domain is a set at each incoming environment; collect the pairs of environment and domain value by Replacement and Union, and use the set of extended environments for the body. Dependent domains and actual parameters must be included in these tuples or retained as fixed complete context parameters. A partially defined application requires its guard on all required tuples. A Binder additionally requires all-input existence/uniqueness and range proof. Empty domain does not excuse malformed syntax or require an actual bound-variable value. A strict mathematical evaluation convention can require all relevant children, not executable short-circuit branches. Combine the finitely many per-occurrence domains for each fixed symbol and restrict its one fixed meaning to their union.

This proves, schematically, why a set of all host values or a globally set-sized declared input domain is unnecessary: for a fixed well-formed source term such as f(g(x)) with x in A, Replacement gives the required intermediate images. It does not establish a uniform theorem over arbitrary host-definition codes. It also does not assert that every set of compatible environments exists as a set: an unbounded class context may require direct primitive clauses, pointwise parameterization or concrete lowering; inference may fail. The source elaborator should emit ordinary proof obligations for coverage and sethood; use a supplied domain bound/interpretation or refuse semantic admission when not established. Do not make proof-search failure a different meaning, fall back to another overload, or declare an outside-domain predicate false.

For a statically known expression such as sin(x)+x*x on REAL, use the graph restrictions for the fixed real symbol instances; add a graph for a fixed user-defined f when it appears. MML domain and correspondence proofs are still required. No new grammar or execution of graph construction is implied.

A finite tree has finitely many symbol occurrences but need not have finitely many required valuations. An unknown tree input may contain a symbol not known to the verifying declaration. Runtime recognition of its ID is not a justification for its host meaning. The supported generic routes are a fixed signature/table, a complete abstract interpretation supplied as a mathematical parameter, or concrete lowering at a proof-producing boundary. A finite list of known symbols can have its domains enlarged by proved bounds, but closure under all possible arbitrary-depth trees is not automatic.

### 13.2 Compatibility and composition (A-8)

Represent each nonprimitive entry as a resolved key, an arity/role, an admitted set domain D of complete actual tuples, and either a functional graph G with dom(G)=D or a relation R subseteq D. Predicate semantics is two-valued only on D. Keys must retain resolved definition/instance identity; parameter-dependent meanings must include the actual parameters or a complete index. Distinct overloads or template instances are not merged by spelling.

Two well-formed tables I and J are compatible if shared keys agree in arity/role and on all tuples in the intersection of their admitted domains:
- Functor: G_I(a)=G_J(a) for each a in D_I intersect D_J.
- Predicate: a in R_I iff a in R_J for each a in D_I intersect D_J. Checking only agreement of positive facts is insufficient.

Their union table K has the union of keys; for common keys take D_K=D_I union D_J, and G_K=G_I union G_J or R_K=R_I union R_J. The graph union is total and single-valued on D_K by overlap agreement; the predicate union restricts to exactly each original relation on its domain by agreement of both truth values. All objects are sets. The proof is ordinary set/function reasoning. Where interpretations were constructed as restrictions of the same fixed host meaning with the same complete parameters, overlap compatibility follows from that meaning's functionality or predicate equivalence. Arbitrary independently supplied object-language interpretations require a proof of agreement; disjoint domains are trivially compatible. Do not unify conflicting interpretations by left/right precedence, allocation identity or equality of tree codes.

Define I <= J (interpretation extension) by preservation of every key, domain inclusion and exact agreement on the old domain; use a fixed primitive evaluator and fixed encoding. This is a partial order on extensional canonical tables (or a preorder before canonical equality). Compatible union is a least common extension in this order. Extension preserves successful evaluation:

    I <= J and Eval(I,t,rho,v)  ==>  Eval(J,t,rho,v).

Paper proof: take a valid evaluation trace for I; at each lookup the old tuple remains admitted with the same value/truth; all other primitive rules are unchanged; for bounded quantifier/Binder, keep the same domain and all body traces; their reconstructed truth/function is unchanged. Equivalently prove this by induction on the finite syntax with quantified obligations over the set of inputs. With existence/uniqueness on admitted uses, if both sides succeed their values coincide. A failure caused by a missing entry/domain is not preserved by extension and is not a proof of falsity. An evaluator with tests for table absence or other observation of I itself as an implicit operation would need a separate lemma; the extension theorem applies to the stipulated evaluation clauses, not arbitrary host formulas about I. If a table is deliberately supplied as an ordinary value in an AST, keep that actual value unchanged when comparing evaluations.

Consequently, a typed view can be widened from I to J at unchanged Gamma and fixed result predicate tau if well-formedness is monotone in the support entries and the guard is defined by universal successful evaluation. Do not silently change Gamma, the valuation, or an I-dependent tau/inner expr guard. When those also change, prove the exact additional implication (and the non-vacuity policy). This widening is a semantic view of the same syntax object, not a value-changing coercion. In the opposite direction, restricting a table is justified only by coverage/agreement on all required applications; a successful evaluation trace may involve a set, not just a finite list, of required tuples.

Example: I_p covers sin on REAL, I_q covers multiplication on REAL^2, and a further fixed graph covers addition on REAL^2. Their compatible union suffices for p+q as expr when p and q both evaluate to Real under the same compatible valuation. If I_p and I_q disagree on f(0), even if both values are Real, no agreement is inferred from types or identical ASTs. If they refer to different resolved f definitions, keys remain distinct instead.

Interpretation compatibility does not solve M-2. Also check free UID correspondence, static capture UIDs, frozen dependent-type parameters and state/version compatibility. For identical free UIDs from distinct activations, do not silently rebind or merge the environments. Bound alpha-renaming and explicit verified abstraction/substitution are different operations from raw tree equality. A common interpretation alone cannot supply a missing private variable or transfer a semantic guard between two contexts.

### 13.3 Stable typed views and complete inputs

Recommend the following design distinction for owner consideration:
- A raw syntax value is its set-coded structural key k. All raw operations, storage and equality are independent of the interpretation and activation correspondence; unsupported or self-referential syntax can exist as data.
- A semantic typed view is a predicate Expr[I,tau,Gamma](k) of the form in §12.4, with a complete fixed interpretation and context/guard schema plus their mathematical parameters. Tau and Adm are fixed TG formulas (or a separately defined set-coded object-language fragment), not a uniform truth predicate over arbitrary host formula codes. Retain a separate proof of applicability to the actual valuation when using val.
- In a source declaration/Algorithm signature, propose allowing I and Gamma's necessary parameters to be implicit but *bound*. An ordinary fixed declaration may resolve them from the context; a generic Algorithm may universally abstract over the interpretation/adequacy parameters in its elaborated contract. A parameter remains the same within its declared scope, unless an explicit or elaborated justified extension/view supplies a different complete parameter. Inference ambiguity is a diagnostic, not freedom to choose a convenient later interpretation. No argument default based on the current registry, no mutation of an old type's definition when new symbols are declared.
- Two occurrences printed expr of Real need not denote the identical semantic view if their complete I or Gamma differ. Show the effective parameters in elaborated diagnostics. The underlying k may be equal without either semantic view being transferable. To combine semantically typed trees in one collection or construction, obtain a compatible common view or retain them as data; do not equate their hidden parameters because their surface type or k is equal.

Alternative considered: make expr of T a stable syntactic-only type and require an additional semantic judgment for each val. This is a viable fallback if implicit dependent semantic parameters prove unmanageable; however it weakens the previous user expectation that expr of T carries a type guarantee. The recommendation above preserves a real semantic guarantee while separating raw data and admitting hidden complete arguments. The exact surface type syntax, optional explicit notation for these arguments, data-only type name, and whether types can abstract over a supported context schema are not frozen. In particular, an ordinary first-order quantifier over a complete table I is not a quantifier over arbitrary host guard formulas. A generic host formula parameter requires a scheme/template instantiation or a genuinely definable set-coded guard interpretation.

Avoid the tempting definition "there exists some I such that Expr[I,tau,Gamma](k)" followed by a bare, unindexed val. It says only that some interpretation works and does not select a unique meaning. E.g. the same code f(0) may be interpreted as 1 or 2, both Real. An existential witness, if legitimately used, must remain available and indexed; changing the witness cannot change the meaning of an identical complete input to an ordinary mathematical operation. A fixed I and compatible rho give a unique value by the evaluator theorem. Hidden arguments may be ghost/logical parameters; do not let them affect executable dispatch without ordinary available data. A static captured UID is not a dynamic activation value. Carry the actual context parameters and beta correspondence at each meaning use; if lost, keep raw syntax but reject unsupported semantic access.

### 13.4 Contracts on unknown syntax (A-9)

Use parametric correctness, not a universal host truth oracle. An Algorithm that manipulates raw trees can be verified structurally without any interpretation. For semantic contracts, fix or quantify the complete interpretation and context parameters in the declaration; require adequate input formation, then prove semantic properties for compatible valuations. If a transformation introduces fixed new symbols, prepare a compatible extension J containing their justified entries before claiming output adequacy. An extension may be inferred statically or supplied/proved as a mathematical input; do not assume one exists if the input table already assigns conflicting meanings to the same resolved keys. Arbitrary abstract interpretations require standard laws explicitly when those laws are used. For host-specialized calls, the fixed per-symbol correspondence lemmas supply the necessary facts. A generic correctness theorem about I is not a theorem saying I is the ambient interpretation of every host symbol code.

Example 1 — quantifier-free CNF: let A(t) be a set of propositional atoms of a well-formed formula t (atomic identities, not truth claims). For a transformation normal-return relation N(t,u), prove that u is in CNF, uses only the allowed atoms (or precisely account for any fresh symbols), and for every Boolean assignment a covering those atoms,

    Sat_prop(t,a) iff Sat_prop(u,a).

This is an ordinary theorem about set-coded propositional syntax and assignments. If atoms are interpreted by a fixed adequate I and rho, compose their Boolean evaluation to get the assignment; the theorem yields equivalence in that interpretation. For concrete host formulas, prove correspondence for each actual atom or generate an ordinary propositional proof using syntactic substitution of the actual formulas. This latter route can handle opaque host atoms, including unbounded formulas, without installing an ambient truth function on their codes. It does not grant unrestricted semantic expr of Boolean to every opaque host formula; arbitrary symbolic host truth import requires further justification. Treat first-order Skolemization separately: satisfiability in expanded signatures rather than equivalence, with model/assignment hypotheses. A conditional meaning-preservation implication is not evidence of input adequacy, output existence or termination.

Example 2 — symbolic differentiation: use a standard real interpretation J extending the input's admissible table and containing actual graph correspondences for addition, multiplication, sin, cos and any introduced fixed operations. For arbitrary abstract interpretations of those printed symbols, the real derivative laws need not hold. Assume/prove the relevant standard laws or exact graph correspondences, preserve the actual Binder domain REAL and codomain/range. A partial Algorithm D can fail on unsupported AST cases. For a normal return N_D(f,g), prove output formation/adequacy in J and, for each compatible outer valuation rho, if Eval(J,f,rho,F) and Eval(J,g,rho,G), then F is differentiable at each required real point x and diff(F,x)=G(x). Here F/G are ordinary mathematical function values, not codes. The actual contract should entail output evaluation existence (not just the displayed implication) when the admitted input context is satisfied. Structural independence, scope/valuation frame lemma and product/trig derivative theorems justify the respective branches; unsupported heads may fail without promising arbitrary differentiation. Do not equate success, normal-return existence (E4), a particular return (E5), termination or the correctness of the implementation. Use the previously agreed E2/E4/E5 boundaries.

For the example source fragment p*q, use the same interpretation for p,q and both derivative results, extending it with the fixed graph of addition if needed. By the compatibility lemma, previously established meanings are preserved. Use the product rule to prove the constructed output Binder. The intended user notation stays as expr, implicit one-layer structural embedding only in construction contexts, and proof-only val. Actual syntax, exact contract abstraction and all proof obligations remain for subsequent specification and formalization; no sample executed.

### 13.5 Host correspondence and the remaining C-1/M-3 boundary

Distinguish three separate judgments: structural code validity, Eval in a specified interpretation, and a proof of correspondence to an actual host expression. A correspondence instance for a fixed resolved source formula follows by finite expansion and the fixed symbol laws (with all formation/context side conditions), not by a global predicate saying the table agrees with the entire ambient language on arbitrary definition codes. A proof about every model/assignment can also be specialized by ordinary syntactic proof substitution, where the proof checker validates the resulting host proof; it is not a rule that Sat or provability of a raw code alone asserts the corresponding ambient proposition.

The C-1 liar is still raw data. It cannot be given the host-truth biconditional for the same interpreted typed guard merely because an arbitrary table has an entry with its spelling. Any concrete host bridge for that predicate must use the actual fixed guard including its I, and prove the correspondence without changing that I. If a new interpretation contains a graph of a predicate about an old interpretation, keep the old interpretation as its actual parameter; no implicit self-rebinding or extension of the host correspondence to arbitrary codes. The incompatible truth equations in C-1 have no solution; do not postulate one. This reasoning gives the intended prevention route, not a complete proof that every current Mizar-evo reflection rule has been translated.

### 13.6 Proposed next steps and formalization controls

The automatic restriction construction is a fixed-source schema. The compatibility/union and successful-evaluation extension lemmas are ordinary TG theorem targets on set-coded interpretation tables, suitable for early formalization after the raw AST/evaluator definitions. No parser, verifier, mechanical proof or test has been run. The existing B4 semantic contract must not be treated as verified or normatively superseded by these research proposals. Before choosing exact public rules, resolve:
- the binding/inference discipline for I and context parameters in signatures, return types, collections, and calls; whether/how to expose explicit notation and raw/semantic views;
- a common set-coded context schema (or fixed host formula schemas) and M-2 correspondence across captures/activations, including context-independent raw escape;
- the complete primitive palette and semantics of opaque and non-bounded host expressions (data, concrete lowering or a proved interpreted fragment); unify with Binder, val and by computation and prove exact import rules;
- independent review of the revised definitions, in particular C-1, M-2, M-3 and all bypass paths; later mizar-evo-formal proof translation/conservativity relative to the base theory and tracked external assumptions.

Positive controls: fixed host functor with class domain restricted to a set of actual arguments; dependent bounded quantifier with a set of environments; two compatible restrictions of one symbol merged without changing old evaluation; two separate real expression signatures combined with the addition graph; generic CNF theorem for all atom assignments; partial symbolic differentiation with fixed real symbol laws; raw equality of same code under distinct interpretations without meaning equality; finite nested semantic result guard with the inner parameters retained.

Negative controls: unbounded context where sethood is unproved; unknown host symbol without a correspondence; predicate relation lookup outside its domain; conflicting overlap even when both results inhabit the same represented type; table extension used to preserve a negative admission/failure result; existential interpretation used to choose arbitrary meaning; hidden context changed by assignment/re-entry; same free UID under incompatible beta; arbitrary reinterpretation of real multiplication in differentiation; CNF equivalence mistaken for original host truth; C-1 same-interpretation bridge, wrapper, opaque and template variants; proof or certificate of a raw code used as an unrestricted reflection principle. These remain paper-level tests.



## 14. Continuation — typed-view binding, opaque syntax, proof import and the C-1 boundary (2026-12-09)

**Status:** paper-level proposals for A-10 through A-13, continuing §13. The owner asked to examine the remaining questions and expressed concern about runtime performance (§15). No new syntax or ABI is frozen, no final owner acceptance of these detailed proposals is assumed, and the existing B4 claims are not certified by this note. The B5 evidence-mode separation is retained; M-5 publication assumptions remain a distinct pending review item.

### 14.1 A-10 — a stable binding discipline for semantic views

Use a raw structural value k and a separate elaborated type predicate Expr[I,tau,Gamma](k) as in §12.4. I is a particular set-coded interpretation; tau and Adm_Gamma are fixed host formulas with complete parameters or a separately justified set-coded context fragment. The latter choice is important: quantification over set parameters does not quantify over arbitrary host formula schemas. Generalization of such schemas requires fixed template/scheme substitution or a supported interpreted language.

Proposed initial observable discipline (owner review required):

| Site | Rule |
|---|---|
| Concrete inferred as expr declaration | Determine represented type, resolved heads, actual context and needed interpretation; emit proof obligations for admission. |
| Ordinary fixed typed declaration/quantifier | Bind a complete interpretation and context schema in the declaration; elaborate a typed quantifier to the ordinary FOL guard. Do not choose an interpretation separately for each quantified k. |
| Generic syntax Algorithm | Abstract over complete mathematical interpretation/context parameters with a fixed admissibility schema; specify all required fixed symbol laws. A useful default is one common interpretation for the related syntax operands, with an explicit interface for independently interpreted inputs if needed. |
| Semantic return type | Use the declared input interpretation or a specified compatible extension with proved required entries. Prefer binding a sufficiently extended interpretation at the call boundary so input/output contracts use one fixed table. No unspecified existential output interpretation followed by a context-free val. |
| Mutable variable | Preserve the fixed elaborated declared type across writes. Assignments must satisfy that guard; never revise it by silently replacing I or frozen parameters. |
| Collection | Use a fixed common semantic view, with proved extensions/guard implications, or a raw data collection. Heterogeneous dependent packages would require an explicit mathematically defined interface, not implicit existential witnesses. |
| Equality | Equality of k alone, not of interpretation, context, evidence, current values, or physical addresses. Context-dependent functor applications have complete inputs, so ordinary congruence still holds after elaboration. |
| Ambiguity | If a semantic interpretation/context is not uniquely determined or properly bound, request an explicit context/interpretation, a verified conversion, or reject semantic admission. No silent weakening to raw or selection by subsequent proof success. |

A source spelling such as expr of Real is a dependent shorthand in this proposal, not a context-free fixed predicate of k unless all hidden parameters are fixed. A type occurrence in a logical definition is elaborated once. A change of I is a separate justified view conversion, not a reinterpretation of a previous guard. Interpretations are ordinary mathematical values; no user-managed truth hierarchy. An elaborated diagnostic should show the complete effective view and unresolved obligations. The exact public syntax for specifying or abstracting I/Gamma and the raw type name remain undecided; do not promise existing grammar supports an explicit annotation.

For generic contracts, bind the needed common I with all fixed operations introduced by the transformation (e.g. multiplication and addition for the derivative product rule). The caller may extend its original interpretation by the compatible-union lemma before instantiation. If arbitrary dynamically supplied tables conflict with a required fixed graph, prove agreement or reject; do not merge by spelling or precedence. A theorem for arbitrary abstract I is valid only under its stated laws; it cannot be silently specialized to the host meaning of every code.

**M-2 controls.** Give every frozen declared-type dependency a distinct static capture UID, analogous to an implicit immutable declaration. Do not change the structural key on re-entry. The value of the capture and actual binding-instance correspondence belong to the complete context/valuation, not the equality of k. For a variable x with declared type Element of the frozen S, the symbolic guard may say x belongs to the set at the capture UID (using the actual MML guard, including the empty-set convention); under S={0},x=0 and S={1},x=1, the same Var(d) can have distinct valid indexed facts. Neither fact states that all valuations give a member of {0} or {1}. A concrete dependent view with S fixed to {0} cannot be instantiated with the second environment. The live S and its frozen capture are separate dependencies. If a later source reference denotes the live S, it is not silently substituted for the frozen capture. Keep original caller correspondence across passing/return; private escape as data is allowed, but no rebinding to a fresh activation. Semantic export requires closure/elimination of private dependencies or a compatible public abstract context. For a declared type quantified over contexts, state exactly what is bound, with a supported fixed schema; do not introduce a universal evaluator of arbitrary Gamma codes.

Keep formation, existence of a typed witness, and applicability of a current valuation distinct. A body under an empty Binder domain may have static syntax formation without a current compatible body value; do not infer a current denotation or an inhabited public witness from a vacuous implication. This does not require populating an empty Binder with an invented element. The exact public non-vacuity policy must be reconciled with B4 Q5/m-6.

A general semantic type test Expr[I,tau,Gamma](k) is not necessarily decidable or executable, even if the shape of k is finite. It belongs to the mathematical/proof context unless a verified executable decision/checking mechanism justifies the particular use. Raw structural tests, known type facts, and verified checked admission are different cases. Do not implement a semantic type test by merely reading an AST tag, checking an arbitrary untrusted type label, or accepting a proof-search failure as false. Checked raw-to-semantic admission must prove the actual indexed guard, not just successfully parse an encoding. A proof of that guard is not a runtime evaluation of infinitely many valuations.

### 14.2 A-11 — non-bounded formulas and opaque nodes

Do not confuse a finite raw syntax code with an interpreted term/formula. Raw quoting, traversing, matching according to the defined raw API, and capture-avoiding substitution remain mathematical data operations for arbitrary finite host syntax, including unbounded quantification and self-reference. The exact raw entry syntax/API remains open. Preserve the prior typed projection's opaque-node matching boundary until separately changed; raw traversal may expose its saved resolved syntax, but typed matching does not manufacture semantic child views. Unknown/malformed raw data can be retained without admitting meaning.

Propose four distinct routes, with no automatic fallback that changes a semantic declaration into a data declaration:

1. **Interpreted bounded syntax.** Eval's defined clauses cover the expression (including supported set-bounded quantifiers and Binder). Use the ordinary indexed guard and val. Arbitrary host definitions are not recursively executed by the evaluator.
2. **A fixed host formula as an interpreted opaque atom.** If P is a fixed translated formula, possibly with unbounded quantifiers, and D is a justified set of complete free-parameter tuples, Separation yields R={a in D | P(a)}. Treat the resolved opaque atom as a predicate with that relation and prove the per-atom correspondence. A closed fixed formula may use the singleton set of empty tuples. This is a fixed-formula schema, not a mapping from arbitrary codes to their actual host truth. The occurrence identity and all parameter/binding roles must be complete; no implicit self-rebinding of I. For fixed host terms with a functional graph use the analogous Replacement restriction. If the required correspondence is circular or the domain is not justified, do not assume it. A pointwise or more restricted interpretation may be possible only by a separately justified definition.
3. **Raw symbolic transformation with an abstract semantics.** For propositional transformations treat each opaque formula as an atom (at the relevant logical scope); prove the transformation for every Boolean assignment to those atom identities. A concrete specialization can generate an ordinary proof by simultaneous substitution of the actual host formulas for the abstract atoms, with hygiene and correct scopes. It does not require a graph of the ambient truth of every opaque code. For substitution beneath binders and first-order transformations, atom identity alone is insufficient: use capture-avoiding substitution and proved model/assignment semantics with the right scope and symbol identities. Skolemization is a satisfiability result, not a propositional equivalence. Neither a generic CNF contract nor a raw proof code asserts an ambient proposition.
4. **Concrete source lowering.** A finite known well-formed resolved code can be translated to its corresponding ordinary host term/formula, with scope, hygiene, type and formation checks. This is a compiler/proof-generation operation, not a first-order truth function on arbitrary codes. The generated proposition has to be proved; reconstructing the formula does not admit it as a theorem. In particular a dynamically produced code may be lowered at proof-checking time only once its concrete identity, intended target and applicable formation are established and the resulting ordinary proof is checked. Unsupported semantic codes must not acquire a public semantic typed witness merely because such a lowering exists.

This retains substantial utility even for unbounded host quantification: a fixed opaque atom may use Separation irrespective of internal quantifier structure; generic propositional rewrites can remain abstract; the full syntax is still data. Do not interpret an arbitrary dynamically supplied opaque formula by a clause "its saved formula is true" (old M3), nor allow the same through a wrapper, template substitution, a type guard or a hidden actual. An explicit model on a set carrier can of course interpret object-language quantification over that carrier; it does not automatically agree with unbounded host truth. No universal host truth table is claimed. The full supported primitive palette, precise raw grammar/API, opaque symbol identity, and bridge from old T1–T8 remain specification tasks.

### 14.3 A-12 — val and proof-producing computation

Recommend making the separation in §14.2 observable in the semantics, without a new public evaluation operator:

- val on admitted semantic syntax means the unique Eval result in its complete I, compatible valuation and context. It is proof/ghost-only, never an implicit executable conversion. In an ordinary mathematical formula the elaborator can introduce the uniquely determined value under a proved existence/uniqueness and applicability obligation (or an ordinary definable selected value with that proof). The obligation applies under the correct scope even in a negative occurrence or a quantifier; do not simply rewrite arbitrary formulas with an existential that can hide an undefined value. An ordinary ghost term is not permitted to determine runtime data/branches.
- Retain as expr and the approved one-layer structural embedding in construction contexts, not evaluation. Construction yields the structural key; the typed formation proof is a separate obligation. Raw construction requires only its own data contract. No runtime val splice and no arbitrary semantic extraction from a raw code.
- For a fixed concrete interpreted host term e, the bridge is an ordinary correspondence theorem Eval(I,code(e),rho,v) iff v=e[rho], under the complete established support, scope and guard premises. The Boolean case is Sat(I,code(P),rho) iff P[rho]. This is a schema proved separately for fixed resolved source instances, not a uniform theorem over arbitrary ambient formula codes. If some concrete source formula is outside Eval, lower it only through the proof-generation route; do not redefine val to be an unrestricted dynamic unquote.
- A generic theorem about Eval or Sat can be instantiated inside ordinary TG FOL reasoning. For a concrete host conclusion, apply the independently established bridge or generate an ordinary proof of the exact host formula. Never infer a host formula from a mathematical statement that an arbitrary code is provable or true-in-some-model. Mathematical proof checking inside TG is useful data mathematics; kernel acceptance of an actual proof is a distinct metalevel event.

B5 interaction: the exact proposition Q, all relevant concrete inputs/outputs and complete semantic/context parameters must be fixed before applying any computation-based evidence. Preserve E2 (partial correctness), E4 (all-execution normal return) and E5 (particular normal return), and the existing distinction between a contract application, direct computation claim, and independently justified checker acceptance implication. A transformation or checker returning true or a proof-shaped raw object does not by itself establish Q, an ambient truth biconditional, or producer E5. The exact acceptance implication and proof/independent evidence must be checked by the existing mechanisms; certificate_only can establish the specific Q without producer E5 only under its separate verified implication. Maintain B5 evidence:true and effective proof_evidence OR/dependency policy; optional_checks only controls optional ordinary return checks, not mandatory checks or certificate-only proof recipes. No change to the owner's trusted-by-default execution evidence decision. The logical translation theorem below assumes legitimate proof rules/verified premises; trusted external computations and unsafe/assumed facts are separately tracked assumptions, not automatically base-theory theorems. Do not claim the strict independent route is already implemented. The complete source-to-Core and independent checker translation is still a formalization obligation.

### 14.4 A-13 — recheck the Fable C-1 obstruction

Use the review's singleton Binder, with domain {0} and codomain {true}. Fix the complete I and context/valuation (or carry their precise parameters throughout). Write G_I(t)=Expr[I,F,Gamma](mk(t)), with the intended compatible context for the Binder. Under the exact admissibility, range and context premises required in the review, the proposed semantic guard and Binder evaluation support the implication from G_I(t) to body truth in I; the reverse requires the actual typed formation/coverage obligations, not merely a proof of a host proposition. In the special adequate singleton case these directions may give the expected biconditional.

For the raw diagonal code t of the host statement not G_I(t), suppose the compiler could establish both

    G_I(t) iff Sat(I,t,rho)
    Sat(I,t,rho) iff not G_I(t).

Classical logic derives a contradiction. No assignment of the candidate relation/table and exact guard can satisfy these equations in a consistent base theory. The mathematical design must therefore NOT provide both for the same complete I and context. This is not a proof that a malformed syntactic tree has been detected or that a particular old parser rejects it.

The new evaluator is defined only by fixed clauses and table lookups. The raw diagonal code is admitted as data. A table may arbitrarily interpret an object-language atom, but that is not proof that the atom equals the host typed guard. If a fixed host predicate about I_0 is restricted by Separation and added to a larger I_1, its host meaning still refers to I_0, not I_1; the self-applicable equivalence above cannot be obtained by changing a hidden argument or invoking extension monotonicity. Successful Eval preservation is not preservation of arbitrary negated admission predicates or of all formulas mentioning I. If someone proposes a genuine circular definition, require its existence and the actual correspondence to be proved in TG; the liar equations cannot pass that condition. The same reasoning applies to type-test/quantifier, Binder range, partial-application guards, Attribute, opaque wrappers, user definitions, and template actuals. No blanket prohibition on syntax containing Expr, val, or diagonalization as raw data is needed. A fixed already defined host predicate can be interpreted when its exact indexed correspondence really is proved. No circular/global correspondence axiom may bypass the obligation.

What has been established here is a conditional prevention argument for the proposed calculus. The review itself used schematic diagonalization with unspecified public guard and raw operations. It was not an executed exploit. We have not mechanized the raw coding/diagonal lemma or checked every normative formation rule. Do not mark C-1 as formally closed until the actual rules and their translation have been independently audited. M-2 has a concrete proposed indexing discipline, not a completed implementation. M-3 has a definitional route for symbolic Eval and proof import, not a complete formal proof.

### 14.5 Conservativity target and proof obligations

Let T0 denote the chosen classical FOL/TG theory plus already justified base-language definitions, and let R be the proposed new reflection definitions and logical rules. For a fixed finite development in T0+R (excluding additional unproved assumptions), define a translation eliminating the new logical symbols into T0. Raw AST sets, fixed Eval clauses and interpretation tables are ordinary definable relations/objects; newly introduced functors require existence and uniqueness on admitted inputs (or a justified ordinary totalization outside the domain that is never used to infer admitted meaning). Predicate definitions must be noncircular or independently justified. Parameterized fixed-formula schemas instantiate at the metalevel, not by a new uniform host truth function. Translate all implicit actuals, guards, local assumptions, quantified contexts and substitutions; ensure identity/congruence. Show each added source/Core inference translates to an ordinary valid T0 derivation, including formation, semantic access, Binder, covariance, import, scheme/template use, and state/activation-specific contract use. For any old-language sentence phi, induction on a finite proof then yields T0+R |- phi implies T0 |- phi. This is a sufficient proof plan, not the conservativity theorem already established. Semantic soundness in one chosen model or a few isolated positive examples alone is not a proof of this result. Relative to explicit unsafe/assumed premises or external trust dependencies, formulate a separate theorem with those premises; do not claim trusted-by-default computation proves only T0 theorems without proving the corresponding evidence/representation/compiler claims.

For mizar-evo-formal, suggested staged theorem dependencies:
- Raw encoding and exact equality, well-formedness, scope, capture-safe substitution, structural induction.
- A precise fixed palette and canonical evaluation derivation as a set; existence/uniqueness under adequate input conditions. For bounded quantification, construct a canonical family of subderivations by Replacement (or use an independently justified Collection argument); finite syntax is not a finite trace guarantee. For partial functors and Binder, state all-input coverage/range conditions. Keep mathematical derivations distinct from executable B5 traces.
- Set-restriction lemmas, table compatibility/union/extension, frame and substitution under context parameters, hidden capture and activation examples.
- Definition schemas for semantic guards, nested views, covariance/inhabitation and well-defined complete-input application; raw escape with no implicit rebinding. Establish the exact context discipline and finite proof substitution rules.
- Correspondence for each supported fixed host application and concrete source/proof lowering, typed admission and all computation import routes; explicitly test C-1 and wrappers/guards. Prove source-to-Core and Core-to-base rule simulation for the covered fragment before claiming full conservativity. Identify any additional trusted execution/evidence assumptions separately.

Potential negative controls: same raw syntax typed at different I or frozen context does not justify equal denotations; quantifier over expr cannot change its own I per witness; return/collection cannot erase hidden logical parameters and then access val without recovery proof; unsupported opaque code may be transformed as data but not automatically gain a semantic witness; concrete lower-to-formula is not proof; C-1 at same I cannot get both directions, including via partial guards or templates; actual proof checked for a different target or context does not prove the current target. Positive controls: opaque fixed formula with unbounded quantifier restricted to set parameters; arbitrary raw propositional rewrite with proof substitution; compatible semantic graph extension; empty Binder domain; explicit abstraction of a private dependency; fixed real differentiation contract. Paper-level only.

## 15. Performance design constraints (A-14, proposed)

The mathematical evaluator/interpretation graphs in §§12–14 are proof-level objects, potentially infinite, noncomputable and not necessarily globally bounded. They are not a second runtime or mandatory data representation. No language rule should require enumerating such a graph or computing ambient truth in ordinary execution. This is compatible with the previously adopted Rust backend and ghost separation.

Separate three cost centers:
1. **Ordinary compiled syntax Algorithms:** preserve compact structural AST data, resolved symbol identities, observable UID/binder information and any reconstruction/representation parameters actually needed to choose the output. A proof-only table I, logical valuation rho, semantic proof and graph membership need not exist at runtime when they do not affect the computed value, branching, representation or ordinary check. Require an erasure/noninterference theorem or an equivalent checked compiler invariant, including proof-only hidden parameters and the complete-input discipline. Do not erase a mathematical parameter if it actually affects a computed AST (e.g. the structural default B in captured Binder reconstruction C), nor omit representation validity. Unknown raw/foreign data requiring checked admission, runtime-inspected data and mandatory/explicit enabled checks are separate costs. No blanket runtime semantic type checking or graph construction.
2. **Elaboration and static verification:** new coverage, context agreement and bridge obligations can add proof effort even when ordinary runtime is unchanged. Represent graphs/restrictions symbolically as ordinary definitions/lemmas rather than enumerate elements; reuse fixed-definition functionality/correspondence proofs, avoid pairwise extensional graph comparisons when identical fixed definitions and parameters already prove agreement. Use compositional evaluator rules and verified library lemmas; prove recursive algorithms once for adequate inputs rather than expand whole semantic derivations at every recursive call. Cache only exact complete logical inputs, declaration identities/parameters, context/valuation dependencies, claim and trust/evidence policy as appropriate, not merely AST hash or printed type. Invalidated dependencies must not reuse old facts. Avoid eagerly widening all ASTs to maximal interpretations, enumerating all possible trees or eagerly flattening dependent contexts. Proof DAG sharing, interning and lazy summaries may be used if extensional semantics and scope remain exact.
3. **Proof-time computation and independent evidence:** keep the B5 distinction between trusted execution, independent accepted evidence, mandatory runtime checks, optional checks, and certificate_only proof recipes. A mathematical Eval derivation may have set-many branches, so it is not an executable trace certificate. The independent route can use a checked finite logical proof/verified certificate for the exact claim, or appropriate concrete execution replay as already specified; do not impose materialization of the mathematical semantics. Measure proof checking separately from ordinary runtime, and never reduce required evidence strength for speed. A verified runtime checked-admission procedure can be costly; optimize/reuse its proved facts only where valid.

For a simple pure tree traversal visiting n node occurrences with O(1) tag/child access, O(n) structural work is a natural baseline; the proposed meaning mechanism need not add a per-node runtime graph lookup, but no measured complexity guarantee is made. Structural comparison/substitution, fresh UID/capture avoidance, raw opaque payload handling, reconstruction, sharing and output size can dominate. CNF distribution can intrinsically cause exponential output. No requirement to perform a full semantic/formation rescan on every trusted internal constructor; derive and preserve the verified typed invariant compositionally, while retaining all required checks at unverified inputs and evidence boundaries. An implementation that instead materializes interpretation tables, carries giant contexts per node, or repeats full-tree checking at each recursive step should be considered a performance regression candidate, not required semantics.

Proposed benchmarks (not run):
| Workload | Ordinary runtime metrics | Verification/evidence metrics |
|---|---|---|
| AST construction, match, equality, traversal, substitution (increasing node and binder counts; shared vs unshared) | wall time, allocated bytes/peak memory, nodes visited | elaboration/formation obligations, cache hit and invalidation |
| Repeated construction and compatible view extension (increasing symbol instances/domains and context size) | no semantic-table materialization, structural allocations | coverage/compatibility proof cost, number/size of generated obligations |
| Symbolic differentiation on growing expression trees; ordinary Rust comparable structural implementation | same workload time/memory and output size; distinguish pure structural cost from optional checks | proof of general contract once; concrete instantiation, checker time/evidence size |
| Quantifier-free CNF and raw substitution/alpha-renaming | time normalized by input/output sizes; account for exponential output | propositional proof generation/check time and size; raw opaque payload handling |
| Checked raw admission and proof-time computation, trusted vs independent evidence | input validation/mandatory or enabled optional costs reported separately | exact evidence policy, generation/check time, peak memory, reused proof counts |

Separate static verification, compiled Rust execution, and publication/independent-evidence cost in reported results. Compare the same structural workloads and semantics, with flags recorded, rather than assert zero overhead from ghost erasure alone. No performance measurement or formal erasure proof has been performed, and runtime data representation/API choices are still open.

**Next review decision:** the proposed binding, raw/opaque/val and proof-import disciplines can be made into owner decisions after the owner reviews them; the exact explicit context syntax and formal theorem coverage still need work. Fable should re-examine the same-interpretation diagonal case, implicit argument binding, non-vacuity, opaque fixed-formula correspondence, proof-time lowering and evidence assumptions, not just the new structural examples. No normative specification, parser, implementation, task ledger, merge, or restart changes are authorized by these research sections.


## 16. Final owner agreement and usability controls (A-15–A-18, 2026-12-09)

**Authority.** The owner explicitly accepted all the revised proposals after discussing the raw type name, the necessity of explicit interpretation/context type arguments, and user-definable syntax constructors. The accepted directions below replace the previous §16 draft. In particular, the proposed separate spelling for raw syntax and its annotation are withdrawn, and the proposed explicit three-argument type notation is deferred. They are not accepted aliases, reserved syntax or implementation requirements. The prior B4 §16 agreement remains in force except where this section expressly refines or supersedes it. The mathematical definitions, lemmas and obligations in §§1–15 are retained; their suggestions about exposing explicit arguments in the surface language must be read subject to §16.2. No normative grammar, mechanical proof, performance measurement, or formal closure of C-1/M-2/M-3 is claimed.

### 16.1 A-15 — public types and construction

| Public type | Accepted design direction |
|---|---|
| expr | General finite structural syntax data, with no assertion of semantic admission. |
| expr of T | The same structural code with a checked semantic view, indexed internally by its complete interpretation, context and represented type. |
| expr of object | A semantic view, not the raw type. It still requires successful admitted meaning. |
| expr of expr | Syntax whose admitted meaning is a structural syntax value. No inner meaning guarantee follows. |
| expr of expr of T | Syntax whose admitted meaning has the inner semantic view with its own complete arguments. Each layer requires its own justified meaning access. |

The raw type is **expr**, not a separate keyword-qualified type. Require the raw schema's finite structural representation invariants; ill-scoped, ill-typed, unsupported or foreign syntax may be represented as data where that schema permits it. Arbitrary malformed records are not automatically raw trees. Host quotation still requires appropriate parsing and resolved identities; use raw data constructors for intentionally invalid host syntax and other object grammars. No commitment that the host grammar can directly quote arbitrary foreign languages.

The previous inferred **as expr** annotation in an Algorithm declaration retains the B4 meaning: construct semantic syntax and infer its represented type, not merely quote raw data. The existing explicit as expr of T and expected semantic construction slots remain. In a type position (e.g. let p be expr or a raw result type), bare expr denotes the raw type. These are distinct contextual uses, not an unrestricted postfix cast. No new raw quotation annotation is adopted now. Expected raw syntax construction positions and ordinary library constructors supply raw construction; exact grammar and entry/role rules are a normative follow-up.

Where the expected raw result is a syntax construction and the head/role is uniquely determined, allow readable structural construction, including logical connectives such as not, & and or. Embed the raw operand's code in a known child role; this supplies no represented type, mathematical truth, or semantic admission. An existing raw value used in an ordinary syntax-valued slot is data, not implicitly evaluated. The deterministic distinction between ordinary syntax-returning calls, existing syntax values, host quotation and node construction must be specified using the expected role and resolved head, not proof-success fallback. In particular, an ordinary use of p or a syntax-manipulating call must not be transformed into Var(p) simply because its result type is expr. Raw quotation/assembly must not guess the identity of an overloaded mathematical head: p+q with only raw operands is rejected if the resolved symbol/role is undetermined. Use the public resolved-head/children constructors or an independently justified typed view instead. For raw logical connectives, a structurally well-formed node may still be an ill-formed object-language formula. Proving formula well-formedness is a separate ordinary mathematical obligation. No additional generic symbol-as-value grammar is authorized.

Keep B4 final one-layer represented-operand embedding exclusively in **semantic construction** contexts, with the approved explicit syntax-value roles and nested expectations. It is not a raw-to-represented-type coercion or an executable val. No silent weakening to raw when semantic formation fails. Preserve first-class structural equality, raw storage/escape and matching. A semantic view widens to expr without changing k; raw to semantic requires proof of the exact indexed guard (or a verified checked-admission procedure proving it). Covariance between semantic result types requires the established same-value guard implication at compatible fixed parameters; interpretation extension uses §13.2 separately. No silent flattening of nested expr. No requirement for separate physical AST wrappers solely for proof-only views. Keep all necessary ordinary structural inputs, including reconstruction C, for executable operations.

### 16.2 A-16 — hidden parameters; no new explicit type syntax

Keep **expr of T** as the only adopted surface spelling of a semantic syntax type. The suggested expr[T,I,G] type-argument form is **deferred**, not added to the grammar. The internal mathematical parameters I and Gamma (or a set of compatible environments G for the supported set-context case) nevertheless remain mandatory complete inputs to the elaborated semantic guard, meaning judgment, applicable contracts and all context-dependent results. Hiding a parameter does not erase it from the logic or permit a fresh choice at each use.

For the supported set-context case, the proposed ordinary TG definition schema is

    Typed[I,T,G](k) iff WF_supported(I,k,G)
       and G is a nonempty set of compatible outer environments
       and forall rho in G exists v (Eval(I,k,rho,v) and T(v,rho)).

Here I is a set-coded interpretation, G is a set of finite UID-to-value maps with the needed declaration/capture dependencies, and T(v,rho) is the FIXED elaborated host guard with its complete actual parameters (or a separately justified interpreted type fragment). WF_supported includes static formation and scope/representation checks; Eval existence/uniqueness and the exact WF definition are formalization obligations. These are mathematical metanotations, not proposed source type syntax. G is not necessarily a set for arbitrary host-definable class contexts: use a justified fixed host formula schema and its bound parameters in those cases, or leave semantic admission unsupported. No first-order argument purporting to denote an arbitrary host formula with its ambient truth. A closed outer context uses the singleton containing the empty environment. Non-vacuity for a public semantic witness is distinct from local formation under symbolic Binder hypotheses, which may have no actual bound value. An empty-domain Binder can still have its unique empty-function meaning in an adequate nonempty outer context. Do not manufacture a detached semantic body witness from vacuous implications.

Accepted direction for implicit binding (precise deterministic algorithms and source acceptance remain to be specified):
- Concrete construction: infer represented type, resolved heads, sufficient interpretation and context from known declarations, captures and operand views; use fixed-formula restriction and compatible union/extension lemmas. Generate actual formation, sethood, coverage and compatibility obligations. Inference is not guaranteed to succeed.
- Syntax Algorithm signature: bind/generalize a common mathematical interpretation/context group for related semantic input/output views when justified. Bind required fixed operation laws at declaration elaboration, before proving the contract. Callers justify those laws and compatible extensions; do not add assumptions retrospectively after a proof fails. Distinct context roles, including Binder body extension and reconstruction, need complete parameters. No guarantee of arbitrary hidden-argument inference. If the interface cannot be uniquely established, reject semantic use or use explicit ordinary mathematical parameters and library predicates/relations with verified conditions, rather than introducing an unapproved surface type notation.
- Mutable declarations, ordinary logical declarations/quantification and collections: the actual semantic guard is fixed by the declaration and applicable bound parameters. No per-witness choice of I, retrospective inference from later proof goals, or change on assignment. Require a common justified view or retain raw data. An existential "some I works" cannot justify a bare val with an arbitrary later I. Expose effective parameters and unresolved obligations in diagnostic/elaborated views.
- Keep frozen declared-type dependency capture UIDs distinct from live UIDs. Static IDs do not change on re-entry; the actual frozen values and beta/state correspondence index the meaning use. Carry original correspondence across passing/returning; no implicit rebinding of escaped private UIDs. Raw data remains usable. Guard facts for one concrete capture or interpretation do not transfer to another by structural equality. A proof-only hidden parameter cannot choose a different runtime AST or control executable dispatch. Preserve the complete-input and erasure invariants of §§14–15.

For users explicitly manipulating models, interpretations or valuations, prefer ordinary mathematical library operations (illustrative names expr_eval(p,I,rho), expr_satisfies(p,M,rho)). The names and exact signatures are not frozen. Use an ordinary TG-definable relation for partial evaluation, or a functor with a proved existence/uniqueness domain; no generally executable total evaluator of arbitrary host syntax or truth. Different interpretations of an abstract object-language symbol may give different values to the same raw syntax, as in P(0) with the domain of P containing or not containing 0. This does not license arbitrary reinterpretation of an already resolved host symbol or provide its host-truth correspondence. A model-theoretic evaluation has its specified carrier and interpretation. A mathematically explicit context can express, for example, x ranging only over the domain of a partial square-root function; no claim about the pinned MML square-root definition is made. These uses justify ordinary mathematical library interfaces without introducing new type grammar. The exact generic library interface, inference failures requiring additional context, and scope of class contexts remain open; do not claim all use cases are expressible with today's grammar.

### 16.3 A-17 — user-visible controls and user-definable constructors

All source-like fragments below are design controls, not parser-accepted or verified programs. Preserve B4 final R1–R3 for semantic construction/matching and the existing definition/let header style.

**(a) Typed reflection and symbolic differentiation.** For a declared real x, p := sin x as expr and q := x*x as expr construct semantic views; r := p+q as expr uses the compatible union with addition. The derivative product branch remains:

    case p * q do
      const fp := (x |-> p) as expr;
      const fq := (x |-> q) as expr;
      const dp := expr_differentiate(fp);
      const dq := expr_differentiate(fq);
      return x |-> (dp.x * q + p * dq.x);
    end;

The actual captured Binder group/domain, compatible contexts and standard real graph correspondences, recursive normal-return postconditions, all-input formation and product derivative law are required. Unsupported branches of a partial Algorithm may fail. This is not a proof of a total derivative procedure or a particular library API. Polynomial normalization similarly requires the actual ring operations/laws, not a law inferred from the printed + or *.

**(b) Raw and semantic CNF/NNF.** The same readable branch can be written in a semantic Boolean expected construction context, or in a raw construction context with uniquely determined logical heads:

    case not (p & q) do
      return (not p) or (not q);
    end;

For the semantic version, use an adequate interpretation and ordinary Boolean meaning lemmas. For the raw version, prove formula well-formedness where required and propositional equivalence for every assignment to the atomic identities; concrete specialization generates an ordinary proof with scope/capture-safe substitution of the actual formulas. No ambient truth function on opaque codes is needed. The raw result does not acquire a semantic expr of Boolean without the exact admission proof. Full first-order prenex/Skolemization/resolution still require separate model/signature/substitution results, and Skolemization preserves satisfiability, not unconditional equivalence.

Users may define logical constructors such as expr_not and expr_or themselves from the public set-coded AST constructors. They are not separate mandatory language builtins. For example, with the adopted expected-raw-construction direction (exact grammar and role validation still pending):

    definition
      let p be expr;
      algorithm expr_not(p) -> expr
      do
        return not p;
      end;
    end;

    definition
      let p, q be expr;
      algorithm expr_or(p,q) -> expr
      do
        return p or q;
      end;
    end;

The mathematical raw construction laws are code(Not(p)) = Node(NOT,[p]) and code(Or(p,q)) = Node(OR,[p,q]) in the selected encoding. These are illustrative encodings, not frozen tags/API. The constructors can alternatively use verified explicit tag/ordered-children operations. Arbitrary p:expr need not denote a formula; the raw result is data even then. A library seeking well-formed formulas must provide the appropriate precondition/result theorem. Permit user definitions of other structural helpers using the same public primitives; do not require one privileged builtin per host mathematical symbol. Ambiguous overloaded heads require a fixed resolved identity, supplied through the library or typed view. No name-based semantic dispatch from the expr_ prefix. Preserve existing B4 matching rules (repeated structural captures, first capture correspondence, existing value patterns, complete Binder group) with the actual raw/semantic expected roles.

**(c) Nested views.** An explicitly expected expr of expr of Real may request Var(p) for an admitted p:expr of Real; the outer evaluation and retained inner view must be justified independently. One val gives p, not its real meaning. The inner valuation must still be compatible to use another val. For p:expr, expr of expr is possible by evaluating the syntax-valued variable as data; no inner semantic guard is asserted. No unbounded truth or automatic flattening arises from these types.

**(d) Metamathematics.** Raw expr, public constructors, FV, capture-safe substitution, alpha-equivalence and structural matching can support the target syntax of a specified calculus, including ill-typed examples and diagonalization. Derivable(T_code,p) is an ordinary mathematical proof relation for an encoded formal theory, not an automatic assertion of the host formula. Model/assignment semantics and soundness theorems retain their hypotheses. An actual host proof import must check the exact ordinary proof and target with tracked assumptions, as in §14.3. Herbrand, resolution, second-order object syntax and Gödel coding remain research/benchmark directions; no host second-order quantifier, universal ambient truth predicate or new type hierarchy is introduced.

**(e) Reject/accept controls to formalize.** In addition to §§12–15, test bare expr versus inferred as expr, fixed raw logical head construction versus unresolved overloaded raw +, ordinary syntax-valued call versus raw quotation, raw-to-semantic proof, two raw-identical trees at distinct interpretations, public non-vacuity versus empty Binder body, hidden signature binding and same-index C-1, opaque/wrapper/Template/partial guard cases, escaped captured UID, independent inner/outer nested meaning, user-defined raw constructors and their well-formedness contracts. No proof-failure fallback, dynamic registry-dependent reinterpretation, or implicit per-witness parameter choice. Mathematical expr_eval must not grant raw code unconditional ambient truth. The exact checks are theorem and specification targets, not executed tests.

### 16.4 Performance constraints

The owner accepts the design direction with the recognition that static semantic admission may add cost compared with syntactic type checking. Do not assert that the overhead is always small or that dependent-type systems are always faster/slower. Scope additional checks to semantic reflection and facts that depend on it. Raw expr operations do not pay for semantic admission merely to traverse, match, construct or substitute raw data. Ordinary code unrelated to reflection should incur no new reflection-specific proof obligations. Compositional formation and graph correspondence proofs, lazy interpretation construction and sharing, and verified cache reuse should prevent unnecessary global rescans. Proof-only data erasure is conditional on noninterference, representation validity and exact evidence; do not erase structural values needed for reconstruction or any enabled checks. Logical graphs/sets may be infinite and need not be materialized in Rust. Separate static verification, ordinary compiled execution, and independent evidence checks in benchmarks (§15). No cross-system benchmark, runtime overhead measurement or mechanized erasure theorem has been produced.

### 16.5 Final decision index and remaining gates (A-18)

| ID | Accepted owner design direction | Remaining obligation |
|---|---|---|
| A-D1 | TG-definable raw syntax, structural equality, self-reference and finite nesting; no new base axioms for reflection | Exact encoding and proof |
| A-D2 | Fixed evaluator, set-valued interpretations, fixed-formula restriction/correspondence and compatible union/extension | Formal definitions and theorem proofs |
| A-D3 | Indexed semantic guard, static capture UID and complete context/activation inputs; public non-vacuity distinct from local Binder formation | M-2 rule and guard/context proof |
| A-D4 | Bare expr for raw, expr of T for semantic; preserve inferred as expr and typed construction rules; uniquely resolved raw construction; user-definable raw constructors | Coordinated grammar, role resolution, raw API and admission rules |
| A-D5 | Bound hidden interpretation/context arguments; defer explicit expr[T,I,G] syntax, use ordinary mathematical library interfaces for explicit evaluation/model semantics | Exact inference/abstraction, supported context schemas, interface and diagnostics |
| A-D6 | Opaque fixed-formula interpretation or raw/proof-substitution route; val only justified indexed Eval; by computation exact B5 evidence | Source/Core lowering, bridge proofs and trust dependencies |
| A-D7 | No mandatory runtime semantic evaluation/graph materialization; checked erasure, compositional proof reuse and separate benchmarks | Implementation, erasure proof and measurements |
| A-D8 | C-1 prevention by exact proved correspondence, no universal truth or circular assumption; base-theory proof simulation and independent review | C-1 and M-3 not formally closed |

The owner accepts all A-D1–D8 as revised here. Batch A is complete **at the owner design-direction level only**. C-1/M-2/M-3 are recorded as load-bearing obligations, not solved theorems. m-6 requires a justified actual witness and context; m-9 requires the complete indexed definitions and glossary. Preserve the raw/semantic/proof-import separation and the TG conservativity target under tracked assumptions. Reviewers should try the same-interpretation diagonal, implicit-argument and context-binding variants, compatible extension, empty-domain and vacuity cases, opaque/partial-guard/Template routes, symbolic evaluator existence/uniqueness, proof-time lowering, B5 evidence provenance and ghost erasure. The revised design has not yet been independently reviewed.

Proceed with the remaining response Batches B–D (M-1, M-4, M-5, M-6, M-7 and relevant Minor items); then request the planned combined independent re-review of PR #24 before merge/normative revision/implementation restart. A focused Batch A review is useful if separately requested. During Batch D reconcile the full final decision index and resolution-plan supersession pointers (M-6), rather than treating older proposal sections or the prior Phase 2 handoff as authoritative. Future mizar-evo-formal work receives this research note and the theorem dependency plan, not a claim of verified implementation. No normative EN/JA/EBNF, formal repository, code, task ledger, test or benchmark changes, merge or restart are authorized here.

