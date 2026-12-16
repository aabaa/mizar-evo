# Task STRUCT-DEPENDENT-20261216: Dependent local structure fields

Canonical language: English. [Japanese pointer](../ja/STRUCT-DEPENDENT-20261216.md).
Ready under [M-DEF](M-DEF.md) after [indexed uses](STRUCT-INDEX-USE-20261216.md).
Full tier for a new field guard and instance mismatch class.
[Checker](../../mizar-checker/en/00.crate_plan.md#task-index) owns formation,
[Core](../../mizar-core/en/00.crate_plan.md#task-index) the obligations and
[Kernel](../../mizar-kernel/en/00.crate_plan.md#task-index) their replay.
[Proof](../../mizar-proof/en/status.md#local-fixed-view-checking) consumes the sequence.
Apply EN [3.4–5, 3.7.3](../../../spec/en/03.type_system.md), [5.2, 5.5.1, 5.6–7, 5.8.1–2/4–5](../../../spec/en/05.structures.md),
[9.9.4–5](../../../spec/en/09.predicates.md), [13.8.4–5](../../../spec/en/13.term_expression.md),
[14.4](../../../spec/en/14.formulas.md) and [18.2.6–7, 18.5–6](../../../spec/en/18.templates.md).

## Boundary

[Local definitions](../../mizar-checker/en/source_sequent.md#local-definitions)
currently require set fields. Close this source gap for fields of earlier
indexed local Structures. Resolve every bracket argument to a declared set
parameter or preceding set field through the [checked layout](../../mizar-checker/en/source_structure_semantics.md).
Retain repetitions and order. Reject unresolved, forward and circular uses.
Check named arguments against complete instances in declaration order,
including unused fields. Type selections with the actual receiver's indices
and preceding projections. Allow chained fields and use the resulting
instance in guarded calls. Preserve distinct static types even under equality.

[Lower](../../mizar-core/en/elaborator.md) the full tuple guard, aggregate
and projections, independent nested witness under only index premises and
selector result guards for arbitrary guarded receivers.
[Replay](../../mizar-kernel/en/checker.md#local-definitions) them with the
existing finite record rules before specializing any law. Preserve all
application guards, including on discarded terms. No broad reconstruction,
nominal inequality, new axiom, trust, pin, policy or diagnostic change.
Defer other field types, defaults, properties, inheritance, recursion,
inference, imports and execution. Keep Frontend, Resolver, trace and
[partial coverage](../../spec_coverage_audit.md#coverage-matrix).

## Exit

Cap at 32 source cases plus two Core mutations in [foundation_pin](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Preserve [SliceBox](../../../../tests/miz/pass/structures/pass_type_elaboration_struct_dependent_bracket_params_001.miz),
[argument gap](../../../../tests/miz/fail/types/fail_type_elaboration_bracket_structure_argument_gap_001.miz)
and [M-VIEW](../../../../crates/mizar-test/src/runner/tests/proof_verification.rs).

1. Inspect resolved dependencies and Core guards before simplification.
   Replay plain and indexed owners, repeated and multiple indices, reordered
   fields, nesting, guard-only existence, constructed witnesses, projections
   and predicate calls with a guarded receiver. Check deterministic admission.
2. Require Checker refusal for unavailable dependencies, wrong arity or
   static type, wrong owner, swapped indices even under equality, mismatched
   receivers and incomplete construction.
3. Require Kernel refusal for an unguarded discarded argument, missing call
   premise, wrong projection, broad reconstruction and invalid witness.
   Mutate the independent witness and a selector obligation to break replay.

Require independent intent and TG reviews before freeze, specialist diff
and combined integrity and final review. Run planning, links, fmt, affected
and workspace Clippy, both lint policies, Foundation, Core, M-VIEW, verifier,
declaration, type, formula and CLI checks and locked full solver regression
with inventory reconciliation.
