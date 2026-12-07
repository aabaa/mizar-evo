# Task VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-EVIDENCE: checked caller uniqueness

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-EVIDENCE.md).
Status: frozen bounded evidence. Tier: full; new public semantic evidence API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [ensures uniqueness identity](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-IDENTITY.md), [ensures uniqueness policy](VC53-PROOF-CALLER-ENSURES-E1-SINGLE-VALUEDNESS-POLICY.md), [typing evidence precedent](VC53-PROOF-CALLER-ENSURES-E1-TYPING-EVIDENCE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [uniqueness association](../../mizar-proof/en/status.md#arena-local-caller-e1-single-valuedness-association), [Kernel checking](../../mizar-kernel/en/checker.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; authentic clause-bearing uniqueness tuples and passive identities exist without normal checked evidence. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `check_source_unary_caller_ensures_e1_single_valuedness(source, typed, symbols, core, request, policy)` in Proof status.rs returning existing `(KernelCheckResult, PolicyDecision)`.
First consume the unchanged authentic ensures uniqueness tuple under current policy; preserve upstream errors. Obtain its original identity and whole raw dependency slice on identical inputs. Independently validate each bounded operational reduction `returns(a,r_i) => r_i=a` through the existing Kernel unary caller postcondition check, using the authenticated exact caller/child bodies, flow, slots and retained input guard. Never infer either reduction from ensures, the other return or a prior success flag.
Construct one private processed obligation with the original context and identity bound into its canonical target/provenance. Its goal is `(r1=a and r2=a) => r1=r2`, retaining distinct input and result variables. Project only authenticated variables, equality and the original object guard. Use existing generic evidence handoff, normal Kernel symmetry/transitivity checking as ProofObligation, default limits and unchanged policy evaluation with BuiltinDischarge origin. Return actual check and decision, including rejection; never synthesize acceptance or use legacy audit.
The processed implication is justified by both bounded reductions and does not replace the raw universally quantified returns proposition. Accept no detached formula/context/evidence/result, limits override, new type, field, adapter or parallel representation. Keep encoding closures inline; lower-stage production remains unchanged.
Preserve source/request/Core authentication, current policy, legacy APIs/refusals, raw Open/unknown/IncompleteUncacheable/cache-miss states and input/prior-product purity. Exclude other roles, selection, whole E1/acceptance/status, receipts/currentness authority, complete footprints/cache, promotion/publication, broader profiles and owner-gated scope.
Files: Proof status.rs and paired status/plan documents, existing algorithm regressions, this contract pair. No language intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases in existing algorithm regressions; establish one genuine fixture success before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) and existing authentic source/lowering setup, without a new shared fixture.
1. Genuine child returns formal / caller ensures result=actual returns child(actual): actual Accepted, untainted ProofObligation, DischargedBuiltin, no imported axioms; repeat and raw tuple/identity/slice/input purity.
2. Rename/trivia/equal-spelling/owner/terminating/source-allocation variants: genuine evidence succeeds; identities/targets follow canonical equivalence and ownership distinctions; all three variables remain distinct.
3. Eligible current policies return actual decisions; missing Builtin, wrong checker schema and other-format compensation refuse after authentication; valid recovery succeeds.
4. Existing complete request/Core and calibrated foreign/stale/forged source/typed/environment controls preserve upstream errors before denied policy. Authentic changed/cloned inputs check freshly; prior original products remain unchanged.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve upstream refusals and legacy boundaries; unsupported operational reductions fail closed.
6. Independent normal Kernel oracle and negative controls for either return reduction, missing symmetry/transitivity, result variables, context and target binding reject invalid evidence. Use existing regression infrastructure or private bounded tests; no public test seam.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed evidence/policy/authentication/identity obligations run; unaffected heavy participant/name-byte/snapshot/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; bounded lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine normal checked uniqueness evidence preserves all excluded authority.
