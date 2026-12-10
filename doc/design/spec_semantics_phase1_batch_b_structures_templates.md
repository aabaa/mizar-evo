# Specification semantic precision — independent-review response Batch B: structures, storage and Templates

**Phase 1 final authority (2026-12-10):** Start from [the final decision index](spec_semantics_phase1_decision_index.md) and [response Batch D](spec_semantics_phase1_batch_d_final_review.md). All response A–D owner directions are agreed; earlier alternatives, pending statuses and handoffs below are historical where superseded. Combined independent re-review is next before merge or Phase 2. No normative or implementation restart authorization. [Batch D §§2–3,5](spec_semantics_phase1_batch_d_final_review.md) settles inhabitation positions, finite static Cluster matching and baseline/signed facts. [Batch C §5](spec_semantics_phase1_batch_c_algorithm_trust.md) extends deterministic type/value inference to Algorithm calls; Algorithm declaration actuals remain explicit.

**Date:** 2026-12-09  
**Status:** owner-approved design directions, not normative grammar or an implementation contract. The discussion of M-1, M-4, m-4, m-5, m-7 and m-11 is complete at the design-direction level. Sections 2–9 below are the authoritative revised directions; supersede incompatible earlier Phase 1 proposals, including the intermediate proposals to preserve the complete dynamic structure of every executable value, use public strict, introduce into, restrict hidden parameters to func/pred type formals, or retain from-it coercion. The exact TG interpretation, grammar, proof rules, representation/erasure correspondence, migration and independent validation remain obligations. No implementation restart, task dispatch, merge or normative amendment is authorized.

## 1. Authority and review scope

Review baseline: PR #24 head `011c05fddc1f162d229dab4de1d158eff84a4e3e`; response baseline after Batch A: `7f09068f3fc98900c03f62fdef2bebdc19639a2d`. Independent Fable review M-1 (structural view identity/reduct, updating and runtime representation), M-4 (hidden type formal identity and theorem reuse), m-4 (greatest versus maximal root), m-5 (context-dependent resolution), m-7 (effective assume restrictions), m-11 (set view). Read Ch.3 §3.0, Ch.5 §§5.0/5.3/5.5/5.7/5.8, Ch.7 §7.4.1, Ch.8, Ch.13 §§13.5/13.6/13.8.7, Ch.15 §15.5.1, Ch.18 §§18.2/18.4/18.5/18.8, Ch.19, Ch.20 §§20.1/20.5/20.9/20.13 and sample_codes.md, together with Batch 1 §§3/6–8/11–12, Batch 2 §§4–5/10–11, Batch 3 §4/12, Batch 5 §§5/12 and response Batch A. The normative text is a discrepancy source where it conflicts with the agreed revision.

The sample sorted.miz in doc/spec/en/sample_codes.md explicitly says “Inherit all functors and attributes from set” above the from-it declaration. This supports its original convenience purpose; no need to assert that every such use was supported or recover the original conversation. Current §5.5.2 calls reconsider a converting constructor, §5.8.3 has path reducts, and §5.8.4 has internal exact_S; these do not yet provide a distinct general forgetful operation for every parent view. No claim about current implementation support or a full historical Mizar/source audit.

### 1.1 Owner decisions

| ID | Accepted direction |
| --- | --- |
| B-D1 | Uniform fixed per-edge mathematical view functions and independently justified identity lemmas, not path-count-dependent logical encoding. |
| B-D2 | Ordinary mathematical applicability and overload resolution do not implicitly change an argument's mathematical value; explicit path selection for changing/ambiguous views. Algorithm storage is a separately defined value construction, not a general new overload conversion. |
| B-D3 | Static storage-directed slicing throughout Algorithms (including nested fields and ordered finite containers), no public strict, no general automatic dynamic hierarchy/vtable; preserve mathematical type semantics. Restore forgetful functors with both the T of x and x.T; use equivalent trailing be/being declarations, retaining as expr for reflection. |
| B-D4 | Representation mapping must preserve the mathematical value **after** the defined storage conversion. No unrecorded lossy native representation conversion or unchecked slicing at a proof boundary. |
| B-D5 | Remove inherit ... extends set and field ... from it; use ordinary library definitions instead. |
| B-D6 | Generalize reconstruction of omitted Template type/value dependencies from uniquely determining declared types, with complete internal vectors. |
| B-D7 | Retain explicit theorem schema actuals and explicit path choice; reject multiply reachable bound type actuals, rather than infer a path. |
| B-D8 | Select a greatest viable ordinary root by individually justified comparison against every viable root, with existing restricted ties. |
| B-D9 | Separate static type and logical proof contexts; assume is not typing. Resolve each occurrence once, compare elaborated terms in proofs and show resolved identities on mismatch. |
| B-D10 | assume is a selected definition's application obligation, not a ranking/deduction criterion. Retain conservative logical-actual full-domain admission and explicit wrappers. |
| B-Q1 | Apply the same storage semantics to ghost var/const; erasure is not a change of denotation. |
| B-Q2 | Automatic recursive conversion for structures, Seq, Array, Tuple. Set/Map conversion by explicit library operations; no arbitrary automatic lifting through other Template types. |

