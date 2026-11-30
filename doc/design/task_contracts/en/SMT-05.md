# Task SMT-05: Persistent SMT sessions and context reuse

Canonical language: English; [Japanese pointer](../ja/SMT-05.md).
Status: frozen; full tier; bounded opt-in CVC5 model-producer slice.
Owner: [atp plan](../../mizar-atp/en/00.crate_plan.md); consumers: Build, Driver, VC, Proof.
Dependencies: SMT-04 genuine CVC5 1.1.2 route; [PERF-A01](PERF-A01.md) and [PERF-A06](PERF-A06.md) measurement conventions.
Authority: specification [21.7](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration), [backend owner](../../mizar-atp/en/backend.md#cvc5-model-values), unchanged [emitter](../../mizar-atp/en/smtlib_encoder.md).
Gap: `test_gap` / unmeasured solver startup and context reuse; generic runner currently owns finite isolated processes.

## Scope and decisions

Add an explicit plural model-producer function beside `produce_cvc5_model`; preserve the isolated API and all acceptance identities. No automatic/default integration or public session object. Use finite stdin batches through the existing runner and pinned probe, with at most sixteen obligations per child. A compatible consecutive group is an equivalent dependency scope: identical logic profile, declarations, axioms, symbol map and provenance. Share only its exact emitted declarations/axioms; type guards, properties and negated conjectures remain inside each push/pop. Incompatible groups and later calls start fresh children; no state survives a call.

First check satisfiability in a bounded batch; for SAT targets only, a second bounded batch requests the same supported nullary values as SMT-04. Frame each target's output and decode against that exact original problem, binding and symbol map. Reject malformed, missing, reordered, extra, incomplete or truncated output. Unknown/UNSAT never become evidence. No proof, Kernel, witness, cache, diagnostic or language change; abstract model values remain unvalidated. Identity does not include process reuse or solver search behavior.

Each child inherits wall timeout, capture bounds, cancellation, unsupported-required-limit rejection and kill/reap from the runner. The wall budget is per batch, conservatively no larger than an isolated solve budget; it is not a new proof-hint timeout policy. On batch failure discard all batch output and retry through isolated extraction, except cancellation or unsupported required limits: fail without further launches. Cancellation reaches isolated retries too. Fresh children provide reset after failure and context edits. Interactive residency, per-function source integration, native theories, general model interpretations and default enablement remain deferred.

Affected artifacts: `backend/smt_model.rs`, its existing tests, paired backend owner sections and opt-in measurement tooling under `tests/`. Reuse existing result/model types; no new public type, field or encoder API. Audit/traceability and lower-stage ownership remain unchanged.

## Test matrix and measurement

Case cap six, extending the existing SMT-04 fixture only after one genuine batch SAT model passes setup:
1. Matched SAT/UNSAT/SAT and opposing local guards agree with isolated outcomes and target-bound Bool/abstract models; no local assumption leakage.
2. Changed declarations/axioms/mapping/provenance/profile and a repeated target binding invalidate sharing; batch cap splits larger groups without reordering.
3. Pre-cancel and in-flight cancel stop launches/reap; a fresh call recovers. Timeout and unsupported required limits remain bounded and fail closed.
4. Malformed/framing/foreign/duplicate/missing/truncated model or status output discards the batch and exercises isolated fallback; cancellation prevents retries.
5. Exact expected-target mismatch fails before launch; SAT models retain original problem identity; existing isolated regressions remain unchanged.
6. Opt-in matched isolated/batched cold/warm/edit runs record process startup, solve intervals, success/unknown/timeout/error rates, model validation and resources. Validate collector failure propagation.

Measurement follows A01/A06: fixed supported workloads, revision/dirty identity, host/toolchain, solver version, commands, jobs, wall/CPU/peak RSS and raw logs outside `doc/`; distinguish fresh application state from OS cache. Separate startup/probe from solve timing and label unavailable counters. Compare repeated statuses and validated model shape/target rather than solver-owned abstract element spellings; no timing thresholds or fabricated proof evidence. Report measured stability/benefit and limitations before any future default decision.

Reviews: specification/test intent before freeze; test sufficiency, implementation precision, removable volume, source/documentation consistency and final quality. No specification review repeat unless contract changes.
Verification: freeze runs both complete lint policies and links/fragments; implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint policies, ATP owner tests, explicit pinned genuine E2E and measurements. Full `cargo test` only on a named cadence trigger; no push. Exit: reviewed isolation/fallback contract, genuine bounded persistent implementation and reproducible comparison; default enablement is excluded. Freeze plus implementation counts as one changed task.
