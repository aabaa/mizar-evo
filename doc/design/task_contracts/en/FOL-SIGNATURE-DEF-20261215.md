# Task FOL-SIGNATURE-DEF-20261215: Guarded local structure binders and fields

Canonical language: English. [Japanese pointer](../ja/FOL-SIGNATURE-DEF-20261215.md).
Ready after [FolSignature](FOL-SIGNATURE-20261215.md), [M-DEF](M-DEF.md)
and [M-VIEW](M-VIEW.md). Full tier for a new guarded term class.
Primary owner [Checker](../../mizar-checker/en/00.crate_plan.md#task-index).
Co-owners [Core](../../mizar-core/en/00.crate_plan.md#task-index) and
[Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index).
[Proof](../../mizar-proof/en/status.md#local-fixed-view-checking) consumes local admission.
Apply EN [3.4–5, 3.7](../../../spec/en/03.type_system.md),
[5.5, 5.7–8](../../../spec/en/05.structures.md),
[9.5, 9.9](../../../spec/en/09.predicates.md),
[13.3.2, 13.8.5](../../../spec/en/13.term_expression.md),
[14.4](../../../spec/en/14.formulas.md) and [Q1-4](../../spec_phase4_19a_decisions.md).

[Local definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
currently treat named types as Modes and cannot read field terms.
Admit earlier plain set-field structures in predicate parameters and universal
binders. Keep the exact structure radix, allow widening to object only and
require matching owners at calls. Preserve guarded quantification, argument
order, scope and the resolved stored field on a bound receiver.
Carry selection through capture-avoiding substitution. Extend
[Core lowering](../../mizar-core/en/elaborator.md) with a closed aggregate
of empty sets and each field's result guard on an arbitrary guarded receiver.
Require [finite record discharge](../../mizar-kernel/en/checker.md#constructive-finite-records)
before using the witness. Require the actual receiver guard at each selection.
Preserve proof rules, citations, policy and the TG basis. No new axiom,
trust, import, execution, pin, syntax or trace change. Defer existential
structure binders, attributed or parameterized structures, inheritance,
constructors in terms, image reasoning, properties and selector calls.
Limit the [audit](../../spec_coverage_audit.md#coverage-matrix) to this profile.

Extend [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs)
within four families. Retain [receiver typing](../../../../tests/miz/pass/attributes/pass_type_elaboration_attr_struct_qualified_reference_001.miz)
and [projection](../../../../tests/miz/pass/structures/pass_proof_verification_struct_constructor_access_001.miz).

1. Replay [FolSignatureDef](https://github.com/aabaa/mizar-evo-formal/blob/cfb23d04134d42af10eafdcb9be5d31a91477a16/formal/fol/syntax.miz#L252-L275)
   through Proof. Check all four fields, repeated uses, nested scopes,
   renaming, order, replay and a subsequent guarded predicate call.
2. Preserve constructor checks. Inspect the closed witness and independent
   receiver obligations. Reject missing or mismatched guards in Kernel.
3. Reject wrong owners, set or object receivers, unknown members, forward
   and circular references, missing application guards and structure as set.
4. Replace the obsolete universal Box reflexivity refusal under §3.7.3.
   Retain bare-name rejection. Check a cited theorem using a selected field.
   Reject absent citation, swapped fields and unsupported binder shapes.

Require independent intent and TG review, planning and links before freeze.
Run fmt, affected and workspace Clippy, both policies, foundation, Core,
M-VIEW, verifier and affected corpora. Replay both Formal drafts to first
refusal or end. Require locked unfiltered solver regression and inventory,
specialist diff and combined independent test integrity and all-nine review.