The intermediate recommendation to limit writes to statically known dynamic exact types was superseded by static storage semantics, not by a requirement to track all possible descendants. The owner explicitly rejected public strict (a central original Evo design aim), chose both forgetful spellings, and approved be and being as exact synonyms. The final two residual decisions B-Q1/Q2 were explicitly accepted.

## 2. Mathematical inheritance, identity and forgetting (M-1; B-D1/D2/D3)

For each accepted resolved edge e: C -> B, fix its complete dependent argument substitution and ordered stored-field/property correspondence. Give it a mathematical view v_e, with proved parent guard and selector correspondence under the child guard. No change in the meaning of an already accepted edge because of later descendants, imports or diamonds. Compose admitted edge views along a resolved path p in order. An identity receipt is the guarded lemma v_e(x)=x, not a conclusion from spelling or from a unique path alone; a path can be treated as same-value only with a justified identity on its domain. A same-name mapping is not sufficient to assert equality of aggregate values or property interpretations. Admit only a proved/justified interpretation; do not issue unchecked view axioms from syntax.

Ordinary mathematical implicit widening is permitted only on a unique syntactic path with established same-value correspondence and target guards. Same-radix attribute weakening also preserves the term. A changing reduct requires explicit selection (qua or forgetting as appropriate); ambiguous paths require an explicitly selected chain even if some paths are extensionally equal. Preserve the existing proof-checked same-value meaning of reconsider y = t as T: y=t and the target guard for that value. Never use reconsider to silently construct a different value. qua selects a statically admitted view, retaining the value when identity is established and otherwise applying the selected reduct; it is not necessarily an exact projection. Attributes/facts on one reduct are not automatically facts on the source or another view. No inequality follows just from two different view terms.

Define a separate forgetting operation F_{p,B}(x) for each admitted parent path p ending at resolved structure instance B. Construct a B aggregate using the complete ordered mapped stored fields of the selected source view (dependent actuals resolved); properties are not fields or constructor arguments. This is a mathematical operation usable in definitions, proofs and Algorithms, not a physical copy requirement or a choice of an arbitrary B. It produces the target aggregate even on an identity-preserving inheritance edge. On a path whose view already is that aggregate it may coincide with v_p; otherwise v_p(x)=x does NOT imply F_{p,B}(x)=x. Forgetting by itself constructs the outer parent aggregate; recursive normalization of its stored fields is the further Algorithm storage operation of §3. A forgetful chain is the composition of the selected forgetful operations; do not conflate it with identity qua or assume an unproved direct/chained equality. Require a compositional correspondence for the resolved field maps, parameters, guards and applicable properties before identifying direct and chained terms.

Schematic accepted surface spellings (ordinary term positions):
```mizar
set M = the MulMagma of R;
set M = R.MulMagma;

set A = R.AddMagma.Magma;
set M = R.MulMagma.Magma;
```
The two spellings denote the same resolved F for the same operands and selected path. R.Magma is ambiguous when two paths exist. No new keyword; keep the existing choice operator the T. A parse/name/role pass may preserve both interpretations of the T of x: (i) ordinary choice of a dependent type, (ii) forgetful operation along a structural path. Resolve by static declaration identities, argument roles/declared types and admitted view correspondence; not by trying proofs or selecting whichever inhabitation/application proof succeeds. If both are statically possible, diagnose ambiguity and recommend the dot spelling for forgetting (or explicit choice of a resolved type, subject to its actual grammar). If an otherwise selected interpretation has missing proof evidence, fail its obligation; no fallback. Likewise dot syntax can collide with an ordinary field/property or qualified name. Do not silently shadow a member with a generated selector, or guess an ancestor path. If both spellings are ambiguous use explicit construction from mapped fields or an unambiguous qualified form when defined. Qualified/parameterized target syntax, precedence of nested the forms and token/role discrimination require coordinated grammar tests. No arbitrary conversion from an unrelated structure, no implicit selection of a mode's extra attributes. No new standalone into operator or general converting constructor syntax was selected.

Properties: the target property value is determined by its admitted mathematical property interpretation at the constructed target; not copied or invented. Prove each required inherited property equation on the applicable domain and all dependent target field guards. A type specialization proof alone or agreement of names is insufficient. Example failure control: a purported parent property depending on a child-only field must not be assumed unchanged under forgetting; without justified compatibility the particular edge/forgetting route is inadmissible. Distinguish mode/refinement conditions from aggregate fields, and do not declare all arbitrary parent reductions sound.

