# Task FORMAL65-FOLZERO-MDEF-INTEGRATION: Empty enumeration in local definitions

Canonical language: English. [Japanese pointer](../ja/FORMAL65-FOLZERO-MDEF-INTEGRATION.md).
Full tier, ready after [M-DEF](M-DEF.md) and S-LOCAL. The [Owner request](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7699635929)
adds a term to the [Checker](../../mizar-checker/en/00.crate_plan.md#task-index)
and [Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index) boundary.
EN [10.1, 10.3 and 10.12](../../../spec/en/10.functors.md) and
[13.4.1](../../../spec/en/13.term_expression.md#1341-set-enumeration) govern.

Close the [local term](../../mizar-checker/en/source_sequent.md#local-definitions)
source gap for the empty enumeration. Preserve the explicit equation and static set
type. Reuse the [checked TG empty image](../../mizar-kernel/en/checker.md#bounded-ordinary-tg-ordinals)
inside [definition checking](../../mizar-kernel/en/checker.md#local-definitions).
Keep Resolver replay, result guards, nonrecursion and Proof policy intact.
Exclude nonempty enumerations, Boolean work, new trust, imports, corpus routing
and trace changes. Record bounded coverage in the [audit](../../spec_coverage_audit.md#guarded-functor-definiens).

Close the test gap in [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs)
with at most two new tests. Use the [Formal source](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz#L8-L10)
and the [empty enumeration precedent](../../../../tests/miz/pass/terms/pass_proof_verification_term_empty_enumeration_goal_001.miz).
Check resolution, guarded equals admission and replay. Check renamed use and
a cited equation. Assert distinct stages and reasons for the RHS-only self-reference,
unsupported nonempty term extraction, and an unsatisfied result guard.
Recheck the full draft separately against the [fixed observation](https://github.com/aabaa/mizar-evo-formal/blob/eed24176f7a8509e8a330ac77f1d7dd8d44e67a5/docs/semantic-checking.md).

Require intent and TG review, focused foundation, policy and corpus tests, planning,
links, fmt and Clippy, independent diff and completeness review, specialist recheck
and one locked unfiltered local regression with inventory comparison. All nine gates apply.
