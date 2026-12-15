# Task FOL-SET-MEMBERS-DEF-20261215: Local unary predicates

Canonical language: English. [Japanese pointer](../ja/FOL-SET-MEMBERS-DEF-20261215.md).
Ready after [M-DEF](M-DEF.md) and [FolOne](FOL-ONE-DEF-20261215.md).
Full tier for a new predicate notation and arity in the
[Checker](../../mizar-checker/en/00.crate_plan.md#task-index) profile.
Apply EN [3.4 and 3.7](../../../spec/en/03.type_system.md),
[9.1–5, 9.7 and 9.9–10](../../../spec/en/09.predicates.md) and
[14.2.1 and 14.4](../../../spec/en/14.formulas.md).

Close the binary-only extraction gap in [local definitions](../../mizar-checker/en/source_sequent.md#local-definitions).
Admit fresh identifier patterns `P(A)` and single prefix calls with or
without argument parentheses. Use the existing ordered signature and static
radices. Preserve the quantified body and all domain obligations for
[Kernel](../../mizar-kernel/en/checker.md#local-definitions) and Proof.
Keep binary infix and refinement behavior. Defer other new patterns,
chains, qualification, imports and overload selection. No changes to parsing,
resolution, proof rules, public interfaces, diagnostics or trace status.
Limit the [audit](../../spec_coverage_audit.md#intrinsic-redefinition-targets)
to this local profile.

Use the [unary source precedent](../../../../tests/fixtures/x-data/foundation/src/finite.miz)
and [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Cap at four source families.

1. Admit [FolSetMembersDef](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz#L172-L177).
   Check symbol replay, binder identities, membership implication, existential
   equality and a consuming theorem. Reject missing citation and a false claim.
2. Check a renamed unary predicate on distinct actuals. Require the cited
   law at the written argument. Preserve set-to-object widening only.
3. Reject mismatched loci, self-reference, unknown roots and wrong static
   arguments at Checker. Keep multi-argument prefix patterns unsupported.
4. Check a prior unary predicate under its assumption in another definition.
   Kernel must refuse an unproved application guard.

Require independent intent and soundness review before freeze, planning, links,
fmt, Clippy, both policy suites, foundation, verifier and affected corpora.
Replay the Formal drafts through their first refusal. Require one serialized
unfiltered regression with genuine solvers and inventory comparison, specialist
diff review and combined independent review of test integrity and all nine gates.
