# Task PERF-D04: Formula and SAT processing
Canonical language: English; [Japanese pointer](../ja/PERF-D04.md).
Status: frozen; full tier. Owner: [Kernel plan](../../mizar-kernel/en/00.crate_plan.md).
Consumers: ATP instance finding and ordinary independent Kernel checking.
Dependencies: [PERF-A01](PERF-A01.md) measurement method and [PERF-D03](PERF-D03.md) landed; D07 interface input is advisory as applicable, not a readiness prerequisite.
Authority: [specification §21.7.1–§21.7.5](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration), [roadmap](../../performance_optimization_roadmap.md#priority-and-sequencing-exceptions), [encoding rules](../../mizar-kernel/en/sat_encoding.md#encoding-rules), [named equality](../../mizar-kernel/en/formula_evidence.md#named-equality-instances), [SAT wrapper](../../mizar-kernel/en/sat_checker.md#wrapper-api).

## Scope and design

`source_drift` / performance: assertion sorting clones complete formula trees and final SAT serialization repeats their canonical encoding. Move assertions through sorting and reuse immutable, Kernel-computed formula bytes within one encoding invocation. Preserve sort keys, stable order, assertion identities, canonical bytes/schema/version, clauses, resource accounting, error precedence and rejection locations. No new public API, type, field or dependency.

Equality generation remains ATP-owned bounded deterministic named-instance search under D03; the Kernel validates names and constructs every instance independently. Measure equality-instance/atom density and repeated formula nodes alongside encoding and SAT checking costs before considering wider generation. No implicit equality rules or producer broadening.

Retain tree-order Tseitin allocation: sharing repeated subformulas would change canonical CNF, auxiliary counts and resource-limit outcomes. Defer that representation change pending separate compatibility design and evidence. Reuse only local immutable encoding data; ATP results confer no Kernel trust. Cross-invocation/context caches and shared acceptance artifacts are excluded. D07 owns solver evidence/certificate redesign; retain trusted SAT re-search. Kernel 32 stays pending, triggered only by a pinned `batsat` version change; no version, solver options or budget changes.

Affected artifacts: `sat_encoding.rs`, existing Kernel encoding/equality tests, paired encoding owner documents and Kernel plan links. No language specification, existing `.miz`/expectation, diagnostics, acceptance policy, owner-gated scope, receipt inventory, full-test policy, AGENTS/protocol or coverage/audit credit changes. Internal representation choice is autonomous within these boundaries.

## Test matrix and measurement

Cap six new test functions; reuse existing fixture builders and rejection matrices:
Existing tests: [SAT encoding](../../../../crates/mizar-kernel/src/sat_encoding/tests.rs), [named equality and malformed evidence](../../../../crates/mizar-kernel/src/formula_evidence/tests.rs), [SAT checker](../../../../crates/mizar-kernel/src/sat_checker/tests.rs), [ATP finder and guarded backend](../../../../crates/mizar-atp/src/translator/tests.rs); [runner](../../../../tests/check.sh) `verifier:standard` identifies the proof corpus and genuine Driver cases.
1. Reordered assertions with nested/repeated formulas retain exact canonical bytes and all assertion identities; sorting moves formula storage instead of cloning it.
2. Existing pinned Tseitin/header/substitution bytes and named-equality schema cases remain identical; independent SAT results include both UNSAT and SAT.
3. Existing formula/assertion/atom/auxiliary/clause/literal/byte limits and malformed/substitution rejection matrices retain outcomes and locations; exercise exact canonical-byte boundary.
4. Opt-in geometric profile over genuine parsed repeated-formula and equality fixtures: record occurrence/unique-node and equality/atom counts, canonical sizes, encoding time and SAT time/statistics/results, with identical before/after inputs and budgets. Include satisfiable and unsatisfiable cases; assert deterministic output and expected results.
5. Existing ATP finder, guarded backend, independent Kernel authentication and proof corpus regressions remain green; no forged/unbound evidence becomes accepted.

Keep raw logs, workload identity, revision/toolchain/concurrency, wall/CPU/RSS and before/after comparisons outside `doc/`, following A01. Separate compilation from execution; state host-load and sampling limits. No numeric speed gate, allocation claim without measurement, or unsupported end-to-end claim. Retain opt-in profiling instrumentation in external task evidence; Kernel source retains its no-clock/no-filesystem guard, including test modules.

Independent reviews: specification/test intent before freeze; sufficiency, precision/trust, removable volume, source/documentation consistency and final quality after implementation.
Verification: freeze runs both lint suites including link/fragment checks. Implementation runs fmt, all-target/all-feature Clippy with warnings denied, both lint suites, Kernel and ATP owner tests, explicit profiles, proof-verification corpus and a representative genuine Driver executable check. Full `cargo test` follows the existing cadence; no lane-branch trigger.
Exit: measured bounded optimization, preserved trust/bytes/limits, required tests and reviews pass; broader equality/Tseitin and certificate changes remain deferred.
