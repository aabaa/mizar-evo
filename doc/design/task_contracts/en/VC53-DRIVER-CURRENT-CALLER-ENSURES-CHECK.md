# Task VC53-DRIVER-CURRENT-CALLER-ENSURES-CHECK: current captured caller check
Canonical language: English; [Japanese pointer](../ja/VC53-DRIVER-CURRENT-CALLER-ENSURES-CHECK.md).
Status: frozen bounded composition. Tier: full; new cross-layer public API.
Owner: [Driver](../../mizar-driver/en/00.crate_plan.md). Consumers: Driver callers.
Dependencies: [caller conjunction](VC53-PROOF-CALLER-ENSURES-ACCEPTANCE.md), [unary handoff](VC53-CORE46-UNARY-CALLER-ENSURES-HANDOFF.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1](../../../spec/en/20.algorithm_and_verification.md), [§16.7.3](../../../spec/en/16.theorems_and_proofs.md#1673-skeleton-encoding).
Invariants: [native capture](../../mizar-driver/en/request.md#native-source-capture), [snapshot association](../../mizar-driver/en/request.md#snapshot-capture), [unchanged conjunction](../../mizar-proof/en/status.md#bounded-caller-ensures-conjunction); [test design](../../mizar-test/en/harness.md#algorithm--logic).
Gap: source_drift/test_gap; protected captures and all lower producers exist, without a current captured-source composition. No language-intent gap or external prerequisite.

## Frozen scope and design
Add one `BuildSession::check_current_source_unary_caller_ensures(&self, snapshots, source: SourceId, policy: &VerifierPolicy) -> Result<bool, String>`.
Select exactly one original native tuple by source ID; require the complete registered snapshot to equal the retained snapshot, all request snapshot inputs to match, and the selected full SourceVersion to match the loaded source. Reject cancelled/superseded sessions, missing/ambiguous/foreign captures and non-current request snapshots before work.
Parse the retained LoadedSource bytes and identity without reload or supplied AST/environment. Use existing preprocessing, source maps, local declaration lexing and real parser with an empty imported environment; reject imports and preprocessing/lexing/parser diagnostics or missing AST. This imports-free profile grants no dependency lexical authority.
Collect the original resolved source/environment, construct the existing source-correlated typed receiver, check the unary pair and lower it through unchanged Checker/Core APIs. Invoke `accept_source_unary_caller_ensures` once on those same-call products and supplied policy.
Repeat complete association and request-current checks after the pipeline, including before returning a lower error. Preserve lower errors when still current; return only the existing boolean/error. Registry request currentness is the boundary; Driver lane/editor/publication currentness remains separate.
No new type, field, adapter, helper, receipt, persistent state, supplied view, generic status, cache, symbol, promotion, publication or owner-gated authority. Existing lower acceptance/profile/policy boundaries remain unchanged.
No language-intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol changes. Audit coverage/owner/deferral unchanged.
Files: Driver request.rs, necessary direct lexer dependency, existing Driver tests, paired request module documentation and this contract; lower production owners unchanged.

## Test matrix and exit
Cap: six case families in existing Driver tests. Establish one genuinely captured caller-ensures source and a passing eligible-policy method call before expanding controls; use existing lower producers as an independent oracle.
1. Genuine Disk/OpenBuffer captures, trivia/rename/terminating variants: equal unchanged conjunction results, repeated success and purity; later disk edits do not replace captured bytes.
2. Missing native capture and foreign source ID refuse; original capture remains reusable. Same canonical snapshot with foreign raw source/version capture refuses.
3. Request supersession, changed complete snapshot association and cancelled/superseded lifecycle refuse; original eligible current capture succeeds. Exercise final guard with registry replacement during work if feasible without a new production seam.
4. Eligible policy succeeds; denied Builtin/schema policy preserves the unchanged first lower error, eligible recovery succeeds; stale capture refuses before denied-policy work.
5. Malformed/unsupported/no-clause/direct-return sources preserve existing lower refusals; imports refuse explicitly and never gain implicit lexical authority.
6. Source-version metadata association includes source identity, package/module/path/hash/edition/origin; protected mismatches refuse without manufacturing a capture. Reuse existing capture controls where applicable.
No changed test intent. Independent specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA and final quality reviews required.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Driver owner tests, algorithm/source_algorithm regressions and short proof-verification E2E. Changed capture/currentness/policy obligations run; unchanged heavy evidence/cache/aggregate-status/edit-versus-clean defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine capture setup established, bounded current-source composition and required gates pass.
