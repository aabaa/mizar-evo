# Task FOL-SUBSET-DEF-20261215: Multi-argument prefix predicates

Canonical language: English. [Japanese pointer](../ja/FOL-SUBSET-DEF-20261215.md).
Ready after [M-DEF](M-DEF.md) and [FolSetMembers](FOL-SET-MEMBERS-DEF-20261215.md).
Full tier because [Checker](../../mizar-checker/en/00.crate_plan.md#task-index)
admits a previously refused class of patterns and applications.
Apply EN [3.4 and 3.7](../../../spec/en/03.type_system.md),
[9.1–5, 9.9–10](../../../spec/en/09.predicates.md),
[14.2.1 and 14.4](../../../spec/en/14.formulas.md) and
[19.4 and 19.7](../../../spec/en/19.overload_resolution.md).

Close the unary limit in [local definitions](../../mizar-checker/en/source_sequent.md#local-definitions).
Read fresh identifier patterns `P(A,B,…)` and single prefix applications
with or without list parentheses. Preserve each actual in written order,
including repetitions. Use the existing local signature and term profile,
[Kernel](../../mizar-kernel/en/checker.md#local-definitions) and Proof.
Preserve unary, infix, primitive and refinement paths. Defer other patterns,
chains, qualification, aliases, imports, Templates and overload selection.
No parsing, resolution, public API, diagnostics, proof rule or trace changes.
Limit the [audit](../../spec_coverage_audit.md#intrinsic-redefinition-targets)
to this local profile.

Use the [source precedent](../../../../tests/fixtures/x-data/foundation/src/finite.miz)
and [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Cap at four source families.

1. Admit [FolSubsetDef](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz#L179-L183).
   Check symbol replay, fresh binder and ordered membership implication.
   Prove reflexivity by citation. Reject missing citation and arbitrary inclusion.
2. Check a ternary predicate on distinct actuals in both list forms.
   A permuted conclusion must fail. Check static types beyond the first slot.
3. Under §9.10 admit the binary `pair_test(A,B)` previously refused by
   the unary profile. Reject mismatched and reordered loci, self-reference
   and wrong call arity at Checker.
4. Use a prior binary predicate under its declared assumption in another
   definition. Kernel must reject a missing or misapplied guard.

Require independent intent and soundness review before freeze, planning, links,
fmt, Clippy, both policy suites, foundation, verifier and affected corpora.
Replay both Formal drafts through the first remaining refusal. Require
serialized unfiltered regression with real solvers and inventory comparison,
specialist diff review and combined independent review of test integrity and
all nine gates.
