# Task VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE-CONSUMPTION: exact wire association
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE-CONSUMPTION.md).
Status: frozen bounded consumer. Tier: full; new public consumer API fails pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependency: [checked handoff](VC53-PROOF-CALLER-ENSURES-E4-CHECKED-HANDOFF.md). Readiness: existing genuine producer and fixture; no external prerequisite.
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E4](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [checked E4](../../mizar-proof/en/status.md#checked-caller-ensures-e4-evidence), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; checked wire is exposed but no consumer enforces its association with freshly authenticated source/policy inputs. No language-intent gap.

## Frozen scope and design
Add only `consume_source_unary_caller_ensures_e4_checked_wire(source, typed, symbols, core, request, policy, wire: &[u8])` in Proof status.rs, returning existing `Result<(KernelCheckResult, PolicyDecision), String>`.
First invoke unchanged `produce_source_unary_caller_ensures_e4_checked_handoff` exactly once on the same six source/policy inputs. Propagate its existing String errors before inspecting wire; compare the entire supplied slice with its fresh checked bytes. On mismatch return `algorithm.proof.caller_ensures_e4_wire_mismatch`; otherwise return that call's actual result and unchanged decision, discarding only bytes/metadata/handoff.
This inline design adds no parser, re-encoding, second Kernel check, identity reconstruction, type, field, helper, adapter, schema, payload profile or I/O. Existing producers and consumers remain unchanged. Inputs and prior products remain immutable.
Claim only exact-wire association under fresh authentication and current policy. Equal bytes across equivalent source arenas are allowed after fresh authentication; no retained source/configuration binding or live currentness validation follows.
Keep owner-gated scope, complete cache collectors, whole-algorithm promotion integration, durable transport authenticated association and all later authority deferred. Raw Open/unknown/incomplete/cache-miss, original/processed identity and legacy refusals remain unchanged.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract. Lower-stage production, spec/.miz/expectation/trace and audit coverage/owner/deferral remain unchanged; no AGENTS/protocol edits.

## Test matrix and exit
Cap: four existing fixture families; reuse genuine setup and independent wire/Kernel oracle in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs) and the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Confirm genuine success before expansion; no new shared fixture or changed test intent.
1. Genuine caller: matching whole checked wire returns the fresh result/decision and agrees with the independent oracle and legacy pair; repeatability and input/wire/prior-product purity hold.
2. Empty, truncated, extended and same-length altered wire (including prefix and tail) refuse with the exact mismatch error after valid inputs. Existing source variants use their own fresh bytes; a genuinely differing variant's wire refuses cross-use, without assuming all variants differ.
3. Existing source/typed/environment/Core/request mismatch and combined-error matrices: exact producer errors precede even malformed wire and denied policy. Existing allowed-policy variants return their fresh decision; denied format/schema precede wire mismatch; restoration succeeds.
4. Existing malformed/unsupported/no-clause/direct-return controls preserve upstream refusals and later-authority boundaries; do not fabricate unreachable rejected/None results or duplicate lower-stage matrices.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed exact-wire/authentication/policy checks run; unaffected heavy evidence participants/name-byte/snapshot-policy, cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; enforce exact fresh wire association and return only the fresh result/decision without later authority.
