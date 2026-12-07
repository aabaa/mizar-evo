# Task VC53-PROOF-CALLER-ENSURES-E1-TYPING-EVIDENCE: checked caller result typing

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-TYPING-EVIDENCE.md).
Status: frozen bounded evidence. Tier: full; new public semantic evidence API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [ensures typing identity](VC53-PROOF-CALLER-ENSURES-E1-TYPING-IDENTITY.md), [ensures typing policy](VC53-PROOF-CALLER-ENSURES-E1-TYPING-POLICY.md).
Authority: [§§20.1.2, 20.2.6, 20.7.2, 20.13.1 E1](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [typing association](../../mizar-proof/en/status.md#arena-local-caller-e1-typing-association), [Kernel checking](../../mizar-kernel/en/checker.md), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; authentic clause-bearing typing tuples and passive identities exist without normal checked evidence. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `check_source_unary_caller_ensures_e1_typing(source, typed, symbols, core, request, policy)` in Proof status.rs returning existing `(KernelCheckResult, PolicyDecision)`.
First consume the unchanged authentic ensures typing tuple under current policy; preserve upstream errors. Obtain its original identity and whole raw dependency slice on the same inputs. Validate the bounded operational reduction `returns(a,r) => r=a` through the existing Kernel unary caller postcondition check, using the authenticated exact caller/child bodies, flow, slots and retained input guard; never infer it from ensures or a prior success flag.
Construct one private processed obligation with the original context and identity bound into its canonical target/provenance. Its goal is `r=a => object(r)` under the original `object(a)` guard, with the distinct result binder retained. Project only authenticated variables, equality and object predicate. Use existing generic evidence handoff, normal Kernel equality/substitution checking as ProofObligation, default limits and unchanged policy evaluation with BuiltinDischarge origin. Return actual check and decision, including rejection; never synthesize acceptance or use legacy audit.
The processed implication is justified by the bounded reduction and is not a replacement for the raw universally quantified returns proposition. No detached formula/context/evidence/result, limits override, new type, field, adapter or parallel representation is accepted. Any local encoding closures remain inline. Lower-stage production remains unchanged.
Preserve source/request/Core authentication, existing policy rules and all legacy APIs/refusals. Preserve raw Open/unknown/IncompleteUncacheable/cache-miss states and input/prior-product purity. Exclude selection, whole E1/acceptance/status, other E1/E2/E4 evidence, receipts/currentness authority, complete footprints/cache, promotion/publication, broader profiles and owner-gated scope.
Files: Proof status.rs and paired status/plan documents, existing algorithm runner regressions, this contract pair. No language intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases in existing algorithm regressions; establish one genuine fixture success before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) and existing authentic source/lowering setup, without a new shared fixture.
1. Genuine child returns formal / caller ensures result=actual returns child(actual): actual Accepted, untainted ProofObligation, DischargedBuiltin, no imported axioms; repeat and raw tuple/identity/slice/input purity.
2. Rename/trivia/equal-spelling/owner/terminating variants: genuine evidence succeeds; identities/targets follow existing canonical equivalence and ownership distinctions, with result/input variables distinct.
3. Eligible current policies return their actual decisions; missing Builtin, wrong checker schema and other-format compensation refuse after authentication; valid recovery succeeds.
4. Existing complete request/Core and calibrated foreign/stale/forged source/typed/environment controls preserve upstream errors before denied policy. Authentic changed/cloned inputs check freshly; prior original products remain unchanged.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes preserve existing upstream refusals and legacy boundaries; unsupported body reductions fail closed.
6. Normal Kernel negative controls for missing/wrong guard, equality/congruence, goal/result variable and context/target binding reject, proving evidence is checked rather than granted by tuple validation. Use private bounded tests if payload access is needed; no public test seam.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed evidence/policy/authentication/identity obligations run; unaffected heavy participant/name-byte/snapshot/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; bounded lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine normal checked typing evidence preserves all excluded authority.
