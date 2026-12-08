# Specification consistency resolution plan (Batch 8)

**Non-normative working decision index — 2026-12-08.** Companion to [the detailed audit record](spec_consistency_audit.md). The inventory is complete for the planned first pass, not a frozen specification or a proof of soundness. Owner review is required. Unless explicitly marked owner-accepted, proposals below remain unapproved. Recorded owner decisions guide the later normative specification amendment; none of this record is an approved implementation task or permission to resume Codex. Preserve the existing owner hold and accepted work. This file and the audit memo can be archived after all dispositions are recorded.

## 1. Summary and scope

Baseline: audit PR #23 head `8e01545143b4ae7b0ec0ae00e57cae172282ddc0`, base `main` at `21698b3fe1e7d51e9404fd0d9d645b2d9e456ff3`. PR #21 and #22 are merged. #23 remains open and mergeable at inspection. Do not merge or rewrite history as part of this audit.

Batches 1–7 recorded 139 findings rows (11 + 10 + 12 + 14 + 12 + 14 + 17 + 17 + 18 + 14) and 72 tracked cross-batch items. These are not 139 confirmed bugs or 72 independent design decisions. Batches 1–4 and 5A contain initial corrections that still require review; 5B onward are findings-only. Preserve the detailed findings, including corrections to earlier interpretations (X19 and X60). Do not automatically mark a finding closed merely because an X item is classified or a textual correction exists.

Assign each X item **one primary next-action track**. Mixed items can have secondary deliverables; the primary classification is a triage decision, not a claim that the other work is unnecessary.

| Track | Primary next action | X items | Count |
|---|---|---|---:|
| D | Owner decision on observable language behavior or a bounded public policy | X02, X14, X18, X20, X21, X24, X25, X26, X27, X28, X29, X33, X36, X37, X39, X42, X43, X44, X51, X52, X56, X57, X60, X67 | 24 |
| F | Formal/semantic validation and precise specification under established decisions | X03, X12, X15, X16, X19, X22, X31, X34, X35, X38, X41, X45, X47, X49, X65 | 15 |
| L | Mathematical standard-library/primitive contract | X04, X30, X46, X55 | 4 |
| I | Implementation, artifact or tooling contract (with observable constraints retained) | X11, X13, X53, X54, X58, X59, X61, X63, X64, X66, X68 | 11 |
| C | Deterministic consistency correction, example or editorial work | X01, X05, X06, X07, X08, X09, X10, X17, X23, X32, X40, X48, X50, X62, X69, X70, X71, X72 | 18 |
| Total | Complete primary partition | X01–X72 | 72 |

The D items form seven discussion packages (P1–P3 owner-accepted; P4–P7 pending). Only genuinely undecided aspects need owner decisions; the rest of their content is correction, formalization or implementation. Do not require approval of a new algorithm for every proof rule or data structure. P7 is a collection of small integration/policy questions, not a redesign of Rust/Cargo. In particular, the 15 F items must not be mistaken for 15 new features.

## 2. Design invariants (do not reopen by default)

- FOL and declarative proofs, mathematical terms/functors and predicates distinct from executable Algorithms; mathematical proofs valid independently of native representability. Type predicates carry all required resolved parameters, selected views and guards.
- Relational Algorithm semantics, immutable mathematical inputs, value semantics, no general promotion, uniqueness or executable mathematical choice. E2 partial correctness of admitted normal returns; E4 normal return on all admitted executions under the precondition; E5 particular admitted return evidence. Existential return is a consequence of totality, not its equivalent.
- Rust-first compiled execution, no revived general MVM interpreter, no source-visible external effects or mutable references. Read/move are physical boundary conventions; representation owner and value-preserving adapters remain. No arbitrary host callbacks. Cargo is package/build basis; feature availability does not change mathematical visibility or choose a different default representation.
- Retain the four ensures forms, guarantee-scoped unsafe, non-propagating source modifiers and transitive dependency recording. Mandatory checks cannot be disabled. Default trusted computation; effective source/TOML check OR; no silent downgrade; independent result proof permitted only for the claim proved. GMP, MPFR, IEEE 754 primitives/interfaces remain in agreed TCB. Target independent UNSAT checking distinct from current trusted SAT re-search.
- Public raw syntax and checked typed expr, contextual reflection, certified restricted meaning interpretation, ordered multi-head Binder and capture-specific C, no val_at/public semantic environment mutation. No new unrestricted evaluator.
- Finite guarded cluster closure with restricted adjective grammar (no synthesized term arguments), item-order activation, separate views, coherent same-root redefinition, no import-order tie-breaker. Indexes accelerate these rules and do not define the language.
- No speculative validation of historical Mizar/MML facts; respect the existing stated Element of {} correspondence until independently checked. Type inhabitation, carrier membership and sethood are distinct.

## 3. Seven discussion packages

Each entry gives the minimum questions to settle and a suggested direction for discussion. The suggestions are not approved decisions. Do not enlarge scope unless an existing feature requires it.