Retain internal constructor-image/exact_S evidence where needed for guarded extensionality, not a user-visible strict Attribute, not a global exclusive nominal tag, and not a mechanism for deriving an inequality of structures merely from different names. Full construction and interpretation laws, particularly same stored-field layouts with different field guards/properties, must be justified in TG. No assumption that any value of is_S has exactly S's fields. Ordinary mathematical use of is_S remains unchanged. The chosen solution does not restore the old Mizar strict/slicing surface model.

## 3. Algorithm storage is a mathematical value conversion (B-D3/D4; B-Q1/Q2)

### 3.1 Reference interface

Distinguish the ordinary mathematical guard G_T(x) from the internal admissible storage image for resolved declared T. The declared type name has one mathematical meaning; the storage operation adds an explicit elaborated value transformation at typed binding/transfer boundaries. It is not merely a backend layout adjustment. Write S_T(x) for a partial, statically resolved storage construction (notation internal only). Its admission and result guard depend on the complete frozen dependent actuals and view coordinates, not on inspecting the eventual Rust memory. For an admitted conversion justify:
- S_T(x) is a well-defined mathematical value of the full declared guard G_T, with the required target aggregate/container image and valid recursively stored components;
- its projections and all unchanged components obey the specified construction laws;
- S_T(S_T(x)) = S_T(x) on the admitted domain, with the same fixed actuals and compatible view. This is an obligation/optimization law, not an axiom imposed on arbitrary user-defined conversions.

Ordinary scalar/refinement widening keeps the mathematical value. No automatic Real approximation, modular arithmetic, arbitrary numeric conversion or proof search to invent a conversion. A Mode/Attribute uses the appropriate underlying storage construction, then requires its complete guard on the converted result; it may have its own admitted native representation, which cannot change that value. For an ordinary structure choose the unique admitted source/target field map (same-value implicit compatibility or explicit selected view), form the target aggregate, recursively convert stored fields to their declared field types in the dependent order, and check the resulting full guards. Resolve dependent field types using the actual converted previous fields, not obsolete source field values. Recompute/establish applicable target properties. Stored field values cannot be dropped as a backend optimization alone. If the guard, compatibility, well-founded construction or necessary executable representation/operation is unavailable, reject; no general runtime discovery/checking of arbitrary mathematical predicates. An explicit forgetting operation on a proof-only term need not have an executable representation.

The normalized domain is defined at the language/abstract operational level. Model formal input and output domains using the established storage-image/fixed-point and full guard conditions, not just Rust layout or the broad is_T guard. Keep definitions and proofs of these conditions in the FOL/TG foundation. An exact aggregate can have non-normal nested field values in an ordinary mathematical context; outer exactness alone is insufficient for storage normalization. Do not assume all mathematical T values can be materialized. No compulsory whole-program analysis, dynamic hierarchy traversal, automatic vtable, downcast by runtime tag, public strict, tracing GC or shared mutable reference. Optional compiler optimizations may eliminate no-op conversions, copy, allocation or materialization only under a correspondence proof.

### 3.2 Source syntax and boundary sites

Owner-approved trailing annotations:
```mizar
var p := c be Point;
var p := c being Point;
const p := c be Point;
const p := c being Point;
var a := p1, b := p2 be Point;
ghost var q := c being Point;
```
be/being are exact synonyms; both specify the **declared storage type of the binding(s)**, not a type assertion about the unconverted initializer. Use the existing shared trailing annotation with left-to-right initialization/capture at each declaration point, mandatory initializer, and permitted justification of required obligations. Retain unannotated initializer type inference and freeze the selected type/actuals and dependency values for that binding; do not retype on assignment. Preserve `as expr` as the separate accepted reflection construction annotation in Batch A; ordinary `as T` declaration annotation is superseded by be/being (no compatibility alias agreed). For explicit expr expected-type positions retain the Batch A construction/role rules, not a blanket storage coercion of the represented value. No colon syntax, into, new keyword or change to mathematical let/reconsider syntax. Illustrative grammar (not a validated production; reconcile Ch.20/A and role of as expr):
```ebnf
storage_type_annotation ::= ( "be" | "being" ) type_expression [ justification ] ;
```

Use S_T wherever a value enters a declared Algorithm storage slot: var/const (including ghost), ordinary assignment, inherited/ordinary field write, simultaneous tuple components, parameter binding, return, executable structure construction/field materialization, and supported container construction/element insertion and transfer. For expression evaluation and mathematical constructor/func/pred arguments that are not storage transfers, retain ordinary logical semantics; do not silently reinterpret every constructor term in all logical contexts. If source syntax in an Algorithm constructs a stored structure, the elaborated aggregate must contain the converted fields, not a conflicting mathematical term whose unconverted fields are claimed unchanged. Specify exact evaluation/formation distinction in coordinated rewrite, including proof-only terms inside Algorithm specifications. A conversion is part of the abstract transition, not an untracked native coercion.

