# X1 evidence for multiple arguments and dependent types

**AB3 decision for [#228](https://github.com/aabaa/mizar-evo/issues/228).** Neither design
requires exactly one Algorithm argument at the common evidence or authentication boundary.
No arity correction is needed before Stage 1. The decisive distinction is between checking
a complete binding against independent authority and recovering it from a reduced goal.
Only the former works. Neither design supplies a general Algorithm call encoding today.

This confirmation follows the [Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7879465295)
and [Formal handover](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7879465470).
It reuses the [preparation report](https://github.com/aabaa/mizar-evo/pull/219#issuecomment-7878596970).
That report assesses the planned controls. It records no X1 Stage 2 authentication.

## Authority and classification

- **Normative.** [§20.1.1][syntax] allows an empty or nonempty parameter list.
  [§20.1.2][transfer] and [§20.4.1][contract] require positional immutable inputs, frozen
  dependencies, normalized guards, preconditions and the actual normalized result.
  [§21.7.1 and §21.7.5][kernel] govern exact evidence checking and its trust limits.
- **Adopted design.** [#213](https://github.com/aabaa/mizar-evo/pull/213) names the handoff
  a proposal. The [Owner adopted it](https://github.com/aabaa/mizar-evo/pull/213#issuecomment-7870263012)
  as the X1 design baseline. References to [S0, reasoning boundary][s] use merged
  `13a4d84d`, identical here to the adopted text. S0 lines 85–105 and 158–176 distinguish
  the future entry from native search and existing payload checks.
- **Preparation proposal.** [#219](https://github.com/aabaa/mizar-evo/pull/219) at
  [P, Stage 1 preparation][p], lines 3–33, inherits S0. Its fixed trial requirements
  govern observation. Its JSON manifest and records describe runs (124–129).
  Candidate encoding, concrete selectors, checker implementation, isolation and independent
  witness route remain open (P 60–65, 236–244, 316–321 and S0 129–143).

Line numbers below refer to those fixed files. The last two rows distinguish the existing
producer path behind the comparison from requirements in the two designs.

| Location | Class | Effect and scope of the restriction |
| --- | --- | --- |
| S0, Obligation authority and candidate producer, 97–125 and Evidence consumers and refusal, 127–156 | (iii) common evidence and checking | One selected obligation can have many binders. Explicit scoped actuals, arity checks, ordered operands, original formulas and side conditions apply at each use. No prescribed input count. |
| S0, Concrete acceptance questions, 180–213, 222–230 | (i) control input only | The two nested unary `pc_right` reads in #133 fix occurrence paths for that goal. #138 already maps three Slots binders and two helper binders, and family 4 distinguishes swapped actuals. These are formula applications, with no implication of Algorithm support. |
| P, Candidate boundary, Generation procedure and Parallel observation, 12–33, 37–65, 77–81 | (iii) common evidence and checking | One candidate per obligation and method can carry ordered operands and simultaneous mappings. Missing authority blocks input. No singleton field or default first argument follows. |
| P, Generation procedure 42, plan 112, trial expansion 168, 193, 223, 228, 231 | (i) control input only | Obj selects the import-free unary input, its deterministic route, and families 1 and 9. No invented premise in Obj. This fixes the trial inventory only. |
| P, Bounded object-return control, 246–263, 264–273, 274–290 and exit 292–298 | (i) control input only | Historical helper, new positive, paired shortage and mandatory exit all refer to that same input. The one actual of reflexivity is a rule instance, independent of the number of Algorithm parameters. |
| [Bounded source return postconditions][generator], [generator.rs][arity] lines 1591, 1628–1630, 1833–1855, 2935–2960 | (ii) limited generation path | The singleton slice pattern refuses zero or multiple parameters with `algorithms.postcondition.unsupported_core`. The flat return case builds one object guard and local premise. This limits VC production here, with no evidence of dropping extra arguments and accepting. |
| P 29, 249–260, 278–286 comparison context, [local return projection][projection] lines 445–457 | (ii) limited generation path | The existing handoff builder regenerates the VC and projects one parameter, one guard and variable zero. Reusing that projection unchanged would block generalization. P references the builder's ownership boundary and retains helper results separately. It does not adopt this profile as the common interface. |

Thus no **(iii)** location imposes unary arity. One result, one obligation and one
schema actual count different things. Neither the current generator nor the helper establishes
what other routes or processor revisions can reach.

## Reconstruction against an independent input

These are paper comparisons. Only Obj is a retained Algorithm control. The other examples
are unmeasured, outside the twelve families. Call notation identifies executable occurrences.
It introduces no logical function symbol or claim that a call ran.

For each row, compare the original declaration, return occurrence and clause with the
Checker/VC snapshot, including the whole signed goal, available premises, path and reaching
versions. At a caller, separately match the selected callee and call occurrence, ordered
operand paths, caller identities and normalized bindings. A declaration VC has symbolic
parameters and no caller to invent. Evaluate ordinary operands once left to right, transfer
to slots in dependency order, then check requires. Use the resulting **simultaneous** map
for capture-free formula instantiation. Separately substitute the normalized return for
`result`. Assume admitted storage preserves the displayed values where used below.

| Case and ordered correspondence | Positive clause and derived goal | Guards, origin and dependencies to match |
| --- | --- | --- |
| Zero, value-returning `constant()` at site C0, `[] ↦ []` | `result = c`, return the same closed object constant `c`, giving `c = c` | Check zero slots explicitly. Retain the resolved constant declaration, its availability, object/result guard, return and clause. No parameter premise. This still has a result and a VC. |
| One, [Formal #143](https://github.com/aabaa/mizar-evo-formal/pull/143) [Obj source][obj], `lib_identity_probe(a)` | `result = a`, `result := a`, hence `a = a` | Both occurrences use the original scoped object binder. Preserve its guard, return correspondence and full context. No import or caller. A hypothetical call at C1 with `u` would map `[a] ↦ [u]` and yield `u = u`. |
| Two, first return, `pick(x,y)` at C2, `[x,y] ↦ [u,v]` | `result = x`, return `x`, giving `x = x` and instance `u = u` | Retain both object guards, declaration positions, operand origins and result typing. Return reads the first binder. The second slot survives even though absent from the equality. |
| Two, second return, same C2 and mapping | Same `result = x`, return `y`, giving `y = x` and instance `v = u` | Only the return operand changes in source. Its edge now targets the second binder. With independent objects, unequal values refute universal validity. Reflexivity on `u` cannot establish this goal. |
| Dependent, `select(M,e)` at C3, operands `A,b` | `result = e`, return `e`, giving `e = e` and instance `b' = b'` | Let `M` be a nonempty set. Both `e` and the result have type `Element of M`. Bind normalized `A'` first and establish its nonempty set guard. Check `b'` and the result against `Element of A'`. Preserve edges from both types to that frozen first binding and its guard evidence. |

For C3 the map is `[M,e] ↦ [A',b']`. A guard about a later value of `A`, another set
with the same spelling, or the raw operand without justified correspondence cannot fill that
dependency. Even a true reflexive equality leaves these guard obligations intact.

### What distinguishes the two returns

Against the same authoritative input, a future checker can make the following comparisons
under S0 97–118, 129–154 and 223–230. P 209–219, 224–231 specifies observation only.

- **Mix-up or omission.** Compare count, slot order, scoped binder IDs and each actual's
  occurrence path before reduction. Swapping `u,v`, dropping `y`, duplicating a mapping or
  redirecting the return read breaks that correspondence. Even `pick(u,u)` has two operand
  occurrences. Equal values are legal and cannot identify the selected slot.
- **Goal and polarity.** Compare the exact signed formula after replay. Refutation uses
  `Γ ∧ ¬G` for the requested G, including when G is negative. Neither a sign change nor a
  proof of `u = u` for the other return transfers. Validate all premises and rule sites.
- **Scope or site substitution.** Resolve module, declaration, proof scope and arena.
  A sibling's `u`, a second call C2′ with identical text, or a raw ID reused after reload
  lacks the required correspondence. Consistent bound renaming with verified correspondence
  is harmless. Free identities and reaching versions stay fixed.
- **Staleness.** Reusing the first package after the return edit changes source and read
  provenance. Also compare the locked graph, revisions, guards, policy, foundation and
  encoding/checker versions even if G survives. Separate mandatory prefix, actual support
  (including implicit type facts) and inspected material. Check directed prerequisites and
  acyclic closure. Proof rechecks effective guarantees and freshness through admission.

**Limit.** S0 authenticates evidence against a trusted sequent. It does not independently
verify source lowering. If both authority and candidate lose the second slot, a checker
seeing only `u = u` cannot discover that loss. The same holds for omitted call identity
or a lost type dependency. Generalized checking therefore depends on upstream correspondence.
Missing or ambiguous authority blocks the affected input. A producer cannot repair it.

## Controls and decisions

| Judgment | Evidence and limit |
| --- | --- |
| Mathematical | Obj reduces to reflexivity with the same binding. This says nothing about execution or acceptance. |
| Recorded native routes | [Z4][z4] and P 249–260 distinguish O (`22d63fd0`) and M (`d2d73c48`). Ordinary VC open on both. Helper VC 0 Kernel accepted on both. Release returned `DischargedBuiltin` on O and `RejectedByPolicy` / `IndependentEvidenceRequired` on M. VC 999 gave `algorithm.return.handoff.invalid_projection` on both. No remeasurement. |
| Stage 1 observation | [AA4][aa4] family 1 requires a new deterministic reflexivity application with actual `a`, exact joins and stable records in all four runs. Missing, incomplete or unsupported fails. Family 9 retains that candidate and provenance for the same input, obligation, binding and run, with no independently authenticated attachment and no credit. Neither helper output nor the shortage substitutes for generation. A coherent defect may remain unauthenticated. |
| Stage 2 independent authentication | Unmeasured. Replay explicit admitted rules and side conditions against the exact goal. SAT-dependent independent claims also require a sound witness for the exact derived CNF, atom map and polarity. No fallback. Family 9 records no Stage 2 verdict. |
| Product acceptance | Unmeasured by Stage 1. Requires separately authorized migration, checked dependencies and effective Proof policy. Candidates never feed current acceptance. |

**(a) Before Stage 1.** No AB3 fix or repeat audit is indicated. The common checks are
arity-sensitive without fixing a count, and the unary control cannot authorize acceptance.
Keep all twelve families and both AA4 records unchanged. Existing entry conditions still
apply (P 116–137, 236–244), including separate Owner authorization, fixed inputs and base,
and resolution of missing authority. Unresolved bindings block affected execution.

**(b) Later.** [AB2](https://github.com/aabaa/mizar-evo/issues/227) can specify the complete
ordered declaration, call, guard and return correspondence through CFG and VC, including
empty and unused slots. Retain refusal outside supported profiles. Before claiming broader
support, compare the above mutations against that independent authority and review the
affected projection, producer and checker together. Any future change to the fixed trials
or common contract needs its own scoped review. This confirmation changes neither.

[syntax]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/spec/en/20.algorithm_and_verification.md#L106-L115
[transfer]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/spec/en/20.algorithm_and_verification.md#L200-L234
[contract]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/spec/en/20.algorithm_and_verification.md#L538-L542
[kernel]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/spec/en/21.source_code_annotation_and_atp.md#L366-L433
[s]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/design/architecture/en/08.reasoning_boundary.md#L85-L243
[p]: https://github.com/aabaa/mizar-evo/blob/27a9b122b6bd29f72b161a57f138cc6f5b2400c3/doc/design/x1_stage1_preparation.md
[generator]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/design/mizar-vc/en/generator.md#L686-L688
[arity]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/crates/mizar-vc/src/generator.rs#L1591-L1630
[projection]: https://github.com/aabaa/mizar-evo/blob/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9/doc/design/mizar-vc/en/kernel_evidence_handoff.md#L445-L457
[obj]: https://github.com/aabaa/mizar-evo-formal/blob/48f42e580c183e28efd612c3834dff3e10dba21a/tests/capabilities/identity.miz#L2-L9
[z4]: https://github.com/aabaa/mizar-evo-formal/blob/48f42e580c183e28efd612c3834dff3e10dba21a/docs/z4-algtype-compare.md#L134-L156
[aa4]: https://github.com/aabaa/mizar-evo/pull/219#issuecomment-7872038317