### P1 — Types, inheritance views and inference
Primary D: X14, X20. Related F: X03, X12, X15, X16, X19, X45, X65. Related C: X01, X10, X70.

**Owner decision accepted (2026-12-08): both P1 proposals approved.** This records the agreed design direction; the normative EN/JA amendments and formal/implementation validation are pending. X14 and X20 are decision-resolved, not implementation-closed.

#### P1-1 (X14): Local contradiction versus type resolution

- Retain classical first-order logic, including ordinary proof by contradiction and implication introduction in a contradictory local context. An authenticated contradiction from scoped assumptions and accepted cluster facts is permitted in that context and can be used in logical proof checking.
- Type inference remains a restricted automatic inference mechanism: apply the existing accepted type, inheritance and finite guarded cluster rules. Do not use the principle of explosion to generate arbitrary type facts, conversions, overload candidates or registrations. A local contradiction does not itself cause the former unconditional fatal cluster diagnostic.
- If incompatible local attributes make multiple ordinary roots applicable, apply the ordinary selection and ambiguity rules; do not select an arbitrary root or suppress a required typing obligation. When a usable unambiguous type cannot be established, report the relevant type/resolution error. Contradiction is not a bypass of syntactic, scope or typing admission.
- Reject a registration whose required correctness proof is not accepted. Distinguish a genuine inconsistency of the admitted global mathematical context (serious diagnostic, requiring actual evidence) from inconsistent local assumptions. Opposite consequents under guards, without evidence that those guards can hold together, do not establish global inconsistency. No new syntax or nonclassical object logic.

#### P1-2 (X20): Viability versus specificity

- Separate actual-argument viability, specificity among viable ordinary roots, and same-root refinement join. The implicit conversion relation with its unique-path requirement is not assumed transitive.
- For implicit structural conversion, require an unambiguous resolved inheritance path and established target type conditions, including dependent arguments and attributes on the selected view. Multiple paths require explicit disambiguation via existing `qua` qualification. Retain distinct reduct identities and do not move facts between unrelated views.
- Compare normalized declared signatures, using accepted type/cluster guarantees and the corresponding resolved views. For the same resolved radix, actual type arguments and view, compare attribute closures by inclusion. For distinct structures, compare only where an established inheritance/view correspondence and target guards justify the comparison. Otherwise treat the candidates as incomparable. Ranking is not based on incidental call-site facts, inheritance distance, import order or arbitrary FOL proof search.
- Select the unique most-specific ordinary root under the existing allowed tie rules; incomparable or equally specific distinct maximal roots remain ambiguous. Apply the existing coherent same-root refinement join only after selecting the root, subject to all refinement applicability and acceptance conditions. For the diamond D→B→A and D→C→A, a D argument cannot be implicitly passed to A; viable B and C overloads are ambiguous if incomparable. `d qua B` and `d qua C` provide explicit view choice.
- Treat the registration subsumption DAG and cluster index solely as acceleration of these language rules. Optimized selection and closure must agree with the reference semantics.

#### Remaining validation and correction

Existing type/inhabitation/sethood and comprehension correctness rules should be formalized, not strengthened indiscriminately. In particular, the stated Element of {} correspondence prevents inferring empty Element type from empty carrier. Empty Binder domain still has no members. Confirm exact mathematical correspondence (X19/X45) before settling bounded Templates. Do not introduce arbitrary new type syntax to solve a formalization gap.

Acceptance: scope-aware type guards and reduct identities; rejection or admissibility of explicit diamond cases; no leakage between additive/multiplicative views; legitimate local contradiction proof plus genuine conflict reject control; finite cluster closure preserving existing prefix constraints; reference enumeration agrees with optimized index/DAG. The exact path-aware ranking relation, guard entailment, proof of ordering properties, local-context closure and diagnostic details require F/I review. Do not infer a globally transitive specificity preorder merely from approved separation. Reconcile Chapters 3, 5, 8, 13, 16–19, 22–23 and Appendix A/B at the coordinated correction pass.

### P2 — Templates and reference/header syntax
Primary D: X18, X21. Related F: X19, X22; C: X17, X23, X69; dependencies P1, P3/P4 contract signatures.

**Owner decision accepted (2026-12-08): all three P2 proposals approved.** This records the agreed design direction; the normative EN/JA amendments and formal/implementation validation are pending. X18 and X21 are decision-resolved as to the three proposals below, not implementation-closed. Remaining syntax details and formal obligations are identified separately.

#### P2-1 (X18): Explicit theorem template parameter lists

