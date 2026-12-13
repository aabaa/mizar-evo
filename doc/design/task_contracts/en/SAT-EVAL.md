# Task SAT-EVAL: Compare independent SAT witnesses on registration VCs

Canonical language: English. [Japanese pointer](../ja/SAT-EVAL.md).
Full tier after local R0 (`c098c7af`). [mizar-atp](../../mizar-atp/en/00.crate_plan.md#task-index)
owns the experiment. Kernel's SAT-CHECK depends on the owner's subsequent choice.

## Boundary

Follow [§§21.4 and 21.7](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion),
[§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step)
and [§23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility).
Close the [D07](PERF-D07.md#frozen-evaluation-slice) comparison gap in
[source candidate tests](../../../../crates/mizar-test/src/runner/tests/source_candidate.rs).
Use [fresh candidates](../../mizar-atp/en/backend.md#source-registration-candidate-inputs)
and Kernel parsing and encoding directly. Keep normal admission and screening
out of preparation and [ordered replay](../../mizar-kernel/en/sat_checker.md#certificate-evaluation-design).
No production, dependency, policy, test selection, trace or coverage audit change.
No proof credit, wire standard, acceptance change or fallback.

## Matrix and exit

Use the [pinned inputs, fixtures and measurements](../../sat_evaluation.md#sat-eval-comparison-after-r0).
Cap at six families including the existing D07 controls.

1. Establish WMarkedExists first. Reconcile source, handoff, substitutions,
   goal, atom map, canonical CNF and ordered DIMACS. Run both producers,
   replay each result and independently measure BatSat on that problem.
2. Repeat with OAExists, OBExists and OABExists and both rename edits.
   Require deterministic reconstruction and count every unsupported witness.
3. Negate each first definition. Expect SAT for affected registrations and
   UNSAT for OBExists. Require no successful replay on SAT inputs.
4. Check hand SAT and UNSAT, early conflict with a trailing original,
   duplicates and tautologies. Refuse ID collision against a valid control.
5. Probe preprocessing and factoring with default, restricted and plain
   settings. Record transformations and first unsupported step.
6. Keep foreign binding, malformed hint, deletion, budget and producer
   failure controls. Retain an active solver-free genuine replay regression.

Require independent intent, specialist and combined reviews, links, fmt,
Clippy, both lint_policy suites, source_candidate and affected Kernel controls.
Keep builds, bounded isolated runs, costs, failures and reproducible inputs
outside doc. Report limitations to the owner. Leave selection and SAT-CHECK
open pending review of complete compatibility, isolation and distribution.
