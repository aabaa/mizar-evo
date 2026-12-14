# Task M1b: Strict citation of a published predicate contract

Canonical language: English. [Japanese pointer](../ja/M1b.md).
Full tier. Owner [mizar-artifact](../../mizar-artifact/en/00.crate_plan.md#task-index).
Ready on [M1a](M1a.md), [S-IMPORT](S-IMPORT.md) and [SAT-CHECK](SAT-CHECK.md).
Apply [M1b and the Base pair](../../todo.md#first-source-pairs-to-freeze),
[Q6-1](../../spec_phase4_19a_decisions.md),
[§12.6](../../../spec/en/12.modules_and_namespaces.md#126-logic-encoding-and-separate-compilation),
[§21.7](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration),
[§§23.2–5](../../../spec/en/23.package_management_and_build_system.md)
and the [strict integration controls](../../sat_evaluation.md#proposed-checks-for-sat-check-and-its-consumers).

## Boundary

Close the source and test gap between the locked public interface and
[claim closure](../../mizar-proof/en/policy.md#claim-closure).
Atomically publish the independently checked public predicate equivalence
with its canonical module summary using [Store](../../mizar-artifact/en/store.md).
Reproduce it against locked source and resolved occurrences before proof.
Use the [bounded Checker](../../mizar-checker/en/source_sequent.md) for
the definition alone and the same theorem in a second module. Preserve both
sources, canonical versioned identities, guards, ordered operands and scopes.
Only the defining contract contributes a premise. No imported proof body,
executable, new axiom, registration or general definition admission.

Share the source sequent, production VC, Vampire proposal and
[Kernel instances](../../mizar-kernel/en/sat_encoding.md#closed-source-sequents).
Check direct logical elimination on the authenticated signed formulas or
[ordered RUP](../../mizar-kernel/en/sat_checker.md) on their exact CNF.
Recompute the strict target and transitive closure under current policy.
Bind method, versions, actual candidate, Kernel input and witness to validity.
Use the M-EXPORT split between production data and fresh evidence. Its held
Driver projection stays separate. No correspondence, release, trace or
general cache credit. Update the [audit](../../spec_coverage_audit.md#coverage-matrix).
Defer the three-link theorem client to X-MML and independent correspondence to M1c.

## Matrix and exit

At most eight families in mizar-test module_imports, reusing the locked
[Base source](../../../../tests/fixtures/x-base2026/foundation/src/subset.miz)
and M1a client. Assert the owning stage and reason for every refusal.

1. Check and export the public definition alone. Refuse a malformed or unsupported contract before publication.
2. Reload and prove imported SubsetTrans by SubsetDef under publish, first by logical elimination, then by independent witness only. Check exact paths, methods, roundtrip and valid replay.
3. Delete only the second inclusion. Require a well-formed unproved obligation. Reject false direct derivation and foreign or incomplete SAT evidence.
4. Change only dependency identity with unchanged client and equivalent contents. Reject stale proof. Bind source, snapshot, policy and target.
5. Refuse private, ambiguous and cyclic imports at S-IMPORT. Reject missing or wrong citation before proof.
6. Reject stale, foreign or mismatched summaries and altered defining contracts at reload or contract validation.
7. Reject weaker cached methods, incompatible versions, export-only validity and closure edits. An early BatSat result cannot stop or win while independent evidence is pending. Preserve local development restrictions.
8. Interrupt publication before replacement. Only the last complete artifact can be read.

Require intent and specialist review before freeze, independent combined
and specialist diff review including test integrity, links, planning,
fmt, affected and workspace Clippy, policy lints, focused owner and import
tests and one serialized genuine-solver full run with inventory reconciliation.