- Declare template parameters using the existing leading `let` declarations of a `definition` block. A parameterized theorem explicitly lists its formal parameters after the label, as in `theorem ClosedUnderCompose[A,F,P]:`. The ordinary non-parameterized theorem form `theorem Label:` remains available.
- The explicit list follows the declaration order of the formal parameters. It includes all required dependencies, including earlier formals on which a listed formal's type, signature or applicable constraints depend. It need not include unrelated block parameters. An omitted parameter must genuinely be independent of the admitted theorem instance; no free schema parameter, required guard or dependency may escape its declared scope.
- The list is an explicit public interface, not a list that the elaborator silently changes when a proof body is edited. Check dependency closure and admission; do not repair an invalid header by silently inserting, reordering or dropping formals.
- The use-site form remains `by Label[actuals]`, with actuals in the declared formal-list order. Theorem schema actuals are explicit; do not introduce inference of omitted schema actuals by this decision. Prefer ordinary universally quantified theorems when only mathematical value generalization is needed.
- Preserve the distinct roles of type, value, logical functor/predicate and Algorithm formals. Algorithm formals remain Algorithm-only under §18.8.4; the theorem-header change does not make Algorithms mathematical symbols or introduce runtime callables.

Illustration (schematic, not verified source):
```mizar
definition
  let A be type;
  let F be func(A) -> A;
  let P be pred(A);
  theorem ClosedUnderCompose[A,F,P]:
    (for x being A st P(x) holds P(F(x)))
    implies
    for x being A st P(x) holds P(F(F(x)))
  proof
    ...
  end;
end;
```
A citation such as `by ClosedUnderCompose[Nat, Succ, EvenPred];` presupposes actual admitted logical declarations with the required signatures and guards. The names are illustrative, not claims about library availability.

#### P2-2 (X21): Separate instantiation, viability, ranking and proof admission

- Retain the existing restricted omitted-type-actual inference for func/pred templates: mode-unfolded declared argument types, unique inference, no search through widened types or cluster closure, and no inferred explicit qua view. Ambiguous inference requires explicit actuals under the existing rule. Algorithm actuals are always explicit.
- Determine the formal/actual correspondence and expand the template candidate signatures; check structural and statically decidable type/signature applicability, including the resolved inheritance view and the existing bound/inference distinctions. Distinguish a statically inapplicable candidate from an unproved arbitrary logical obligation. A name or type hierarchy alone is not evidence of a required semantic guard.
- Rank viable candidates by the P1 specificity decision and preserve the existing non-template priority only in its specified equal-specificity case. Ordinary overload roots compete; coherent refinements are joined under their own accepted rules. No new ranking by proof-search success, cost, or arbitrary logical constraint strength.
- For the selected instance, establish all applicable inhabitation, explicit constraints, domain/definedness, logical-symbol signature/domain compatibility, Algorithm formal/actual contract implications and other required admission conditions, under the active trust policy. Preserve dependency and evidence identities, including erased logical parameters and forwarded formals. Never publish an admitted instance based on an unresolved obligation.
- Failure, incompleteness or timeout of a proof obligation for the selected instance is a verification failure, not a reason to fall back to a less-specific overload or infer different actuals. Do not make overload resolution depend on ATP search success. This does not prevent ordinary candidate rejection for a statically established type or signature mismatch. Precisely distinguish the decidable applicability checks from proof admission when reconciling Chapters 18–19.
- Retain the approved relational Algorithm contract matching rules: explicit actual declaration identity, exact declared input/result types with aligned binders, formal precondition implies actual precondition, formal precondition plus actual postcondition imply formal postcondition, and a terminating actual for a terminating formal. Preserve trust dependencies and no mathematical promotion.

#### P2-3 (X18): Mode bounds

- Permit a Mode as a bounded-type-parameter bound where normalization establishes the corresponding structural bound, resolved inheritance view, dependent arguments and required attributes; for example `let T be type extends Group;` or `let T be type extends VectorSpace[K];`, subject to the actual accepted declarations.
- Align `bound_type` with this intended surface syntax in the later grammar revision. Do not interpret this approval as unrestricted bounds over arbitrary type expressions with no corresponding structural view. Preserve the P1 rule for unambiguous implicit paths and explicit qua disambiguation.
- Inhabitation and sethood obligations concern the actual domain represented by the bounded parameter, not merely the existence of a structure object or the spelling of a Mode. The existing stated Element of {} correspondence and the distinction between empty carrier membership and type inhabitation require the X19/X45 formal check. No new existence axiom or claim of certified library semantics is made here.

#### Remaining validation and correction

Reconcile Chapters 3, 12, 16, 18–20 and Appendix A, including the declaration grammar, reference/formal-list correspondence, dependency closure and the previously inconsistent theorem examples. Exact treatment of restricted qua_arg, its zero-step identifier alternative, parenthesized type expressions, and the formal-list/header syntax in other declaration kinds remains to be checked against the approved principles; this decision does not independently extend those grammars. The exact classification of static bound applicability versus required proof, especially for inferred versus explicitly supplied type actuals, must preserve the prior inference restriction and no-fallback rule. Do not widen inference or make ATP a ranking oracle.

Domain/definedness for logical func/pred actuals, dependent substitution, contract variance, bounded-domain encoding and exact proof/evidence admission remain F items X19/X22 (and related X15/X16/X45). Check the prior corpus against the approved header rule; migrate obsolete examples/tests through reviewed contracts, not by treating their current presence as proof of parser admission. No new higher-order type system.

