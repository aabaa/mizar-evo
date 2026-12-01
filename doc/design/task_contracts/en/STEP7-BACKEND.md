# Task STEP7-BACKEND: guarded backend portfolio execution
Canonical language: English; [Japanese pointer](../ja/STEP7-BACKEND.md).
Status: frozen. Tier: full. Owner: [ATP plan](../../mizar-atp/en/00.crate_plan.md), [ATP TODO](../../mizar-atp/en/todo.md); consumer: [PERF-D05](../../performance_optimization_roadmap.md).
Purpose: compose genuine guarded extraction with explicit portfolio execution, without duplicating either producer.
Authority: specification [21.7](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration); architecture [10](../../architecture/en/10.atp_backend_integration.md#portfolio-execution); roadmap PERF-D05 and existing Step 7 inventory.
Dependencies: [guarded extraction](ATPK-BACKEND-EXTRACTION.md), [sequential dispatch](ATP-SEQUENTIAL-PROCESS-DISPATCH.md), existing planner/collector and provisioned Vampire 4.9. [STEP7-REUSE](STEP7-REUSE.md) remains an independent metadata handoff, not backend acceptance authority.
Readiness: existing genuine translator fixture, guarded runner, finder and independent Kernel checker are available; establish the real fixture before additional test implementation.
Classified source_gap/test_gap: generic portfolio execution does not call guarded extraction; Driver's direct guarded producer already exists and is not replaced.

## Scope and boundaries
Add execute_vampire_portfolio(PortfolioInput, &VcKernelEvidenceHandoff, Option<[u64; 4]>) returning the existing portfolio Result. Preserve the original structured problem via a local clone before consuming input into the unchanged planner; no new public type, field, error, adapter, dependency or representation.
For each canonical scheduled run, check portfolio cancellation, invoke run_vampire_backend with the original problem/handoff and unchanged finder limits, then pass original terminal results and the consumed plan to the unchanged collector. No early stop on success or local failure. Stopped plans launch nothing; preserve original per-run tokens and existing cancellation suppression.
Use only the [guarded route](../../mizar-atp/en/evidence.md#guarded-route-and-input) and [finder boundary](../../mizar-atp/en/evidence.md#finder-handoff-and-trust). Existing encoding, command/version, resource, target/provenance, advisory, classification and Kernel checks remain mandatory. Guard refusal never falls back to generic execution or another backend.
Backend reports remain advisory; every emitted candidate must permit independent Kernel validation. Success without a finder candidate supplies no proof evidence or accepted status.
Write scope: portfolio.rs and appended portfolio tests; exact additive ATP public-function lint allowance; paired portfolio/evidence boundary and source API inventory documents; owner-plan/TODO contract links; this contract pair.
Forbidden: new extraction/parser/producer, altered generic executor, solver:auto/profile discovery, concurrent scheduling or resource policy, other backends/formats, Proof policy or Kernel changes, witness/cache/artifact publication, source reuse eligibility, owner-gated scope, language/specification intent, MIZ/expectation/trace/audit credit, AGENTS or protocol edits. Broader Step 7 and PERF-D05 remain open; coverage audit unchanged.

## Test matrix and exit
Case cap: five groups; use existing genuine fixture and real guarded executable, no synthetic successful backend results.
1. Real translator fixture: encoded FOF, pinned execution, explicit candidate bytes and fresh independent Kernel acceptance; compare composition with manual planner/guarded runner/collector on stable identities and candidates.
2. Multiple genuine runs in shuffled input order: canonical run/candidate order and repeatable candidate/plan identities; collect every run after success.
3. Literal zero/exhausted finder limits: real backend success supplies no candidate and is never Proved; pass optional limits unchanged.
4. Foreign encoded input, wrong command/version or unsupported format: existing guard refuses without candidate; local refusal continues to a later genuine run. Foreign handoff cannot produce a candidate.
5. Empty, budget-zero and pre-cancelled plans: no child results/candidates; original shared/distinct per-run tokens retain existing semantics. Reuse adequate generic executor cancellation matrices.
Independent intent, sufficiency, precision, volume/scope and consistency reviews; full-tier scoped gates and quality scoring.
Verification: fmt; workspace all-target/all-feature Clippy with warnings denied; checker/test and ATP lint_policy suites; ATP portfolio/backend/guarded extraction owner groups, genuine portfolio-to-Kernel end-to-end check, changed-document links/fragments. Full cargo test only at protocol cadence.
Exit: reviewed freeze and implementation committed locally; genuine composition and fail-closed matrix pass without granting accepted status or broader scheduling/Step 7 completion.
