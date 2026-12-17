# Task M-DEF: Guarded local definition admission

Canonical language: English. [Japanese pointer](../ja/M-DEF.md).
Full tier, ready on M-ACT, M1a, X-REL and S-FRONT. Primary owner
[Checker](../../mizar-checker/en/00.crate_plan.md#task-index), with
[Resolver](../../mizar-resolve/en/00.crate_plan.md), [Kernel](../../mizar-kernel/en/00.crate_plan.md) and [Proof](../../mizar-proof/en/00.crate_plan.md).
[M-DEF](../../todo.md#ready-order).
Authority is EN [3.4–5/7](../../../spec/en/03.type_system.md), [6.8](../../../spec/en/06.attributes.md),
[7.8](../../../spec/en/07.modes.md), [9.5/6/9](../../../spec/en/09.predicates.md),
[10.3–6/12](../../../spec/en/10.functors.md), [11](../../../spec/en/11.symbol_management.md),
[12.3 and clause ownership](../../../spec/en/12.modules_and_namespaces.md), [14.3–5](../../../spec/en/14.formulas.md), [15.2–4/8/10–11](../../../spec/en/15.statements.md), [16.3–6](../../../spec/en/16.theorems_and_proofs.md),
[17.3.4](../../../spec/en/17.clusters_and_registrations.md) and [19.5](../../../spec/en/19.overload_resolution.md).

## Boundary

Read [X-REL](X-REL.md) [relations](../../../../tests/fixtures/x-rel/foundation/src/relations.miz) locally (2026). Preserve 2025 and both pins.
Reuse [edition-bound intake](../../mizar-checker/en/source_sequent.md) and M-VIEW's [Kernel](../../mizar-kernel/en/checker.md) and [policy](../../mizar-proof/en/policy.md) boundary. Require prior admissions,
scoped ordered substitution, complete guards and distinct static radices.
Local Kernel checks constructive TG extensionality, pairing, union, separation, bounded images, graph functionality and independent witnesses. No recipe/label/clause axioms.
No imported competition, general registration closure, alias search, recursion,
formal export, execution, new trust, trace promotion or parked follow-up.
Update the [audit](../../spec_coverage_audit.md) for bounded coverage only.

## Matrix and exit

[foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs) (eight families). Establish Frontend/Resolver input first. Assert refusal stage/reason.
1. Replay full relations, projections and application across renaming and layout. Reject union projection, wrong citations or operands and lost domain.
   [Formal #79](https://github.com/aabaa/mizar-evo-formal/pull/79) checks nonmembership in `{}` and cited unconditional equivalents ([§13.4.1](../../../spec/en/13.term_expression.md#1341-set-enumeration)).
   Both projections and range cuts need [complete instances](../../../spec/en/16.theorems_and_proofs.md#1633-skeleton-decomposition-rules) from established rows.
   Kernel rejects empty membership, uncited laws, wrong coordinates, relations, missing guards or rows. Preserve X-DATA/X-REL pins.
2. Check strict primitive refinement and unique named prior predicates under the old signature. Reject wrong targets, competition, weak domains, false equivalence, unproved guards and self-support.
   [Formal #85](https://github.com/aabaa/mizar-evo-formal/pull/85) tests cited equivalence and existential reuse under renaming (two tests covering Same, sharing and nesting). Reject complements, changed bindings, quantifiers, guards, symbols and missing citations.
   [Formal #90](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7775440994) and #86 (§14.4, three tests) cover Widen, Specialize and explicit graph restriction replay with guards, conjunction, disjunction, inclusion, totality and uniqueness. Reject changed carriers, escaped witnesses, wrong keys, missing branches, guards, rows, functionality or laws.
3. Reject a fresh self-reference at definition admission, forward dependencies,
   and unsupported or inconsistent descriptions. Distinguish existence from
   uniqueness and both from equals result typing. Check set properties. Fix [local suffix conflicts](../../mizar-resolve/en/symbols.md) exposed by X-REL.
   [Formal #80](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7761440595) covers [listed membership](../../../spec/en/13.term_expression.md#1341-set-enumeration), pair equations, PairForms, SameCode and local [X-DATA](X-DATA.md) correspondence. Preserve row witnesses and refusals for open items, missing `take`, changed laws, unguarded calls and unjustified nonmembership.
   [Formal #86](https://github.com/aabaa/mizar-evo-formal/pull/86) needs [membership transport](../../../spec/en/14.formulas.md#1452-equality-and-inequality) by scoped equality or common values (one cited unconditional equation per side, cited pair extensionality). Two tests cover Transfer, equalpairs, reversal, replay and Restrict's range step. Reject changed coordinates, relations, scope and missing citations.
   [#95](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7792805191) checks capture-free membership instances, TG extensionality, guarded row congruence and [nonvariable keys](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7795968978) without forward generation. Reject mixed substitutions, missing guards/rows/disjuncts, unequal keys and one-way, restricted or unrelated membership.
   [S-IMPORT](S-IMPORT.md) owns structure and property loading and public lemma reuse. Different functors may repeat properties. Reject duplicate suffixes per owner.
4. Check overlapping guards for equivalent means/equal terms and prove otherwise outside their union. Refuse
   conflicting overlaps, uncovered application guards and bad branch results.
5. Prove graph application on and off domain using the exact functional guard.
   Refuse missing functionality, wrong coordinates and unconditional results.
6. Require independent prior registrations for attributed Modes (empty/constant graphs). Reject weaker, stale, swapped or missing
   evidence and empty-guard witnesses. Guarded quantification needs no witness.
7. Exercise separate formation, actual typing, inhabitation, set bound, exact
   carrier and executable requirements. No implicit evidence upgrades.
8. Preserve S-LOCAL source/environment and policy refusals. Reject recovery, unsupported context, changed dependencies and unsupported proof authority.
   Formal #81 Covered needs [scoped steps](../../mizar-core/en/source_sequent.md) for explicit `take`, including in nested claims. Verify FromRow with row introduction.
   In four tests cover renaming, replay, [ordered witnesses](../../../../tests/miz/pass/formulas/pass_formula_statement_existential_multi_witness_001.miz), unrelated terms and existential reuse. Defer named witnesses and general blocks.
   Reject scope, skeleton and radix errors at intake. Kernel checks all instantiated guards and occurrences, child proofs, cited facts and wrong witnesses or operands.

Require independent intent, specialist preflight/recheck, combined integrity/volume/sufficiency review and nine gates. Check planning/links, fmt, Clippy, policies, source/proof tests and serialized full solver regression with inventory comparison.
next61 (1/2, two tests). Match complete guarded universal instances and explicitly cited prior closed theorems. Reject capture, missing guards/citations, changed operands and unproved producers.
