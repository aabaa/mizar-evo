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

## Using the three admitted Functors

[Owner request](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7849274359) · [Formal comparison](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7845534447) · [Parallel source work](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7849264627)

**All three complete properties, all seven guarded consequences and the three value equalities checked
with intermediate proofs on both routes.** Their direct definition citations failed. For the complete property,
the Kernel has the entire required premise and misses it modulo bound variable renaming.
Some guarded goals lose information earlier. No change to proof rules or admission is proposed.

### Reproduce the comparison

| Input | Commit | Tree |
|---|---|---|
| Documentation base | `1938115cb22105308ef2a9b3a550a637b54f5287` | `1cc87177442287d86a93bd46ad5f10af798bccd5` |
| [Processor #183](https://github.com/aabaa/mizar-evo/pull/183) alone | `53d49bb51143d03f3f692177904b2c00d81f3b2e` | `9fcdbb89005f3d79fee5376e82c4e9dc618cc8da` |
| [Formal launcher](https://github.com/aabaa/mizar-evo-formal/blob/5cf772304bf5f58153b8389f906139a5cc044fca/tests/parsing/subsettrans/proof-checks.sh) | `5cf772304bf5f58153b8389f906139a5cc044fca` | `7b3e49e3483f2a2d1e843acbfd0f0c794103b915` |
| [Source bodies](https://github.com/aabaa/mizar-evo-formal/blob/ee847da5223de616b3cf008236d0e5589ee7c085/formal/source/parsing.miz#L155-L176) | `ee847da5223de616b3cf008236d0e5589ee7c085` | `67f7429bff13a57007be18d0afa767ed775824f7` |

Follow the [R3 recipe and input constructors](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7845522256)
through `python3 "$SCRIPTS/replay.py" "$B"`. I reused verified inputs and rebuilt the two probes against
a separate unchanged clone with Cargo 1.99.1, four jobs and debug info.
From the probe's parent run `cargo build --locked --offline --manifest-path probe/Cargo.toml --target-dir target --bin direct --bin imported`.
For each local case copy the input to a fresh unit's `src/sample.miz` and run `direct sample indexed` from that unit.
For linked cases use `src/source/parsing.miz` and `imported source.parsing indexed` with the same five dependencies.
Use the binaries in the absolute `target/debug` directory. The definition and consumer share the entry module.
All input, output, error and exit records matched R3 for #121 (78), #123 (136), after (18), guard (42) and split (36).
These unsigned comparisons give no additional original-graph credit and make no selection between #183 and #189.

For each of Left, Right and Get subtract the exact `cited` prefix from #121 `use` and append the remaining
`theorem Pc…Use` verbatim to `unfold`, immediately after the definition. Keep the predicate law and its explicit
`UniqueDef` expansion. The prefix checks 25 items locally and 212 linked. With Use, 26 and 213 collect.
The original `cited` plus Use stops at `kernel.definition.uniqueness` before Use.
The expanded version first fails at Use with `kernel.theorem.unproved` (T below).
[§10.12.3](../spec/en/10.functors.md#10123-means-definitions-as-unique-existence) gives the admitted law.
[§16.5.1](../spec/en/16.theorems_and_proofs.md#1651-simple-citation) specifies its citation.

### What reaches the proof search

Write f for the actual application and Z for f = fol_zero. The full property P is (D ∧ A) ∨ (B ∧ Z).

| f | D | A | B |
|---|---|---|---|
| pc_left(z) | ∃a,b. z = fol_pair(a,b) | ∃b. z = fol_pair(f,b) | ¬D |
| pc_right(z) | same | ∃a. z = fol_pair(a,f) | ¬D |
| pc_get(R,k) | ∃v. V(v) | ∀v. V(v) → v = f | ¬D ∨ C |

V(v) means fol_value(R,k,v). C is ∃v,w. V(v) ∧ V(w) ∧ v ≠ w. Each displayed quantifier binds sets.
The [collector](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-checker/src/source_sequent.rs#L3344-L3402)
resolves the earlier local Functor label to index 24 or 211 (zero-based). Unknown and self citations give
`checker.definition.citation` before collection completes. Omitting the citation or citing existence alone gives T.

Use GDB on each probe, breaking in
[theorem](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-kernel/src/checker.rs#L5847-L5974)
at prefix length 25 or 212. Inspect citations, goal and facts at entry, instance at 5953, and facts at 5974.
At [prove_from](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-kernel/src/checker.rs#L6730-L6819)
compare goal and assumptions at 6770 on each call and watch the case split at 6950.

* Use enters with no local facts. After opening the input universals, the visible application in Z produces
  one True → P. Simultaneous substitution replaces the formals by the free inputs and both occurrences of
  `it` by f, preserving argument order, guards and independent binders. Normalization removes True → and
  orders equalities, including zero before f. The sole assumption and goal differ only in binder IDs both
  before (comparing the consequent) and after normalization. For Left and Right the first D binder is
  11143 versus 11243 locally, 11060 versus 11160 linked. For Get it is 12633 versus 12770 and 12503 versus 12640.
* [Boolean entailment](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-kernel/src/checker.rs#L5460-L5497)
  keys quantified atoms structurally. The whole-goal `known` check covers Exists and All. For Or it tests
  each disjunct against whole facts. Neither arm matches P. Splitting the premise exposes D and A separately,
  then opens witnesses. The first arm fails and short-circuits the second. With the same citation P ∨ Z
  passes before splitting. The R3 splits Z ∨ D and Z ∨ A pass. For Z ∨ A the active case matches intact A
  up to renaming, the default case supplies Z. Neither split excludes a constant-zero interpretation.
* [R2](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7847372397) used the assertion checkpoint.
  No checkpoint breakpoint fired here. Repeating the definition citation or adding the existence theorem
  leaves all ten direct goals at T. Both citation orders were tested for full Use.
  [P2/P3](https://github.com/aabaa/mizar-evo/pull/190) concerns parsing and [P4](https://github.com/aabaa/mizar-evo/pull/187)
  concerns collection. [P6](https://github.com/aabaa/mizar-evo/pull/188) also encounters structural comparison
  but reuses a local Step. Here no Step exists. On #183, #123 `def-let` still fails at intake,
  `def-project` checks, `check-step` checks and `specialize-again` gives T.

### First stops by branch

Each row gives T on both routes. The initial facts below include the opened antecedent. P denotes the normalized law.

| Direct target | First observed limitation |
|---|---|
| Both projections, D → A | Only D remains. The work list skips the unopened existential in A, the sole occurrence of f is inside it, and no law is instantiated. |
| Both projections and Get, ¬D → Z | ¬D and P reach search. The active case adds D with different binder IDs. Structural atoms miss the contradiction before D opens. |
| Get, D ∧ ¬C → A | Opening A leaves V(v), D, ¬C and P for v = f. The active case has the universal implication, but matching the entire implication against equality fails. The later membership join skips the predicate row. |
| Get, C → Z | Two fresh conflict witnesses open before the split. The active case retains the distinct rows and universal, without deriving both equalities to f. |

For bare pair equalities the active case ends with equalities between pair terms and no coordinate conclusion.
For a stored row and no conflict the active case again retains the guarded universal alongside the row.
Adding the corresponding lemmas and definition labels to a single `by` still gives T.
The traces locate missing facts or unsuccessful matches. They do not isolate a sufficient search change
for the guarded or value goals, or establish that one change would recover them all.

### Proof-side construction and controls

Use the existing `pilot_paired`, `pilot_left_part` or `pilot_right_part`, and `pilot_left` or `pilot_right`
for D, A and P. For Get use `pilot_has`, `get_returns`, `get_conflict` and `get_result`.
In a theorem Read over the inputs prove D ∨ Z, A ∨ Z and A ∨ B as separate claims, each by the Functor
and the predicate definitions in that claim (include `GetEqualDef` for returns). Keep the predicates folded
when combining the three claims with just the definition of P. D ∨ B is tautological.
For the final claim use ∃t. t = i ∧ P(t), replacing input i throughout, including in f, with i = z or k.
Take i, prove the conjunction, then conclude by this claim. The [block profile](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-checker/src/source_sequent.rs#L3852-L3865)
requires a `take`. Cite Read and the predicate definitions together at the original universal goal.
This retains the entire formula for #183's comparison before opening.

* For active inputs combine A ∨ B with D (and ¬C for Get). For absence combine D ∨ Z with ¬D.
  Prove each folded implication with the same witness pattern, then unfold at the original guarded theorem.
  For conflict, specialize `GetConflicting` to obtain `get_exact(R,k,fol_zero)`.
  Combine Read with this exact result via `GetCompare`, retaining its common witness for equality.
* For z = fol_pair(a,b) specialize Read at that term and `PilotPairFields` at (z,a,b,f,f).
  Keep the whole implication with both coordinate conclusions. Reflexivity and the matching predicate
  give f = a on the left and f = b on the right. For V(a) ∧ ¬C specialize `GetSingle` to get
  `get_exact(R,k,a)`, then use Read and `GetCompare` as above. Unfolding C also checks.
* With the selected value u ≠ zero (and a ≠ b for pairs), specialize the proved equality and the checked
  implication x = y ∧ y ≠ zero → x ≠ zero at (f,u). Take f for ∃s. s = f ∧ s ≠ zero.
  All three nonzero conclusions check. Citing the equality theorem alone for nonzero gives T.
  These are conditional results. They do not require a new nonzero axiom.
* Against passing proofs, renaming bound variables still checks. Omitting Read or the branch lemma,
  changing the default to fol_pair(zero,zero), exchanging coordinates or reversing Get arguments gives T.
  So do negating each branch conclusion, omitting the pair or singleton lemma, dropping the specialized
  equality from the nonzero step, switching its output to zero or swapping inputs in the final application.
  Rejections paired only with failed direct attempts give no sensitivity evidence.

### Small reproduction and proposal for review

With arbitrary sets z,w let E mean ∃x. x ∈ z and Q mean (E ∧ z ∈ w) ∨ w ∈ z.
In one theorem with no definitions or citations, write Q literally in both the `st` and `holds` positions.
This gives T, also with y bound instead in the conclusion. E ∨ w ∈ z and Q ∨ w ∈ z check as conclusions.
Changing E to ∃x. x ∈ w in the first successful conclusion gives T.

For review, extend the existing whole-goal `known` test at 6771 to Or before trying its arms.
Use only the current normalized assumptions and existing capture-free α comparison. Preserve free inputs,
symbols, quantifier kinds, both guards and default, with unchanged fallback on a miss.
Require Q and the three full Uses including renamings to check. Retain the passing split and staged proofs,
and reject uncited, wrong-default, swapped and captured variants in isolated controls. Test binder capture separately and recheck cost on large
disjunctions. This proposal was not implemented. Leave traversal under binders, atom keys, implication
specialization and assertion replay unchanged pending separate evidence and Owner review.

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
  requires exact antecedent equality. Reflexivity is a negative control. The expanded guards' precise rejection site remains open.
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
