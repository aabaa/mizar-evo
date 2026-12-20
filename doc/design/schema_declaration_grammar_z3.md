# Schema declaration grammar: investigation and adopted basis

Report tag: **「12/20 第1回・Z3」**. Status: investigation with candidate A adopted
as the basis for the main Parser fix line, per the 2026-12-20 Owner decision
and AA2 review (linked below).
Authority: [Owner Z3 directive on #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7869756352).
No specification, implementation, fixture, formal pin, TCB, axiom, inference rule,
acceptance criterion or coverage status is changed by this document. Implementation,
specification edits and pin migration remain separate work; no merge is authorized.

## Revisions and method

| Input | Fixed revision / root tree |
| --- | --- |
| Formal specification pin | `22d63fd0673b9b00e589ef4c363f67ca350277ec` / `66a834ce653e86ebf4b8a3555feba0e67c6519fb` |
| Latest upstream main checked on 2026-12-20 | `d2d73c48823bb6488324bc766ad1077112ff2cd3` / `69305e7e90faacab2f7cdfc39891f390112b74e2` |

The sibling Formal checkout's [pin record](https://github.com/aabaa/mizar-evo-formal/blob/31c6510735da04d9791e070f4cb0e0a28022b78f/docs/upstream-spec.md)
confirms the first revision. Upstream's main branch API confirmed the second.
Both trees were inspected with `git show`, including English/Japanese Chapters
16, 18, 20, Appendix A and Parser source. This is static evidence, not a parser,
Checker, Core, proof, execution or formal-conformance result. Existing results
stand under NO-RETEST; no Rust, solver or full-suite rerun accompanies this report.

## Formal pin: the inconsistency is real

The pin's [§18.8 examples](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/18.templates.md#L724-L795)
write `FinSeqConcat[T]`, `NatInduction[P]` and `MonotoneStep[P,F]` at declaration.
However, [§18.11](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/18.templates.md#L1214-L1240),
[Chapter 16](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/16.theorems_and_proofs.md#L110-L125)
and [Appendix A.16](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/appendix_a.grammar_summary.md#L727-L735)
put `":"` immediately after the theorem label. Their declaration grammar cannot
derive those headers. Reference-time `template_args` cannot repair that production.

| Question | What the pin establishes, and its limit |
| --- | --- |
| Explicit declaration | Examples consistently demonstrate bracket headers for type/pred/func schemas; the theorem grammar lacks them. This is an unresolved authority conflict, not permission to choose the Parser's behavior. |
| Declaration omission | A headerless ordinary universally quantified value theorem is shown in §18.8. No unambiguous rule defines headerless schemas, their inferred interface or defaults. The grammar's missing header is not such a rule. |
| Binding source | Leading enclosing `let` declarations supply the block context (§18.2.1/6); examples reuse their names. The pin does not provide a complete theorem-header dependency-closure rule. |
| Binding order | Examples suggest written positional correspondence. They do not settle whether all enclosing formals, only listed formals, or dependencies inferred from signatures are exported. In particular, `MonotoneStep[P,F]` has an enclosing `A` used by both signatures but omits it. |
| Reference actuals | §18.9 and §18.11 require a nonempty bracket list for scheme application; Chapter 16's generic reference syntax permits an absent list. §18.2.7's omission inference is explicitly for func/pred applications, not theorem schema citations. No complete omitted-schema-citation rule follows. |

The pin's [scope and inference text](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/18.templates.md#L403-L444)
must therefore not be extrapolated into theorem interface inference from the
thesis, proof search, or the caller's visible declarations. A citation's following
labels (`Base`, `Step`) are proof premises, not additional schema actuals.

## Latest main: specification reconciled, Parser gap remains

Main already includes explicit declaration interfaces. The Chapter 18 change is
[Batch 10, b51b819e](https://github.com/aabaa/mizar-evo/commit/b51b819e1a201f0ab9184dcdb314502b9e294300).
This report does not propose that its rules be retroactively applied to the pin.

| Question | Main's current normative answer |
| --- | --- |
| Declaration syntax | `label_identifier [ theorem_formals ] ":"`, with a nonempty comma-separated identifier list inside brackets. The outer optional production accommodates ordinary theorems; it does not waive schema well-formedness. |
| Required list | Required schematic type/func/pred formals and their required value dependencies are explicitly listed in enclosing declaration order. Include transitive signature, bound, constraint and proof dependencies, including a formal used only in the proof. |
| Omission | An ordinary value-only theorem needs no schema list; remaining ordinary values receive guarded universal closure. A required schema interface cannot be omitted or hidden through inference. `[]` is not the empty-interface spelling. |
| Binding | Header names select existing enclosing formals, never introduce fresh variables. Resolve declaration dependencies there; resolve actuals in caller scope and substitute without capture. Do not re-resolve the stored body under caller imports. Algorithm declaration formals are excluded from theorem schemas. |
| Order and actuals | The dependency-closed declaration order fixes the exposed slots. Each citation supplies every exposed actual in that order and role; the syntax has no named-argument mapping. Neither a shortened list nor deduction from the thesis is admitted. Fixed global declarations are resolved dependencies, not caller-supplied formals. |

These rules come from [§16.2](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/doc/spec/en/16.theorems_and_proofs.md#L121-L138),
[§18.2](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/doc/spec/en/18.templates.md#L64-L125)
and [§18.8](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/doc/spec/en/18.templates.md#L174-L219).
For example, enclosing `A`, then `F:func(A)->A`, then `P:pred(A)` yields
`ClosedUnderCompose[A,F,P]`; citation `[Nat,succ,Even]` pairs those three slots
positionally, subject to actual admission. Supplying `[succ,Even]` cannot silently
recover `A`. Actual typing, independent inhabitation, bounds and logical
signature compatibility remain separate obligations (§18.10).

Main's §18.11 generic `param_name` omission comment must be read with §18.2.7's
role restrictions; it is not a theorem exception. Chapter 16's final open-question
list still mentions reconciling schema grammar. That broad follow-up text does
not negate the explicit declarations now present or establish implementation conformance.

## Appendix, English and Japanese correspondence

| Surface | Formal pin, both languages | Main, both languages |
| --- | --- | --- |
| Chapter 18 §18.8.2 example | `theorem NatInduction[P]:` | Same header |
| Chapter 18 §18.11 | No theorem header list | Optional `theorem_formals`, nonempty identifier list |
| Chapter 16 declaration grammar, including repeated summary | No theorem header list | Same `theorem_formals` production as Chapter 18 |
| Appendix A.16 | No theorem header list | Same `theorem_formals` production |
| Appendix A.18 | References `theorem_item`; scheme application uses actuals | References `theorem_item`; shared Chapter 16 reference grammar supplies actuals |
| Chapter 20 / Appendix A.20 Algorithm header | Optional bracketed `schema_params` identifiers | Optional bracketed `schema_params` identifiers |

The relevant EBNF productions agree between EN and JA at each revision; the pin
defect occurs in both languages. Main's Japanese [§16.2](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/doc/spec/ja/16.theorems_and_proofs.md#L118-L138)
and [§18.8](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/doc/spec/ja/18.templates.md#L174-L219)
also state the closure, declaration-order, existing-binding and explicit-citation
rules. This is parity for the investigated rules, not an audit of every translation.

## Algorithm Template comparison and existing examples

At the pin, [§18.8.4](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/doc/spec/en/18.templates.md#L797-L828)
explicitly says Algorithm bracket headers list schema parameters following the
same convention as schema theorems. Chapter 20 and Appendix A already admit that
header syntactically. This supports A's explicit theorem headers; it does not
supply the pin's missing theorem production or settle its omitted A retroactively.

Main's [§20.1.1](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/doc/spec/en/20.algorithm_and_verification.md#L104-L120)
delegates bracket interfaces/reconstruction to Chapter 18. Algorithms may hide
uniquely reconstructible type/value dependencies and may omit a whole call list
under §18.2.7; schema theorems retain stricter explicit interfaces and citations.
Logical and Algorithm declaration identities remain explicit, with distinct roles.
Sharing bracket syntax does not equate Algorithm calls with logical theorem
instantiation, permit Algorithm formals in theorems, or import the pin's executable
logical-formal policy into main.

| Existing usage | Consequence of adopted A |
| --- | --- |
| Pin/main `NatInduction[P]` declaration and citation | Keep the spelling; separate admitted induction authority and proof obligations remain necessary. |
| Pin `FinSeqConcat[T]`, `PermProduct[T]` | Keep explicit type-slot spelling; actual admission still follows the chosen revision, including differing qua/type rules. |
| Pin `MonotoneStep[P,F]` and earlier `ClosedUnderCompose[F,P]` | On the adopted main fix line, their dependent `A` is explicit: `[A,P,F]` and `[A,F,P]` respectively. Each declaration and citation has three slots instead of two, with a type actual first; see the worked difference below. The pin remains unchanged. |
| Main `IdentityEquality[T]`, `ClosedUnderCompose[A,F,P]` | Already match main's declaration interface rule. |
| Ordinary value-only theorems | Keep headerless syntax and guarded value quantification; do not turn every enclosing value into a bracket slot. |
| Existing `.miz` schema fixtures | Preserve intent and expectations. `StaysSmall[F]` (logical-result widening), `Inhab[T]` (inhabitation), and `PointEmpty[T]` (qua/view bound) have explicit headers. Parser support alone would not establish that their intended later-stage checks ran. |

Fixture examples are in [tests/miz/fail/templates](../../tests/miz/fail/templates/).
Main's Chapter 18 Algorithm illustrations `reverse[T](s : Seq[T])` and
`sort[less](s : Seq[T])` also differ from Chapter 20's `identifier_list`, which
selects surrounding typed `let` bindings. Both translations retain this adjacent
example/grammar discrepancy. Any example correction belongs to a separate Owner
decision; adopted A does not broaden Algorithm parameter syntax.

## Parser correspondence at both revisions

| Path | Static source observation |
| --- | --- |
| Theorem declaration | Pin `parse_theorem_item` at L2876; main at L3025: consume the label and expect `:` immediately. Neither consumes a declaration bracket list. The corresponding lookahead (pin L14707; main L15381) has no header-bracket branch. Token-preserving fallback/recovery must not be counted as a parsed schema declaration. |
| Algorithm declaration | Pin `parse_algorithm_definition_at` at L5429; main at L5569: after the name, a bracket list is parsed as `TemplateLoci`. This preserves declaration identifiers; it does not validate their bindings, dependency closure or semantic roles. |
| Citation | Pin `parse_local_reference_at` at L1601; main at L1637, plus qualified/grouped paths: bracket suffixes are parsed as `TemplateArguments`. This is use-site syntax, not theorem declaration support or evidence of semantic actual/formal correspondence. |

Source: [pin Parser](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/crates/mizar-parser/src/module.rs),
[main Parser](https://github.com/aabaa/mizar-evo/blob/d2d73c48823bb6488324bc766ad1077112ff2cd3/crates/mizar-parser/src/module.rs).
Existing Algorithm unit assertions distinguish `TemplateLoci` from use-site
`TemplateArguments`; they were inspected, not rerun. No diagnostic count, first
runtime stopping phase, or downstream acceptance result is inferred here.

## Adopted A and excluded alternatives

The [Owner adoption](https://github.com/aabaa/mizar-evo/pull/214#issuecomment-7870262831)
and [AA2 confirmation](https://github.com/aabaa/mizar-evo/pull/214#issuecomment-7872038027)
select **A as the adopted basis for the Parser fix line**, resolving the choice
left open in this report at `f1d0485d`. B and C are not adopted.

| Authority / work | Decided rule and boundary |
| --- | --- |
| Main §§16.2, 18.2.7, 18.8 (existing) | The syntax permits an absent `theorem_formals`; if present it is nonempty. At legitimate schema declaration sites in a `definition` block, headers select existing enclosing `let` formals. This does not introduce bindings or authorize schemas at module level, in claim blocks or as proof statements. Ordinary value-only theorems retain headerless guarded universal closure. |
| Main dependency closure (existing, retained by A) | Start with the item's required schematic type/func/pred formals from its signature, bounds, constraints, body and proof, including proof-only uses. Recursively include their required type/func/pred and value dependencies until transitively closed. Expose exactly this required closure in enclosing declaration order; the written header must match that order. Fixed globals are resolved dependencies, not slots; unrelated ambient formals are not exported. Remaining ordinary values receive complete guarded universal closure. |
| Owner addition to A | Reject duplicate names and extra names outside that required closure, even if the extra name is an otherwise eligible enclosing formal. Also reject undeclared names, missing required names and order violations. These are binding/interface checks, not properties of the identifier-list EBNF. |
| Main citation rule (existing, retained by A) | Supply every exposed actual, positionally in declaration order and with its declared role. No partial list, inference from the conclusion, named remapping or Algorithm omission rule applies. Resolve actuals in caller scope and substitute without capture; actual admission and mathematical proof obligations remain separate. |
| Follow-up work (not delivered here) | Record the added duplicate/extra rejection decision in EN/JA specification text separately. Parser lookahead and declaration syntax generation ([#218](https://github.com/aabaa/mizar-evo/pull/218)) must be distinguished from binding/closure validation and later mathematical admission. Neither implementation nor specification edits nor pin backport are part of this document change. |

### Worked difference and explicit exclusions

The [audit's bounded surface difference](https://github.com/aabaa/mizar-evo/pull/214#issuecomment-7871521237)
is bracketed formal names between a
theorem label and `:` at a legitimate schema declaration site under enclosing
`let` bindings, preserving body, proof, existing references and mathematical
meaning. For example, in `definition` with `let P be pred(Nat);`, the label/colon
segment `S:` becomes `S[P]:` for the unchanged body `P(0) implies P(0)`.
This is a syntax illustration, not a claim that the pin defines a valid
headerless schema interface or that a processor/proof checker admitted it.

A also deliberately retains main's dependency-closed interface, rather than
claiming that all pin examples need only punctuation repair:

| Pin example and enclosing declaration order | Adopted main declaration interface | Citation consequence |
| --- | --- | --- |
| `MonotoneStep[P,F]`; `A`, then `P:pred(A,A)`, then `F:func(A)->A` | `MonotoneStep[A,P,F]` | `MonotoneStep[R,f]` becomes `MonotoneStep[T,R,f]` (two actuals to three): the admitted type actual `T` precedes the binary predicate and functor actuals. |
| `ClosedUnderCompose[F,P]`; `A`, then `F:func(A)->A`, then `P:pred(A)` | `ClosedUnderCompose[A,F,P]` | `ClosedUnderCompose[f,Q]` becomes `ClosedUnderCompose[T,f,Q]` (two actuals to three): the admitted type actual `T` precedes the functor and unary predicate actuals. |

In both rows, signatures force the transitive dependency on `A`; the added slot
and corresponding citation type actual are decided consequences of A. The
theorem body, proof, premise references and mathematical obligation are retained;
the exported arity and citation spelling change explicitly. This is not a
meaning-preserving migration claim about the pin's unspecified old interface.

Copying the whole main `theorem_item` production is outside the adopted change
set. The pin's `conditional` versus main's `draft` status alternatives, and their
justification/computation-organization differences, are not spelling repairs.
They remain separate Owner decisions if ever needed. Shared theorem-production
callers do not gain schema legality merely because bracket syntax is recognized;
no blanket extension to ordinary theorems or claim blocks is adopted.

| Candidate | Declaration and omission policy | Assessment |
| --- | --- | --- |
| **A — explicit at declaration (adopted)** | Required schemas list exactly the dependency-closed enclosing formals in declaration order; no list for ordinary value-only theorems. Citations supply the complete ordered actual list. | Retains `NatInduction[P]`, aligns with main's existing rules and Algorithm header notation, and makes exported arity visible. Implementation remains separate. |
| B — explicit list optional, inferred when absent | If absent, compute an item's required dependency closure in enclosing source order; explicit and inferred forms would have to export exactly the same interface. No citation inference implied. | Requires new semantics on main and resolution of proof-only dependencies. Editing a proof or signature can silently change an unlisted exported arity; migration and diagnostics need design. |
| C — no declaration list, implicit block interface | Derive slots from all eligible enclosing declarations in source order and remove bracket headers from examples. Keep explicit actuals at citation. | Resembles the pin's declaration grammar but contradicts its examples and main. Unused ambient formals alter interfaces; must define value closure, role filtering and multi-item blocks. Least suitable. |

If implementation is later authorized, the review matrix should cover: explicit
type/pred/func headers; required dependent values versus universally closed values;
omitted required headers; empty, duplicate, extra, unknown or reordered names; missing
transitive/proof-only dependencies; wrong actual count/role/order; local/qualified/
grouped citations and capture/shadowing; and matched Algorithm/headerless-value
controls. Parser structure/diagnostic checks, binding/interface checks and
later mathematical admission must be reported separately. This is a proposed
future matrix, not new acceptance criteria or coverage credit.
