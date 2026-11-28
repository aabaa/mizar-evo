# Task PERF-A07: Storage and retrieval comparative benchmarks
Canonical language: English; [Japanese pointer](../ja/PERF-A07.md).
Status: frozen; full tier (new storage/retrieval measurement family).
Owner: [test plan](../../mizar-test/en/00.crate_plan.md); consumers: PERF-B07, E03/E05 and C06.
Authority: [roadmap](../../performance_optimization_roadmap.md#persistent-knowledge-storage-and-retrieval), [test strategy](../../architecture/en/20.test_strategy.md#performance-and-memory-evaluation), [A01 method](PERF-A01.md), [A06 fixture/method](PERF-A06.md).
Dependencies: existing supported JSON publication/readers; B07 is not required for this baseline.

## Scope and decisions

Gap: `test_gap` in comparative storage/retrieval measurement; compressed/binary/DAG/mapped publication routes are unavailable. Extend the A06 collector and genuine source-pipeline benchmark rather than introducing another pipeline harness. First validate one singleton reflexivity publication through existing manifest/main/witness readers. Scale independent modules only after that succeeds. Use the existing Doc export-index reader for genuine import/retrieval; it grants no new proof acceptance.

Compare canonical JSON with compressed JSON, ordinary binary, interned/DAG binary, indexed/mapped records and selective cold-payload compression using benchmark-local encodings of the genuine fixture. These alternatives are synthetic codec/query microbenchmarks, never supported publication/import or proof routes. Retain exact decoded data equality and exhaustive exact-key query oracles, including missing keys. No candidate format is published or adopted. Genuine JSON/proof observations and synthetic results remain separate, with unsupported cells explicit.

Measure total persisted bytes including indexes/tables, build and one-record replacement/rebuild cost, first-process and warmed import, exact retrieval latency/distribution/throughput, wall/CPU/peak RSS and sampled PSS where available. First-process is not OS-cache cold; unavailable true cold-cache, native alternative imports, incremental updates and proof outcomes remain explicit gaps. Synthetic update cost is replacement/rebuild, not compiler invalidation. Compression selectivity separates hot lookup records from cold witness payloads.

Reuse A01/A06 provenance (tree/dirty identity, host/toolchain, commands, workloads, concurrency, raw logs outside `doc/`); process resource peaks include setup and are distinguished from timed operations. Record supported conclusions outside `doc/`, with no thresholds or semantic coverage credit. A bounded representation comparison cannot select a production codec or establish general structural retrieval performance.

Affected artifacts: `tests/perf_scaling.py`, benchmark-local storage experiment tooling under `tests/`, `crates/mizar-driver/benches/source_pipeline.rs`, this contract pair and owner index links. No production APIs or dependencies, language/specification, published schema, trust/acceptance, corpus/expectations, audit/trace coverage, receipt/test-selection, AGENTS or protocol changes. Owner-gated semantics and B07 architecture remain deferred.

## Test matrix and exit

Case cap six: (1) genuine singleton source publication/readback succeeds before geometric module scaling; (2) genuine JSON import and Doc export-index retrieval preserve stored exports and existing proof outcomes on first/repeated reads, without treating metadata as proof; (3) every local representation roundtrips all fixture records exactly and includes all sidecar bytes; (4) hit/miss exact retrieval agrees with exhaustive reference for each representation; (5) replacement/rebuild then retrieval matches the changed oracle, preserving unchanged records; (6) collector separates build/runtime, genuine/synthetic and cold/warm semantics, records resources/provenance/gaps, propagates failures and detects source drift.

Relevant existing tests: A06 `source_pipeline` benchmark assertions, Driver `source_load/native_theorem_artifact.rs`, Artifact store/manifest readers, Doc artifact-reader/doc-build tests. Benchmark preflights assert the matrix; existing tests are not rebaselined.

Reviews: specification/test intent before freeze; sufficiency, implementation precision, removable volume, source/documentation consistency and final quality after implementation. No audit ownership change.

Verification: freeze runs both `lint_policy` suites with link/fragment checks; implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint suites, affected Driver benchmark and Doc/Artifact owner checks, collector preflight and measured runs. Full `cargo test` follows named cadence triggers only; lane push disabled. Exit: reproducible comparative baseline, supported conclusions and explicit unavailable routes; freeze plus implementation counts once on landing.
