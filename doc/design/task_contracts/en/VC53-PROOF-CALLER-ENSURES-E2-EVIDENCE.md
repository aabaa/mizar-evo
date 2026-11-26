# Task VC53-PROOF-CALLER-ENSURES-E2-EVIDENCE: checked caller postcondition
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E2-EVIDENCE.md).
Status: frozen bounded evidence. Tier: full; new public semantic evidence API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [native E2 identity](VC53-PROOF-CALLER-E2-NATIVE-IDENTITY.md), [typing evidence](VC53-PROOF-CALLER-ENSURES-E1-TYPING-EVIDENCE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E2](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [native E2](../../mizar-proof/en/status.md#native-caller-e2-adoption), [Kernel E2](../../mizar-kernel/en/checker.md#bounded-unary-caller-e2-postcondition), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; authentic native E2 and identity lack normal checked evidence. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `check_source_unary_caller_ensures_e2(source, typed, symbols, core, request, policy)` in Proof status.rs returning existing `(KernelCheckResult, PolicyDecision)`.
First construct unchanged `NativeUnaryCallerE2::from_source` on identical inputs, preserving upstream errors before policy refusal. Obtain its original identity and whole raw dependency slice through unchanged native identity on identical inputs.
Independently validate exact operational reduction `returns(a,r) => r=a` through the existing Kernel unary caller postcondition checker with the authenticated caller/child bodies, flow, slots, result binder, equality and input guard. Never infer reduction from ensures, normal return or a prior success flag.
Bind original context, identity and whole slice into one private processed `(r=a) => (r=a)` goal, retaining distinct result/input variables. Replace only the private returns premise with the authenticated equality; preserve the original raw quantified relation.
Use existing generic evidence handoff and normal Kernel checking as ProofObligation at default limits, unchanged policy evaluation and BuiltinDischarge origin. Return actual check and decision, including rejection; never synthesize acceptance or use legacy audit.
Accept no detached formula/context/evidence/result or limits override; add no type, field, adapter or parallel representation. Keep encoding inline; lower-stage production remains unchanged.
Preserve source/request/Core authentication, current policy, legacy APIs/refusals, raw Open/unknown/IncompleteUncacheable/cache-miss states and input/prior-product purity. Exclude E1/E4 evidence, selection, whole acceptance/status, receipts/currentness authority, complete footprints/cache, promotion/publication, storage, broader profiles and owner-gated scope.
Files: Proof status.rs and paired status/plan documents, existing algorithm regressions, this contract pair. No language intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases in existing algorithm regressions; establish one genuine fixture success before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) and authentic source/lowering setup, without a new shared fixture.
1. Genuine child returns formal / caller ensures result=actual returns child(actual): actual Accepted, untainted ProofObligation, DischargedBuiltin, no imported axioms; repeat and raw tuple/identity/slice/input purity.
2. Rename/trivia/equal-spelling/owner/terminating/source-allocation variants: evidence succeeds; identities/targets follow canonical equivalence and ownership distinctions; result/input remain distinct.
3. Eligible current policies return actual decisions; missing Builtin, wrong checker schema and other-format compensation refuse after authentication; valid recovery succeeds.
4. Existing complete request/Core and calibrated foreign/stale/forged source/typed/environment controls preserve upstream errors before denied policy. Authentic changed/cloned inputs check freshly; original products remain unchanged.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve upstream refusals and legacy boundaries; unsupported operational reductions fail closed.
6. Independent normal Kernel oracle and negative controls for reduction, equality/variable, context and target binding reject invalid evidence. Use existing infrastructure or private bounded tests; no public test seam.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed evidence/policy/authentication/identity obligations run; unaffected heavy participant/name-byte/snapshot/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; bounded lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine normal checked E2 evidence preserves the raw relation and all excluded authority.