Acceptance: explicit dependency-closed theorem interface in declaration order, correct ordinary and schema citations, rejected missing/reordered/dependency-omitting lists, valid and invalid normalized Mode bounds with selected views, declared-only inference and explicit Algorithm actuals, statically inapplicable candidate versus failed selected obligation, no proof-failure fallback and no automatic promotion. Validate by citation and executable template calls independently; no tests executed here.

### P3 — Algorithm surface and operational semantics
Primary D: X24, X25, X26, X28, X29. Related F: X31, X34, X35; L: X30, X55; P4/P5/P6 downstream.

**Owner decision accepted (2026-12-08): all P3 proposals approved, including the revised Boolean-condition and declaration-time type capture proposals.** The earlier partial agreement is superseded by this final agreement. X24, X25, X26, X28 and X29 are decision-resolved; normative EN/JA amendments and formal/implementation validation remain pending. No implementation dispatch is authorized.

#### Accepted subdecisions

- X24: remove void Algorithm declarations; mandatory result type and value-bearing return on every normal exit. No bare return, implicit normal fallthrough, standalone discard call statement, or new Unit requirement. Keep partial divergence, explicit fail, Option/Result and one packed return value. Existing bounded void-claim implementation/test route is a migration target; coordinate with P4 before deciding Snapshot/Claim. Do not erase an evaluated call whose failure or divergence affects observation.
- X25 (evaluation order): executable operands and actual arguments are evaluated left to right, once per occurrence; independent relational calls are not identified merely by equal inputs. Short circuit not/and/or/implies as applicable: & evaluates RHS only after true LHS, or only after false LHS, implies only after true LHS; iff evaluates both in order. Failure/incomplete/divergence has no normal continuation. Guarded proof obligations follow actual evaluation paths. Optimizations preserve admitted observable semantics, not blindly eliminate repeated calls. Boolean/formula context rules are specified in the accepted refinements below.
- X26 (initialization): require initializers for var/const declarations, including ghost bindings in principle (P4 governs ghost admission). No typed or untyped uninitialized declaration. Multiple declarations initialize left to right with preceding bindings in scope. Existing tuple destructuring evaluates the RHS once and updates distinct targets simultaneously. Maintain immutable parameters and stable declared types; dependent argument capture follows the accepted rule below.
- X28: strict mathematical Nat/Integer range endpoints, positive Nat step (default 1), evaluated once left to right before entry. Inclusive ascending/descending arithmetic progression, empty reversed range, stop before crossing endpoint even if step misses endpoint. Loop variable immutable and loop-local; Nat when both endpoint types are Nat, otherwise Integer; fixed-width values require explicit conversion if needed. No out-of-range final index binding, no requirement to materialize the finite index sequence, no explicit decreasing annotation for the finite iteration domain alone. Body/call totality remains independent.
- X29: frozen set iteration domain; arbitrary permitted order; processed is a loop-local automatically maintained ghost set of completed/advanced elements, initially empty. Add current element on normal body completion or continue before the next iteration/invariant check. Do not add on break/return/fail; no exhaustion fact on those exits. Upon actual exhaustion the internal equality V = S0 can discharge facts projected to the outer scope, but the binding V does not escape. Keep finite-sequence zero-origin positional order/duplicates and no processed extension to sequences. Exact break/invariant obligations coordinated with P4.

#### Accepted refinements (final owner agreement)

**X25 — Boolean values and executable logical conditions.**

- In executable conditions, including if and while, admit both formulas with an executable interpretation and terms of type Boolean. A Boolean condition tests the actual normally returned value for equality with true; it is not a proposition that is true merely because it is a well-typed term. Evaluate the term once per occurrence. Failure, divergence and incomplete evaluation are not Boolean values.
- Boolean-valued terms may also serve as operands of executable logical connectives, e.g. `if is_even(n) & n > 10 do ... end;` and `while not is_finished(state) do ... end;`. Apply the accepted left-to-right and short-circuit rules. No mandatory explicit `= true` and no general truthiness conversion for arbitrary types.
- Keep ordinary mathematical formulas and Boolean-valued terms distinct in theorem/proof/specification contexts; the executable condition rule does not extend ordinary mathematical formula grammar indiscriminately. In an executable initializer, assignment or return with expected type Boolean, an admitted executable formula may produce its Boolean truth value. An expected expr of Boolean instead invokes the established reflection rules, not the truth-value computation rule. Preserve ordinary Boolean terms and syntax-valued terms in their respective roles.
- Resolve predicate versus Boolean-term interpretations under the contextual grammar and existing overload/ambiguity principles. If both interpretations remain viable and cannot be unambiguously resolved under the specified rules, reject ambiguity rather than silently choosing based on evaluation or proof-search success. Exact grammar and elaboration details are deferred to the coordinated correction and P5; no claim of implemented admission. The accepted semantics do not provide automatic evaluation of unrestricted mathematical formulas, arbitrary quantification, ghost operations or unadmitted primitives.

**X26 — Stable dependent declaration types by implicit declaration-time capture.**

