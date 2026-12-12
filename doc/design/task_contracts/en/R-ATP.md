# Task R-ATP: Isolate backend fixtures and diagnose solver crashes

Canonical language: English. [Japanese pointer](../ja/R-ATP.md).
Full tier, ready under issue 30 §2 after [R-ENV](R-ENV.md).
[mizar-atp](../../mizar-atp/en/00.crate_plan.md#task-index) owns the repair.
Driver tests and Muse consume it. Gate R0 in the [plan](../../todo.md#ready-order),
its derived DAG, verifier and recovery handoff.

## Boundary

Follow [terminal failures](../../../spec/en/21.source_code_annotation_and_atp.md#2142-solver-selection-and-portfolio-execution),
[process ownership](../../mizar-atp/en/backend.md#process-model) and
[guarded execution](../../mizar-atp/en/evidence.md#executable-provisioning).
Repair test gaps in backend/tests.rs and backend/smt_model/tests.rs.
A shared snapshot observes unrelated spools. Investigate inherited writable
handles before fixing mock ETXTBSY. The original held-pipe Error has no
confirmed errno. Separate the signal-less Driver log from supplemental
SIGSEGV traces. Preserve failures and identify a supported remedy or blocker.
No retry, fallback, blanket serialization, solver or trust changes, selection,
expectation, language, production API, trace or coverage audit changes.

## Matrix (six cases maximum)

1. Private file timeout, cancellation, crash and missing executable retain
   their distinct failures and remove their own file and directory under load.
2. Concurrent mock creation and execution preserve exact bytes, successful
   launches and denied-execution refusal. Reproduce descriptor inheritance
   under controlled conditions. Require the CVC5 wrong-version probe to run
   and report the mismatched version before refusal.
3. Descendant-held output returns within the existing bound after clean exit,
   Unknown and incomplete. Even matching evidence cannot prove.
4. Nonzero or signalled mock exit stays Error with no usable candidate.
5. Compare pinned probes, exact Driver input and scheduled_theorem_vampire_genuine_fixture
   serially and concurrently. Record exits and signals. Require genuine success
   for credit and preserve probe, crash and malformed-output refusals.
6. Require R-ENV before R-ATP and R-ATP before R0. Reject bypasses.

## Exit

Require independent intent, sufficiency, precision and final reviews,
DAG self-tests, links, fmt, Clippy, both lint_policy suites, serial and
parallel ATP controls, Driver E2E and unfiltered cargo test under
[preflight](../../ci_receipt_model.md#solver-preflight). Keep R0 blocked on
unresolved crashes, failed gates or missing custody and owner approval.
