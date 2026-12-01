# Task STEP7-REUSE: class-correct Proof reuse metadata handoff
Canonical language: English; [Japanese pointer](../ja/STEP7-REUSE.md).
Status: frozen. Tier: full. Owner: [Proof plan](../../mizar-proof/en/00.crate_plan.md), [Proof TODO](../../mizar-proof/en/todo.md); consumer: [PERF-C03](../../performance_optimization_roadmap.md).
Purpose: hand already-projected Proof results to existing Cache validation without reconstructing private selections or promoting evidence classes.
Authority: specification [20.9.1](../../../spec/en/20.algorithm_and_verification.md#2091-the-mizar-virtual-machine-mvm), [23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility); architecture [22 completeness/witness rules](../../architecture/en/22.incremental_verification_contract.md#dependency-slice-completeness).
Dependencies: landed [STEP6-FP](./STEP6-FP.md) and [STEP6-COMPAT](./STEP6-COMPAT.md); existing accepted producers and Cache snapshot conversion are available.
Owner invariants: [Proof metadata](../../mizar-proof/en/status.md#proof-reuse-metadata), [Cache validator](../../mizar-cache/en/proof_reuse.md#validation-predicate).

## Scope and boundaries
Add a consuming compatibility attachment method on existing ProofStatusProjection, using the existing ProofReuseDependencyCompatibility boundary input and canonical validation hash. Change only dependency compatibility and its derived hash; preserve every other projection field. No new adapter, receipt, schema or representation.
Compatibility is supplied by the artifact/cache boundary, exactly as for ProofStatusProjectionInput; it authenticates neither dependency completeness nor currentness. Existing Cache validation remains independently mandatory.
KernelVerified needs its selected witness; DischargedBuiltin needs its deterministic discharge; other classes remain metadata-only. Missing required metadata, incomplete footprints and unknown compatibility stay misses.
Genuine source reflexivity remains DischargedBuiltin with no discharge hash and an incomplete raw VC slice. STEP6-FP semantic completeness and STEP6-COMPAT observations do not establish composed Cache eligibility. Test this refusal rather than fabricate source reuse authority.
Classified source_drift/test_gap: genuine producers return private, already-projected selections without a late compatibility attachment. Existing Cache conversion already exports the required structured fields.
Write scope: Proof status.rs and tests, Cache proof_reuse tests, genuine Driver native_theorem_kernel regressions, paired Proof metadata boundary documentation and owner contract links.
No cache lookup/scheduling, Kernel skip, witness publication, new discharge producer, language/specification intent, acceptance policy, owner-gated work, MIZ/expectation, trace/audit credit, AGENTS or protocol changes. Broader source reuse and PERF-C03 composition remain consumer work; coverage audit unchanged.

## Test matrix and exit
Case cap: six groups; establish a genuine source fixture and its existing status before further test implementation. Reuse genuine Kernel/source fixtures and the existing Cache conversion/validator.
1. Late versus input-time compatibility attachment: whole projections agree; replacement is deterministic, changes validation hash and preserves all other fields.
2. Internal accepted KernelVerified and DischargedBuiltin metadata: existing conversion preserves class/evidence; matching complete environments validate with the class-required hash.
3. Missing compatibility/witness/discharge, inappropriate cross-class hash or altered policy/identity/evidence/schema: miss; metadata never supplies absent evidence.
4. External, assumed, open, rejected and no-selection status/evidence fields remain unchanged and miss after attachment; no trusted status/axiom promotion.
5. Genuine native source reflexivity with STEP6-FP: preserve whole projection except compatibility/hash and raw incomplete slice; compatibility cannot create discharge/witness/publication authority; Cache misses.
6. Identical attached metadata with incomplete/uncacheable footprint or unavailable dependencies: miss; semantic module completeness alone is insufficient.
Independent intent, sufficiency, precision, volume/scope and consistency reviews; full-tier gates and scoped quality scoring.
Verification: fmt; all-target/all-feature Clippy with warnings denied; both lint_policy suites; Proof status and Cache proof_reuse owner groups; Driver native theorem Kernel group as genuine end-to-end check; changed-document links/fragments. Full cargo test only at protocol cadence.
Exit: reviewed freeze and implementation committed locally; class-correct internal handoff and genuine-source fail-closed validation pass, enabling subsequent PERF-C03 composition without granting source reuse eligibility.
