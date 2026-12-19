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
disjunctions. The original investigation stopped at this proposal. Leave search under binders, atom keys, implication
specialization and assertion replay unchanged pending separate evidence and Owner review.

### P1 — Whole disjunctions in isolation

[Owner scope](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7857227996) · [Parallel Formal lemma port](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7857233711)

**The isolated change recovered Q and all three complete Uses on both routes, including renamings.**
The [seven guarded consequences](#first-stops-by-branch) remain undecided for direct citation.
They were excluded from this comparison. The [intermediate proofs](#proof-side-construction-and-controls)
remain available independently.

#### Proposed check

In a disposable copy of the [fixed #183 processor](#reproduce-the-comparison), add only Or to the
Exists / All condition for `known(&goal)` in [prove_from](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-kernel/src/checker.rs#L6730-L6778).
This applies at each call with fuel remaining. Keep normalization, conjunct extraction, local equality
elimination and Boolean entailment first. Compare the entire remaining Or with **one assumption at a time**.
A hit reuses that premise. A miss continues with universal instances, individual arms and the existing search
in their original order. No new fact, citation, substitution candidate or recursive proof goal is generated.

For these formulas [the existing comparison](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-kernel/src/checker.rs#L6498-L6517)
follows ordered connective pairs, replacing corresponding binders of the same kind with a shared variable
absent from both bodies. Free inputs, symbols, argument order, both guards and the default must still agree
in the normalized expressions. This traverses binders for comparison only. There is no search under binders,
reordering of disjuncts, change to atom keys or general logical equivalence test.

#### Paired source results

Rebuild the two [probes and inputs](#reproduce-the-comparison) before and after that single change.
Use the expanded passing prefix, the same five linked dependencies and a fresh unit per run.
Q collects 1 item locally and 191 linked, a prefix 25 and 212, a direct Use 26 and 213,
and Read followed by Use 27 and 214. Each row gives counts **per route**.
T is `kernel.theorem.unproved` after collection. A check requires the complete probe to succeed.

| Cases | Count | #183 | With whole Or |
|---|---:|---|---|
| Q and each full Use, original and renamed | 8 | T | Check |
| E ∨ w ∈ z and Q ∨ w ∈ z | 2 | Check | Check |
| Three prefixes alone, P ∨ Z, Z ∨ D and Z ∨ A for each Functor | 12 | Check | Check |
| Read with witness, original and renamed Use | 6 | Check | Check |
| Q with changed free input or capture, and the wrong E split above | 3 | T | T |
| Full Use without citation, with existence alone, wrong default, swap, inverted D or capture | 18 | T | T |
| Z ∨ D and Z ∨ A without citation or with Z negated | 12 | T | T |
| Staged Use without Read, with wrong default or swap | 9 | T | T |
| Unknown or self citation in Use | 6 | `checker.definition.citation` | Same |
| Preliminary Read without the witness step | 3 | `subset.source.unsupported_or_inconsistent` | Same |

Only the first row changed. The last two rows stopped before collection completed and give no evidence
about α matching. The preliminary Read inputs omitted the required `take`. The staged rows use the
witness construction above.

Change only the conclusion for the direct renamings (x to y in Q, fresh names for a,b or v,w in Use).
For Q replace y ∈ z by y ∈ w or y ∈ y. For capture in A replace the free z in f by the bound b
(Left) or a (Right), or k by the bound v (Get), leaving Z intact. Invert only D in the active arm.
Use the [same default and argument swaps](#proof-side-construction-and-controls) as for the staged negatives.

Separately compare the expressions (∃a,b. a ∈ b ∧ b ∈ u) ∨ z ∈ w and its fresh renaming in both directions,
with u at the maximum variable ID. They match. Reversing the first membership, replacing u by either binder
or decrementing its ID fails. With a single existential, changing ∃a. a ∈ u to ∃u. u ∈ u also fails,
as do changing the quantifier kind and exchanging arms. A fresh binder preserving u matches.

#### Incremental cost

Median microseconds for **one additional assumption scan**. Each cell gives a hit on the last premise
and a miss on every premise, in that order. A miss changes only the last free argument of the last leaf.
The original path pays for no such scan. These timings exclude construction, normalization, Boolean
entailment and any fallback saved by a hit.

| Vary one dimension | Sizes in order | Hit / miss (µs) |
|---|---|---|
| Balanced Or, leaves | 2, 16, 128, 512 | 0.30 / 0.30, 2.55 / 2.54, 20.86 / 20.86, 84.30 / 83.70 |
| Right-associated Or, leaves | 16, 128, 512 | 2.41 / 2.40, 19.11 / 19.15, 76.85 / 76.16 |
| Premises, 16 balanced leaves each | 1, 8, 64 | 2.55 / 2.55, 20.48 / 20.54, 164.56 / 164.59 |
| Existentials per leaf, two leaves with 64 atoms each | 1, 4, 16, 32, 64 | 39.64 / 28.59, 118 / 119, 779 / 789, 1980 / 1968, 6104 / 6232 |

Use one premise unless varying their count. Each ordinary leaf is ∃x. x ∈ u with distinct free inputs
and fresh binder IDs on each side. For depth d, bind d variables outside a left-associated conjunction
of 64 memberships per leaf. Cycle through those variables on the left and use distinct free inputs on the right.
Check that normalization leaves every tree unchanged. In a separate release library test on Rust 1.99.1
(Ryzen 9 5900X, one test thread), time the existing `any` scan with black-box inputs and result.
Double the batch from one scan until it takes at least 3 ms, then take 11 batches and divide by batch size.

Cost grew roughly in proportion to width and premise count here. At depth 64 even one premise took about 6 ms
(6.01–9.67 ms across the fixed-body samples). Each paired binder can rescan both bodies for freshness
and rebuild them for substitution. At equal width the right spine also needs deeper recursion.
These local measurements establish neither a stack bound nor an end-to-end speedup. Assess deep inputs
and repeated misses before any adoption decision. No product change, rule, axiom, trust or pin change follows.

## T7 — One equality from a specialized conjunction at 11838

**The complete conditional instance passes on the updated #194. Each equality alone fails.**
Conjunction elimination would justify the last equality **under all five guards**. Even that
would leave four obligations at the [original assertion](https://github.com/aabaa/mizar-evo-formal/blob/e9c91ba79614befdf6c6377a54612ccd5848b903/tests/parsing/subsettrans/terms.miz#L241-L252).
The existing result remains **1/4**, with only 31790 accepted.

[Owner T7](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7862933756) ·
[Formal split of work](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7862937773) ·
[S5 inputs and controls](https://github.com/aabaa/mizar-evo-formal/blob/f2dd6638ea5171d968801f2c93148df7f1315ccf/docs/pilot-115-s5.md)

### What changes between the two checks

Write L and R for `pc_left` and `pc_right`. Open the four goal sets z, s, k, B at distinct
arbitrary values. In [PilotTokenProjection](https://github.com/aabaa/mizar-evo-formal/blob/e9c91ba79614befdf6c6377a54612ccd5848b903/tests/parsing/subsettrans/projections.miz#L83-L134)
keep those four arguments and simultaneously replace span, r1, kind, word by
L(z), R(z), L(R(z)), R(R(z)). With p = fol_pair(k,B), the instantiated guard G is the
ordered conjunction of the following five formulas.

1. z = src_token(s,k,B)
2. pilot_coordinates(fol_pair(s,p),s,p)
3. pilot_coordinates(p,k,B)
4. pilot_split(z,L(z),R(z))
5. pilot_split(R(z),L(R(z)),R(R(z)))

The complete result is (L(z) = s ∧ L(R(z)) = k) ∧ R(R(z)) = B. The last equality in the
collected tree is identical to the requested equality. Both guards also match structurally.
Neither comparison requires unfolding a definition. The original goal retains only guard 1.
The earlier coordinate and split assertions supply no evidence here. A checked application
establishes formation, leaving the four mathematical hypotheses to prove.

[Checkpoint](../../crates/mizar-kernel/src/checker.rs#L5818-L5896) first tries whole formulas.
After fresh opening, [inference](../../crates/mizar-kernel/src/checker.rs#L6578-L6615)
can bind **all eight** variables from corresponding guard positions in either variant. The
complete simultaneous comparison succeeds for the three equalities. For a single equality
it compares an And against an Eq. The later fact-based attempt faces the still quantified
goal with no supporting facts. The [#194 fallback](../../crates/mizar-kernel/src/checker.rs#L5776-L5798)
takes whole universal leaves of an outer And. This law starts with All. These are different
operations, even though both involve a conjunction.

### Checks on the updated candidate

Processor `9b266be6d7fe0848bf4c5f0c2a35e84d8d72ac07`, tree `6317645c3356c4d41dbc3bb317177b25c4745551`.
Use Formal #125 (`e9c91ba7`, 388 items), SHA-256 prefixes `7febb48779a34832` for the package
manifest, `5cbaadff028c8eef` for terms.miz and `e57e400f2fd5ec0f` for projections.miz.
The original statement starts at UTF-8 offset 11838 and ends before 11958 (`c52f6bced03d6b44`).
The cited declaration starts at 2516 and ends before 4321 (`87fe27899e372f86`).
S5 used #183 `53d49bb5`. The earlier #194 `cc91e16f` and the #126 series of 417 items
are separate comparisons. No result below comes from those runs.

Use one scratch package per variant with the [release probe](https://github.com/aabaa/mizar-evo-formal/blob/e9c91ba79614befdf6c6377a54612ccd5848b903/tests/parsing/subsettrans/comparison/application.sh)
built against this processor. Run `application tests.parsing.subsettrans.terms 11838`.
Follow S5 P2 and P3 for the single-line replacements. Their statement hashes start with
`6cf49525dfe91f12` and `12977f6886170b23`. Keep the citation fixed. For the other two leaves
replace just the result. For each main variant delete one guard at a time with its adjacent
conjunction, change only the final B to k, or remove `, Part2` from the producer's final
justification. The latter keeps the cited statement intact.

| Scratch selections | Cases | Collected | Prefix passed | Selected proof passed | First stop on failure |
|---|---:|---:|---:|---:|---|
| G and all outputs | 1 | 1 | 1 | 1 | — |
| G and final equality | 1 | 1 | 1 | 0 | Selected proof |
| G and first or middle equality alone | 2 | 2 | 2 | 0 | Selected proof |
| One missing guard, both result shapes | 10 | 10 | 10 | 0 | Selected proof |
| Wrong final value, both shapes | 2 | 2 | 2 | 0 | Selected proof |
| Unproved producer, both shapes | 2 | 2 | 0 | 0 | Declaration 396 |
| Nested guard added directly, both shapes and both scopes | 4 | 0 | 0 | 0 | Collection |
| Separate scope control, both shapes and both scopes | 4 | 4 | 4 | 1 | Selected proof |
| Total | 26 | 22 | 20 | 2 | |

Collection requires a printed candidate. Trace [declaration replay and assertion entry](../../crates/mizar-kernel/src/checker.rs#L5334-L5356)
with GDB breakpoints at `definitions::{check,assertion,checkpoint}`. Both main variants pass
404 declarations, select slot 396 and reach checkpoint. The full result passes. The final
equality alone and the broken producer both report `kernel.theorem.unproved`. Only the
broken producer fails before assertion entry among these Kernel refusals. Collection stops
report `subset.source.unsupported_or_inconsistent` and give no Kernel verdict.

For the direct nested controls append ∃w. w = k ∧ w = B to the producer guard and its
Data assumption, and to G, then change only the target's w = B to w = w. Because collection
stops, isolate scope in a scratch theorem TSevenScope appended to projections.miz. Quantify
sets x,y,z with guard (∃w. w = x ∧ w = y) ∧ x = z ∧ y = y and conclusion x = z ∧ x = y
`by PilotSplitDef`. Select it at the same offset with x,y,z mapped to a,b,a and w renamed v.
After 207 declarations the complete instance passes. Replacing v = b by v = v fails.
For a ≠ b the changed guard holds while a = b fails. Asking only for a = b fails in both
variants. The full-result pair isolates capture. The [existing overlapping-ID test](../../crates/mizar-kernel/src/checker.rs#L6710-L6724)
also passed in the candidate's full run. No scratch proof counts as an original success.

For the unchanged four sites reuse the updated candidate's archived release outputs and
separate prefix checks (4 collected, 4 prefixes passed, 1 selected proof passed). The first
refusal at 11838, 18210 and 32207 is the selected proof. The post-write check at 31790 passes.
No auxiliary theorem for the original claim was attempted here. That comparison belongs to T4.

### Scope and cost of a possible check

Under [§14.7.5](../spec/en/14.formulas.md#1475-quantified-formulas),
[§16.5](../spec/en/16.theorems_and_proofs.md#165-proof-justification-by) and
[§20.4.2](../spec/en/20.algorithm_and_verification.md#2042-inline-assertions), a narrow
experiment could be confined to the selected assertion after existing checks miss.

1. Require a single explicit citation matching the original symbol and slot of a replayed,
   parameterless theorem with a unique unconditional body. Preserve visibility, application,
   state and proof checks. Never supply a failed earlier claim or retry it with this path.
2. For a shorter nonempty universal goal, open only its prefix at distinct variables fresh
   for the law, goal and local facts. Require implications on both sides. Infer one complete
   assignment from the entire ordered antecedent alone, outside nested binders. Leave free
   program values fixed. Reject undetermined variables and inconsistent repeated uses.
3. Apply [capture-free simultaneous substitution](../../crates/mizar-kernel/src/checker.rs#L5367-L5440)
   to the whole matrix. Require the complete antecedent up to binder renaming, including
   dependent guards. With that antecedent assumed locally, the checked theorem gives the
   full consequent. Descend only through its outer And nodes and compare one complete
   equality leaf to the whole requested result. Discharge the same antecedent and generalize
   only the fresh variables. Never export a witness, strip another connective or retain an instance.

This would cover all three individual leaves here and still miss the original. Matching only
word = B would leave six variables undetermined. Searching local facts for their values,
combining citations or recursively specializing new premises would greatly widen the problem.
A single-citation restriction could make adding a redundant citation lose a proof. Review
that case, permutations, malformed unused citations and scope collisions before adoption.

[#192](https://github.com/aabaa/mizar-evo/pull/192) compares an intact implication with a cited
local fact at a terminal theorem step, before opening or after normalization.
[#196](https://github.com/aabaa/mizar-evo/pull/196) compares an entire normalized disjunction
against one assumption in `prove_from`. Neither derives a component of a specialized consequent.
A disjunction never licenses choosing an arm by this argument.

Counting expression constructors in the dumps, specialization takes the guard from 34 to
41 nodes and the result from 11 to 16. A left-to-right scan sees two And nodes and at most
three equality leaves (4, 5 and 5 nodes). One assignment and one instantiated tree suffice.
After substitution a binder-free scan costs at most a traversal of that result plus the
guard comparison. Repeating inference per leaf would repeat guard work. Large repeated
actuals can expand the tree, and freshness and nested α checks can rescan bodies.

On Linux x86-64, Rust 1.99.1, dev opt-level 2, time fresh release-probe processes without
GDB using a monotonic clock. Warm each once then run full, last, last, full three times.
Median wall seconds (range) were 3.080 (2.931–4.440) and 3.085 (2.803–4.155) respectively.
These include loading, collection and replay on a shared host. They cannot isolate a matcher
delta. No new path was implemented or timed. Deep trees, repeated misses, corpus impact,
strict execution, independent R generation and integrated P⇒R were not measured here.
The Formal pin, trust base, axioms, proof rules and acceptance criteria remain unchanged.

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

## P2 — Matching a scoped uniqueness assumption in Checker

[Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7849495593) · [Investigation #187](https://github.com/aabaa/mizar-evo/pull/187) · Design only, base `3a3fa602`

**Can the label H stand for the entire antecedent already in the goal?**
Under [§16.3.3](../spec/en/16.theorems_and_proofs.md#1633-skeleton-decomposition-rules),
a match consumes one implication and leaves its consequent to prove. For
[means uniqueness](../spec/en/16.theorems_and_proofs.md#1661-existence-and-uniqueness)
this leaves x = y. The proposal changes only how Checker recognizes that antecedent.
This design leaves axioms, inference rules, acceptance criteria, pins and the TCB unchanged.

### Where to compare

On both local and linked routes, [correctness with order 1](../../crates/mizar-checker/src/source_sequent.rs#L3521-L3541)
builds ∀x,y ((P(x) ∧ P(y)) → x = y). Each [candidate](../../crates/mizar-checker/src/source_sequent.rs#L1908-L1954)
includes its result guard and every guarded case. Substituting the candidate for `it` preserves inner IDs.
After both `let` introductions, Law can add a claim without consuming the implication.
[Lowering H](../../crates/mizar-checker/src/source_sequent.rs#L3470-L3493) assigns independent IDs in each guard.
The [P4 trace](#first-mismatch-and-variable-correspondence) at `1938115c` reached the comparison at 3473
and diverged at And → Or → And → Exists in P(x), before any variable use.
The same check is at 3483 on this base. The trace explains the same-name and renamed failures
but cannot tell whether P(y) is correct without walking further.

Let `correctness` designate just the original implication beneath the two universals for this
outer proof call. Permit the fallback once, when both introductions have consumed their original
slots and that very implication is current. Do not infer eligibility from formula shape.
Theorem, existence and recursive claim calls retain exact comparison, including inside Law or Keep.
Keep label checks, [binding and freshness](../../crates/mizar-checker/src/source_sequent.rs#L3069-L3108),
typing and the implication check ahead of matching. A failed comparison keeps the same refusal
and publishes no label. A match emits the existing payload-free `Assume`, advances the goal once
and records H in the current block only. Preserve label order, child visibility and block truncation.

### A correspondence for each binder occurrence

1. Keep derived equality on the **whole** antecedent and H as the first check. On a miss,
   start with an empty stack of pairs. Compare the complete ordered conjunction in lockstep.
   Neither side may drop, duplicate, reorder or simplify a guard, including a dependent result guard.
2. Pair `All` only with `All` and `Exists` only with `Exists`. For the first slice require
   [recorded](../../crates/mizar-checker/src/source_sequent.rs#L3099-L3107) plain set binders
   (`Radix::Set`, trivial guard) on both sides. A missing entry or another domain fails the fallback.
   Reject reuse of a live ID on its own side. Push the two IDs for the body alone and pop on return,
   including failure. Discard all state after the comparison.
3. At each `Var`, look up each ID independently from the top on its own side.
   Bound uses must point to the same stack entry. Two absent IDs must be identical free slots.
   One absent ID always fails, even for numerically equal IDs. Never shortcut an equal subtree
   under a pairing. Its identical leaves could refer to different binders.
4. For the [P4 bodies](#reproduction-boundary), descend through `And`, `Or`, `Not`, `Implies`,
   `Eq` and `App` with identical tags, resolved application slots, arities and child order.
   Reject other variants on this path. In particular, do not zip enumerations by raw ID order.
   Leave global `DefinitionExpr` equality and ordering intact.

For local Left, the first 11260 pairs with 11352 in P(x). That pair has expired when
11260 pairs with 11413 in P(y). A global bijection would reject this valid reuse.
Conversely, matching only the occurrence of a bound variable would confuse the two witnesses
in a pair. Stack position preserves which witness occurs at each argument. The formal inputs
and introduced x,y remain fixed throughout both comparisons.

### Replay and specialization stay separate

[Kernel reconstructs both obligations](../../crates/mizar-kernel/src/checker.rs#L6137-L6188)
and [replays Assume](../../crates/mizar-kernel/src/checker.rs#L5662-L5701) using its own antecedent.
No H tree, renaming or new premise crosses that boundary. Only selected local labels join the ambient
guards alongside explicit item citations at the final step. [Existing specialization](../../crates/mizar-kernel/src/checker.rs#L5880-L5907)
can [infer instances](../../crates/mizar-kernel/src/checker.rs#L6490-L6527) of universal laws.
Here every binder must remain present. Do not instantiate, normalize, search citations, split
conjunctions into facts or try logical equivalence. Keep P6's Step-only question independent.

### Suggested units and adoption tests

**1. Comparison.** Reproduce the [P4 inputs](#reachability) on the intended base and freeze the first stop per case.
Exercise the private comparison separately, including both operand orders, each tree against itself,
nested outer versus inner uses, equal raw leaves with different binding status, and sibling reuse.
Test missing or mismatched binder metadata and unsupported nodes on a structural miss.
Confirm that exact inputs still work outside the fallback subset.

**2. Collection.** Connect only the designated assumption and check the matrix below for Left, Right and Get on
`direct sample indexed` and `imported source.parsing indexed`. Record entry, first mismatch,
emission of `Assume`, collection, Kernel result and downstream use separately. A later failure
must remain visible. No definition or subsequent use is predicted to pass solely from matching.
Isolate mutations with well-formed inputs. Use separate guarded examples for nontrivial result
guards and private comparisons for cases that cannot reach this point through source lowering.

| Control | Required observation |
|---|---|
| Both guards verbatim or consistently renamed, including Get's separate v scopes | Reach the next statement with one H and goal x = y. Require the same after renaming only Keep's x,y to s,t. |
| Original Keep, or a binder renamed to live z or k | Stop at binding (3073) before comparing H. No relaxation of rebinding. |
| Change a free input, capture it by using a bound witness, exchange witnesses, change a symbol, argument order or quantifier kind | Refuse at comparison. Repeat edits independently in each guard with the other intact. |
| Remove a binder from either operand, add an unused binder, omit either guard, repeat P(x) for P(y), or lose a required result guard | Refuse even when every remaining use matches. |
| Replace H by i = i | Refuse And versus Eq. Test reflexivity separately with the two self-comparisons and the passing [IdDef controls](#recovery-and-following-declarations). |

**3. Replay.** Retain [local](../../crates/mizar-test/tests/foundation_pin/m_seq.rs#L3952-L3999)
and [imported](../../crates/mizar-test/tests/module_imports.rs#L425-L460) proof controls, including
citation omissions, wrong types and duplicate candidates. Check that child labels cannot escape,
unrelated proof paths are unchanged and a matching H cannot prove an invalid uniqueness claim.
Recheck the P6 theorem controls without changing their citations. Require independent soundness
review and full regression verification before any adoption decision.

Compare base and candidate with recorded revisions, identical hashed inputs, toolchain, build profile,
machine, budgets and route order. Use P4 debug traces for attribution. Time repeated uninstrumented
runs separately, reporting sample counts, median and spread for collection and replay.
Separate exact hits, early misses, late P(y) misses and full α matches. Vary binder depth and repeated
guard size independently. Count node visits, stack probes and peak live pairs. A reverse scan can cost
depth per use. Account separately for metadata lookups and newly reached proof work. Hold adoption
on any unexpected phase or outcome change, lost control, budget breach or unexplained regression.

## Proof-local type aliases at item boundaries

The [Owner review of #190](https://github.com/aabaa/mizar-evo/pull/190#pullrequestreview-6420215088)
separates this Parser question from the diagnostic fix. An ordinary theorem suffices to expose both
failures. In a uniqueness proof the same alias can also stop lookahead **before** the alias.

### Minimal reproduction

Use main `9c95b8be96a0e6d35bf2ed92df5f5c9a8e142046`. In the
[Frontend fixture](../../crates/mizar-frontend/tests/determinism.rs#L497-L517), write each input
alone to `src/recovery.miz` with `PackageFixture` and call `run_frontend` with `ProviderSchedule::InOrder`
(edition 2026, no imports). Compare ordered diagnostics, then inspect direct `child_views()` and
their source slices. Repeated reads agreed on diagnostics and `snapshot_text()` on each revision.
These are syntax probes. Names such as T and z need no semantic binding for this observation.

In `theorem P: z = z proof type A = T; end;`, replace just the proof body as follows.

| Body | Main observation |
|---|---|
| `type A = T;` | `missing_end` and `missing_semicolon` at `type`. The proof spans only `proof` with empty recovery. `ItemList` owns the alias. The real `end` and `;` each draw `unexpected_top_level_token`. |
| `@[mark] type A = T;` | First `malformed_annotation` at `type` (“expected statement after annotation”). Only `@[mark]` forms an `AnnotatedStatement` in the proof. The same split follows. |
| `let w be set; type A = T; thus thesis;` | Stops at `type` after the let. Even the conclusion moves outside the proof. |
| `type A = set;` or `type A = ;` | Same split. The latter also diagnoses the absent RHS. |
| `type = T;` | No item split. `malformed_formula_expression` at `type` and `;`, with the real end in the proof. |
| `thus thesis;`, `@[mark] let w be set;` or `@eval(z) thus thesis;` | Clean proof through `end`. The diagnostic and conclusion are siblings. |

Both `type A = T;` alone and `definition type A = T; end;` are clean. Their
`TypeAliasDeclaration` parents are respectively `ItemList` and `DefinitionBlockItem`.
The split depends on position and the identifier after `type`, even without a valid RHS.

### Interaction with uniqueness lookahead

Use the [R4 reduction](#recovery-and-following-declarations) with the entire body between
`uniqueness proof` and its `end;` replaced by the indicated fragments, joined with spaces.
A denotes `type A = T;`, D denotes either `@eval(z)` or `@show_type(z)`, L `let w be set;`,
and C `thus thesis;`. Compare the same Frontend inputs with the
[reviewed #190 revision](https://github.com/aabaa/mizar-evo/blob/c5572233db5a0c5b158b2a3cb49c4a58a630b935/crates/mizar-parser/src/module.rs#L2646-L2774).

| Body | Main | #190 at `c5572233` |
|---|---|---|
| C or L C | Clean | Clean |
| A or L A C | `missing_end` and `malformed_term_expression` at `type`. No alias node | Same |
| D or L D C | `missing_end` at D | Clean, D is a separate proof child |
| D A or L D A C | `missing_end` at D. Both D and A become definition children | Same, now because lookahead reaches A |
| A `@eval(z)` | Stops at A. The diagnostic belongs to the definition | Same |
| `assume H: z = z;` with and without a following A | Stops at `assume` in both | Stops at `assume` only with A |

In the failing rows of this table the definition consumes the proof's end, Later loses its
`FunctorDefinition` and After remains an `ItemList` theorem. On the clean rows Later stays
in the definition. Moving A just after the proof end in the C control gives a clean definition alias.
Removing the proof end in the A row instead adds lexical `ScopeSkeleton(MissingEnd)`.
Compensating with an extra `end;` before After removes that count mismatch, yet both damaged
inputs still report syntax `missing_end` at A and preserve Later and After in their proper parents.

### Where the parser loses the alias

1. `is_item_start_at` delegates to [`item_head_position`](../../crates/mizar-parser/src/module.rs#L18097-L18109), which singles out bare
   `type` plus identifier. The [reasoning loop](../../crates/mizar-parser/src/module.rs#L2639-L2675)
   breaks before statement dispatch, even with definition checks off. Its leading-let exception
   cannot override the item test. In a correctness condition, [tail recovery](../../crates/mizar-parser/src/module.rs#L9064-L9092)
   can consume the alias through its semicolon because the [definition synchronization set](../../crates/mizar-parser/src/module.rs#L16019-L16024)
   omits this head.
2. After a prefix the item test consults only [ordinary item keywords](../../crates/mizar-parser/src/sync.rs#L7-L26).
   This lets `@[mark]` reach the [statement reader](../../crates/mizar-parser/src/module.rs#L338-L401).
   It consumes the prefix but `parse_statement_core_at` has no alias alternative. The next iteration sees bare
   `type`. Changing only the loop would leave even the bare form without a reader.
3. On #190 the extra `has_local_uniqueness_end` scan rejects an item keyword at **any** nesting
   depth, including `type A` after a diagnostic or inside a nested proof. Thus a valid earlier
   statement can lose its local end witness. Main has no such scan.

### Proposed Parser change and regression conditions

[§15.10](../spec/en/15.statements.md#1510-scoping-and-context-rules),
[§15.12](../spec/en/15.statements.md#1512-complete-syntax-ebnf) and
[§16.8](../spec/en/16.theorems_and_proofs.md#168-complete-syntax-ebnf) put the alias among
standalone statements. The [local production](../spec/en/20.algorithm_and_verification.md#2013-variable-declarations-var-const)
has no visibility or formal list. Limit this repair to the
[existing identifier form](mizar-parser/en/grammar.md#transparent-type-aliases).

- In reasoning bodies only, classify a candidate **before** the item break, looking through
  attachment annotations. Require `type`, identifier, `=`, a complete type and its own `;`.
  Use the same bounds in lookahead and dispatch. A bounded trial of the existing
  [`parse_type_alias_at`](../../crates/mizar-parser/src/module.rs#L4213-L4259) must consume the whole
  candidate without diagnostics or recovery. Bound the trial at the first unnested semicolon,
  stopping at a hard boundary even on malformed input. Discard trial events and diagnostics. Guard the
  head first because even its local mode allows `public` and template loci.
- Require a matching `end;` at this body's depth before treating the alias as local. Reuse #190's depth and
  branch checks, including for an alias reached without an earlier introduction. Let a scan
  begun earlier step over exactly the complete declaration at a statement start, including
  after D without an intervening semicolon. Track nested reasoning separately. An inner end
  cannot close its parent. Reuse the result within that body to avoid scanning the suffix per alias.
  Keep the existing missing-end veto and leading-let behavior for introductions.
  In definition proofs retain the veto for aliases too. Use this check for A independently of
  whether introductions are eligible. Keep #190's permissions for other statements unchanged.
  Leave other
  item starts, definition-only heads such as `func`, foreign branches and EOF as barriers.
  On uncertainty keep recovery at the boundary. Leave [P5](#p5--local-recovery-across-definitions)
  and global item detection unchanged.
- Pass the confirmed head only to the reasoning call of the statement reader. At its core
  emit one `TypeAliasDeclaration` through the semicolon, wrapped in `AnnotatedStatement`
  only for a real prefix. A failed prefix must leave a following item untouched. Keep the
  [diagnostic reader](../../crates/mizar-parser/src/module/annotations.rs#L587-L641)
  first. Each complete D remains a separate child without a semicolon under [§21.6.1](../spec/en/21.source_code_annotation_and_atp.md#2161-eval).
  Keep `then` restricted to linkable statements. Module, definition and Algorithm paths stay separate.

Require clean, repeatable trees with exact child order and spans for the valid rows above, consecutive
aliases, a following `let x be A;`, aliases in `existence`, nested proofs, `now`, `hereby` and case
bodies. Exercise both diagnostics on each side of A, before and after annotated introductions.
Retain #190's alias-free controls and assert Later and After ownership independently of diagnostic counts.

Reject missing name, `=`, RHS or semicolon, `then`, visibility and left-hand formals in proof position.
Keep [definition formals](../../tests/fixtures/m-alias/types.miz) valid. Retain errors for empty or
unclosed diagnostics, omitted or extra ends, the compensated edit above and a missing proof end
before a module alias followed by another theorem. Check that recovery never claims that outer alias
as a proof child or skips the theorem. Distinguish unrecoverable surplus ends from recovered trees.

This proposal changes no proof rules or coverage. [Resolve's collector](../../crates/mizar-resolve/src/symbols.rs#L402-L425)
visits direct module and definition children. Before adoption check that no proof alias is published,
used as evidence or silently ignored to admit a proof. Binding, expansion and proof acceptance require
separate review. A clean parse establishes none of them.

## P1 — Where theorem assumptions stop

[Owner request](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7857822752) ·
[Formal #126 observation and Same](https://github.com/aabaa/mizar-evo-formal/blob/bbcdbb2801fb2b9efe5f67181c07c46547ce13e1/docs/original-connection-design.md#reproduction-and-first-stops)

**Expanded PcGetStored and Same fail the same exact comparison as Get uniqueness.**
The first unequal field in each is the ID of an existential binder. All three
claims have already lowered, and the current goal is an implication.
[PR #193](https://github.com/aabaa/mizar-evo/pull/193) describes a fallback only for
the original uniqueness implication. Neither theorem would qualify. This investigation
measures the unchanged collector and makes no prediction about a subsequent proof.

### Reproduce the three comparisons

Use [#183 at 53d49bb5](https://github.com/aabaa/mizar-evo/tree/53d49bb51143d03f3f692177904b2c00d81f3b2e)
(tree `9fcdbb89`) with [Formal bbcdbb28](https://github.com/aabaa/mizar-evo-formal/tree/bbcdbb2801fb2b9efe5f67181c07c46547ce13e1)
(tree `1d9ff177`). Use the [R3 probe build and commands](#reproduce-the-comparison)
with four jobs, Cargo 1.99.1, unoptimized dev, debug level 2 and Mizar edition 2026.
The reused probe sources match Formal's direct.rs and the imported.rs generated
by [imports.sh](https://github.com/aabaa/mizar-evo-formal/blob/bbcdbb2801fb2b9efe5f67181c07c46547ce13e1/tests/parsing/subsettrans/comparison/imports.sh#L42-L78).
Run each change independently on both routes. Record exit, streams and collection
count outside GDB. Use GDB 15.1 separately for the first comparison in the target block.

- Take the [parsing prefix](https://github.com/aabaa/mizar-evo-formal/blob/bbcdbb2801fb2b9efe5f67181c07c46547ce13e1/formal/source/parsing.miz#L5231-L5258)
  up to but excluding PcGetStoredNonzero. Follow [original.py](https://github.com/aabaa/mizar-evo-formal/blob/bbcdbb2801fb2b9efe5f67181c07c46547ce13e1/tests/parsing/subsettrans/comparison/original.py#L74-L100)
  for dependency order, local flattening and linked imports. Keep this folded control.
  For expansion, replace only the first two `get_conflict(R, k)` in PcGetStored
  (statement and Data) by the [parenthesized existential from PcGetValue](https://github.com/aabaa/mizar-evo-formal/blob/bbcdbb2801fb2b9efe5f67181c07c46547ce13e1/formal/source/parsing.miz#L5281-L5285).
  Keep Exact folded. Append GetConflictDef after Compare in Common's citation list.
- Use Same from the Formal observation as a standalone module on each route. For the
  folded control, prepend a definition with `let a be set` and predicate
  `HasDef: has_value(a)` whose means body is the original existential.
  Replace that existential in the statement and Data by `has_value(a)`. Preserve Witness.
- Reuse [P4's Get after Law](#reachability) with both guards in H, including
  its renamed, free-input, capture and live-name controls. This supplies a
  uniqueness comparison on the very same binaries.

### First return and scope

In [the measured Checker](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-checker/src/source_sequent.rs#L3425-L3482)
select `Definitions::proof` under `item` at 3857 for Data (413 prior items for
PcGetStored, zero for standalone Same), or under `correctness` at 3531 for H (order 1).
At 3438 record `*slot` and `*v`. At 3473 inspect `**p`, `claim`, `**body`, scope,
steps, labels and `*has_take`. Trace the derived DefinitionExpr equality calls
at 1832 until 3474 (return) or 3476 (record Assume). At both `9c95b8be`
and `1058375a` the [same comparison](../../crates/mizar-checker/src/source_sequent.rs#L3477-L3492)
is at 3483. The table gives the call order through the first unequal field.

| Block | Completed steps and live labels | Comparison | Consequent still pending |
|---|---|---|---|
| PcGetStored, Data at line 5236 before flattening | Three Lets, no labels | And → App 41 → three equal Vars → Not → Exists | pc_get(R, k) = a |
| Same, Data at line 5 | One Let, no labels | Exists | a = a |
| Get uniqueness, H | Two Lets and claim Law, only Law | And → Or → And → Exists in P(x) | x = y |

All return at 3474 with `has_take` false, before the existential body, label
insertion or goal advance. Collection never reaches the next claim (Read or Witness) in either theorem. The later
theorem check for a `take` at 3858 cannot explain this stop. No sequence reaches
Kernel. This is the [exact antecedent check](mizar-checker/en/source_sequent.md#local-definitions)
at the [implication introduction](../spec/en/16.theorems_and_proofs.md#1633-skeleton-decomposition-rules).

[Binding](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-checker/src/source_sequent.rs#L3060-L3098)
assigns a source quantifier the resolved arena length plus its identifier node index.
[Formula lowering](https://github.com/aabaa/mizar-evo/blob/53d49bb51143d03f3f692177904b2c00d81f3b2e/crates/mizar-checker/src/source_sequent.rs#L3224-L3257)
restores the enclosing scope after each quantified body. Each proof `let`
starts at the current scope length and takes the corresponding All ID.
Those slots remain free **within** both operands. Data's inner names get fresh
IDs and leave scope again before comparison. Numbers below are specific to
these inputs. Each row also held with only the inner names in the assumption renamed.

| Input and route | Arena length | Initial slots → live outer IDs | Inner IDs in antecedent → assumption, in binder order |
|---|---:|---|---|
| PcGetStored local | 121265 | R,k,a = 0,1,2 → 177053,177055,177057 | v,w = 177073,177075 → 177135,177137 |
| PcGetStored linked | 98472 | R,k,a = 0,1,2 → 143094,143096,143098 | v,w = 143114,143116 → 143176,143178 |
| Same, both | 146 | a = 0 → 150 | v = 155 → 176 |

For Same the complete comparison is ∃155 (155 = 150) against ∃176 (176 = 150).
For PcGetStored, v and w supply the third argument of the first and second
inner fol_value respectively and both operands of the disequality. Inside
w's body, v is one level out and w is nearest. R and k still refer to the
introduced universals. Get uniqueness keeps R,k,x,y at 0,1,2,3.
The first copied binder pairs with two distinct H binders in disjoint scopes,
12813 → 12940 and 13034 locally, 12683 → 12810 and 12904 linked.
These reproduce [P4](#first-mismatch-and-variable-correspondence) on #183.

### Controls and limits

For a separate check of the complete captured operands, express each bound
use by distance to its enclosing binder, leaving free IDs, tags, application
slots and child order intact. The table reports both routes. Change Data alone
unless stated otherwise. A collection refusal here means exit 1 with
`subset.source.unsupported_or_inconsistent` and no completed count.

| Input change | First outcome | Difference after accounting for scope |
|---|---|---|
| Same and expanded PcGetStored, verbatim or rename v to u and w where present to t, including uses | Refusal at 3474 | None |
| Same with b added after a in both the universal and let | Refusal at 3474 | None. The inner IDs are 161 → 184 |
| In that two-input control change v = a to v = b | Refusal at 3474 | Free 154 → free 156 |
| Original Same with v = v | Refusal at 3474 | Free 150 → nearest binder |
| Expanded PcGetStored, first inner fol_value only, change k to R or v | Refusal at 3474 | Free k → free R or outer existential v under w |
| Rename the binder v and its uses to live a in Same or k in expanded PcGetStored | Earlier refusal at 3063 in bind | No complete claim |
| Folded PcGetStored and folded Same | 3476, then success with 414 and 2 items respectively | Exact match |
| Original Same with both existentials for v replaced by a = a, or separately with the entire proof replaced by a semicolon | Both check one item | Exact match at 3476, or no assumption |
| Folded PcGetStored with both occurrences of the negative guard in statement and Data replaced by k = k | 3476, collects 414, then `kernel.theorem.unproved` | Exact match on the changed antecedent |

Get uniqueness with H gave the same separation. Verbatim and renamed operands agree by
scope. Changing k to R or v in P(y)'s first existential leaves a free-slot
change or capture, masked by the earlier P(x) ID mismatch. Rebinding k stops
at 3063. Thus the shared first failure can hide a different assumption.
Across 21 cases per route, 13 stop at 3474 (seven agree by scope, six differ),
three reject a live name, four check and one reaches a Kernel refusal.
Any extension beyond [the uniqueness design](#where-to-compare) needs a separate decision.

## R3 — Separate draft for theorem assumptions

[Owner scope](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7858468760) · Design and control plan only

**Can Data advance the original theorem implication without changing what
Kernel must prove?** [#198](#first-return-and-scope) stopped before Read in
expanded PcGetStored and before Witness in Same. The proof `let` slots retain
the original universal IDs. Lowering Data allocates distinct inner IDs even
for verbatim binders. The first unequal ID explains the early return but
does not establish agreement of the bodies or a subsequent proof result.
The [uniqueness slice](#where-to-compare) must leave both stops intact.

### Proposed experiment and boundary

For a separately authorized trial, select only the [outer theorem block](../../crates/mizar-checker/src/source_sequent.rs#L3861-L3878).
Allow one comparison opportunity at the original implication after peeling
only its leading universals by checked `let` steps. A completed claim does
not advance the parent goal. Never derive eligibility from the shape of a
child, a consequent or a goal exposed by `take`. An exact match also consumes
the opportunity. Keep correctness proofs, recursive claims and other proof
profiles on their respective baseline paths.

Retain [the existing order](../../crates/mizar-checker/src/source_sequent.rs#L3469-L3493)
through label checks, lowering and implication selection. On a structural
miss only, apply [P2's scoped walk](#a-correspondence-for-each-binder-occurrence)
to the whole antecedent and Data with fresh state. Keep a, or R, k and a,
fixed. Failure keeps the same refusal without publishing Data. Success
emits one `Assume` and makes Data visible locally, leaving a = a or
pc_get(R, k) = a. Preserve the [theorem profile](mizar-checker/en/source_sequent.md#local-definitions)
requirement for a `take`, which can occur later in Witness or Common.
[Replay](../../crates/mizar-kernel/src/checker.rs#L5662-L5701) still requires
each child and uses the original premise with the existing citation rules.

### Paired controls before any activation

Reproduce [all 21 inputs per route](#reproduce-the-three-comparisons) on
the recorded #183 and Formal revisions. Repeat on `a061ec62` and any trial
with identical input hashes, build settings and both probe commands.
Keep a uniqueness-only arm separate. Reconcile the [observed partition](#controls-and-limits)
on each base before comparing deltas. Change only Data unless indicated.

| Control | Required distinction in a theorem-only trial |
|---|---|
| Same and expanded PcGetStored verbatim and consistently renamed, plus unchanged two-input Same | Only these five of the 13 comparison stops per route may advance in the original matrix. Check Data and the next statement separately from completion. |
| Same with free a changed to b or to bound v, expanded PcGetStored with k changed to R or v | Reject at comparison. Distinguish free substitution from capture under one or two binders. |
| Rename a binder to live a or k | Preserve the earlier binding refusal. No complete operands exist. |
| Get uniqueness with H | Keep all outcomes of the chosen base, including independent sibling scopes. Never attribute a uniqueness change to theorem matching. |
| Folded controls, reflexive Same and proof omitted | Retain the four successes and distinguish exact matches from no assumption. |
| Folded PcGetStored with the negative guard changed to k = k on both sides | Retain collection of 414 items followed by `kernel.theorem.unproved`. This exact hit exercises no α walk. |

Add targeted pairs beyond #198. Exchange outer v and inner w uses, remove
a guard, change quantifier kind or change a resolved argument position.
Require comparison failure after successful lowering. Test identical raw
leaves at different binder positions and unsupported metadata directly if
source cannot express them. Repeat a valid rename in a nested claim and
after an earlier exact assumption. Both sites stay exact. Check a missing
implication, duplicate label and [escaping child label](../../crates/mizar-test/tests/module_imports.rs#L2960-L3018)
at their original stages. Remove Witness and its citation from Same to
isolate the later missing-`take` refusal. Separately keep Witness and change
only the theorem consequent to a ≠ a. Require Data to advance and Kernel
to reject the false goal. Preserve a failing child even under a trivial goal.

Record the first failing check, live slots and binder positions, label and
step counts, residual goal, completed collection, Kernel verdict and first
unreached use per case. Trace separately from repeated timings. Bound extra
work to one P2 walk per eligible miss. Sum node pairs and depth-dependent
probes across theorems, varying count, depth and width independently.
Separate peak stack, memory, collection time and newly reached replay time.
Hold activation for unexplained deltas, cost overruns or missing negative
controls. Reconcile parallel investigation results by revision and phase
before independent soundness review, full regression and Owner decision.

## P2 — Matching the complete implication cited by a terminal step

[Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7849495593) · [Investigation #188](https://github.com/aabaa/mizar-evo/pull/188) · [Owner supplement](https://github.com/aabaa/mizar-evo/pull/192#pullrequestreview-6420214721)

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

At the final step of a [theorem proof](../../crates/mizar-kernel/src/checker.rs#L6124-L6131), require
successful replay of all earlier steps, no item citations and no declaration guards. Validate **all**
[references](../spec/en/16.theorems_and_proofs.md#165-proof-justification-by) before matching
or searching. An invalid reference or failed child blocks the proof even if Step would match.
Preserve every witness and application check. [Visibility](../spec/en/16.theorems_and_proofs.md#1642-scope-and-visibility)
alone supplies no premise.

**Initial experiment only.** Restrict the trial to exactly one local citation to isolate each check.
[Collection](../../crates/mizar-checker/src/source_sequent.rs#L3332-L3351) appends a slot for each
occurrence. Under a count limit, repeating Step or adding an unrelated valid citation could
disable the new path. This risk is unmeasured.

**Product proposal.** At each check, compare the [remaining thesis](../spec/en/16.theorems_and_proofs.md#1632-the-thesis-keyword)
G independently against each explicitly cited local fact F. A single F must supply the complete
implication, either bare or as a top-level conjunct. A miss on one fact cannot veto another.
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
  As in the [whole-disjunction proposal](#small-reproduction-and-proposal-for-review),
  compare the entire normalized goal modulo α before decomposition. Keep the implication
  checks at this handoff without changing `prove_from` or its treatment of disjunctions.

At either point use conjunction elimination only as needed, then identity up to
[bound renaming](../../crates/mizar-kernel/src/checker.rs#L6490-L6511) on the **entire** pair.
Pair like quantifiers in scope at a shared fresh variable. Keep free inputs, outer references,
symbols, argument order, both guards and the conclusion fixed in the compared views.
Never mine a disjunct, unopened binder or nested conditional, combine guards across facts,
or invoke general logical equivalence. A hit closes only G. If neither check finds a match,
discard temporary views and pass the original premises, citations and goal to unchanged search
with its original fuel.
No new axiom, rule, evidence source, trust boundary or acceptance policy is proposed.

### Implementation units and adoption tests

1. Separately review and freeze the baseline and source controls. Confirm both probes reach
   the terminal call with a proved Step before attributing any failure to matching.
2. Isolate the pre-opening comparison. Expect the bare α-match to close and the wrapped
   failure to remain. Check the actual raw trees before crediting that prediction.
3. Add the normalized comparison separately. Require both Step-only finishes to pass for
   Left, Right and Get locally and linked, and in the reduction. Attribute each recovery to
   its first hit. Preserve the Keep-only and joint successes. In the single-citation trial,
   Step with Keep still uses the existing route.

For product adoption, test both goals with Step as a bare implication and inside a conjunction,
locally and linked. Extra is an admissible but unrelated local fact. Use refusal controls with
no alternative proof.

| Final citations or proof condition | Required outcome |
|---|---|
| Step alone, Step twice, Step then Extra, Extra then Step | Accept from Step in all four cases |
| Extra alone or no citation, with Step visible | Reject at the terminal goal |
| Step with an inadmissible reference in either order | Reject during citation checks before search |
| Step cited but its child proof fails | Reject at the child before using Step |

For both shapes test exact identity and consistent inner renaming, then mutate **only the goal**
with Step unchanged. Change a free input, capture a free use under an inner binder, remove
either required guard in turn, or change the conclusion. Also hide the candidate under a
disjunction and leave a nontrivial extra goal conjunct. Require no match. For terminal refusal
require `kernel.theorem.unproved` at the finish with Keep visible but uncited and no alternative
proof. Separately preserve out-of-scope label rejection, P4 stops and the propositional guard successes.

Compare baseline, each unit and combined results with fixed processor revisions and trees,
Formal inputs and hashes, probe commands, toolchain, profile, hardware and four build jobs.
Replay all 136 records and explain every delta by phase and target. Use separate untimed traces
and repeated interleaved runs after warm-up. Report sample counts, median and tail latency,
peak memory and counts of visited conjuncts, normalizations, α-comparisons and fallback calls.
Separate no candidate, early hit, normalized hit and late miss. Vary guard depth and conjunction
width independently, including the normalization boundary. Charge repeated work on misses.
Require deterministic results, unchanged search limits, no unexplained regression, full solver
regression and independent soundness review before adoption. Cost and downstream effects remain open.

## R3 — Scope-preserving comparison in Checker

[Owner scope](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7858468760) · Design only on `a061ec62`

**Share the comparison rule. Each caller must justify where it applies.**
In [#198](#first-return-and-scope), the first unequal existential ID hid both
consistent renamings and changed assumptions. Matching that ID alone cannot
distinguish them. Compare two complete, already lowered operands in the same
environment, the current implication's antecedent and the labeled assumption.
Leave global equality, ordering, proof search and Kernel α comparison alone.
This proposal needs no shared API or persistent binder table. Kernel option B
remains a separate medium-term candidate.

### Eligibility and result

The only first use is [#193](#where-to-compare). The outer `means` uniqueness
proof must have introduced both original candidates and still face the original
implication. An intervening proved claim can leave it current. Its child block
cannot inherit eligibility. Match the ordered P(x) and P(y) together, including
every case and dependent result guard. Consume this opportunity even on an
exact hit. Existence, theorem assumptions (including Same and PcGetStored),
nested proofs and subsequent implications retain the current exact check.
General `assume` requires its own draft, controls and Owner decision.

1. Preserve [label checks, lowering and implication selection](../../crates/mizar-checker/src/source_sequent.rs#L3469-L3493).
   Binding a live name still fails [during binding](../../crates/mizar-checker/src/source_sequent.rs#L3069-L3081).
   Try structural equality first, even outside the α subset. Only an eligible
   miss permits one additional walk from the root.
2. Apply the [P2 node and binder rules](#a-correspondence-for-each-binder-occurrence).
   Keep the same ordered constructors, resolved symbols and arities. Pair
   like quantifiers with recorded plain set domains and trivial guards for
   their bodies alone. Resolve each use independently on its side. Require
   the same enclosing binder position or the same free ID on both sides.
   Formals and introduced slots stay free here. A free/bound pair is capture,
   even with identical raw leaves. With two witnesses, the outer use cannot
   match the nearer one. Discard each pair on exit, including failure, so the
   copied ID in P(y) can acquire a different partner than in P(x).
3. A mismatch, unsupported node, missing metadata, active ID reuse or
   incomplete walk leaves the original refusal in force. Publish no step or
   label and do not advance the goal. Never retry with a guard removed.
   On success take the existing [implication step](../spec/en/16.theorems_and_proofs.md#1633-skeleton-decomposition-rules)
   once. Emit payload-free `Assume`, register the local label and leave the
   consequent to prove. [Kernel replay](../../crates/mizar-kernel/src/checker.rs#L5662-L5701)
   uses its own antecedent. No proposed renaming supplies evidence.

### Upper bound on additional work

An exact hit or ineligible site adds zero walks. For an eligible miss let n
be the smaller operand's node count by occurrence, q and v the quantifier
and variable pairs visited, d the maximum live binder depth, h the smaller
tree height and m the size of Checker's ordered quantifier map.

- Visit at most n node pairs, checking arity before descending. At most
  2q metadata lookups, qd live-pair inspections for duplicate binders and
  2vd inspections for variable resolution give
  O(n + q log(m + 1) + (q + v)d) time including the walk. Deep binder chains
  alone can incur quadratic work. Do not clone, normalize or enumerate renamings.
- Keep at most d live pairs and O(h) traversal frames, including connectives.
  These bounds give no machine stack safety guarantee. Measure deep
  negations as well as deep binders and wide late misses. Sum visits and probes
  across all eligible sites in a collection, including repeated occurrences.
  Keep existing resource limits. An exhausted budget cannot establish a match.

Use the [P2 adoption controls](#suggested-units-and-adoption-tests) and account
for newly reached replay separately. [Draft #199](https://github.com/aabaa/mizar-evo/pull/199)
at [8ead765b](https://github.com/aabaa/mizar-evo/blob/8ead765bfed2c4dd9924be2c8b04028bb015ff6e/crates/mizar-checker/src/source_sequent.rs#L2409-L2447)
reports that Left, Right and Get pass H then stop at `kernel.definition.uniqueness`.
Their downstream uses remain unreached. That result covers its own branch only.

## Common test conditions for local proposition reuse

[12/19 second review, R4](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7858468760) · [Scope](../spec/en/16.theorems_and_proofs.md#1642-scope-and-visibility) · [Justification](../spec/en/16.theorems_and_proofs.md#165-proof-justification-by)

### Citation controls on the unchanged Kernel

Run `cargo test -p mizar-test --test module_imports local_proposition_reuse_checks_citations_before_the_terminal_goal -- --exact`.
The [test](../../crates/mizar-test/tests/module_imports.rs) sends one import-free theorem through
both local and imported collection. For arbitrary sets x, z, w let P = x ∈ z, Q = z ∈ w and R = x ∈ w.
Use F = (P ∧ Q) → R and F = P ∨ Q separately. Assume H stating F, take x for the existential
witness t in F(t,z,w), prove Extra (x = x), then prove Step stating F by H in a child block.
Check the child reference and ordered terminal slots (H = 0, Extra = 1, Step = 2), with no item citations.

| Change from finishing by Step | First required result on both routes |
|---|---|
| None, repeat Step, or add Extra in either order | Accept. Preserve every occurrence. |
| Replace Step with Extra or omit all references | Collect, then reject the finish despite visible H and Step. |
| Add unknown Lost or the visible variable x in either order | Stop at `checker.definition.citation`. Kernel is unreached. |
| Finish by Step and H | Accept. Changing only the child citation to Extra must fail replay despite H at the finish. |
| Keep Step fixed and change only the goal | Reject either missing antecedent conjunct, reversed R membership or R alone. For Or reject either arm alone, a changed second arm or their conjunction. |

Both replay failures and unsupported goals return `kernel.theorem.unproved`. Use the paired successes
to isolate the change. These propositional controls can pass by Boolean reasoning. They establish
neither a new matcher hit nor behavior across module dependencies.

### Separate observations for candidate trials

Validate the entire reference list, scope, applications, witnesses and child proofs before reuse.
Record the first stop and every unreached stage separately from a comparison miss. Record original
and normalized operands with binder IDs, active premises, selected slots, first hit and final verdict.

* [Implication](#two-checks-at-the-theorem-block-boundary) — compare at the terminal handoff before
  opening, then in temporary normalized views. Cross bare and reflexively wrapped goals and facts.
  Require one complete implication for the remaining goal. A surviving extra goal conjunct blocks reuse.
* [Disjunction](#proposed-check) — observe each positive-fuel call after normalization, conjunction
  splitting, local equality elimination and a Boolean miss, before trying either arm. Compare one
  complete ordered Or per premise. Keep the three full restatements separate from the seven branch
  consequences. Reuse the dedicated trial's results only for its recorded inputs and revision.

For each path require identity and consistent bound renaming to match. Change one free argument,
capture it under a binder, change binder kind, drop a guard or alter the conclusion or default.
Require a miss, also for a candidate hidden inside a disjunct. Require final refusal only where
independent search cannot prove the goal. On every miss compare the fallback inputs, call order,
remaining fuel and cutoff with the baseline at the same call. Charge no search fuel for comparison.

### Cost comparison

Fix processor SHA/tree, input hashes, route, toolchain, profile, host, stack limit and four build jobs.
Vary premise count, connective width, association and binder depth independently, including depths
63, 64 and 65 around normalization fuel 64. Separate absent candidates, first and last hits,
normalization-only hits, late mismatches and repeated recursive misses. In untimed traces count
visited nodes, scans, substitutions, normalizations, α comparisons and fallback calls per attempt
and cumulatively per proof. Record peak recursion depth separately from stack high-water bytes
in an isolated process, retaining overflow and timeout as incomplete runs.
After warm-up interleave baseline and candidate without tracing on an otherwise idle host.
Report sample count, median and p95 for comparison, normalization and end-to-end time separately,
plus peak RSS. Reconcile verdicts and first stops before interpreting timings. Cost, common
implementation and adoption remain open.
