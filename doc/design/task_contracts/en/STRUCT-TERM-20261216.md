# Task STRUCT-TERM-20261216: Local structure constructor terms

Canonical language: English. [Japanese pointer](../ja/STRUCT-TERM-20261216.md).
Ready after [EX-STRUCTURE](EX-STRUCTURE-20261216.md) under M-DEF and M-VIEW.
Full tier for a new term class and projection on a constructed receiver.
[Checker](../../mizar-checker/en/00.crate_plan.md#task-index) owns formation.
[Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index) checks instances.
[Proof](../../mizar-proof/en/status.md#local-fixed-view-checking) consumes admission.
Apply EN [3.4–5](../../../spec/en/03.type_system.md),
[5.5.1, 5.7–8](../../../spec/en/05.structures.md),
[9.9](../../../spec/en/09.predicates.md),
[13.3.1–2, 13.8.4–5](../../../spec/en/13.term_expression.md)
and [14.4](../../../spec/en/14.formulas.md).

[Local definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
lack constructor terms despite [Core](../../mizar-core/en/elaborator.md)
already generating aggregate guards and projection laws for arbitrary
set fields. Close this source gap only for earlier plain Structures.
Check every named argument, preserve the complete tuple in declaration
order and retain the exact Structure radix. In [Kernel](../../mizar-kernel/en/checker.md#local-definitions)
require the declaration's [finite record check](../../mizar-kernel/en/checker.md#constructive-finite-records)
and all argument obligations before using its guard or reducing a projection.
Keep capture avoidance and all additional call conditions. No broad-guard
extensionality, nominal inequality, new axiom, trusted component, policy,
pin or trace change. Defer defaults, parameters, properties, inheritance,
selector calls, imports and execution. Keep the [audit](../../spec_coverage_audit.md#coverage-matrix) partial.

Extend [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs)
with at most 24 source cases. Retain [projection](../../../../tests/miz/pass/structures/pass_proof_verification_struct_constructor_access_001.miz),
[missing field](../../../../tests/miz/fail/structures/fail_type_elaboration_struct_constructor_missing_field_001.miz)
and [property argument](../../../../tests/miz/fail/structures/fail_structure_constructor_property_arg_001.miz).

1. Inspect owner, member and reordered tuple. Replay both projections,
   identical mappings and a constructed existential witness through Proof.
   Refuse wrong values, mismatched witnesses and arbitrary reconstruction.
2. Check declaration visibility, field completeness and uniqueness. Reject
   hidden or unknown heads, unknown fields, non-set values, wrong owners
   and Structure as set in Checker. Keep circular checks inside fields.
3. Check substitution into a guarded predicate. Require the matching
   extra premise. Refuse absent or swapped premises and an unproved
   application even in an unselected field in Kernel.

Require independent intent and TG reviews before freeze, specialist diff
review and combined test-integrity and final review. Run planning, links,
fmt, affected and workspace Clippy, both lint policies, Foundation, M-VIEW,
Core, verifier, declaration, type and formula checks and a locked unfiltered
solver regression with inventory reconciliation.
