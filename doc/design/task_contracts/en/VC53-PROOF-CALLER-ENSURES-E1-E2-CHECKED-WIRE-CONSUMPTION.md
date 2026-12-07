# Task VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-WIRE-CONSUMPTION: exact wire association

> **Superseded / hold (PR #21 RELALG, 2026-12-07):** parts of this
> contract are premised on specification material removed by the
> relational Algorithm semantics (definitional fragment, defining
> equations, computation uniqueness, promotion, E1/E3, contract
> axioms). Do not dispatch further work under those premises until
> RELALG-05 reconciles this contract.
Canonical language: English; [Japanese pointer](../ja/VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-WIRE-CONSUMPTION.md).
Status: frozen bounded consumers. Tier: full; new public consumers and mismatch refusals fail pattern eligibility.
Owner: [Proof](../../mizar-proof/en/00.crate_plan.md). Consumer: mizar-test.
Dependencies: [checked handoffs](VC53-PROOF-CALLER-ENSURES-E1-E2-CHECKED-HANDOFF.md), [E4 consumer](VC53-PROOF-CALLER-ENSURES-E4-CHECKED-WIRE-CONSUMPTION.md). Readiness: existing genuine producers and fixtures; no external prerequisite.
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1 E1/E2](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [Proof evidence](../../mizar-proof/en/status.md#caller-ensures-e1-and-e2-metadata), [runner](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; checked wire is exposed but no E1/E2 consumer enforces its association with freshly authenticated source/policy inputs. No language-intent gap.

## Frozen scope and design
Add only `consume_source_unary_caller_ensures_e1_typing_checked_wire`, `consume_source_unary_caller_ensures_e1_single_valuedness_checked_wire`, `consume_source_unary_caller_ensures_e1_inhabitation_checked_wire`, and `consume_source_unary_caller_ensures_e2_checked_wire` in Proof status.rs. Each takes `(source, typed, symbols, core, request, policy, wire: &[u8])` and returns existing `Result<(KernelCheckResult, PolicyDecision), String>`.
Each invokes its unchanged corresponding checked-handoff producer exactly once on the same six source/policy inputs. Propagate existing String errors before inspecting wire; compare the entire supplied slice with fresh checked bytes. Mismatch returns `algorithm.proof.caller_ensures_<role>_wire_mismatch`, with role `e1_typing`, `e1_single_valuedness`, `e1_inhabitation` or `e2`; equality returns that call's actual result and unchanged decision, discarding only bytes/metadata/handoff.
Use the inline E4 design: no parser, re-encoding, second Kernel check, identity reconstruction, new type, field, helper, adapter, schema, payload profile or I/O. Existing producers and consumers remain unchanged; inputs and prior products remain immutable.
Claim only exact-wire association under fresh authentication and current policy. Equivalent source arenas may have equal bytes after fresh authentication; no retained source/configuration binding or live currentness validation follows.
Exclude all five larger gaps: effective configuration/policy binding; retained-currentness receipts/lifecycle; complete cache collectors/source-bound compatibility; promotion definition/group association/all-member acceptance; durable transport authenticated aggregate production. Mixed-group specification issues, owner-gated SMT and all later authority stay out. Raw Open/unknown/incomplete/cache-miss and legacy refusals remain unchanged.
Files: Proof status.rs, existing algorithm tests, paired Proof status/plan documents and this contract pair. Lower-stage production, spec/.miz/expectation/trace, audit coverage/owner/deferral and AGENTS/protocol remain unchanged.

## Test matrix and exit
Cap: four existing role fixture families in [algorithm tests](../../../../crates/mizar-test/src/runner/tests/algorithm.rs), reusing the [ensures return fixture](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz). Confirm genuine success for all roles before extending controls; no new shared fixture or changed test intent.
1. Genuine caller per role: matching whole checked wire returns the fresh result/decision and agrees with independent wire/Kernel oracle and legacy pair; repeatability and input/wire/prior-product purity hold.
2. Empty, truncated, extended and same-length altered wire (prefix and tail) refuse with the exact mismatch error. Existing source variants use their own fresh bytes; a genuinely differing variant's wire refuses cross-use, without assuming all variants differ.
3. Existing request/Core/typed/source/environment and combined-error matrices: exact producer errors precede malformed wire and denied policy. Existing allowed-policy variants return their fresh decision; denied format/schema precede wire mismatch; restoration succeeds.
4. Existing malformed/unsupported/no-clause/direct-return controls preserve upstream refusals and later-authority boundaries; do not fabricate unreachable rejected/None results or duplicate lower-stage matrices.
Require independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy/link suites, Proof/VC/Kernel owner groups, algorithm/source_algorithm regressions and short proof-verification E2E. Changed exact-wire/authentication/policy checks run; unaffected heavy evidence participants/name-byte/snapshot-policy, complete-cache/currentness and resolver matrices defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; enforce exact fresh wire association and return only fresh result/decision without later authority.