Example (illustrative, admitted representations/definitions assumed):
```mizar
var c := ColoredPoint(x: 0, y: 1, color: red);
var p := c be Point;
p.x := 10;
```
p initially stores the normalized Point aggregate (forget c then normalize components); c is unchanged. p has no color field or obligation to preserve a ColoredPoint guard. For PositivePoint(x: 1,y: 2) stored as Point, p.x := -1 is admissible if Point's declared field/guard allows it. Keeping a PositivePoint storage type still requires its positive field guard. No dynamic subtype update is attempted. This is not the previously considered rule preserving every hidden child field: the complete stored target is fixed, and subsequent writes preserve its other fields and required guards. In a type with dependent fields, isolated writes still need all resulting guards and must not silently modify another field; use an explicit whole-value construction for coordinated updates. Resolve a unique writable owning field and retain the prior no-property/no-detached-reduct/no-const-write rules. Preserve value semantics, old states, immutable parameters and frozen declared type dependencies; never alter a caller value via an update. Source argument/RHS evaluation remains once in the agreed order, including left-to-right call arguments and simultaneous tuple assignment (no intermediate published partial assignment).

### 3.3 Nested values and containers

For Line with start -> Point and finish -> Point, executable storage recursively constructs Line with both Point fields normalized, even when their inputs have more fields. It is not enough to normalize only the outer aggregate. For Seq, Array and Tuple use ordered componentwise conversion; Seq length/order and Array shape/length and tuple arity are preserved, each element checked with its aligned target type. A stored Seq[Point] contains stored Points; a transfer from compatible Seq[ColoredPoint] converts every element, with O(n) element conversions in the general case, not a zero-cost promise. Do not invent an Array length or infer an element from a proof; validate dependent values and preserve finite sequence/index rules. Recursive types require justified finite value construction or an admitted explicit representation operation; do not infinitely unfold a type definition or infer recursion inhabitation.

The owner accepts B-Q2: Set and Map cross-element/key/value conversions are **explicit library operations**, not an automatic lift of S through those Templates. A set image may merge distinct input elements; a map key projection may collide and needs a specified policy. In constructing/inserting into a declared executable collection, normalize supplied elements/keys to the declared slot type under its own admitted operation; use that operation's mathematical equality and collision semantics. Do not reinterpret an existing broad mathematical Set[Point]/Map[Point,...] as a stored fixed-point collection by silently transforming its elements. It requires an already suitable value/representation or explicit normalization operation. Do not automatically traverse arbitrary user Template type arguments, higher-order/function values, abstract sets, or syntax objects to slice their contents. A lawful explicit library conversion is not an implicit overload conversion.

Heterogeneous data can be represented using explicit Union/Enum choices and generic type preservation using Template Algorithms; do not infer an arbitrary Union alternative or equate ordinary mathematical unions with tagged sums. Keep whatever resolved alternative/payload semantics is separately admitted. Union/Enum syntax, representation, overlap and introduction/elimination rules are not newly specified by this note. Preserve the selected concrete instance for an exact type-preserving Template operation, not the unexpressed dynamic subtype of an input to a wider storage slot.

Ghost var/const follow identical abstract storage rules (B-Q1); only execution/materialization is erased. The source semantics does not change when adding ghost; no executable representation required for erased data and no ghost-to-runtime influence. To retain an original mathematical value use an appropriate declared value type or a mathematical proof binding, not an exception secretly granted by ghost. For a ghost variable whose declared type still requires a projection, omission of a type annotation is not in itself a guarantee of identity. Batch A raw expr/semantic expr views and proof-only val remain separate: storing syntax preserves the admitted structural data/meaning-context correspondence; no implicit projection of its denotation or dropping UIDs. A target semantic expr view needs its normal admission proof.

### 3.4 Overload, contracts, execution and native correspondence

Resolve the ordinary source argument types, actuals and selected signature under §6 first. Same-value unique inherited compatibility and already admitted ordinary typed-container compatibility may establish viability; a storage transform is not a new ranking criterion or path/type search. Do not make a previously nonviable unrelated/reduct-only root viable merely because some storage transformation could be constructed; use an explicit forgetful/qualified value to select changing or ambiguous paths. Direct typed initialization/assignment with known target and container transfer uses admitted structural conversion as specified above; no automatic conversion search across arbitrary generic signatures. Missing storage/representation/guard/contract proof of a selected candidate is failure, not overload fallback.

