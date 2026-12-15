# Task FOL-ONE-DEF-20261215: Nonempty finite sets in local definitions

Canonical language: English. [Japanese pointer](../ja/FOL-ONE-DEF-20261215.md).
Ready after [M-DEF](M-DEF.md) and [FolZero](FORMAL65-FOLZERO-MDEF-INTEGRATION.md).
Full tier because nonempty terms cross a previously refused boundary from
[Checker](../../mizar-checker/en/00.crate_plan.md#task-index) to
[Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index).
Follow EN [3.4](../../../spec/en/03.type_system.md),
[10.3–6 and 10.12](../../../spec/en/10.functors.md) and
[13.4.1 and 13.8.6](../../../spec/en/13.term_expression.md).

Close the [local term](../../mizar-checker/en/source_sequent.md#local-definitions)
extraction gap. Resolve every element recursively in the same scope, including
objects, then form a set with deterministic structural deduplication. Preserve
empty terms. Under the authenticated TG basis use pairing, finite union and
extensionality in [definition checking](../../mizar-kernel/en/checker.md#local-definitions).
Check nested obligations, occurrence, capture-safe substitution and cited
equations. No new axioms, inequality inference, proof search, imports, execution,
trace promotion or policy changes. Limit the [audit](../../spec_coverage_audit.md#guarded-functor-definiens)
to this profile.

Use the [enumeration precedent](../../../../tests/miz/pass/terms/pass_proof_verification_term_set_enumeration_membership_001.miz)
and existing [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs)
intake. Cap at four source families including the corrected assertion.

1. Replace the obsolete extraction refusal for the [Formal prefix](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz#L8-L14)
   with the exact prior application in the singleton and ordered admission on replay.
2. Admit renamed, nested and repeated object elements, including reordered
   or coincident actuals in cited equations. Reject missing citation and wrong values.
3. Reject nested circular, unknown and mistyped applications at Checker.
4. Refuse missing nested domain evidence, unmet result guards and self-dependent
   descriptions at Kernel. Check a satisfied domain. Preserve FolZero controls.

Require intent and TG reviews before freeze, planning, links, fmt, Clippy,
policy, focused foundation and verifier tests, and one locked unfiltered
regression with inventory comparison. Recheck the complete Formal draft through
its first refusal. Require independent diff, integrity and TG review and all nine gates.
