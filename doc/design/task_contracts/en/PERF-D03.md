# Task PERF-D03: Evidence-driven ground instance search
Canonical language: English; [Japanese pointer](../ja/PERF-D03.md).
Status: frozen; full tier. Owner: [ATP plan](../../mizar-atp/en/00.crate_plan.md).
Consumers: existing guarded Vampire extraction and Step 7 instance finding.
Dependencies: [PERF-A01](PERF-A01.md) measurement method (pending landing), existing [finder](../../mizar-atp/en/instance_finder.md#api-and-boundary) and [extraction](../../mizar-atp/en/evidence.md#extraction-and-advisory-mapping).
Authority: [specification §21.7.1–§21.7.5](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration), [architecture 10](../../architecture/en/10.atp_backend_integration.md#evidence-extraction-by-instance-finding), [roadmap](../../performance_optimization_roadmap.md#priority-and-sequencing-exceptions).

## Inventory and scope

`source_drift` / performance: the finder enumerates complete Cartesian substitutions and equality tuples with a fresh Kernel/SAT check after every addition. The guarded Vampire parser extracts SZS status and input axiom labels only; formula bodies, inference steps and substitutions are opaque. No genuine backend substitution producer exists. Preserve that boundary and backend-free operation; use the validated advisory premise restriction already available. Broader Step 7 producers, owner-gated routes and missing source extraction remain deferred.

Prioritize complete substitutions obtained by structural matching of authenticated premise atoms against observed ground atoms, with consistent repeated-variable bindings and closed observed-domain terms only. Retain deterministic lazy Cartesian fallback for unmatched/partial cases within unchanged literal policy limits; charge unique materialized candidates and generated terms. Do not grow the substitution domain from generated instances. Avoid duplicate substitutions and tautological equality names; aggregate additions into bounded deterministic Kernel-query batches, including the final partial batch at exhaustion. Each returned candidate still passes independent ordinary Kernel checking; consumers retain their own acceptance checks. No incremental trusted solver, evidence schema, public search API, backend parser or lower-stage change.

Affected artifacts: finder implementation, existing translator tests and paired finder owner documents; add a contract link to the paired ATP plans. Existing `.miz` tests, diagnostics, receipt inventory, full-test policy, coverage/audit credit and language specification are unchanged. Internal search order and query scheduling are autonomous implementation decisions. Preserve mismatched-input rejection, advisory label validation, rigid variables, scoped theorem handling and absence/zero semantics of all four limits.

## Test matrix and profiling

Six cases (cap six new test functions; reuse existing fixture builders and rejection matrices):
1. Multi-variable premise with distracting ground terms: a matched useful instance proves the goal within a small candidate budget in both encoders; independently Kernel-check outputs and compare repeated bytes.
2. Repeated-variable/nested-term patterns: reject inconsistent or non-domain bindings; partial matches reach a proof through the bounded fallback, without duplicate substitution rows.
3. Several required instances: a final partial batch or candidate-limit boundary is checked; fewer queries than additions suffice; zero/insufficient budgets yield no evidence.
4. Equality chains/congruence/reflexivity: preserve proofs and rigid scoped goals while omitting tautological symmetry/transitivity/congruence names; check independently and exercise equality/query exhaustion.
5. Existing authenticated-input, satisfiable, report-subset/forged-label and guarded backend tests remain green; backend information never creates facts or changes acceptance.
6. Opt-in repeatable geometric profile over actual finder fixtures: report time and Kernel-validated proof success under identical budgets for useful-match, fallback, equality and satisfiable shapes; capture before/after logs outside `doc/`, with revision, commands and concurrency. Do not claim unimplemented backend substitution coverage or an end-to-end source producer. Reuse PERF-A01 measurement conventions without landing its branch.

Independent reviews: specification/test intent before freeze; sufficiency, precision/trust, removable volume, source/documentation consistency and final quality after implementation.
Verification: both documentation lint suites for freeze; fmt, all-target/all-feature Clippy with warnings denied, both lint suites, ATP owner/determinism/mock corpus tests, relevant Kernel tests and a representative executable end-to-end check. Full `cargo test` follows existing cadence only. Exit: bounded deterministic search and profile results, unchanged trust/policy boundaries, required checks and reviews pass.
