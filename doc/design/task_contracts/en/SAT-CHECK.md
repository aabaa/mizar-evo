# Task SAT-CHECK: Check independent registration refutations

Canonical language: English. [Japanese pointer](../ja/SAT-CHECK.md).
Full tier, local R0 c098c7af and SAT-EVAL 4b414233. Owner adopted CaDiCaL
on 2026-12-13 at 15:31 JST. [mizar-kernel](../../mizar-kernel/en/00.crate_plan.md#task-index)
owns checking, [mizar-proof](../../mizar-proof/en/00.crate_plan.md#task-index)
source binding and [mizar-driver](../../mizar-driver/en/00.crate_plan.md#task-index)
isolated production. Close the production and test gaps behind diagnostic D07.

## Boundary

Apply [§§21.4, 21.7](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion),
[§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step)
and [§23](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility).
In [status](../../mizar-proof/en/status.md#source-candidate-checking) rebuild the
current Checker/Core, original VC graph, default discharge and complete local
NeedsAtp registration handoff. Check the premise budget before production.
Require exact v2 formula/substitution candidate correspondence to the handoff
plus closed-choice reflexivity. Reject imports and unsupported contexts.
Share [checker](../../mizar-kernel/en/checker.md#corrected-input-and-context)
target, proof polarity, context, import and encoding checks before search.
Expose only immutable prepared input and independent SAT-step evidence.
Partition in-memory reuse by full source/VC binding, candidate, structural
problem, method and rule/checker versions. Retain and replay the exact bytes.

Use [sat_checker](../../mizar-kernel/en/sat_checker.md#certificate-evaluation-design)
ordered text RUP with fixed bounds and complete consumption.
[Driver](../../mizar-driver/en/driver.md#ownership-boundary) sends only exact
ordered DIMACS to isolated CaDiCaL 3.0.0 with factoring disabled on supported
Linux. Bound input, concurrent output, memory, CPU, wall, files and descendants.
Require success of supervision and UNSAT exit and status before checking.
No fallback, BatSat upgrade, new proof status, dependency closure credit,
persistent cache, selection, publication, spec, audit or trace change.
M1b and wider syntax/closure consumers retain their own integration controls.

## Matrix and exit

Use the [registration fixtures](../../sat_evaluation.md#sat-eval-comparison-after-r0)
and [controls](../../sat_evaluation.md#proposed-checks-for-sat-check-and-its-consumers).
Cap at six families in owner tests and mizar-test source_candidate.

1. Fresh WMarkedExists saved and live proofs pass without ATP search or BatSat.
   Negated definition fails. Exercise aggregate registrations and changed origins.
2. Match exact current input. Reject foreign VC, atom/auxiliary, polarity, clause,
   premise, scope, binder, equality, context and version mutations even on shared CNF.
3. Replay valid multi-step additions and deletions. Refuse all listed RUP,
   ID, deletion, preprocessing, format, truncation and trailing-data faults.
4. Check boundaries for bytes, records, IDs, storage and work, plus E0321.
5. Reject SAT, unknown, crash, cancellation, timeout, exhaustion, I/O,
   incomplete or excessive output and unavailable isolation. Check cleanup.
6. Preserve R-TRUST strict refusals, independent alternatives and dev behavior.

Require independent intent, specialist and combined reviews, paired links,
fmt, Clippy, both policy lints, focused owner and source E2E and unfiltered
full regression with solver preflight and test inventory reconciliation.
