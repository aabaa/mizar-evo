# Preserving quantified uniqueness during local proof replay

[Owner R4](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7841489211) · [Formal #121](https://github.com/aabaa/mizar-evo-formal/pull/121) · Design for review only

The shared failure is **opening the uniqueness goal before comparing it with an available whole formula**.
All three expanded theorems and all three explicit definition blocks reach equality with the law still available.
Their first guard comparison fails on binder identity, even though both complete guards are still present.
The smaller projection example loses its existential guards earlier. A direct citation of the private predicate has a separate limitation.

## Reproduction boundary

Use [Formal's replay](https://github.com/aabaa/mizar-evo-formal/blob/33c2a71ebaf357dbef4752ec4000f3029302f7f6/tests/parsing/subsettrans/comparison/individual-lemmas.sh)
via `bash tests/parsing/subsettrans/proof-checks.sh --pilot-individual-lemmas` at that revision.
Set `UPSTREAM` to a checkout containing [D3](https://github.com/aabaa/mizar-evo/commit/cfa83548dc72d28801ecbad4877794fb18fc4a76).
The comparison used offline Rust/Cargo 1.99.1, four build jobs and dev debug info level 2 for GDB.
Keep the [frozen declarations](https://github.com/aabaa/mizar-evo-formal/blob/ee847da5223de616b3cf008236d0e5589ee7c085/formal/source/parsing.miz#L155-L176)
in separate scratch copies with their original bodies and the same joint proofs. Local uses the small basis.
Linked loads the five dependencies and puts each proof and its target in the same entry module.

For fixed inputs let P(r) be the entire body with r substituted for `it`.
Write E for ∃x P(x) and U for ∀x,y ((P(x) ∧ P(y)) → x = y), with all set guards understood.
[§10.6](../spec/en/10.functors.md#106-correctness-conditions) and [§16.6.1](../spec/en/16.theorems_and_proofs.md#1661-existence-and-uniqueness)
require both under the old signature. The [Kernel](mizar-kernel/en/checker.md#local-definitions) rebuilds them independently.

| Target | P(r) retained in both substitutions | Local E / U | Linked E / U |
|---|---|---|---|
| PcLeftDef | Pair test and z = pair(r,b) for some b, else zero on non-pairs | passes / rejected | passes / rejected |
| PcRightDef | Pair test and z = pair(a,r) for some a, else zero on non-pairs | passes / rejected | passes / rejected |
| PcGetDef | Some value at (R,k) and every value equals r, or zero on absence or conflict | passes / rejected | passes / rejected |

The 78 baseline calls reproduced 16 successes and 62 refusals. For **each** row, E and then predicate-form uniqueness
check through items 23 and 24 locally, 210 and 211 linked. Replacing that last theorem by its expansion stops at
`kernel.theorem.unproved` before any definition. With the passing prefix, both direct and explicitly unfolded proofs
stop at the target's `kernel.definition.uniqueness` (25 / 212 collected). Appending a use (26 / 213) leaves it unreached.
Collection alone proves no admission.

## First divergence

In [Project](https://github.com/aabaa/mizar-evo-formal/blob/33c2a71ebaf357dbef4752ec4000f3029302f7f6/tests/parsing/subsettrans/comparison/quantified-guard.miz),
P(r) is ∃a (a ∈ z ∧ r ∈ a). A smaller one-theorem reproduction uses P(r) = ∃a (a ∈ r).
For arbitrary set z, assume (z = z ∧ U) and conclude U with the candidates renamed s,t.
Both fail on both routes. Removing the reflexive premise conjunct passes. In Project, atomic P(r) = r ∈ z also passes.

Trace [checker.rs](../../crates/mizar-kernel/src/checker.rs) at D3 with the indexed direct and imported probes.
Filter by admitted prefix length 0 for Project, 23 / 210 for the last theorem and 24 / 211 for the target.
Compare `goal` and `facts` at 5855, normalized assumptions at 6729, removals at 6775, instantiated guard and result at 6794,
and subsequent case analysis at 6908. The following observations agree across routes.

1. After block replay (5651–5702), `theorem` tries universal instances of local facts and whole or instantiated cited theorems.
   It strips leading `All` and `Implies` before `prove_from` normalizes facts and splits conjunctions.
   A bare universal premise can specialize at the implication. The surrounding conjunction hides it.
2. In Project, the goal is now x = y. The assumptions are U, P(x), P(y).
   Two fresh witnesses replace the existential premises before equality is tried. Four memberships remain alongside U.
   Neither original existential is present. Atomic guards survive and match.
3. In each expanded theorem, the cited `At` fixes its witness by equality to z or k.
   Normalization with `SolvedDef` and `UniqueDef` exposes E ∧ U. At equality the assumptions are E, U, P(x), P(y).
   Only E opens before the first equality attempt, adding P(w). Both candidate guards are still disjunctions.
4. In each explicit block, the child establishes `Law` from the predicate theorem. The final citation of `UniqueDef`
   exposes U directly. Apart from trivial domain facts, U, P(x), P(y) remain. No existential has yet opened.
   Direct citation alone instead supplies a closed theorem ending in an opaque predicate. It leaves only P(x), P(y)
   at equality, with no two-binder law to instantiate.

`guarded_equality` tries both operand orders. The normalized result matches, but every top-level guard conjunct
must occur by structural equality via `assumptions.contains`. The table shows the first existential binder ID inside
the x guard as **instantiated law → available guard**, before any disjunction split. IDs are trace observations only.

| Target | Expanded local | Expanded linked | Explicit local | Explicit linked |
|---|---|---|---|---|
| Left | 10317 → 10959 | 10234 → 10876 | 10269 → 10982 | 10186 → 10899 |
| Right | 10317 → 10959 | 10234 → 10876 | 10269 → 10982 | 10186 → 10899 |
| Get | 11518 → 12419 | 11388 → 12289 | 11405 → 12389 | 11275 → 12259 |

Comparing both guards from the traces by binder depth while retaining free IDs, symbols and argument order
gave two α-matches and zero structural matches per orientation in all twelve cases. Compare normalized forms on
both sides, since Get's inner v = r may reverse during equality normalization. Later case splits cannot restore the first match.

**Control on the unchanged processor.** Conclude (z = z ∧ U), using k for Get, in place of U in the expanded theorem.
The outer conjunction keeps `theorem` from opening U. Normalization removes the reflexivity and `prove_from`
sees the intact quantified goal and an α-equivalent fact. All six pass. Removing the `UniqueDef` citation fails all six.
Both minimal examples also pass with this wrapper. Inside each explicit definition proof, insert the same wrapped
claim proved by `Law` and `UniqueDef`, then cite only that claim for U. All six reach the final step and fail there.
This separates successful unfolding from failed projection without changing a declaration or admitting a target.

## Candidate and refusal criteria

In the `theorem` loop, after existing direct checks and before opening a universal goal, try the existing
normalized quantified-fact check from `prove_from` (6699–6734). Compare the complete normalized universal
against each whole normalized fact or its outermost conjunction leaves using `alpha_equivalent` (6457–6476).
Use the same explicit citations, checked ambient premises, capture-avoiding substitution and normalization budget.
Preserve binder kinds, scope, free inputs, both candidate guards and conclusion. Never project through a quantifier,
implication or disjunction. On a miss continue unchanged. Bound and measure repeated normalization across long prefixes.

This reorders a check already available with the wrapper. It can recover the expanded and explicit cases without
altering block replay, formation, proof obligations, witness scope, trust or inference rules. Keep direct opaque citations
refused. Moving existential elimination alone leaves the ID mismatch. Weakening guard lookup would also affect
membership transport and would miss Project after witness opening. Leave both paths unchanged.

Before implementation approval, review the following regression plan against [existing controls](../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Replay each mutation independently on both routes, check the passing prefix and first diagnostic, and repeat under renaming.

| Comparison | Required observation |
|---|---|
| Project, smaller example, expanded theorems, explicit blocks | Recover intact U only with complete evidence. Independently check any subsequent use. |
| Remove joint citation or damage either `take` | As observed, predecessor `kernel.theorem.unproved`, target unreached. |
| Swap E and U citations or omit E | As observed, `kernel.definition.existence`, U unreached. |
| Keep E and omit U, cite E for U, omit `Law` or omit its definition citation | As observed, `kernel.definition.uniqueness`. Pair each with a passing explicit proof after repair to establish sensitivity. |
| Drop one candidate guard from the smaller wrapped conclusion | As observed, `kernel.theorem.unproved`. Test both sides independently. |
| Capture a free input, change z or (R,k), exchange coordinates, merge independent witnesses, or leave a matching fact uncited | Require an intact-match miss and rejection in isolated invalid sequents with no alternative proof. Include a matching law hidden under a disjunction. |

No implementation, pin change, original-source credit or downstream validation follows from these comparisons.

## 2026-12-19 R4 — Introductions inside a uniqueness proof

[Processor request](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7845006071) · [Formal handoff](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7844990878) · Independent of [#183](https://github.com/aabaa/mizar-evo/pull/183)

**The first token of the proof decides who owns every later introduction.**
On [e4807708](https://github.com/aabaa/mizar-evo/blob/e480770877f791405b6df26a68162af5955bf6b7/crates/mizar-parser/src/module.rs#L2639-L2674),
`candidates` is set once on entry to definition reasoning. It requires `uniqueness` two tokens back,
an immediate `let` and no `MissingEnd` anywhere in the diagnostics so far.
Both [keywords also start definition content](../../crates/mizar-parser/src/module.rs#L16279-L16299).
Without the exception the loop breaks before statement parsing. Returning from a nested proof never resets that choice.

[§16.8](../spec/en/16.theorems_and_proofs.md#168-complete-syntax-ebnf) gives uniqueness an ordinary justification.
Its proof repeats annotated statements. [§15.12](../spec/en/15.statements.md#1512-complete-syntax-ebnf)
allows generalization and assumption at each position. The [parser description](mizar-parser/en/grammar.md#task-23-definition-blocks-and-attribute-definitions)
covers only the leading-`let` case. Whether an introduction fits the remaining goal belongs to
[§16.3.3](../spec/en/16.theorems_and_proofs.md#1633-skeleton-decomposition-rules) and [§16.6.1](../spec/en/16.theorems_and_proofs.md#1661-existence-and-uniqueness).

### Reconstructing the first stop

Use the [Formal launcher inputs](https://github.com/aabaa/mizar-evo-formal/blob/5cf772304bf5f58153b8389f906139a5cc044fca/tests/parsing/subsettrans/quantified-uniqueness.md#reproduction-and-scope)
and [#123 recipe](https://github.com/aabaa/mizar-evo-formal/pull/123). I reused the checksum-verified
`33c2a71e` scratch inputs and generated probe sources with the frozen `ee847da5` bodies.
In a fresh copy, point the probe's sibling processor directory at e4807708, build `direct` and `imported`
offline with the locked probe manifest and a fresh target, then run the recipe there.
All 136 input, output, error and status records together matched #123's published digest.
For local syntax, also inspect diagnostics, witness presence and the AST snapshot immediately after
[the frontend call](https://github.com/aabaa/mizar-evo-formal/blob/33c2a71ebaf357dbef4752ec4000f3029302f7f6/tests/parsing/subsettrans/comparison/direct.rs#L57-L66).

Each row held for PcLeft, PcRight and PcGet on both paths. Keep the trailing conclusion and citations.
L is `let x, y be set;`. Use `Seen: i = i;` for a simple claim and `assume H: i = i;` for A,
with i = z for the projections and k for Get. Law and Keep each end in a nested proof.
Start from `def-let` for Law and `def-close` for Keep, retaining Step in the latter.

| Uniqueness body in source order | Local first stop | Linked first stop |
|---|---|---|
| Move L before Law | Proof, 25 collected | Proof, 212 collected |
| Replace L with A and put A first | Syntax at A | Syntax at A |
| Insert Seen before the initial L or A in those two variants | Syntax at L or A | Syntax at L or A |
| Law then L (original `def-let`), or replace L with A | Syntax at L or A | Syntax at L or A |
| Law, Keep, L (original `def-close`), or insert A just before L | Syntax at L or A | Syntax at L or A |
| Move L first, insert A after Law or after Law and Keep | Collection | Collection |
| Same, replacing reflexivity in A with both guards verbatim from the expanded theorem | Collection | Collection |
| Law, Keep, conclude by Keep without L or Step (`def-project`) | Proof, 25 collected | Proof, 212 collected |

- **Syntax.** The first diagnostic is `missing_end` on the keyword, anchored to the outer proof.
  In the local tree the inserted recovery point lies beyond the truncated proof's range.
  This violates [metadata containment](../../crates/mizar-frontend/src/orchestration.rs#L818-L843).
  [Lowering](../../crates/mizar-resolve/src/resolved_ast.rs#L685-L703) reports `missing source witness`.
  Linked loading surfaces `frontend` syntax directly. Neither reaches collection.
- **Collection.** Local syntax is clean with a witness and linked loading succeeds. Both return
  `subset.source.unsupported_or_inconsistent` before a sequence is reported. The [collector](../../crates/mizar-checker/src/source_sequent.rs#L3459-L3482)
  requires exact antecedent equality. [P4](#p4--where-checker-stops-during-collection) separates the two collection stops.
- **Proof.** Both paths report `kernel.definition.uniqueness`. No target declaration was admitted.
- **Separate Step control.** The theorem variants collect 24 locally and 211 linked. With the same Step claim,
  finishing the guarded conjunction by Keep or Step and Keep passes (`check-step`, `check-matrix`).
  Step alone fails with `kernel.theorem.unproved` (`specialize-again`). Closing the original goal by Step
  also fails (`close`). Neither result diagnoses the uncollected `def-close`.

### Recovery and following declarations

Join these fragments in order for a local reduction.

| Part | Source fragments |
|---|---|
| Definition | `definition let z be set;` · `func IdDef: ident(z) -> set means it = z;` · `existence proof take z; thus thesis; end;` |
| Proof | `uniqueness proof` · L · `assume Both: x = z & y = z;` · `thus thesis by Both;` · `end;` |
| Suffix | `func Later: later(z) -> set equals ident(z);` · `end;` · `theorem After: for z being set holds ident(z) = z by IdDef;` |

The baseline checks all three declarations, as does inserting `Seen: z = z proof thus thesis; end;`
between L and Both. A bare `Seen: z = z;` there parses but stops in collection. Put either Seen **before** L
and the parser inserts a missing end at L, reads it as a definition parameter and closes the definition
at the proof's real end. Later loses its functor node. After remains a top-level theorem.

The [block prepass](../../crates/mizar-parser/src/recovery.rs#L68-L124) counts openers across the input.
For the uncompensated omissions below the merged diagnostics start with lexical `ScopeSkeleton(MissingEnd)`.
The table follows the parser's recovery nodes and AST ownership. Every damaged input stopped before collection.

| Change to the baseline | First proof recovery | Later and After |
|---|---|---|
| Delete the uniqueness end | At L, reclassified as a definition parameter | Later stays inside, After outside |
| Instead leave only `thus thesis;` in that unterminated proof | At `func`, or at an intervening `let w be set;` or `assume Eq: z = z;` | Intervening content belongs to the definition. Both declarations retain their owners |
| Omit the inner end of nested Seen placed before L | Inner proof takes L, Both and the real proof end. Outer recovery at `func` | Both retain their owners |
| Delete only the definition end, or append an unrelated unclosed `definition` to the intact file | At L even though its proof is closed | Later loses its functor node, After stays outside |
| Delete both ends | At L | Later and After both fall inside the definition |
| After `thus thesis;` with neither end, replace the suffix by a fresh complete definition then a theorem | At `definition` | The new block becomes a placeholder and the theorem stays inside the first definition |

Also add an extra `end;` immediately before After in the two intervening-content cases.
The count now balances, yet the first syntax error is still at the intervening keyword.
Both introductions remain outside the proof and both declarations retain their owners.

The [outer loop](../../crates/mizar-parser/src/module.rs#L3073-L3104) continues to an end or EOF.
Stopping the proof alone cannot guarantee the next item's ownership. Repeated local snapshots and diagnostics agreed.

### Minimal parser proposal for review

Replace the first-token restriction with a local check for the newly eligible cases.
Keep the uniqueness context, the existing leading-L path, the missing-end veto and the per-statement
test for just `let` and `assume`. At the first ambiguous introduction in a proof that starts with another statement,
check once for a closing `end;` at this proof's depth before a hard boundary. Skip complete nested
blocks. Stop at a definition-only head such as `func`, another correctness clause, an item, a case
boundary or EOF. On uncertainty keep the current synchronization point. Never let the scan consume input.
A global count alone would wrongly take the intervening content in the compensated cases above.

Defer any change to cross-item recovery to a separate Parser decision. Require clean proof children and intact
Later and After on balanced controls, and preserve rejection on damaged input. Keep all other correctness paths, proof rules and admission checks unchanged. Recheck the
[imported leading introductions](../../crates/mizar-test/tests/module_imports.rs#L423-L453) and both Formal paths.
The proposal predicts syntax progress only. Collection, Step reuse and Kernel results require separate evidence.

## P4 — Where Checker stops during collection

[Owner R4 supplement](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7845933365) · [Processor 1938115c](https://github.com/aabaa/mizar-evo/tree/1938115cb22105308ef2a9b3a550a637b54f5287) · tree `1cc87177`

**After Law, the first existential ID breaks the comparison. The original Keep blocks it earlier.**
Both paths return `subset.source.unsupported_or_inconsistent`. Neither produces a sequence for Kernel replay.

### Reachability

Repeat the [R4 reconstruction](#reconstructing-the-first-stop) at the processor revision above with dev debug info level 2.
Run `direct sample indexed` and `imported source.parsing indexed` inside the respective scratch packages.
For each of Left, Right and Get move only L to the front of the original `def-let` or `def-close` proof.
After Law in the former or Keep in the latter, insert `assume H:` with the entire conjunction
between the final `for x, y being set st` and `holds x = y` of the corresponding
expanded theorem, followed by a semicolon. Leave Step, conclusions and citations in place where present.
The following observations agree on both routes.

| Input | First stop |
|---|---|
| Original `def-let`, Law before L | Local `missing source witness`, linked `frontend` / `missing_end` at L |
| L, Law, no H | Collects 25 local or 212 linked, then `kernel.definition.uniqueness` |
| L, Law, H | L consumes both universals. Law completes in collection. H lowers to a formula and the goal is an implication. Comparison at 3473 rejects H at 3474. |
| L, Law, Keep, H | While reading Keep at 3467, `for x, y` tries to bind the live candidate x. The [name check](../../crates/mizar-checker/src/source_sequent.rs#L3060-L3069) returns at 3063 before allocating that binder or reading H. |
| Rename only Keep's quantified x,y and their uses to s,t | Keep completes in collection. H reaches 3473 and fails at 3474 before Step. |

In the two unrenamed H inputs, replacing H by the earlier `i = i` control gives `And` versus `Eq` after Law
and the same collision inside Keep. This control cannot establish reflexivity of the comparison.

### First mismatch and variable correspondence

In GDB select [proof](../../crates/mizar-checker/src/source_sequent.rs#L3425-L3482) directly under
`correctness(order = 1)`. Inspect label at 3467 and both `**p` and `claim` at 3473.
Follow the [derived equality](../../crates/mizar-checker/src/source_sequent.rs#L1831-L1856) calls and distinguish
3474 (return) from 3476 (record assumption). For each of the six Law variants below and the renamed Keep
control, all three definitions on both routes gave the same call sequence on the two operands.
**And → Or → And → Exists** ends at the ID of the first existential in P(x), before its body or P(y).
Calling the same compiled equality function separately in GDB on the antecedent with itself and H with
itself returned true for both in all 42 cases. The cross-comparison returned false each time.

[Candidate construction](../../crates/mizar-checker/src/source_sequent.rs#L1908-L1954) copies the body twice,
replacing `it` with [successive slots](../../crates/mizar-checker/src/source_sequent.rs#L3517-L3531) but retaining
inner binder IDs. A source quantifier instead gets arena length plus identifier index. Each H copy thus
has its own IDs. The first binder in source order gave these values for both same-name and renamed H.

| Target | Local antecedent → H(x), H(y) | Linked antecedent → H(x), H(y) | Outer slots on both sides |
|---|---|---|---|
| Left and Right | 11260 → 11352, 11413 | 11177 → 11269, 11330 | z, x, y = 0, 1, 2 |
| Get | 12813 → 12940, 13034 | 12683 → 12810, 12904 | R, k, x, y = 0, 1, 2, 3 |

For example, local Left's five binder occurrences in each antecedent guard are 11260, 11262, 11277, 11295, 11297.
In H they pair in order with 11352, 11354, 11369, 11387, 11389 for x and 11413, 11415, 11430, 11448, 11450 for y.
A single global ID map would conflate the two scopes.

**Separate trace analysis.** Compare the complete captured trees by indexing each bound use from its nearest
enclosing binder, retaining binder kind, free slots, symbols, argument order and connective structure.
The last column gives the first remaining difference. Checker stopped earlier in every row.
Change only H after Law. For the last four rows edit P(y) alone, keeping P(x) and the outer conjunction.

| Control | Change | First difference after pairing binders by scope |
|---|---|---|
| Same names | Copy both guards verbatim | None. All five binders per guard and their uses correspond. |
| α-renaming | Rename a,b to u,t or Get's v,w to u,t throughout H | None, including Get's universal v and each separate existential v. |
| Free input | In the first existential replace z by x or Get's k by R | Pair equality left operand 0 → 1 or second value argument 1 → 0, both still free within the guard. |
| Capture | At that same use replace z by a or k by v | Free 0 → bound a under b, or free 1 → innermost v. |
| Antecedent-only binder | In the first a,b pair test drop b and use a for b. In Get's conflict test drop w and use v for w. | After matching a or v, `Exists` faces `Eq` or Get's `And`. No partner for b or w. |
| Claim-only binder | Append unused u to that original two-name binder group | After both paired binders, `Eq` or Get's `And` faces `Exists`. No partner for u. |

An attempted capturing **rename** of the first a to z or v to k in P(y), including its uses, stops while
forming H at 3063. The input is already in scope. No complete claim or variable pairing exists there.

As a positive source control, the [IdDef example](#recovery-and-following-declarations) and a variant with
P(r) = (r = z ∧ r = r) and matching `Both` reach 3476 with identical trees and slots z,x,y = 0,1,2.
Both collect and check three items on each route.

The ID difference alone accounts for the same-name and α-renamed comparison failures. It also masks
real differences in the negative controls. These observations establish no subsequent proof result for H,
no general logical equivalence and no fix. Changing the [exact assumption check](mizar-checker/en/source_sequent.md#local-definitions)
would require separate review.

## P5 — Local recovery across definitions

[Owner scope](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7845933365) · Design for review only

### Fixed edit and observations

On [1938115c](https://github.com/aabaa/mizar-evo/tree/1938115cb22105308ef2a9b3a550a637b54f5287),
make A from the [reduction above](#recovery-and-following-declarations). Put each fragment
on its own line, without indentation, using UTF-8 and LF including the last line.
Expand L to `let x, y be set;`. A has eleven lines. Append only `definition` and LF to make B.

Use the same disk path `src/probe.miz`, edition 2026, no imports, empty summaries and
`MizarParserSeam`. Compare the merged diagnostics, comment metadata witness and
`snapshot_text()` from [the loaded frontend](../../crates/mizar-frontend/src/orchestration.rs#L731).
The two runs of each input agreed. All offsets below count bytes from zero, with exclusive ends.

| Input | First merged diagnostic | First definition and following theorem |
|---|---|---|
| A | None | The uniqueness `ProofBlock` spans [120, 195) with `LetStatement`, `AssumptionStatement` and `ConclusionStatement`. Later is its definition's second `FunctorDefinition`. After is a sibling of the definition. Witness present. |
| B | `Lexing(ScopeSkeleton(MissingEnd))` at 307, the start of line 12 | The proof shrinks to [120, 125). Line 5 becomes a `DefinitionParameter`. Line 8 closes the definition. Later loses its functor node. After stays outside. Witness absent. |
| B plus a line containing `end` | Syntax `missing_semicolon` at 321 | The first definition matches A again. |
| B plus a line containing `end;` | None | The first definition matches A and the new definition is separate. |

In B the [lexer](../../crates/mizar-lexer/src/scope_skeleton.rs#L377-L385) reports the unmatched opener.
The [parser prepass](../../crates/mizar-parser/src/recovery.rs#L68-L124) independently inserts
`missing_end` at 317, the last token's end, anchored to that opener. The
[proof test](../../crates/mizar-parser/src/module.rs#L2646-L2667) sees **any** such diagnostic
before parsing the body. The [frontend orders by class then location](../../crates/mizar-frontend/src/orchestration.rs#L1210-L1239),
so its first **syntax** diagnostic is instead `missing_end` on `let` [126, 129), anchored
to `proof` [120, 125). The insertion at 126 falls outside the proof.
The snapshot also shows two recovery nodes at 317, one under the new definition and one at the root.

### Proposed division of responsibility

**P2 stays local.** Keep its leading-`let` path and MissingEnd veto. P2 checks only newly
eligible introductions, once at the first ambiguity, without consuming tokens.
B exercises the existing path. Changing that veto, prepass emission or the outer loop belongs to P5.

**Prepass.** Keep the [shallow stack](mizar-parser/en/recovery.md) and the
[unrecoverable stray close](../../crates/mizar-parser/src/lib.rs#L885). Record tentative matches
and unmatched openers by token position within this parse. These describe token balance only.
A later unmatched opener cannot veto an earlier closed proof. Conversely an extra close past
`func` cannot certify that proof. Keep lexical scope diagnostics and phase ordering independent.

**Proof.** For a uniqueness introduction that the global veto would reject, consult the same
local boundary evidence as P2, including for leading `let`. Require a complete `end;` at this
proof's depth before any competing head. Recognize statements under
[§15.12](../spec/en/15.statements.md#1512-complete-syntax-ebnf) and the justification under
[§16.8](../spec/en/16.theorems_and_proofs.md#168-complete-syntax-ebnf).
Inspect whole statement heads through complete ordinary annotations. A standalone diagnostic
annotation is a separate statement. Skip only demonstrably complete nested blocks including
their terminators. Stop on a definition-only head such as Later's `func`, a new correctness
clause, item, peer case boundary or EOF. If a nested close, annotation or head is uncertain,
keep the original synchronization point. Never search through a boundary for a balancing close.
In particular, deleting the inner end of Seen can leave the outer proof without a close even
when the inner proof can consume line 8.

**Enclosing definition.** Return the boundary unconsumed, including its annotation prefix.
The [definition loop](../../crates/mizar-parser/src/module.rs#L3073-L3104) should resume on
legal definition content, including Later. Before placeholder recovery, unwind on a definite
module-only head such as a fresh `definition`. If both closes are missing, report both
openers there and let the module parse the new item once. Each step must advance or return
to a shallower owner. With the proof and definition closed, After must remain top-level.

A theorem alone cannot force that unwind.
[§12.7](../spec/en/12.modules_and_namespaces.md#127-complete-syntax-ebnf) and the
[definition fixture](../../tests/miz/pass/parser/pass_parser_definition_attributes_001.miz)
allow it inside. Moving line 10 after After parsed cleanly with After inside. Deleting
lines 8 and 10 also put After inside, with errors. Preserve rejection and defer any
heuristic to lift such ambiguous theorems to the Owner. A fresh definition is unambiguous
and currently becomes a placeholder in the two-missing-ends control above.

**Diagnostics.** For each affected opener, prefer the grammar's synchronization point to
a tentative EOF report. Fall back to the last token's end for an unresolved opener.
Emit one parser `missing_end` and one structural recovery node per missing close, keyed by
opener, even when two insertions coincide. Retain distinct semicolon errors. Follow
[§22.2.2](../spec/en/22.error_handling_and_diagnostics.md#2222-structural-errors-missing-end-unmatched-delimiters)
for the primary boundary token or EOF point and secondary opener. Extend the damaged node
and its ancestors just to include the zero-width insertion before the next token, preserving
[containment](../../crates/mizar-frontend/src/orchestration.rs#L818-L843) without owning
that token. A witness can attest to source structure on erroneous input. It grants no acceptance.

### Editing and cost

For recoverable suffix edits with unchanged prefix tokens and parser inputs, compare the
closed items' structural children, ranges and diagnostics through After. B should differ
from A only in the suffix under that comparison. Root extent, source identity, cache keys
and whole-file witness presence can change. Recompute on each edit. While typing inside
an open proof, keep uncertain introductions at the current boundary until the close is
complete. Recheck deletion, completion and undo, including bare `end` and malformed annotations.
An unmatched extra `end` that aborts parsing remains outside this guarantee.

These are **cost targets**, without timing measurements. For n tokens and maximum depth d,
the forward stack walk takes n steps and O(d) active space. Its
[opener predicates](../../crates/mizar-parser/src/sync.rs#L119-L226) can themselves scan to
a boundary. Repeated malformed heads can cost O(n²). Scanning all accumulated diagnostics
for each proof or missing close can likewise multiply work. For a linear recovery pass,
summarize next markers and boundaries in directional passes and index opener state directly.
Budget O(n) temporary storage including matches. Inspect at most the remaining proof up to
the first stop once, regardless of introduction count. Jump over verified child intervals
and cache failed scans too, so nested proofs do not each traverse a shared tail.
Charge each token to one innermost scan and each child to one parent. Use an explicit stack.
This targets O(n) recovery work, excluding general parsing and diagnostic sorting.

### Candidate implementation order, subject to review

1. Pin the edit sequence and [damaged controls](#recovery-and-following-declarations) in
   parser and frontend comparisons. Include nested Seen, compensated ends, ordinary and
   standalone annotations and the [imported control](../../crates/mizar-test/tests/module_imports.rs#L423-L453).
   Compare syntax, ownership and rejection separately. Count token visits as proof length,
   introductions and depth double independently, including incomplete tails.
2. Index prepass facts privately with unchanged observable output. Check equivalence on
   algorithm openers, quantified formulas, EOF and stray closes before changing consumers.
3. After P2, replace the global veto for locally closed uniqueness proofs. Require A's prefix
   in B and retain synchronization on uncertain inputs. Review parser cache versioning with
   each observable change.
4. Reconcile diagnostics and recovery ranges, then separately guard the definition loop at
   module-only heads. Review diagnostic order, duplicate removal and ambiguous ownership
   with the Owner before changing recovery policy. Leave other correctness paths, proof
   checking and admission unchanged.

## P6 — Reusing the specialized Step

[Owner R4 supplement](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7845933365) · [Formal #60](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7841872140) · [Four theorem controls](https://github.com/aabaa/mizar-evo-formal/blob/e456ba61f4618202ab3af40eadf430949078175d/tests/parsing/subsettrans/quantified-uniqueness.md#first-stops)

**Step reaches the Kernel intact.** Keep can supply an instance of a universal law. Step already
is that instance, but the terminal proof has no corresponding whole-implication check up to binder
renaming. In `close` the Kernel opens the implication even before it normalizes the goal.

### Observed on 1938115c

Repeat the [scratch procedure](#reconstructing-the-first-stop) with the processor at
[1938115c](https://github.com/aabaa/mizar-evo/commit/1938115cb22105308ef2a9b3a550a637b54f5287)
(tree `1cc87177`), four build jobs and dev debug level 2. The #121 launcher still generates its inputs
on D3. Rebuilding the two probes against this processor and running [#123's recipe](https://github.com/aabaa/mizar-evo-formal/pull/123)
reproduced the published digest across all 136 cases. The four rows below cover Left, Right and Get,
local and linked, with 24 and 211 collected respectively. All twelve refusals first report
`kernel.theorem.unproved` at the final theorem. The child proof of Step succeeds in all 24.

Write T for z = z (k = k for Get), M for (P(x) ∧ P(y)) → x = y and U for ∀x,y M.
Keep proves T ∧ U from At and both definition citations. After [introducing x,y](../spec/en/16.theorems_and_proofs.md#1633-skeleton-decomposition-rules),
Step proves T ∧ M by Keep. Here, At, Keep and Step are in scope. At the last
[block call](../../crates/mizar-kernel/src/checker.rs#L5686-L5702) there are no ambient guards or item citations.
Only the listed labels supply premises. Subscripts s and g distinguish Step's and the goal's binder IDs.

| Last step | Cited premises | Remaining goal | First normalized premises ⊢ goal | First decisive branch |
|---|---|---|---|---|
| check-step | Keep | T ∧ Mᵍ | U ⊢ Mᵍ | Instantiate U at x,y. Pass |
| check-matrix | Step, Keep | T ∧ Mᵍ | Mˢ, U ⊢ Mᵍ | Skip Mˢ as a universal source, instantiate U. Pass |
| specialize-again | Step | T ∧ Mᵍ | Mˢ ⊢ Mᵍ | No U remains to instantiate. Open Mᵍ in `prove_from`. Refused |
| close | Step | Mᵍ | Mˢ, Pᵍ(x), Pᵍ(y) ⊢ x = y | `theorem` opens Mᵍ before `prove_from`. Refused |

1. [Replay](../../crates/mizar-kernel/src/checker.rs#L5847-L5874) sees a conjunction as each cited fact.
   None has a leading universal. The first three goals stay wrapped. In `close` the exposed implication
   immediately contributes its antecedent and leaves equality. This is the first difference from `specialize-again`.
2. [Normalization](../../crates/mizar-kernel/src/checker.rs#L6588-L6647) makes T true and removes it.
   P retains both branches shown [above](#reproduction-boundary), with equality operands ordered
   (in Get the inner equality reads r = v). In the first three rows the
   [first successful test](../../crates/mizar-kernel/src/checker.rs#L6728-L6735), when available, is
   [universal_instance](../../crates/mizar-kernel/src/checker.rs#L6480-L6492). It infers both candidates
   from the equality and compares the entire substituted law modulo α-renaming. This also proves Step.
   Dropping Keep removes exactly that route. Mˢ has no leading `All`, and the direct `known` check
   for a whole goal here only covers `All` and `Exists`.
3. [Boolean consequence](../../crates/mizar-kernel/src/checker.rs#L5458-L5497) first tries structural
   containment. Comparing the normalized traces by binder depth with all free IDs and symbols fixed
   gave Mˢ ≡α Mᵍ but Mˢ ≠ Mᵍ in every row citing Step (reassemble the implication in `close`).
   For example, Left local `specialize-again` has first existential IDs 11974 and 11627.
   The propositional fallback keys quantified subformulas structurally. Its first atom counts in table
   order were 10, 16, 15, 15 for either coordinate and 12, 20, 19, 19 for Get. All exceed
   [six](../../crates/mizar-kernel/src/checker.rs#L4993-L5002), including the successes.
4. [Opening Mᵍ](../../crates/mizar-kernel/src/checker.rs#L6875-L6878) in `specialize-again` now gives
   the same sequent shape as `close`. Both disjunctive guards are present at the first equality attempt.
   [Guarded equality](../../crates/mizar-kernel/src/checker.rs#L6780-L6798) lacks a two-binder law.
   It never gets to the structural guard comparison described for the earlier expanded proofs.
   Subsequent case splitting fails to close the proof.

To inspect with GDB, filter `block` at line 5700 by index 23 or 210. Compare the last two calls
(Step child and terminal) at 5855, normalized assumptions and goal at 6729, atom count at 4998,
instance comparison and success at 6491 and 6734, and decomposition at 6876, 6884 and 6908.

### One-theorem reduction

Use either indexed probe with an import-free entry. Substitute B(r) with
`(((ex a being set st a in z) & x in z) implies r in w)` in these fragments, in order.

| Part | Source |
|---|---|
| Goal | `theorem Replay: for z, w being set st z in w holds ex t being set st for x being set holds t = t & B(t)` |
| Input | `proof let z, w be set; assume H: z in w;` |
| Keep | `Keep: (z = z & (for x being set holds B(z))) proof thus thesis by H; end;` |
| Specialize | `take z; let x be set; Step: (z = z & B(z)) proof thus thesis by Keep; end;` |
| Finish | `thus thesis by Step; end;` |

Both probes collected one. Keep or Step, Keep at the finish passes. Step alone fails with
`kernel.theorem.unproved`, also after deleting only `t = t &` from the goal. Both failures have four
atoms at the first normalized check. Assign true to x ∈ z and the goal's existential, false to
z ∈ w and Step's existential. This satisfies the abstract premise while falsifying the goal.
The atom limit alone cannot explain the failure. Replacing every `(ex a being set st a in z)`
by `w in z` makes both Step-only forms pass. Omitting the final citation in the wrapped form
fails for both guards. Retain [the take](../../crates/mizar-checker/src/source_sequent.rs#L3852-L3862)
to reach Kernel replay.

**Phase boundary.** The definition probe `def-close` still stops at syntax as recorded
[above](#reconstructing-the-first-stop). P4 concerns syntax-clean definition variants that stop
[in collection](../../crates/mizar-checker/src/source_sequent.rs#L3459-L3482) before reporting a sequence.
Neither supplies a terminal Kernel trace. P6 establishes no cause for those stops or admission of a definition.

### Candidate for separate review

Try matching a complete normalized implication against the same admitted premises modulo
[α-renaming](../../crates/mizar-kernel/src/checker.rs#L6457-L6476). For a wrapped goal, review extending
the existing `known` test to implications. For a bare implication, review the same comparison before
`theorem` opens it. The first change alone would miss `close`. Predict recovery only for intact
matches. Require unchanged citation scope, both guards, free inputs, binder scope and normalization
bounds. Test uncited, captured, changed-input and missing-guard cases without alternative proofs.
Neither change, its cost nor downstream effects have been tested.

## P2 — Matching the complete implication cited by a terminal step

[Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7849495593) · [Investigation #188](https://github.com/aabaa/mizar-evo/pull/188) · Proposal for separate implementation review

A cited Step already proves the implication. Reuse that proposition while both sides are intact.
The two opportunities differ in **when the goal has an implication at its root**.
The [P6 observations](#observed-on-1938115c) are measurements on 1938115c.
The source locations below refer to 3a3fa602. The predictions here have not been tested.

### Follow one terminal sequent

Reproduce the [one-theorem reduction](#one-theorem-reduction) unchanged on both indexed routes.
Keep the witness and the proofs of Keep and Step fixed. Cross the two goals (retain or remove
only `t = t &`) with final citations Keep alone, Step with Keep, Step alone, and no citation.
In this reduction T is z = z and M is B(z) at the introduced x. H justifies Keep but is absent
from the Step-only finish. Use the four-atom failures to distinguish identity from a search limit.

For the full inputs use T, U, M and the four finishes in the P6 table. In a debugger key each
record by route, target, finish, item index, block depth and call order. Separate the child
that establishes Step from its parent's final call. Save trees with variable IDs, not just text.

1. At [block exit](../../crates/mizar-kernel/src/checker.rs#L5686-L5702) record the residual
   goal after replay, the guard prefix, live label slots, selected slots and item citations.
   At [theorem entry](../../crates/mizar-kernel/src/checker.rs#L5882-L5910) compare that pair
   of premises and goal with each loop iteration after the initial empty substitution.
2. Record the first opening and the exact addition to the premises. In `close`,
   T ∧ Mˢ ⊢ Mᵍ becomes T ∧ Mˢ, Pᵍ(x) ∧ Pᵍ(y) ⊢ x = y. The intact target is gone.
   In `specialize-again`, T ∧ Mˢ ⊢ T ∧ Mᵍ reaches normalization unopened.
3. At [prove_from](../../crates/mizar-kernel/src/checker.rs#L6724-L6770) capture inputs,
   normalized facts before and after splitting, normalized goal, and both sides after any
   local equality substitution. The wrapped case gives Mˢ ⊢ Mᵍ. Structural identity misses
   at a quantified guard, `known` excludes implications and Step has no universal prefix.
   With Keep present U supplies the instance. Record the first successful branch or the
   [later opening](../../crates/mizar-kernel/src/checker.rs#L6910-L6913) and final diagnostic.
   Compare trees by binder depth as well as exact ID, reporting the first differing path.
   Mark unvisited stages explicitly. A reconstruction of Mᵍ after opening is no proof input.

Require a collected sequence first. [P4](#p4--where-checker-stops-during-collection) stops at
[Keep rebinding](../../crates/mizar-checker/src/source_sequent.rs#L3070-L3074) or, with that
collision absent, [H comparison](../../crates/mizar-checker/src/source_sequent.rs#L3477-L3487).
Neither reaches this check. Keep the original `def-close` syntax failure separate too.
No rebinding, Checker assumption change or definition admission follows.

### Two checks at the theorem block boundary

Limit the first trial to a [theorem proof](../../crates/mizar-kernel/src/checker.rs#L6124-L6131)
after successful replay and resolution of **all** references, with exactly one cited local fact F,
no item citations and no declaration guards. Use the [remaining thesis](../spec/en/16.theorems_and_proofs.md#1632-the-thesis-keyword)
G and the selected fact only. [Visibility](../spec/en/16.theorems_and_proofs.md#1642-scope-and-visibility)
alone supplies no premise. Preserve every child, witness, application and citation check.
Place both attempts at the last handoff from `block` to `theorem`. This keeps the change out of
assertions, correctness blocks, recursive search and other callers of the shared procedures.

* **Before opening.** If G is an implication, compare it intact with each implication obtained
  from F by descending only through [top-level conjunctions](../../crates/mizar-kernel/src/checker.rs#L6213-L6219).
  This exposes Mˢ in Step even before T simplifies. Never add G's antecedent to find a match.
* **After normalization.** On a miss or a conjunction goal, for G rooted at implication or
  conjunction and F with an implication among its top-level conjuncts, use temporary views
  N(F) and N(G). Apply the [existing normalization](../../crates/mizar-kernel/src/checker.rs#L6570-L6576)
  once per whole operand with the same admitted prefix, empty citation set and depth 64.
  Require N(G) itself to be an implication. Compare it with each intact implication among
  the top-level conjuncts of N(F). Thus T disappears on both sides of the wrapped case.
  A surviving goal conjunction cannot be discharged by matching one component.
  This is the implication case of the normalized `known` test localized to this handoff.
  It needs no equality elimination or extra pass through `prove_from`.

At either point the justification is conjunction elimination followed by identity up to
[bound renaming](../../crates/mizar-kernel/src/checker.rs#L6490-L6511) on the **entire** pair.
Pair like quantifiers in scope at a shared fresh variable. Keep free inputs, outer references,
symbols, argument order, both guards and the conclusion fixed in the compared views.
Never mine a disjunct, unopened binder or nested conditional, combine guards across facts,
or invoke general logical equivalence. A hit closes only G. Discard temporary views on a miss
and pass the original premises, citations and goal to unchanged search with its original fuel.
No new axiom, rule, evidence source, trust boundary or acceptance policy is proposed.

### Implementation units and adoption tests

1. Separately review and freeze the baseline and source controls. Confirm both probes reach
   the terminal call with a proved Step before attributing any failure to matching.
2. Isolate the pre-opening comparison. Expect the bare α-match to close and the wrapped
   failure to remain. Check the actual raw trees before crediting that prediction.
3. Add the normalized comparison separately. Require both Step-only finishes to pass for
   Left, Right and Get locally and linked, and in the reduction. Attribute each recovery to
   its first hit. Keep-only and joint successes must retain their existing route.

For both shapes test exact identity and consistent inner renaming, then mutate **only the goal**
with Step unchanged. Change a free input, capture a free use under an inner binder, remove
either required guard in turn, or change the conclusion. Also hide the candidate under a
disjunction and leave a nontrivial extra goal conjunct. Require no match. For terminal refusal
choose instances with no alternative proof, including omitted Step with Keep visible but uncited.
Require `kernel.theorem.unproved` at the finish, not an earlier failure. Separately preserve
out-of-scope label rejection, failed child proofs, P4 stops and the propositional guard successes.

Compare baseline, each unit and combined results with fixed processor revisions and trees,
Formal inputs and hashes, probe commands, toolchain, profile, hardware and four build jobs.
Replay all 136 records and explain every delta by phase and target. Use separate untimed traces
and repeated interleaved runs after warm-up. Report sample counts, median and tail latency,
peak memory and counts of visited conjuncts, normalizations, α-comparisons and fallback calls.
Separate no candidate, early hit, normalized hit and late miss. Vary guard depth and conjunction
width independently, including the normalization boundary. Charge repeated work on misses.
Require deterministic results, unchanged search limits, no unexplained regression, full solver
regression and independent soundness review before adoption. Cost and downstream effects remain open.
