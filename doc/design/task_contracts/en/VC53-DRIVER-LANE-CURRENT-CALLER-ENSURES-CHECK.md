# Task VC53-DRIVER-LANE-CURRENT-CALLER-ENSURES-CHECK: lane-current caller check
Canonical language: English; [Japanese pointer](../ja/VC53-DRIVER-LANE-CURRENT-CALLER-ENSURES-CHECK.md).
Status: frozen bounded composition. Tier: full; new public API.
Owner: [Driver](../../mizar-driver/en/00.crate_plan.md). Consumers: Driver callers.
Dependency: [captured check](VC53-DRIVER-CURRENT-CALLER-ENSURES-CHECK.md).
Authority: [§§20.1.2, 20.2.6, 20.4.1, 20.7.2, 20.13.1](../../../spec/en/20.algorithm_and_verification.md), [§23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility), [snapshot contract](../../architecture/en/22.incremental_verification_contract.md).
Invariants: [combined currentness](../../mizar-driver/en/request.md#current-session-publication-boundary), [captured check](../../mizar-driver/en/request.md#current-captured-caller-ensures-check), [Driver ownership](../../mizar-driver/en/driver.md#ownership-boundary).
Gap: source_drift/test_gap; stored sessions, combined guard and lower check exist, without their Driver composition. No external prerequisite or language-intent gap.

## Frozen scope and design
Add one `CompilerDriver::check_current_source_unary_caller_ensures(&self, session: BuildSessionId, snapshots, source: SourceId, policy: &VerifierPolicy) -> Result<bool, String>`.
Select only the Driver's stored session by ID; unknown sessions refuse. Require `DriverLanes::publication_decision` to be Current before work and after one unchanged BuildSession check, including its error returns. Preserve its boolean/error when still current; obsolete sessions refuse before lower work.
Internal design: reuse the combined lane/registry point guard; this grants no later currentness, editor, receipt or publication authority. The lower method retains capture/lifecycle/profile/policy ownership.
No new type, field, helper, adapter, persistent state, caller-supplied session/view, generic status, cache, symbol, promotion, publication or owner-gated behavior. Lower production owners remain unchanged.
No language-intent, diagnostics, spec/.miz/expectation/trace/audit-status, AGENTS or protocol changes. Audit coverage/owner/deferral unchanged.
Files: Driver driver.rs, existing source_load/native_algorithm.rs tests, paired driver module docs, paired contract and crate-plan links.

## Test matrix and exit
Cap: five case families; reuse existing genuine capture and lower oracle. Establish a passing stored-session check before expanding controls.
1. Genuine Disk/OpenBuffer stored captures match the unchanged lower result, repeat successfully and preserve stored session state and captured bytes after disk edits; no output publisher prerequisite.
2. Unknown session and foreign source refuse; returned/cloned session mutation cannot select or alter the stored session, and eligible recovery succeeds.
3. Ordinary newer same-lane submission makes the older session refuse while its registry request remains current and its unchanged lower check still succeeds; newer stored session succeeds. Include same-snapshot generations.
4. Registry replacement refuses despite lane currentness; restoring the request snapshot recovers. Eligible/denied policy calls preserve exact lower outcomes; obsolete refusal precedes denied-policy work.
5. Current unsupported source preserves its lower error. Inspect unconditional final combined guard on both result paths; exercise in-flight replacement only if an existing deterministic seam supports it, without adding a race seam.
Required independent reviews: specification/test-intent/trust, sufficiency, precision/trust, removable-only volume, source/docs/EN-JA, final quality.
Run fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites including links/fragments, Driver owner tests, algorithm/source_algorithm regressions and short proof-verification E2E. Changed currentness/policy controls run; unchanged evidence/cache/aggregate-status/edit-versus-clean heavy obligations defer to Muse sealed integration. Full cargo test only on cadence; lane push:no has no full trigger.
Exit: freeze committed before implementation; genuine setup established, composition and required gates pass.
