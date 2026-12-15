# Task A-GHOST: Boolean ghost erasure

Canonical language: English. [Japanese pointer](../ja/A-GHOST.md).
Full tier, ready after [A-CALL](A-CALL.md).
Owner [mizar-core](../../mizar-core/en/00.crate_plan.md#task-index).
Authority [ready order](../../todo.md#ready-order), [18D-011](../../phase4/successor-index.tsv),
[Q3-4](../../spec_phase4_19a_decisions.md),
[§§20.1.2–3, 20.2.1, 20.4.3, 20.7, 20.13.1–5](../../../spec/en/20.algorithm_and_verification.md).
Source gap between blanket refusal, [existing ghost effects](../../mizar-core/en/control_flow.md#ghost-effects)
and executable projection. Test gap for erased calls and observations.

Extend [checking](../../mizar-checker/en/type_checker.md#static-source-algorithm-checking)
within A-STATE's initialized top-level Boolean locals and ordinary assignment.
Keep ghost var and const distinct. Preserve lexical scopes, guards and frames.
Reject obsolete ghost assignment, ghost tuple destinations, immutable writes
and ghost dependencies of any ordinary value, call or decision, even off path.
Retain [VC](../../mizar-vc/en/generator.md#bounded-boolean-validation) source,
flow, assumption and dependency binding, including proof-only helpers.
[Kernel](../../mizar-kernel/en/computation.md) checks the simulation for both
admitted bits. Require a normal child derivation on each reached ghost actual
including nested calls, independently of caller totality. No partial contract,
unchecked assumption, cycle, execution log or empty path supplies a witness.
Preserve every ordinary transition, branch, call, argument, result and failure.
Codegen and [Driver](../../mizar-driver/en/driver.md#local-boolean-runtime)
omit only proved ghost work. No new axiom, trust, E5, schema or trace credit.
Refuse erasure of mandatory effects. Integrate attached checks and iterations
when A-CHECK and A-LOOP supply their V inputs. Recursive calls belong to A-SCC.

## Matrix and exit

Extend boolean_validation with tests/fixtures/a-bool caller, negation and partial,
cap eight new functions. Preserve ghost_snapshot and ghost_isolation in
tests/miz, A-STATE and A-CALL. Compare two proof variants with captures,
reassignment, joins and imported calls on both bits through checked paths,
compiled outcomes, actual call order/arguments, depth and source maps.
Check a ghost-only dependency, reload and invalidation, retained failure,
guarded partial success, missing, excluded, unsafe or nonreturning child,
and wrong flow. Pair leaks through initialization, write, return, executable
argument and branch with valid controls. Check refusal stage and reason.
Exercise mandatory entry and ensure no unchecked attachment can disappear.
At integration compare actual mandatory arguments and order, loop boundaries,
iterations and exits, rejecting ghost-dependent check or loop control.
Update paired owners and [audit](../../spec_coverage_audit.md#coverage-matrix).
Require independent intent and Kernel review, combined integrity and specialist
diff review, planning, links, fmt, affected and workspace Clippy, policies,
focused owners, corpora and serialized solver-backed full identity comparison.