- Permit a binding's declared or inferred type to depend on mutable variables. Freeze their relevant mathematical values when that binding is declared, including transitive dependencies needed to establish its type. The binding's declaration type retains those captured values throughout its lifetime. This is implicit immutable value capture, not dynamic retyping.
- Example (schematic): `var S := S0; var x := a as Element of S;` fixes x's type using the value of S at x's declaration. A subsequent `S := S \\ {a};` does not change x's type. It has the same capture intent as introducing an explicit `const InitialS := S;` and using `Element of InitialS` in x's declaration.
- Later assignments to x must satisfy its fixed declared type, including the captured dependencies. Newly evaluated ordinary terms, formulas and newly elaborated type expressions referring to S use the current S unless they explicitly refer to a captured value. For example, `assert x is Element of S;` after S is updated requires proof in the current state; it does not follow solely from x's fixed type. Apply the stated Element-of semantics rather than assuming membership in an empty carrier.
- Capture is a mathematical value-semantics operation, not a requirement for physical deep copying or general executable evaluation of type expressions. Proof-only data can be erased subject to the established noninterference and correspondence rules; runtime-relevant values remain available through admitted immutable sharing, ownership or other value-preserving representations. Preserve declaration order, pre-state RHS evaluation and simultaneous tuple assignment. Do not confuse declaration-time type capture with source Snapshot/Claim or Reflection capture.
- The formal state/version correspondence, type elaboration timing, scope/lifetime, dependent fields, inferred types, write-frame conditions, representation requirements and ghost erasure must be reconciled with X35 and P4/P5. No new public capture syntax or dynamic-type mechanism is introduced.

Acceptance: small-step/outcome examples for nested calls and short circuit, initialization and branch merge, writes and stable dependent types, zero/one/multiple iterations, range overshoot, processed and all early exits, and failure/normal return. Source grammar, mathematical semantics and library index types must agree. Implementation of CFG/SSA is not a language choice. No specification or implementation changes in this record.

### P4 — Verification, normal return, recursion and proof-only state
Primary D: X27, X33, X36, X37, X39. Related F: X31, X34, X35, X38, X22; depends on P3; coordinates P5/P6.

- **Optional validation vs E4.** Suggested: E4 covers admitted abstract Algorithm execution including mandatory return checks; optional runtime certification is a separate observation layer that may reject/incomplete without refuting E4. Confirm this interpretation and which published output guarantee an enabled validation profile offers. Alternative requiring completeness of optional checkers changes their existing purpose and must be explicit. Static proved Q remains proved. No change to independent computation check option.
- **Termination rules.** Decide whether multiple decreasing clauses are disallowed or combined into one lexicographic measure; prefer one explicitly typed Nat/lexicographic tuple, compared at the specified actual continuation/recursive invocation points. Clarify guard-false final step and no spurious out-of-domain state. Define admissible mutual recursion group (common ranking or justified compatible rankings), partial/terminating/unsafe combinations, contract use at smaller inputs and checker/template dependency closure. Suggest conservatively reject unsupported combinations rather than invent new recursive proof syntax.
- **Ghost.** Decide admissible erased operations: prefer proof-only typed/defined expressions and justified total ghost computations, never rely on a nonreturning computation's hypothetical postcondition. Require preservation of ordinary runtime observations, no ghost flow into runtime sinks, including control/return/checks. Exact simulation/VC obligations belong to Formal; no new ghost executor or unrestricted mathematical choice at runtime.
- **Snapshot/Claim.** Decide supported scope deliberately. Suggest retain the smallest useful, well-defined snapshot use (e.g. proven single-visit/dominating points with initialized captures) and defer or restrict general multi-visit claims if not needed; alternatively formalize claims over explicitly correlated invocation/visits. Never derive reachability from a vacuous universal claim. Determine how a claim's label and dependencies escape, if permitted, and consequences of void removal. Do not remove existing functionality without owner choice.

Acceptance: E2/E4 theorem statement and separate universal totality, four ensures modes, a rejecting optional checker, nonreturning alternatives, continue/early exits and lexicographic SCC cases, ghost noninterference and a repeated/unreachable snapshot. Establish a single outcome-aware VC scheme; no full operational semantics for physical Rust resources in the source language.

### P5 — Reflection, Binder and public syntax
Primary D: X42, X43, X44. Related F: X16, X41, X45, X47, X49; L: X46; C: X32, X48; depends on P1–P4.

- **Reflection elaboration.** Freeze R1/R2/R3 expected-type and syntax-valued argument priority, nested expr and no-expected-type behavior, contextual labels/thesis, how to treat executable syntax-producing calls in a Binder/opaque body without a concrete value. Suggested: preserve explicit context-sensitive reflection; reject unsupported ambiguous cases rather than introduce general quotation or implicitly evaluate symbolic bound values.
- **Identity and environment.** Choose the observable structural key (resolved declaration/instance, ordered children and UID rules) separately from proof/context sidecars and capture-specific C; do not make all ambient assumptions part of structural equality or equate structural equality with alpha-equivalence. Specify full input/context for proof and cache admission. For mutable locals, choose the source meaning of a reflected variable versus a captured value (declaration UID plus compatible state/version correspondence or explicit value construction); no retroactive proof fact across assignments and no public environment mutation.
- **Meaning admissibility.** Settle semantic FV versus typing/formation dependencies, compatible valuation/Adm/KΓ/InputOK, all relevant Binder inputs including empty domains, and guard/occurrence correspondence on imported facts. The actual public raw encoding, restricted meaning fragment, T1–T8 soundness and exact multi-head substitution are F/L/I work under these decisions. Preserve the user's metatheory use case; invalid raw syntax is data, not logical truth.

