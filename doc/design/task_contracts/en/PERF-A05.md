# Task PERF-A05: Local feedback and Cargo tuning
Canonical language: English; [Japanese pointer](../ja/PERF-A05.md).
Status: frozen; full tier, first tuning pattern. Owner: [test plan](../../mizar-test/en/00.crate_plan.md#responsibility).
Consumers: local developers; dependencies: [PERF-A01](./PERF-A01.md) measurement method and [PERF-A02](./PERF-A02.md) target split, available as pending reference commits, not integration prerequisites for isolated measurements.
Authority: [roadmap](../../performance_optimization_roadmap.md#work-packages) PERF-A05 / TEST-08 / TEST-10, [test strategy](../../architecture/en/20.test_strategy.md#performance-and-memory-evaluation), [harness](../../mizar-test/en/harness.md), [verification cadence](../../autonomous_crate_development.md#verification-cadence), [receipt custody](../../ci_receipt_model.md#local-gate-and-custody).
Gap: `test_gap` / development velocity; debug-info, linker, target reuse and focused-feedback tradeoffs lack controlled comparisons.

## Scope and boundaries

Measure identical pinned workloads in disposable archives, reusing A01's isolation, Cargo timings, GNU time and metadata method. Keep raw commands, source identities, results and host-load limitations outside doc. Compare current base separately from the pending A02 target; never claim their differing trees are interchangeable.
Measure debug-info settings and available linkers, cold/warm/edit compilation, shared versus isolated target reuse, scoped versus workspace Clippy/test feedback, and repeated full-active-corpus determinism and representative mutation rejection costs. Separate compile/link intervals from execution; unavailable linker-only attribution stays explicit. Repeat key warm/edit/runtime comparisons at least three times.
Apply only measured local Cargo tuning, preferably an opt-in workspace profile inheriting development assertions, overflow checks and optimization. Preserve ordinary profiles and target/test inventory; document cache separation and debugging tradeoffs in the paired owner plans. A platform-specific linker requirement is excluded unless the evidence supports a portable optional choice.
Affected artifacts: workspace Cargo.toml and paired test plans/contracts; measurement scripts and evidence live outside the repository. Existing tests/check.sh selections remain the feedback interface.
Forbidden: AGENTS.md/protocol edits, production Rust/API changes, language intent, diagnostics, acceptance, canonical output, coverage/expectation changes, ignored/removed tests, receipt inventory or full-test/frequency policy changes, and owner-gated work. Frequency changes may only be proposed to Muse. No new semantic credit, ownership or deferral; no spec-coverage-audit edit.

## Test and measurement matrix

Six cases maximum; a sufficiency addition must identify its authority.
1. Same pinned mizar-test targets under default/reduced debug info and available linker variants: compare clean, warm and real test-body edit costs; preserve executable inventories and successful outcomes.
2. Identical source/configuration with reused versus fresh targets: record freshness and invalidation; no cross-profile reuse claim.
3. Workspace versus mizar-test all-target/all-feature Clippy, and existing focused test selections: measure feedback; mandatory task checks remain unchanged.
4. Existing metadata full-active-corpus byte-stability and failure-report tests, repeated without narrowing their internal corpora: identical outcomes and canonical-byte assertions.
5. Existing source-registration corruption and false-coherence admission matrices, repeated intact: every existing mutation remains rejected.
6. Applied tuning on current source plus the isolated pending A02 doc_profiles target: inventory parity and affected outcomes; short proof-verification CLI output parity under ordinary and tuned profiles.

## Reviews, verification and exit

Independent specification/test-intent, sufficiency, precision, removable-volume, source/docs and final quality reviews. Freeze first after documentation checks; implement after the freeze commit.
Run cargo fmt --check; cargo clippy --all-targets --all-features -- -D warnings; both Checker/Test lint_policy suites (including tracked links/fragments/volume); affected mizar-test targets/matrices and proof-verification CLI. Repeat affected checks under any applied profile. Full cargo test only on a cadence trigger; no selection/policy/inventory change is authorized.
Exit: reproducible measurements, explicit limitations and a supported tuning or evidence-based retention decision; detection obligations, receipt custody and ordinary exhaustive testing preserved.
