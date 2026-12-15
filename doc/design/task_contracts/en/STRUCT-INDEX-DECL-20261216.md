# Task STRUCT-INDEX-DECL-20261216: Indexed local structure declarations

Canonical language: English. [Japanese pointer](../ja/STRUCT-INDEX-DECL-20261216.md).
Design only. Ready for implementation under [M-DEF](M-DEF.md) after
[STRUCT-TERM](STRUCT-TERM-20261216.md). Full tier for a new declaration
class and parameterized obligations. [Checker](../../mizar-checker/en/00.crate_plan.md#task-index)
owns admission candidates, [Core](../../mizar-core/en/00.crate_plan.md#task-index)
owns lowering and [Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index)
checks the laws. [Proof](../../mizar-proof/en/status.md#local-fixed-view-checking) consumes local admission under unchanged policy.
Apply EN [3.4–5, 3.7.3](../../../spec/en/03.type_system.md),
[5.1–2, 5.5.1, 5.6–8](../../../spec/en/05.structures.md),
[13.8.4–5](../../../spec/en/13.term_expression.md) and
[18.2.1, 18.2.6–7, 18.5](../../../spec/en/18.templates.md).

## Declaration boundary

[Local definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
refuse `Entry[i,j]` after resolution. [Core](../../mizar-core/en/elaborator.md)
uses an empty argument list. Limit this source gap repair to one Structure
after one or more distinct builtin set `let` bindings. Expose each once in
declaration order in brackets. Require distinct stored set fields without defaults.
Seal the [resolved interface](../../mizar-checker/en/source_structure_semantics.md)
including unused formals, member identities and scope. Preserve sequence
order without introducing citations. Never fall back to a plain Structure.

For arbitrary guarded indices, use the same complete instance throughout.
Under all field guards prove the aggregate satisfies the full guard and
every projection equation. Prove each selector's result guard for an arbitrary
guarded receiver. Separately check the aggregate of empty sets under only
the index guards. Establish inhabitation for each definition `let` independently.
[Kernel](../../mizar-kernel/en/checker.md#local-definitions) must rebuild and
[check all goals](../../mizar-kernel/en/checker.md#constructive-finite-records).
Guard simplification cannot establish instance identity. No index fields,
nominal inequality, broad-guard reconstruction, new axiom, TCB or pin change.
Defer indexed uses, hidden dependencies, dependent fields, defaults,
properties, inheritance, recursion, imports and execution. Preserve Frontend,
Resolver, diagnostics and trace. [Coverage](../../spec_coverage_audit.md#coverage-matrix) stays partial. Credit only verified implementation.

## Implementation exit

Cap at 20 cases in [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Keep [SliceBox](../../../../tests/miz/pass/structures/pass_type_elaboration_struct_dependent_bracket_params_001.miz),
[reserve gap](../../../../tests/miz/fail/types/fail_type_elaboration_bracket_structure_argument_gap_001.miz)
and [M-VIEW nested projections](../../../../crates/mizar-test/src/runner/tests/proof_verification.rs) unchanged.

1. Under §§5.6 and 18.5 replace only the indexed declaration refusal
   with Proof success. Retain plain, Frontend and Resolver controls.
   Replay one and two indices, renamed binders and multiple fields.
2. Inspect ordered formals, fresh variables, owners and every goal/context.
   Detect erased or swapped indices before proof. Require Kernel refusal
   for a wrong projection and an unsupported receiver guard.
3. Assert refusal stage and reason for unbound, repeated, missing or permuted
   indices, non-set fields and assumptions. Refuse both bare and applied indexed
   binders and constructors in local Checker after successful declaration.

Require independent intent and TG review before freeze, specialist diff
and combined integrity and final review. Check links, planning, fmt, affected
and workspace Clippy, both lint policies, Foundation, Core, M-VIEW, verifier,
declaration and type corpora and locked full solver regression with inventory.