Acceptance: R1/R2/R3 cases, equal denotations with different syntax, alpha-renamed binders, two C contexts with same Var UID, nested/empty multi-head Binder reconstruction, typed-vs-raw traversal and state version tests; independently justify typed admission, meaning conversion and substitution without self-evaluation or promotion.

### P6 — Trust, execution evidence and proof acceptance
Primary D: X51, X52, X57. Related F: X34, X35, X47; I: X11, X53, X61, X64; C: X07, X50, X62. Depends on P3–P5; coordinate P4 X33.

- **E5 claim.** Suggested: independent evidence establishes an admitted abstract execution/result, not forensic attestation of an untrusted physical Rust process. Trusted default may report observed compiled execution under its stated trust basis. Do not infer a physical trace from a valid witness of another allowed result or E4 from a witness.
- **Coverage.** Distinguish independent proof of a mathematical proposition, complete attached ensures clause(s), E5/transition evidence, and data-only execution. Suggested: each attached clause must be justified in full; require every clause if claiming the conjunction. Permit direct proof of a separate proposition without claiming producer return. A checker of Q is not automatically a checker of reachability or exact child transition. Confirm eligible claim granularity and independent acceptance closure; avoid circular contract proof. Exact transition/frame/call/return evidence rules must be developed under these choices before a producer, not a full duplicate interpreter.
- **Effective policy.** Preserve source/TOML true OR and default/strict distinctions already decided. Specify applicable package/workspace/closure settings and checked-relative derivations vs unresolved logical premises; actual evidence and trust mode per guarantee. Decide exact policy of import/release rejection and public reporting, not a new set of proof modifiers or implicit downgrade. Independent proof of data facts need not trust the generator's mathematical result relation. Native representation/safety/effect/isolation and source translation remain separate trust obligations.
- SAT current/target correction X50 is already decided in direction; do not reopen format choice as language design. LRAT, trace format, proof compression, runner IPC, resource accounting, provenance hashes, and implementation of proof dependency reporting are I/F work. Maintain the existing TCB primitives and no blanket standard-library trust.

Acceptance: valid and mutated exact state transitions, missing child/mandatory check, two permitted results, false checker and partial evidence, computed or assumed premise in otherwise checked conclusion, source/package/workspace OR and no fallback, data-only producer direct proof, native boundary invalid-domain cases. Formal/Kernel acceptance review precedes implementation.

### P7 — Limited integration and public tooling choices
Primary D: X02, X56, X60, X67. Related I: X13, X53, X54, X58, X59, X63, X64, X66, X68; L: X04, X30, X46, X55. Resolve identity conventions needed by P1–P6 early; remaining tooling choices can follow.

- Cargo alias/root resolution and collision/relative import behavior: choose minimal explicit binding that preserves package/version/source identity, no fixed namespace taxonomy or Mizar registry. Restrict Mizar package naming where necessary without imposing it on arbitrary Rust dependencies. Native features do not make mathematical declarations visible.
- Executable basic operations vs prohibition of direct mathematical Native Binding: define the admitted identity-based primitive route (suggest keep a small explicit language/standard-library primitive set, ordinary Algorithm/native contracts for other operations). Confirm static Template actuals, bounded generic export and adapter-only interface, reject unsupported signatures. Keep read/move, value semantics and no host callback already decided.
- Annotation policy: confirm `@suppress` scope/meaning (grammar already present; no suppression of trust dependencies, release errors or proof authority); `@eval` actual concrete diagnostic vs abstract/type-only context and unsupported @resolve reference. Avoid a new annotation system.
- SemVer: choose whether current strict computational-equivalence requirement for PATCH is intentionally retained, or a contract-based compatibility rule is sufficient for callers (including observable failure, checked/unsafe guarantees and Rust API changes). Explicitly resolve directional requires/ensures precedence. This is a release-tool policy, not a reason to require proof of program equivalence for every compile. Distinguish canonical artifact serialization from identical witnesses/results, with relational computations and resource-dependent search.

Acceptance: unambiguous alias/version resolution, native feature vs mathematical import controls, fixed primitive/adapter admission, annotation diagnostic not authority, and coherent API classification. No new dedicated resolver, registry, scheduler, backend or effects feature.

## 4. Non-decision tracks and concrete deliverables

