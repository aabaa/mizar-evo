# Task PERF-C05: Incremental and worker-count verification benchmarks
Canonical language: English; [Japanese pointer](../ja/PERF-C05.md).
Status: frozen; full tier (new measurement family, no pattern predecessor).
Owner: [test plan](../../mizar-test/en/00.crate_plan.md).
Consumers: [Driver plan](../../mizar-driver/en/00.crate_plan.md).
Authority: [roadmap](../../performance_optimization_roadmap.md#benchmark-and-exit-policy), [performance evaluation](../../architecture/en/20.test_strategy.md#performance-and-memory-evaluation), [equivalence](../../architecture/en/22.incremental_verification_contract.md#clean-build-equivalence).
Dependencies: PERF-A06 `8199ef564f0aa60f48013fa85352623532a4acb6` and PERF-A01 `48a644208cd458eeac23b2a91438315f6aa671c2`; pending landings supply reference methods, not imported production changes.

## Scope and decisions

Gap: `test_gap` in measured native cache execution and worker-count scaling. Add an opt-in Driver benchmark and collector using existing [native cache routes](../../mizar-driver/en/driver.md#retained-native-frontend-cache-scheduling), genuine PersistentPrefix writes and fresh Disk captures. Measure independent singleton reflexivity-theorem modules through artifact publication and a frontend-only importer/leaf profile through the existing supported prefix. Grow module/leaf counts geometrically; compare cold, warm, importer edit and public leaf-summary edit with independent cache-disabled runs. Validate the shared fixture before expanding cases.

Measure scheduler SourceLoad/Frontend hits and actual stage dispatches separately; assert expected dependency invalidation and semantic output/diagnostic/status equivalence. The prefix remains blocked by missing later services, not verified. Read back genuine theorem artifacts and witnesses. Reuse A06's source workload and semantic projection for same-host comparisons without copying its pending implementation into this branch.

Current scheduler dispatches admitted tasks synchronously. Vary worker counts 1/2/4 as admission-width baselines, explicitly recording serial dispatch and unavailable real parallel overlap; Running/event overlap is not concurrency evidence. No worker pool is added. Module/VC proof reuse, ATP/Kernel/SAT work avoided, allocation/clone counts and unexposed cache reasons remain explicit gaps; stage counts cannot substitute for internal calls. Frontend hit preparation still performs full expectation analysis; skipped scheduler dispatch does not imply avoided parsing. Add future routes only under later producer contracts.

Follow A01/A06 provenance/resource conventions: revision and dirty-tree identity, host/toolchain, exact commands/environment, dimensions, build versus runtime, wall/CPU/process high-water RSS, raw results and equivalence checks outside `doc/`. Fresh application/cache state does not mean cold OS caches. Record comparable A06 reference runs separately; timing thresholds and semantic coverage credit are excluded.

Affected artifacts: `crates/mizar-driver/benches/verification_scaling.rs`, its Cargo target, `tests/perf_verification.py` and this contract pair. Lower-stage APIs, cache admission and proof authority stay with their existing owners. Forbidden: production behavior/instrumentation changes, language/spec/test intent, existing corpus/expectations, diagnostics, soundness/acceptance, coverage/audit credit, owner-gated scope, receipt inventory, full-test policy, AGENTS or protocol edits.

## Test matrix and exit

Case cap six: (1) singleton cold/warm genuine prefix setup with Driver-produced Store records before scaling; (2) geometric prefix cold/warm runs show genuine hits and preserve whole frontend semantic aggregates versus clean; (3) importer edit invalidates its prefix while leaves remain reusable; (4) public leaf-summary edit invalidates the changed leaf and importer while independent leaves remain reusable; (5) geometric source-to-artifact theorem runs and worker counts preserve normalized artifacts, witness readback, diagnostics/status and stage counts; a malformed-source control preserves rejection and publishes no artifacts/witnesses; (6) collector separates build/runtime, records resources/provenance/gaps, rejects drift and propagates failures, with same-host A06 comparison.

Existing oracles: `crates/mizar-driver/tests/source_load/native_disk.rs` imported prefix and edit-versus-clean families; `native_theorem_artifact.rs` genuine publication; A06 `source_pipeline` benchmark. No existing tests are rebaselined. Reviews: specification/test intent before freeze; independent sufficiency, precision, removable volume, source/documentation consistency and final quality afterward. Audit/trace coverage is unchanged.

Verification: freeze runs both lint_policy suites including links/fragments; implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint suites, affected Driver source_load tests, benchmark preflight and measured runs. Unchanged heavy cache/evidence matrices defer to sealed integration; no admission/identity policy changes. Full cargo test only on a named cadence trigger; push disabled. Exit: reproducible measured baseline, equivalence assertions and explicit unavailable-route metrics; freeze plus implementation counts as one changed task.
