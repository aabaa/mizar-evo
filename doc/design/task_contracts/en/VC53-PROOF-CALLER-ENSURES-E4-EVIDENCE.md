# Task VC53-PROOF-CALLER-ENSURES-E4-EVIDENCE: checked caller existential
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-EVIDENCE.md).
Status: frozen bounded evidence. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [native E4 identity](VC53-PROOF-CALLER-ENSURES-E4-NATIVE-IDENTITY.md), [inhabitation evidence](VC53-PROOF-CALLER-ENSURES-E1-INHABITATION-EVIDENCE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding), [identity boundary](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [native E4](../../mizar-proof/en/status.md#native-caller-e4-adoption), [association](../../mizar-proof/en/status.md#arena-local-caller-e4-association), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; native positive E4 and identity lack normal checked evidence. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `check_source_unary_caller_ensures_e4(source, typed, symbols, core, request, policy)` in Proof status.rs returning existing `(KernelCheckResult, PolicyDecision)`.
First construct unchanged `NativeUnaryCallerE4Existential::from_source_with_ensures` on identical inputs, preserving authentication errors before policy refusal. Obtain its original identity and whole raw slice through unchanged native `obligation_identity_with_ensures` on identical inputs.
Validate the exact retained descriptor, context, existential binder/body, ordered equality, original target and witness against the positive native Kernel result and request. Require the witness to be the actual input variable and the result binder distinct. Never infer E4 from ensures, E2, a terminating declaration or a prior success flag.
Bind original identity, context and whole slice into one private processed witness-instance `a=a` goal. Preserve the original raw existential; this private substitution is authorized only by the authenticated positive E4 result.
Use existing generic evidence handoff, normal Kernel ProofObligation checking at default limits, unchanged current policy evaluation and BuiltinDischarge origin. Return actual check and decision, including rejection; never synthesize acceptance or use legacy audit.
Accept no detached formula/context/evidence/result or limits override; add no type, field, adapter or parallel representation. Keep encoding inline and lower-stage production unchanged.
Preserve source/request/Core authentication, current policy, legacy refusals, raw Open/unknown/IncompleteUncacheable/cache-miss states and input/prior-product purity. Exclude E1/E2 evidence, acceptance/status aggregation, receipts/currentness, complete footprints/cache, promotion/publication, durable storage, later authority and owner-gated scope.
Files: Proof status.rs and paired status/plan documents, existing algorithm regressions, this contract pair. No diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits; audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: six cases in existing algorithm regressions/private tests; establish one genuine fixture success before expansion. Reuse the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) and authentic lowering without a new shared fixture.
1. Genuine caller returning child(actual): actual Accepted, untainted ProofObligation, DischargedBuiltin, no imported axioms; repeat, raw tuple/identity/slice and input purity.
2. Rename/trivia/equal-spelling/owner/terminating variants succeed; canonical identities and targets follow equivalence and ownership distinctions.
3. Eligible current policies return actual decisions; missing Builtin, wrong schema and other-format compensation refuse after authentication; recovery succeeds.
4. Complete request/Core drift and calibrated foreign/stale/forged source/typed/environment controls preserve upstream errors before denied policy. Fresh changed/cloned inputs succeed independently; prior products remain unchanged.
5. Unsupported/malformed/reversed/no-clause/direct-return shapes retain upstream and legacy refusals.
6. Independent literal normal Kernel oracle and negative descriptor/witness/equality/variable/context/target controls reject invalid bindings without a public test seam.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed evidence/policy/authentication/identity obligations run; unaffected heavy participant/name-byte/snapshot/cache/aggregate-status/edit-versus-clean matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine checked E4 evidence preserves the raw existential and all excluded authority.