At a call, evaluate explicit arguments once, apply their resolved storage conversions in dependency/evaluation order, establish the full normalized parameter guards and then requires on **those** values. Body/ensures/termination refer to these immutable bound values, including frozen dependent actuals. Return evaluates the candidate once, performs the resolved return storage conversion and establishes the complete result guard; then prove ordinary ensures, run mandatory checkers followed by enabled optional checks on that **same converted candidate** per B5. An independently checked return cannot publish a different result. No postcondition or requires checked on a pre-conversion value may be transferred without its justified relation. E2/E4/E5, mixed SCC edges, exact abstract transitions and return correspondence, proof-time by computation/attached recipe modes, and the selected evidence policy must all include the exact conversion and binding; do not claim guarantees for unnormalized raw inputs by instantiating a theorem about normalized bindings.

For example, identity(p:Point)->Point with ensures result=p, invoked on a ColoredPoint by a legal same-value implicit widening, denotes the call on S_Point(c); the guarantee is r=S_Point(c), NOT r=c. A Template with T=ColoredPoint and T storage preserves that target, not an arbitrary further descendant. This distinction must be available to ghost assertions, theorem export and diagnostics; no proof erasure of the conversion itself. When a mathematical func is implemented by impl, the admitted correspondence must establish equality of the mathematical application on its original specified arguments and the Algorithm result on normalized arguments on the full registered domain. Do not infer this equality from a shared spelling, type compatibility or a requires. Reject a nonconforming impl or use an explicitly specified wrapper/restricted domain with the required proof. This is an important downstream Batch C/re-review check.

Representation mapping alpha_T is for the chosen stored mathematical values. For representation conversion c from source r, require alpha_T(c(r))=S_T(alpha_src(r)) with complete dependent guards and failure/ownership correspondence. Do not claim alpha_T(c(r))=alpha_src(r) for a genuinely changing storage conversion. For mere alternate Rust representations of the same stored mathematical value the original value-preservation law still applies. new/get/set/Clone/read/move/Drop, safe export admission, external read-only handles and tracked trust obligations in B5 remain; runtime constructors and setters satisfy the normalized aggregate/field-update laws. Automatically generated structures use local resolved stored-field representation types, normally Rust structs, and static Template specialization; no need to enumerate future descendants. Cost of recursive conversions may be nonzero; no claim of measured speedup, ABI layout, zero-copy, universal representation or universal executability. If internal/native adapters provide dynamic metadata for some separate abstraction, that is not an automatic source inheritance/vtable mechanism.

## 4. Remove set inheritance (B-D5; m-11 and M-1)

Delete the set parent alternative and the from-it field mapping production in the later coordinated Ch.5/A rewrite. Keep ordinary struct inheritance and member renaming with from; do not remove the unrelated it placeholder in definitions. No special compiler carrier projection, including a special exception for dependent type arguments. Retain ordinary set operators on sets. A library may supply definitions for selected structure-level membership, finiteness, cardinality and dependent Element types. Schematic (proofs/labels/complete declarations omitted):
```mizar
definition
  let S be 1-sorted;
  mode Element of S is Element of S.carrier;
end;
```
This requires admitted library mode resolution, appropriate structural applicability, existence and guard proofs; no assertion of current grammar/library support or that all arbitrary carrier structures are nonempty. When needed write Element of G.carrier or a separately defined Element of G. Preserve the Batch 1 Element-empty correspondence and uniform comprehension rule; no compiler special case by spelling. Remove outdated examples/encoding/lexer-parser acceptance controls and task references during the authorized later phases. M-1's set overload counterexample is excluded by construction, not repaired with a special ranking rule. An explicit library operation can still intentionally project carrier values.

## 5. Generalized reconstructible Template dependencies (B-D6/D7; M-4)

Accepted principle: a type or mathematical value Template parameter omitted from the declaration's exposed argument interface may be reconstructed when it is syntactically and uniquely determined by the normalized declared type of an explicitly supplied argument (and the established ordinary operand inference positions). Extend the narrow B2-Q2 rule beyond just func/pred hidden type formals, in particular to Mode and Struct dependent interfaces. No general proof search, higher-order unification, selection of an object, or search for a bound view. Apply the common criterion to Template type/value omissions; reconcile precise exposed-list productions and ordinary Algorithm explicit-list admission during grammar rewrite (no inferred Algorithm declaration actuals, no blanket omitted theorem schema actuals or arbitrary holes in caller lists). Keep the existing full omitted-list func/pred type-inference rule and candidate-local static deduction failure from B2-Q3. A declared explicit list still has its declared arity/roles; do not silently accept a second arity.

