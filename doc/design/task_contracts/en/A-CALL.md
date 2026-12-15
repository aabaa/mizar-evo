# Task A-CALL: Imported Boolean Algorithm calls

Canonical language: English. [Japanese pointer](../ja/A-CALL.md).
Full tier, ready after [A-STATE](A-STATE.md) and [S-IMPORT](S-IMPORT.md).
Owner [mizar-checker](../../mizar-checker/en/00.crate_plan.md#task-index).
Authority [ready order](../../todo.md#ready-order), [Q2-6 and Q4-5](../../spec_phase4_19a_decisions.md),
[§§20.1.1–2, 20.7.2–3, 20.9.1–4, 20.13.1–3](../../../spec/en/20.algorithm_and_verification.md)
and [§16.5.1](../../../spec/en/16.theorems_and_proofs.md#1651-simple-citation).
Source gap between resolved imports, local state transitions and compiled entry.
Test gap for checked cross-file composition and label consumption.

Extend [locked resolution](../../mizar-resolve/en/imports.md#locked-source-interfaces)
and [checking](../../mizar-checker/en/type_checker.md#static-source-algorithm-checking)
for one unary Boolean Algorithm per module. Resolve public imported helpers
and their terminating labels separately against original declarations.
Keep interface metadata unproved. Authenticate the same Base Mode, current
source, contracts, bodies and package keys through VC, including dependencies.
Use existing [Core](../../mizar-core/en/elaborator.md) Apply occurrences in
executable value positions only. Reject missing targets even off path.

[Kernel](../../mizar-kernel/en/computation.md) replays finite acyclic calls on
normalized actuals. Check reached guards and requires, preserve child failure,
check all plain ensures on the same normal result and require nonvacuous E4
through reached children of a terminating caller. Bind an imported citation
only to the validated original guarded existential contract, retaining its
dependencies. No assumption-based import, arbitrary goal adoption, promotion,
result uniqueness, new axiom, registration, wire schema or E5 extension.
[Driver](../../mizar-driver/en/driver.md#local-boolean-runtime) and Codegen run
generated bodies in one invocation. Evaluate nested explicit operands and
reached Boolean checks once before using their values. Count each Algorithm
entry under the same nest and wall clock. Preserve ordinary direct exports.
A-CHECK owns attached recipe admission and nested E5. Preserve existing
mandatory entry controls. A-SCC owns recursion, A-DATA wider values.

## Matrix and exit

Extend mizar-test boolean_validation under tests/fixtures/a-bool, cap twelve
new functions. First run an importing caller and a real checked helper.
Check opposite values, nested and repeated sites, state and reached checks,
unselected failure, partial failure, renamed/layout variants and deterministic
reload. Inspect actual Rust entry order and multiplicity. Check root plus
children at, below and without depth limits, one invocation timeout and
cancellation. Exercise an imported label with full guards and joint clauses.
Pair negatives with valid controls and assert rejecting stage and reason.
Refuse unresolved/private target, wrong arity, discarded result, name as label,
label as call, changed source or mismatched child, excluded child input,
wrong postcondition and nonreturning child used as total. Preserve A1b,
A-STATE, S-IMPORT and original unary-call controls. Update paired boundaries
and [audit](../../spec_coverage_audit.md#coverage-matrix) without trace changes.
Require independent intent and Kernel reviews, fresh combined and specialist
diff reviews, fmt, affected and workspace Clippy, policies, planning, links,
focused owners, corpora and one serialized exact-tree genuine-solver full
regression with identity reconciliation and all nine gates.
