# Task STRUCT-INDEX-USE-20261216: Indexed local binders and constructors

Canonical language: English. [Japanese pointer](../ja/STRUCT-INDEX-USE-20261216.md).
Ready under [M-DEF](M-DEF.md) after [indexed declarations](STRUCT-INDEX-DECL-20261216.md)
and [plain constructors](STRUCT-TERM-20261216.md). Full tier for new
indexed term and binder admission. [Checker](../../mizar-checker/en/00.crate_plan.md#task-index)
owns formation and [Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index)
checks instances. [Proof](../../mizar-proof/en/status.md#local-fixed-view-checking) consumes local admission.
Apply EN [3.4–5, 3.7.3](../../../spec/en/03.type_system.md),
[5.5.1, 5.6–8](../../../spec/en/05.structures.md),
[9.9](../../../spec/en/09.predicates.md),
[13.8.4–5](../../../spec/en/13.term_expression.md),
[14.4](../../../spec/en/14.formulas.md) and
[18.2.6–7, 18.5–6](../../../spec/en/18.templates.md).

## Use boundary

[Local definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
reject applied Structures despite the checked parameterized laws.
Close this source gap for explicit ordered set actuals on earlier local
Structures. Resolve scoped names and supported set terms. In predicate
parameter types use earlier set parameters as indices. Substitute the
call operands before comparing full static instances. Retain actuals
separately from the subject and declaration-ordered fields through guards,
constructors, selectors and capture-avoiding substitution.

[Kernel](../../mizar-kernel/en/checker.md#local-definitions) must check every
actual and field obligation before reduction. Use only the corresponding
[finite record laws](../../mizar-kernel/en/checker.md#constructive-finite-records)
at the complete instance for projection, typing and inhabitation.
No reconstruction from a broad guard, nominal inequality, inference,
new axiom, trust, policy or pin change. Defer dependent fields, properties,
inheritance, imports and execution. Preserve Frontend, Resolver, diagnostics
and trace. Keep [coverage](../../spec_coverage_audit.md#coverage-matrix) partial.

## Exit

Cap at 28 source cases in [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Preserve [SliceBox](../../../../tests/miz/pass/structures/pass_type_elaboration_struct_dependent_bracket_params_001.miz),
[gap](../../../../tests/miz/fail/types/fail_type_elaboration_bracket_structure_argument_gap_001.miz)
and [M-VIEW](../../../../crates/mizar-test/src/runner/tests/proof_verification.rs).

1. Under §§5.5–8 and 18.5 replace only the two well-formed applied
   use refusals with Proof success. Retain bare refusals and plain controls.
   Inspect ordered indices, subject, owner, member and reordered fields.
2. Replay one and two indices, repeated actuals, bound selection, both
   quantifiers, guard-only existence and a constructed witness. Check
   predicate parameters and calls with matching and missing extra premises.
   Prove nested witness substitution preserving a free variable
   occurring only in constructor indices across an inner binder.
3. Require Checker refusal for wrong arity, unknown and non-set actuals,
   indexed plain heads, wrong owners, mismatched predicate indices and
   incomplete fields. Require Kernel refusal for an unguarded index or
   unused field, wrong projection, swapped witness and nominal inequality.

Require independent intent and TG reviews before freeze, specialist diff
and combined integrity and final review. Run planning, links, fmt, affected
and workspace Clippy, both lint policies, Foundation, Core, M-VIEW, verifier,
declaration, type and formula checks and locked full regression with solvers
and inventory reconciliation.