Illustrative interfaces (not parsed or verified):
```mizar
definition
  let T be type extends Group;
  let G be T;
  let n be Nat;
  func copies[T](G,n) -> Seq[T] means ...;
end;
:: ordinary operand-type inference: copies(G,10)

definition
  let K be Field;
  let V,W be VectorSpace[K];
  mode LinearMap[V,W] is ...;
end;

definition
  let K be Field;
  let V be VectorSpace[K];
  let B be Basis[V];
  mode CoordinateVector[B] is ...;
end;

definition
  let T be type;
  let N be Nat;
  let A be Array[T,N];
  mode Reordering[A] is A-reordering Array[T,N];
end;
```
The first example needs no hidden partial bracket rule; use ordinary operand inference. The next three illustrate reconstructing K from V/W, V then K from B, and T,N from A. K/N are value actuals, T is a type actual. They are not inferred by querying a value's contents. The previously considered blanket requirement to expose all bounded type formals is not adopted.

### 5.1 Deterministic reconstruction reference

At declaration, build the complete ordered dependency-closed formal interface, including signatures/constraints and bodies, and distinguish exposed formal slots from reconstructible hidden dependencies. Validate a finite acyclic reconstruction plan from allowed occurrence paths in declared type expressions of the exposed inputs, possibly through other reconstructed dependencies. No inverse evaluation of f(K), arbitrary equation solving or choosing an inhabitant; only extraction of an explicitly represented normalized actual (e.g. the K slot of VectorSpace[K] or the declared type of G:T). Keep original resolved declaration/application spines and captured actuals needed for reconstruction even when Mode unfolding would erase that parameter from the normalized guard; do not guess it from an equivalent expanded guard. The normalization/declared-interface metadata are deterministic and identity-aware, including dependent binder substitutions, not a second public type equality. A forwarded abstract type/actual can be recovered as such. No arbitrary matching through mathematical equivalence or cluster-induced equality.

At use, role-check explicit actuals, resolve their declared types and finite dependency spines without arbitrary proof search, and follow the reconstruction plan until all required slots are filled. Multiple determining occurrences must agree by the established normalized resolved identity (including frozen values/actual expressions); reject mismatches even when a common wider type or a mathematical proof of equality might exist. Do not use local logical assumptions, result expected type, a runtime subtype or a hidden value search to fill a slot. Evaluate runtime-needed recovered value dependencies consistently with their existing captured values and binding identity, not by re-running a relational call or reading a mutated dependency; reject an unavailable or unsupported runtime actual. Check bounds/roles and all selected proof/storage obligations with the full reconstructed vector. A statically missing/conflicting deduction excludes the candidate, not failure of its later proof obligations.

Retain the complete internal actual vector, including every reconstructed type and value, in symbol/instance identities, diagnostics/elaborated displays, theorem statements/references, AST semantic context, proof/evidence and caches as appropriate. Distinct T or K actuals are not automatically equated even if the same printed call or equal source values. If mathematical equality across instances is intended prove it; no automatic cross-instance equivalence proof. A value-only Group operation should ordinarily declare G be Group rather than introduce a gratuitous T extends Group; a truly type-dependent declaration may expose T explicitly for readability. M-4's changed static declaration type issue is an explicit part of the language design, not a soundness bug hidden by erasure.

Preserve B2-Q1: theorem schema required type/func/pred dependencies explicit, value dependencies as required, other values guarded universally closed. Ordinary theorem citation/substitution uses its original resolved instances. Do not infer theorem actuals from thesis or invent an Algorithm-valued mathematical formal. Algorithm declaration actuals remain explicit and static. Bounded T is a structure-object type with a statically established unique bound-view correspondence, not an Element type or hidden structure value. Multiple resolved paths to the bound reject type actual admission; no type-position path-selection syntax was chosen. Use a suitable unambiguous named actual or an explicitly selected structure value/view and a value-parameter definition. If a bound relationship is genuinely value-changing, it does not manufacture same-value subtyping; its access/reduction correspondence must be explicit/justified under §2. No relaxation of logical actual variance.

## 6. Resolution and proof contexts (B-D8/D9; m-4/m-5)

### 6.1 Greatest viable ordinary root

Keep the stages of B2 §4 with the following revision. Candidate eligibility is static and before arbitrary proof admission. For finite nonempty viable ordinary roots V, select a root a only when for every b in V there is an individually justified comparison a at least as specific as b, including dependent argument alignment and the compatible resolved view. This is the greatest-candidate criterion, not “no strictly more-specific candidate.” An unavailable comparison does not count as success. If V is empty report no matching definition/deduction failure; if V is nonempty but no greatest candidate exists report ambiguity. If several greatest candidates remain, use only the already approved identical-signature/current-module and equally specific non-template tie rules under their actual conditions; unresolved distinct roots ambiguous. Same-root refinements are joined only after root selection. No ranking via return type, arbitrary formulas, source/import order or proof success. Pending required accepted resolution evidence is not silently a failed candidate. Example: A stronger than B stronger than C, with A versus C comparison unavailable, does not justify choosing A. Do not assume transitivity of a path-sensitive comparison, or use graph reachability as a proof substitute. Cache individually justified comparisons keyed by complete aligned declaration/view/actual identities; optimized selection must match the greatest-root reference. Worst-case pairwise O(n^2) comparisons; no performance claim.