### F — Formal/semantic validation (15 primary items)
- X03/X12/X15/X16/X19/X45/X65: type/guard/view and sethood/inhabitation/comprehension/finite closure; use exact established library semantics and formal model, not proof by analogy with classical Mizar.
- X22/X31/X34/X35/X38: typed contract substitution, universal normal-return/partial result relations, outcome-aware VC calculus, ghost projection and recursive proof conditions. Do not treat missing formalization as a request for extra source syntax.
- X41/X47/X49: multi-head T4, certified raw/typed meaning and matching, capture-safe reconstruction and T1–T8. Explicitly assess the existing independent mizar-evo-formal model and identify deltas; no such validation has been performed here.
- These are proof obligations, precise formal statements and reject controls; do not make completion of a fully mechanized proof of the entire Rust implementation a prerequisite for every unrelated development task. Review which formal obligations are load-bearing for acceptance and gate the affected implementation only.

### L — Library and primitive contracts (4 primary items)
- X04/X55: exact numeric domains, bounds, overflow, float logical equality versus numeric comparison, exceptional values/rounding, String/Byte/scalar/slice operations, exact representations and appropriate trust interface.
- X30/X46: collection/tuple/sequence contracts, index origin/empty constructors/packing, pinned MML correspondence and explicit transport; preserve canonical zero-origin sequence and no invented library identifiers.
- Stage by actual first-release use cases and dependency ownership (Shared Foundation, Std, MML). Source-language guarantees (e.g. no silent wrap of exact Integer, value semantics) remain normative; individual APIs, numeric conversions and data structure implementations are library contracts. No blanket new runtime or exhaustive standard library prerequisite.

### I — Implementation and tooling contracts (11 primary items)
- X11/X13/X63/X64: identity/import and Cargo graph/staging/metadata, artifact/witness schema and policy-aware publication. Resolve P7/public semantics before implementing. Preserve distinct proof, executable and native caches; no source hash as logical authority.
- X53/X54/X58/X59: native adapter law/validation, safety/effect/lifetime, exact resource/failure boundaries, computation runner/cache/reproducibility. Record the required behavior and evidence, not a particular copying/GC/IPC/trace encoding algorithm.
- X61/X66/X68: ATP/diagnostic premise authority and safe tooling, citation/import edits with semantic verification and transactional failure handling; documentation producer/identity/visibility/anchor/HTML contracts. Preserve established CommonMark and direct-By provenance rules. Do not turn implementation detail into a language feature. Use no new producer/schema until reviewed contracts are ready.
- Reconcile already planned TRUST-01–07, CARGO-01–07, RELALG-01–05, AST families and held/obsolete MVM/VC/Proof/Artifact contracts against final decisions. Identify completed, unaffected, superseded and blocked tasks; preserve accepted work. Update todo.md/actual ledger/DAG later, not by this document. Do not create duplicate tasks just because an X entry exists.

### C — Existing-rule corrections and editorial work (18 primary items)
- X01/X10/X17/X32/X48/X69/X70: grammar/context/name consistency, Chapter 2/3/8/12/13–21 and A/B. Use an authoritative complete grammar after decisions, chapter excerpts referring to shared rules. Proposal: maintain Appendix A (or a single extracted grammar source used to generate it) as complete grammar, chapter-local explanatory excerpts with explicit references; don't copy stale A over newer rules. No parser generator change required. Verify contextual acceptance, not only equality of strings.
- X06/X07/X50/X62: retired MVM/extractor/promoted function/Pick/general uniqueness references, current vs target SAT, diagnostic terminology. Correct actual obsolete claims, not every occurrence of a legacy word or legitimate internal evidence replay. Keep trace/certificate checking, not the retired interpreter. Fix false/incomplete/unknown distinctions. 
- X05/X23/X40/X72: repair examples/VC summaries once their authority is settled. Require verified example label only for an actual verified example, with pinned library/context and toolchain; illustrative and rejected examples have explicit status. Do not force every mathematical sketch into an executable corpus.
- X08/X09/X71: verify or remove unsupported historical/compatibility claims; user-first chapter ordering and glossary, indices, headings/links, spelling/term conventions. Keep chapter numbering/grammar units; lead with purpose, minimal example and meaning, then normative rules, grammar and implementation/open notes. Add a short Getting Started after pilot chapters, not a second full specification. Existing parser/algorithm/ATP implementation details belong in architecture where not part of observable behavior.

## 5. Sequence and review gates (proposed)

