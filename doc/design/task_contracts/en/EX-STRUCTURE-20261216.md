# Task EX-STRUCTURE-20261216: Existential structure binders

Canonical language: English. [Japanese pointer](../ja/EX-STRUCTURE-20261216.md).
Ready after [FOL-SIGNATURE-DEF](FOL-SIGNATURE-DEF-20261215.md).
Full tier for a new quantifier scope and changed refusal in M-DEF/M-VIEW.
[Checker](../../mizar-checker/en/00.crate_plan.md#task-index) owns formation,
[Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index) checks applications
and witnesses. [Proof](../../mizar-proof/en/status.md#local-fixed-view-checking)
consumes local admission. Apply EN [3.7](../../../spec/en/03.type_system.md),
[5.6–8](../../../spec/en/05.structures.md), [9.9.4–5](../../../spec/en/09.predicates.md)
and [14.4.3, 14.7.5](../../../spec/en/14.formulas.md).

[Local definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
currently refuse existential binders over earlier plain set-field Structures.
Retain the ordered guarded conjunction for each binder. Check its direct
fields and typed calls under the exact local guard. Keep extra application
conditions separate. [Kernel](../../mizar-kernel/en/checker.md#local-definitions)
may discharge existence of the guard alone from that declaration's checked
[finite record](../../mizar-kernel/en/checker.md#constructive-finite-records).
Never infer a residual proposition, field equation or exact image from
inhabitation. Keep other conjunctions and binder classes unchanged. Defer
constructor terms, attributed and parameterized structures, new witness
search and imports. No new axiom, TCB, policy, syntax, pin or trace change.
Limit the [audit](../../spec_coverage_audit.md#coverage-matrix) to this profile.

Use [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs)
with a cap of 16 source cases across three groups. Retain [multiple witnesses](../../../../tests/miz/pass/formulas/pass_formula_statement_existential_multi_witness_001.miz)
and [projection](../../../../tests/miz/pass/structures/pass_proof_verification_struct_constructor_access_001.miz).

1. Inspect ordered nested existentials, distinct receivers, selectors and
   guarded calls in a predicate. Require deterministic replay through Proof.
2. Replace the obsolete Box existential reflexivity refusal under §§3.7.3,
   5.6 and 14.4.3. Prove guarded field reflexivity and a bound witness.
   Refuse contradiction, an unsupported field claim and an unguarded witness
   in Kernel. Retain the empty-guard control.
3. Reject incorrect owners and unsupported selections in Checker. Refuse
   missing or mismatched extra application guards in Kernel, including
   under ordinary conjunction. Check the matching scoped premise.

Require independent intent and TG reviews before freeze, then specialist
diff and combined test-integrity and nine-gate review. Run planning, links,
fmt, affected and workspace Clippy, both lint policies, Foundation, M-VIEW,
verifier, declaration, type and formula checks and locked unfiltered solver
regression with inventory reconciliation.
