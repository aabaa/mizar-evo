# Task VC53-PROOF-CALLER-ENSURES-E4-METADATA: same-call acceptance metadata
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-METADATA.md).
Status: frozen bounded producer. Tier: full; new public semantic API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [checked wire](VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [checked E4](../../mizar-proof/en/status.md#checked-caller-ensures-e4-evidence), [existing metadata map](../../mizar-proof/en/status.md#source-theorem-reflexivity-metadata-and-checked-wire), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; checked E4 retains genuine metadata inputs but exposes no metadata. No language-intent gap or external prerequisite.

## Frozen scope and design
Add only `produce_source_unary_caller_ensures_e4_metadata(source, typed, symbols, core, request, policy)` in Proof status.rs, returning existing `Result<(KernelCheckResult, PolicyDecision, Vec<u8>, Option<KernelAcceptanceMetadata>), String>`.
Move the existing same-six-input checked-wire body into this producer; retain its actual result, unchanged decision and exact entire parsed/checked wire. Derive metadata only from that call's genuine handoff, parsed evidence, actual result and supplied policy, using the existing guarded metadata field map linked above. Require actual DischargedBuiltin, Accepted, untainted ProofObligation, AssertFalseForRefutation, a real accepted evidence hash and successful local component hashes for Some; otherwise None without changing errors or decision.
Use explicit BuiltinDischarge origin, actual parsed evidence version (not envelope version), current policy/configured checker version, canonical processed handoff target and existing component/accepted-result hash families. Keep formula_context_hash None; preserve original/processed identity separation, authentication, encoding, limits, errors/order and policy behavior.
The existing triple producer delegates exactly once on identical inputs, propagates errors and discards only metadata. The legacy pair checker remains unchanged. No replay/re-encoding/second checking, detached caller evidence/result/policy metadata or new type, field, helper, adapter, schema or payload profile.
Exclude handoff exposure, duplicate replay, all-role expansion, currentness receipts/live revalidation, complete footprints/cache collectors, promotion, publication, durable transport association and later authority; owner-gated scope stays out.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Lower-stage production, spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: four existing fixture families; reuse setup and independent handoff/wire/Kernel oracle in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs) and the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Establish genuine success before expansion; no new shared fixture or changed test intent.
1. Genuine ensures caller: whole metadata equals independently derived existing field map from oracle handoff/parsed evidence/real Kernel result/current policy; schema is parsed version; target is processed, distinct from original. Exact wire/actual result/decision match oracle and legacy triple/pair; repetition and input/prior-product purity hold.
2. Existing rename/trivia/equal-spelling/optional-terminating variants and policy matrix: preserve exact triple parity and repeatability; metadata reflects current policy while same checked wire/result remain unchanged where applicable; denied format/schema preserve exact errors/recovery. Do not fabricate unreachable rejected/None results.
3. Existing request/Core/typed/source/environment and combined-error matrices: metadata producer preserves upstream errors, including before denied policy; retain prior-product purity.
4. Existing malformed/unsupported/no-clause/direct-return controls retain upstream refusals and legacy/later-authority boundaries.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed E4 metadata/wire/error/policy checks run; unaffected heavy evidence participants/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine same-call optional metadata is returned without changing legacy behavior or authority.