### 6.2 Static versus logical contexts

Separate a static typing context (declared and frozen inferred types, admitted inheritance/view and Template data, active verified registration/cluster closure from admitted **static** type facts, explicit type introductions/refinements) from the ordinary logical proof context. An assume or a general established formula, even x is A, supplies a logical fact only; no implicit conversion of arbitrary proved formulas into static type facts. No automatic promotion through equality or via a cluster seed imported solely from logical context. A proof can justify an explicit reconsider/other admitted type introduction; after its accepted type obligation the resulting binding/exposed type can seed ordinary static inference. Preserve the omitted-justification gate for proof-free static evidence, not an implicit arbitrary prover or automatic use of general logical facts as typing. Static result/refinement facts obtained by verified type inference under its own guards remain eligible; do not conflate them with incidental proof statements. If required application/constraint proof is missing, reject at admission, not by reranking.

```mizar
let x be Real;
set a = f(x);
assume A1: x is positive;
set b = f(x);
reconsider y = x as positive Real by A1;
set c = f(y);
```
With independent f(Real)/f(positive Real) roots and no other static inference changing the type, a and b choose the same root. c may choose the narrower root. Assume may support ordinary proof/application obligations, not candidate viability, specificity or a hidden type actual. Retain the restricted finite cluster closure, signed facts and local classical proof contradiction handling: contradictory assumptions do not make unrelated types automatically viable. An explicitly established static contradictory fact set is still not classical explosion in automatic inference, and B2-Q4 same-root supported local facts remain scoped. Adapt earlier B1 §7/8 examples that allowed ordinary local assumptions to seed viability. Preserve state versioning/frozen declared types and scope.

Resolve each syntactic occurrence once at its original admitted context; do not re-resolve after subsequent facts, upon substitution, import, caching, or proof citation. Match thesis and referenced formulas using resolved logical symbol/instance/view and actual argument identities (modulo the justified logical correspondence, not spelling). A mismatch diagnostic shows expected and actual resolved roots/instantiations and selected paths; explicit qua/reconsider/qualification may resolve intended meaning in new source occurrences. No proof-failure fallback. A proof using an earlier fact about an old state/value cannot retype a new value without accepted explicit evidence.

## 7. Logical actuals and assume restrictions (B-D10; m-7)

A definition-level assume/constraint is not part of the overload ordering or static type declaration; after root selection, prove its application obligation on the actual inputs. In a logical func/pred Template actual the whole formal domain must be supported. Keep B2-Q5 same-value static input contravariance/output covariance, dependent guards and no automatic value-changing adapter. Reject direct admission of an actual with an additional effective assume-domain restriction, including via aliases/instantiation, instead of proving arbitrary formal-domain implication at every instantiation. For an already certified actual whose **own entire declared domain** implies a syntactically present redundant restriction, an existing full-domain admission receipt may establish no additional effective restriction; no new implication proof search at the Template use. No admission merely because the narrower formal type logically implies the actual restriction. Record exact admission proof/dependency identity. This does not ban ordinary assume inside a proof.

Schematic example:
```mizar
definition
  let x be Real;
  assume x <> 0;
  func inv(x) -> Real equals 1/x;
end;

definition
  let x be non zero Real;
  func inv_nonzero(x) -> Real equals inv(x);
end;
```
The first has an additional effective restriction and is not directly admitted even for let F be func(non zero Real) -> Real. The wrapper must prove inv's applicability on its whole declared domain and all other required typing/definedness obligations once at definition verification. A proof-local verified deffunc/defpred or appropriate ordinary wrapper can also implement a needed explicit structural reduct. No arbitrary repeated implication proof search or proof-driven overload fallback; no new constraint syntax. Retain Algorithm exact signature and pre/postcondition/termination compatibility proofs, which are a different contract rule. Adjust wrapper and impl obligations for storage conversion per §3.4. Evaluate description burden during library migration, not by enlarging the language now.

## 8. Acceptance/rejection controls (design tests, not executed)

