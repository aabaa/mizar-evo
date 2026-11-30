# Task PERF-E04-SCALE-16: Generated verification workloads through sixteen
Canonical language: English; [Japanese pointer](../ja/PERF-E04-SCALE-16.md).
Status: frozen; pattern tier; predecessor [PERF-C05](PERF-C05.md), landed `27a6141f2`.
Owner: [test plan](../../mizar-test/en/00.crate_plan.md).
Consumer: [Driver plan](../../mizar-driver/en/00.crate_plan.md).
Authority: [benchmark policy](../../performance_optimization_roadmap.md#benchmark-and-exit-policy), [performance evaluation](../../architecture/en/20.test_strategy.md#performance-and-memory-evaluation), [clean equivalence](../../architecture/en/22.incremental_verification_contract.md#clean-build-equivalence).
Dependencies: landed A06/C05 and C01 captured workers; compatible pinned A06 evidence and an admitted quiet runtime window are evaluation prerequisites.

## Scope and decisions

Resolve a measurement `test_gap` by extending C05's generated breadth counts from 1/2/4 to 1/2/4/8/16 under collector flag `--extended-scale`; preserve the legacy default, singleton smoke, workers 1/2/4 and singleton-only rejection. The benchmark accepts the extended counts directly. Change only `crates/mizar-driver/benches/verification_scaling.rs`, `tests/perf_verification.py`, this pair and the owning plan link.

Retain all genuine cache/edit/clean, publication/readback, refusal and complete semantic/status/diagnostic/work-count equivalence assertions. Compare A06 only at 1/2/4; explicitly record unavailable references at 8/16 while retaining current-tree equivalence. Record selected dimensions in method metadata and reuse `--repetitions`.

Correct stale concurrency descriptions: four cached prefix requests remain synchronous; three cache-disabled clean oracles are eligible for captured SourceLoad/Frontend workers. Prefix actual overlap is unmeasured; remove its numeric maximum. The theorem registry remains synchronous. No overlap instrumentation is added. Existing [native cache scheduling](../../mizar-driver/en/driver.md#retained-native-frontend-cache-scheduling) and C05 producer/assertion ownership remain unchanged.

Use fresh output directories outside `doc/` for extended repetitions=3 and repetitions=10 on the same candidate/toolchain/flags/host, after compilation and in a quiet window. Preserve raw process wall/CPU/RSS, request timings, commands/environment, reference identity, source inventories/diffs and failure logs; report medians and sample ranges without timing thresholds. Validate pinned A06 provenance without substituting landed-equivalent hashes.

Forbidden: production changes or new observation APIs (return to Muse if needed), compiler/language intent, spec/corpus/expectations/coverage credit, trust/acceptance/cache/resource policy, ordinary test selection, dependencies, new runner/target/helper, owner-gated work, AGENTS/protocol edits, historical C05 rewrites or broad E04 completion. Real libraries, complex proofs, resident-state/leak evaluation, allocation/internal-call counts and AI repair remain deferred to their existing owners and prerequisites.

## Test matrix and exit

Case cap six families:
1. Legacy 1/2/4 and singleton smoke remain usable; reject 0/3, unsupported widths and nonsingleton rejection; direct 8/16 accepts benchmark inputs.
2. Prefix 8/16 leaves at widths 1/2/4 retain all cache/clean/edit assertions; singleton fixture then first 8-leaf case passes before expansion.
3. Accepted 8/16 independent theorem modules at widths 1/2/4 retain exact phase/publication/readback checks; first 8-module setup precedes 16.
4. Singleton rejection at every width; complete across-repeat/width equivalence at each scale; valid 1/2/4 A06 comparison with missing larger references explicit and incompatible reference evidence rejected.
5. Extended repetitions=3 and =10 preserve raw bounded fresh-process evidence and median/range reporting; no steady-state, leak, speedup or allocation claim without observations.
6. Mixed execution metadata is accurate; inventories match before/after each run; nonzero benchmark/collector errors propagate; interrupted/contaminated runs are incomplete evidence.

Existing oracles: Driver `source_load` imported-prefix/edit-versus-clean and native theorem publication tests, C05 benchmark assertions and collector semantic projection. No semantic audit/traceability change. Reviews: frozen contract, combined implementation/sufficiency, removable volume/scope and paired documentation consistency.

Verification: freeze both lint_policy suites including links/fragments. Delivery: `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; both lint_policy suites; `cargo test -p mizar-driver --test source_load`; `cargo run -p mizar-test -- proof-verification --workspace-root .`; benchmark smoke/default/invalid-input checks and both extended evaluations. Keep build jobs four. Unaffected heavy matrices defer to sealed integration; full `cargo test` only on a named cadence trigger. Exit requires the bounded evidence and unchanged correctness assertions; freeze/delivery count as one changed task, push disabled.
