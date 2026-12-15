# Task SAT-UNIFY: Check strict imported refutations with LRAT

Canonical language: English. [Japanese pointer](../ja/SAT-UNIFY.md).
Full tier, ready on [M1b](M1b.md) and [SAT-CHECK](SAT-CHECK.md).
Owner [mizar-proof](../../mizar-proof/en/00.crate_plan.md#task-index).
Apply the [Owner decision](../../sat_evaluation.md#current-decision),
[Q2-3](../../spec_phase4_19a_decisions.md),
[§§21.7.1–5](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion)
and [§§23.2–5](../../../spec/en/23.package_management_and_build_system.md).

## Boundary

Close the production and test gap between the
[Driver CLI](../../mizar-driver/en/driver.md#ownership-boundary)
and [imported claims](../../mizar-proof/en/policy.md#claim-closure).
Share isolated per-invocation production with registrations. Treat every
reply and saved witness as untrusted. Rebuild the locked export, policy,
guarded VC, Vampire proposal and [Kernel instances](../../mizar-kernel/en/sat_encoding.md#closed-source-sequents)
before [ordered RUP](../../mizar-kernel/en/sat_checker.md#independent-registration-checking).
Bind the exact proof bytes and method to the existing evidence hash.
Keep signed substitutions, guards, target, closure and local development
behavior. No direct rule extension, record conversion, trusted fallback,
new axioms, worker, linked solver, cache or correspondence credit.
M1c and the coverage audit remain unchanged.

## Matrix and exit

Use at most five families in [module_imports](../../../../crates/mizar-test/tests/module_imports.rs)
and migration checks over the same locked Base fixture. Assert refusal stage and reason.

1. Before removing direct elimination, inventory its successes on all ordered
   one- and two-premise subset sequents over the three binders, including
   repetitions. Reprove every success with fresh isolated LRAT on identical
   candidate and problem. Include both locked versions and restored publication.
2. Deserialize old method records. Require stale comparison after fresh checking,
   identical non-evidence fields and successful roundtrip of new closures.
   Reject relabeling, weaker authority, changed inputs, policy or dependency paths.
3. Compare live and saved witness replay against the production VC. Reject
   missing, corrupt, foreign and over-budget evidence and producer faults.
4. Keep the missing-inclusion goal unproved. Reject foreign proposals and
   retain M1b import, guard, scope and publication controls.
5. Preserve SAT-CHECK isolation and bounds, registration replay and dev-only BatSat.

Require independent combined and Kernel reviews before freeze and on the diff.
Pass migration and focused regressions before deleting the direct rule.
Check links, planning, fmt, affected and workspace Clippy, policy lints,
owner and source tests and one serialized exact-tree full regression with
solver preflight and inventory reconciliation before landing.