1. **Freeze audit record and decide minimum remaining public semantics.** Discuss P1 → P2 → P3 → P4 → P5 → P6, with namespace identity portion of P7 early and remaining integration policy afterwards. These are dependencies, not seven mandatory sequential sessions or a dispatch DAG. If a decision is already established, cite it and skip discussion. Record only actual owner decisions; revisit dependent contracts once. In particular, P3 void/return and evaluation decisions precede changes to Hoare, AST or Native export grammar. P4 optional validation and P6 evidence decisions must agree.
2. **Write short semantic decision notes and authoritative rules, then perform one coordinated bilingual correction.** Fix already-decided drift in the same revision pass as affected semantic rules. Prefer removing obsolete parallel descriptions and sharing normative rules, retaining examples and current numbering. For complex type/VC/AST/evidence sections have F work define and validate the intended rules in conjunction with the independent formal project before claiming soundness. Do not require new language syntax to close every formal question.
3. **Pilot user-first rewrite of Ch.3, Ch.16 and Ch.20.** Preserve normative content and contextual grammar; do not replace rigor with informal analogies. Establish terminology (Mode, Attribute, Cluster, mathematical functor/predicate vs Algorithm, proof/thesis, Template, contract/ghost/unsafe/expr). Apply to all chapters in one coordinated pass, add minimal Getting Started and improve appendix/glossary. Avoid rewriting a section twice: combine correction with its editorial revision once decisions and authority are ready.
4. **Verification of the corrected specification.** Normalize and compare complete grammar and chapter excerpts, EN/JA parity and keyword/contextual sets; lint internal and cross-file links. Use actual positive/reject-first parser and verifier corpus when implementation supports the new rules, mark not-yet-supported examples explicitly. Check representative mathematical and executable examples with correct library imports, policy and representation. Independently review sensitive semantics with Opus/Formal; no assertion that full mathematical soundness is already proved. Review existing #23 edits too, not only the new decision notes.
5. **Implementation-contract reconciliation and controlled restart.** After owner approval, compare actual latest main, specification/architecture, todo.md, task contracts, ledger and dependency graph. Retain completed valid work; retire stale promotion/MVM-specific tasks rather than revive them. Reuse held producers where compatible. Register approved replacement contracts and real dependencies; prioritize common authority (parser/resolver, typed Core/VC, Kernel evidence acceptance) before Rust trace producer and consumer tooling. Owner decides dispatch scope; no all-or-nothing requirement to implement documentation and optional tooling before unrelated work can resume. No change to holds now.

### Minimum handoff criteria

- Decision notes resolve actual observable behavior and unambiguously mark remaining deferred/unsupported cases; all X items get a disposition with link to authority or reviewed task/contract, not just a new label.
- Canonical grammar and prose agree; distinguish complete syntax and contextual semantic admission. Day-one supported examples have actual evidence; other examples explicitly schematic/unimplemented/rejected. No stale current MVM or mathematical Algorithm function symbol.
- High-risk formal rules and evidence boundaries receive independent review; all checked claims state assumptions and remaining trust. Regression contracts include rejection cases, not just success examples.
- Affected implementation contracts and dependencies reconciled against frozen authority; explicitly distinguish target design from current capability. Owner authorizes restart. No release or soundness completion claim from this audit.

## 6. Coverage and final cross-check

Full primary X coverage checked programmatically: 72/72, no duplicates or omissions; D packages cover 24/24 primary D items exactly once. The mapping is a planning classification, not verified closure of 139 findings. Preserve batch records as evidence and link individual dispositions during correction. B1–B4/5A corrected text must be reviewed for accidental design additions; B5B–B7 findings remain pending unless independently resolved.

| Check | Result | Limit |
|---|---|---|
| Spec file pairs | 31/31 inspected at pinned head (index, 24 chapters, five appendices, samples) | Targeted textual checks, not full bilingual semantic translation verification |
| Fenced EBNF | 140/140 EN/JA blocks match after comment/whitespace normalization | No parser or equivalence proof |
| A vs chapter-local grammar | B7: 428/482 matching RHS pairs; 54 textual differences | Includes aliases and equivalent forms; not 54 defects |
| Same-file Markdown anchors | 9 candidate mismatches checked against actual headings: EN Ch.8, Ch.12, Ch.16 (2), App.E; JA Ch.10, Ch.20 (2), App.E | Simplified heading slug test, not full GitHub rendering/link lint |
| Legacy text | Remaining MVM/manifest/old symbol references in Ch.12 JA, Ch.13 C both langs, Ch.20 design links/extractor, Ch.21–22, App.C/D; B6/B7 list other known drift | Keyword scan includes legitimate historical/rejection uses; do not indiscriminately delete |
| Prior PRs | #21/#22 merged; #23 still open and mergeable at inspection, base main unchanged from B7 | No merge/rebase performed |

Explicit remaining same-file anchor targets: EN `8-type-inference-and-conversion`, `128-example`, `1652-grouped-citation`, `1653-bulk-citation`, `e2-statement-and-item-annotations`; JA `1033-非再帰の定義レイヤー`, `2025-ast-パターン-マッチ-match`, `20134-再帰的アルゴリズムのエンコーディング`, `e2-ステートメントと項目の注釈`. Verify rendering after editing. Full cross-file anchor and source implementation conformance tests still pending. The scan confirms Ch.13 EN and JA contain the obsolete logical-function-symbol sentence; JA Ch.12 still mentions MVM evaluation while EN uses compiled execution. Record under X06/X71 rather than new X IDs.

No external library or legacy Mizar verification, local parser/build/proof/runtime test, formal repository review, or independent soundness certification performed. No new implementation work or task/ledger/dependency change. No specification text changed in Batch 8. Proposed defaults in section 3 remain subject to owner review except where explicitly marked owner-accepted. The classification/sequence remains a working plan.
