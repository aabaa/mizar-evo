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