| Control | Expected design result |
| --- | --- |
| Already admitted C->B followed by later diamond | Edge interpretation unchanged; ambiguous indirect path rejected. |
| Same-name identity vs exact projection | reconsider preserves value; forgetting constructs B; no arbitrary equality/inequality. |
| Diamond addition/multiplication | Explicit chosen paths; no collapse of distinct operations, including in AST or theorem references. |
| the dependent type vs the parent of value; field named like parent | Unique static role or ambiguity diagnostic; no inhabitation/proof-based fallback. |
| Inherited property not preserved by projection | No invented equality, reject unsupported conversion/edge law. |
| PositivePoint as Point storage, then negative x | Valid if Point's guards hold; source unchanged. PositivePoint storage still needs positive field. |
| Line with colored inputs; Seq/Array/Tuple nested inputs | Target recursively normalized, admitted dependent guards and unchanged other fields. |
| Map keys collide under forgetting | No automatic cross-type transform; library must specify result/failure. |
| ghost var vs var and as expr | Same abstract storage; erasure only; no projection of expr meaning. |
| identity(c) contract and by computation | Exact converted input/result, not equality to c. Failed conversion/proof no fallback. |
| impl equality with pre/post-conversion mismatch | Reject without a full-domain justified correspondence. |
| Set inheritance and from it | Removed; explicit carrier/library definitions instead. |
| LinearMap[V,W] / CoordinateVector[B] / Reordering[A] | Recover declared dependency vector; mismatched K, absent erased provenance, arbitrary inverse expression or ambiguous bound rejected. |
| copies[T](G,n) and fits[T](q) | Ordinary inferred T when operand determines it; otherwise explicit T. No instance equivalence by printed notation. |
| A > B > C, A/C unavailable | Ambiguous absent greatest. |
| assume x is positive then f(x) | No static root change; explicit justified reconsider can change subsequent resolution. |
| inv with additional assume as logical actual | Reject; verified full-domain wrapper accepted. |
| Recursive/representation unavailable; same-type store | No cyclic proof/unsafe erasure; idempotence required on admitted normalized domain. |

## 9. Disposition and handoff

| Review item | Revised direction / remaining validation |
| --- | --- |
| M-1 | §§2–3: separate mathematical view, forgetting and normalized storage; TG aggregate/property/path and operational/representation/contract proofs required. |
| M-4 | §5: general structural reconstruction with full identity, explicit theorem/bound rules; grammar, dependency metadata and migration controls required. |
| m-4 | §6.1: greatest-root criterion and restricted ties. |
| m-5 | §6.2: separation of contexts, frozen resolution and diagnostics; revise previous local-fact examples and seed provenance. |
| m-7 | §7: effective restrictions and wrapper policy. |
| m-11 | §4: remove special set inheritance rather than permit any implicit set projection. |

Revision targets Ch.3 type/representation, Ch.4 declarations, Ch.5 inheritance/constructors/selectors/extensionality, Ch.7 properties/modes, Ch.8 type inference, Ch.10 definition assumptions, Ch.13 forgetful/qua and reflection roles, Ch.14 formulas, Ch.15 reconsider, Ch.16 theorem references, Ch.17 clusters, Ch.18 Template interface, Ch.19 resolution, Ch.20 storage/operational/VC, Ch.21 proof correspondence, Ch.22 diagnostics, Ch.23 Native Binding, Appendix A/B, samples, keyword inventory/glossary and cross-links. Preserve Batch A decisions; no independent proof of reflection or of this new storage interpretation. The exact domain/normalization laws, property compatibility, proof import/substitution, result and call evidence, erasure, and source/grammar correspondence are load-bearing independent review obligations. Do not treat the acceptance table as parser/verifier/runtime results. Do not dispatch implementation or imply that a source-to-TG proof, runtime or native mapping is complete.

All accepted design directions of response Batch B are recorded; proceed to response Batch C (Algorithm and Trust Model), especially any consequences of storage conversion for B3/B5 contract and independent evidence rules. Preserve m-8/m-10 performance and migration evaluation work as appropriate; no mandatory whole-program runtime specialization or performance guarantee. The complete final-decision/authority index and resolution-plan supersession are Batch D (M-6). Combined independent Fable re-review of Batches A–D remains required before merge or Phase 2 normative rewrite. No normative EN/JA/EBNF, implementation, tests, Formal repository, task/ledger/DAG or restart change here.

**Response Batch C supersession (2026-12-10):** [Batch C §5](spec_semantics_phase1_batch_c_algorithm_trust.md#5-template-inference-and-execution-correspondence-m-8-c-q6ab) confirms extension of §5's deterministic type/value Template reconstruction to Algorithm declarations/applications, including omitted complete lists when all actuals are reconstructible, and declaration-side hidden dependencies. Explicit Algorithm declaration actuals, explicit theorem schemas, static binding, exact compatibility and prohibition of arbitrary partial actual lists remain. Batch C also records the downstream §3 normalized-storage correspondence for contracts, checker evidence, call graph and native mappings. No change to Batch B's storage law.
