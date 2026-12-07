# Task VC53-PROOF-CALLER-ENSURES-E1-TYPING-IDENTITY: passive clause-bearing caller typing identity

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-TYPING-IDENTITY.md).
Status: frozen bounded passive identity. Tier: full; new public canonical APIs fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Producer: [VC](../../mizar-vc/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [ensures typing association](VC53-PROOF-CALLER-ENSURES-E1-TYPING-ASSOCIATION.md), [legacy typing identity](VC53-PROOF-CALLER-E1-TYPING-IDENTITY.md), [ensures E4 identity](VC53-PROOF-CALLER-ENSURES-E4-IDENTITY.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1](../../../spec/en/20.algorithm_and_verification.md), [identity model](../../architecture/en/22.incremental_verification_contract.md#identity-model-vcid-vs-obligationanchor).
Invariants: [association](../../mizar-proof/en/status.md#arena-local-caller-e1-typing-association), [canonical inputs](../../mizar-vc/en/dependency_slice.md#source-unary-caller-e1-typing-canonical-inputs), [ensures request](../../mizar-vc/en/generator.md#clause-bearing-unary-caller-e1-typing-request), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; authenticated ensures typing tuples and same-arena association exist without passive clause-specific identity. No language-intent gap or external prerequisite.

## Frozen design and boundaries
Add VC `source_unary_caller_ensures_e1_typing_canonical_inputs(source, typed, symbols, core, request)` returning existing VC/goal/context Hash values and whole DependencySlice. FIRST regenerate the unchanged authenticated ensures E1 typing tuple on identical inputs; preserve errors. No injected descriptor/hash or identity reuse.
Use existing length framing and bridge hashes under `mizar-vc/source-unary-caller-ensures-e1-typing/{definition,goal,context,vc}/v1`. Definition binds ordered authentic callee/caller owners, both terminating flags, complete bounded Return/Apply/formal/actual/result joins and `caller.ensures=equals(caller.result,caller.parameter)` in operand order. Goal binds definition, `forall caller-result.(returns(caller,caller-parameter,caller-result)->object(caller-result))` and actual input. Context binds original object guard and fresh result binder. VC binds ensures typing role and goal/context hashes. Binder spelling, trivia and arena/source/range IDs are neutral.
Raw slice retains local VcId(0), AlgorithmE1Typing/Open, sorted Definition/LocalContext/GeneratedFormula entries and explicit footprint/evidence unknowns under ensures-typing-specific keys/reasons; reuse existing fingerprinting. Preserve IncompleteUncacheable/cache-miss without VcSet/seeds/status or complete-footprint claims.
Add `SourceUnaryCallerE1TypingAssociation::obligation_identity_with_ensures` taking the same five inputs. FIRST call unchanged `matches_source_with_ensures`; errors propagate and mismatch returns None. On true obtain new canonical inputs on identical arguments. Anchor is `source-unary-caller-ensures-e1-typing-candidate-anchor-v1:` plus full lowercase VC hash. Hash normal five-string obligation object under Interface `mizar-proof/source-unary-caller-ensures-e1-typing/obligation` v1.0. Return Some(existing ProofObligationIdentity, whole slice); no fields, holders, helpers, schema storage, policy input or repeated Kernel check.
Preserve all legacy bytes/APIs/refusals, including legacy typing identity on ensures associations. Canonical equality across arenas grants no association/currentness. Exclude native identity, E1 single-valuedness/inhabitation identities, E2/E4 changes, policy/adoption, whole acceptance/status, evidence, currentness receipts, complete footprints/cache, promotion/publication, broader profiles and owner-gated scope. No lower-stage production, language-intent, diagnostic, spec/.miz/expectation/trace/audit-status, AGENTS or protocol edits.
Files: existing VC dependency_slice.rs, Proof status.rs, runner/tests/algorithm.rs and paired owner dependency/status/plan documents. Audit coverage/owner/deferral unchanged.

## Test matrix and exit
Cap: four existing fixture families; confirm one genuine identity setup before expanding. Reuse independent whole-tuple/framed-byte/hash/JSON/slice oracles and [ensures return](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz); no new fixture or changed test intent.
1. Compare every canonical/identity/slice field against independent pre-API oracles; distinct legacy/ensures-E4 domains, exact retained typing tuple, purity and determinism.
2. Trivia/alpha-renames/scoped equal spelling preserve identity; package/module/either owner/either terminating flag participate. Equal cloned Core has equal raw inputs but old association returns None; fresh cloned association succeeds. Authentic changed inputs require their own association.
3. Complete existing request/Core drift and foreign/stale/forged source/typed/environment/combined-error matrices preserve exact authentication errors before mismatch; original recovers unchanged.
4. Unsupported/malformed/no-clause/direct-return controls preserve producer refusals; unchanged legacy identities/refusals, native identity refusals, raw Open/unknown/IncompleteUncacheable/cache-miss and later-authority boundaries remain.
Independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews required.
Run fmt, all-target/all-feature Clippy denied warnings, both lint_policy suites including links/fragments, Kernel/Proof/VC owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed identity/canonical/authentication matrices run; unchanged heavy evidence/policy/cache/aggregate-acceptance/edit-versus-clean defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; passive ensures typing identity follows authenticated whole same-arena association and preserves excluded authority.
