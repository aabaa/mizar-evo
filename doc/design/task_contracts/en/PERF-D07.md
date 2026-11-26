# Task PERF-D07: SAT search and certificate checking separation
Canonical language: English; [Japanese pointer](../ja/PERF-D07.md).
Status: frozen; full tier. Owner: [Kernel plan](../../mizar-kernel/en/00.crate_plan.md).
Consumers: ATP candidate generation and future independent Kernel checking.
Dependencies: [A01](PERF-A01.md), [A06](PERF-A06.md), [D03](PERF-D03.md) on the dispatch HEAD; D04 evaluation uses branch `perf/perf-d04` at `a234272ed4cccc43c1358ff0815a2d7435bd5848` without merging it.
Authority: [specification §21.7.2–§21.7.5](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration), [early-design sequencing](../../performance_optimization_roadmap.md#priority-and-sequencing-exceptions), [SAT wrapper](../../mizar-kernel/en/sat_checker.md#wrapper-api), [encoding](../../mizar-kernel/en/sat_encoding.md#encoding-rules).

## Scope and boundaries

Design/benchmark decision only: compare trusted SAT re-search with untrusted UNSAT evidence generation followed by independent Kernel checking. Own the decision in `mizar-kernel/en/sat_certificate_separation.md` with a Japanese pointer and plan links. Classify missing producers/checkers explicitly; design readiness does not wait for generalized Step 7 or authorize its implementation.

Evaluate DRUP/DRAT, hinted LRAT and explicit resolution, with primary format references. Specify formula/CNF/target binding, trusted base, deterministic parsing/checking and resource bounds, malformed-proof rejection, compatibility and the approval prerequisites for any later integration. Keep current formula/substitution evidence, canonical encoding, pinned solver/options/limits and trusted acceptance path unchanged. Kernel 32 retains its version-change trigger.

Use only existing HEAD/D04 formula and SAT inputs for bounded external experiments. Reuse A01/A06 provenance, separate build/runtime, and wall/CPU/peak-RSS conventions. Existing solver callback/proof surfaces may be exercised in a disposable harness; any reference checker is measurement-only, grants no Kernel acceptance, and must not be represented as a production or verified checker. Missing full-format generation/checking costs remain unmeasured, never inferred from a subset or byte-copy timing.

Affected tracked artifacts are this contract pair, the decision pair and Kernel plan links only. Keep scripts, temporary instrumentation, source copies, raw results, review evidence and numeric measurements outside `doc/`; record their locations and conclusions in commit bodies. No production API/type/dependency, test/corpus/expectation, coverage/audit credit, diagnostic, receipt inventory, full-test policy, AGENTS/protocol or language specification change. Any later acceptance-policy or language-intent choice needs a separate authorized task.

## Evaluation matrix and exit

Case cap six evaluation groups, no new semantic tests:
1. Existing repeated-formula UNSAT shapes at geometric sizes: replay current trusted checking and D04 encoding; verify matching inputs/results and distinguish encoding from SAT costs.
2. Existing repeated-formula and equality SAT shapes: no UNSAT evidence may establish acceptance; record density, bytes and available SAT statistics.
3. Available untrusted proof production on those exact CNFs: measure generation separately from search baseline, proof bytes and deterministic repetition; report callback/format completeness gaps.
4. Transfer and independent checking: measure available serialization/copy/parse/check phases and process RSS separately; mark unavailable LRAT elaboration or checking explicitly. Do not equate process RSS with checker allocation or local transfer with IPC/storage.
5. Measurement-only checker, if available: reject wrong-CNF, malformed/truncated evidence and unsupported steps; distinguish exercised rejections from the future Kernel rejection matrix in the design.
6. Decision review: compare trusted-base size, binding, malformed-proof rejection, deterministic bounds and compatibility; retain the current path and identify a bounded next experiment with approval gates.

If all measurements share a new fixture, validate one existing input through setup before expanding. No fabricated source-to-artifact producer or speed threshold. Report host/load/sampling and subset limitations, reproducibility commands and unavailable measurements outside `doc/`.

Reviews: independent specification/test intent before freeze; sufficiency, precision/trust, removable volume, source/documentation consistency and final quality over the whole unit. Unchanged audit/trace ownership stays untouched.
Verification: both `lint_policy` suites including links/fragments at freeze and completion; validate external experiment setup and matrix explicitly. Tracked changes remain documentation-only, so fmt/Clippy, owner/executable checks and full `cargo test` are unrun unless a named protocol trigger arises; no push or lane full-test trigger.
Exit: reviewable comparison, reproducible bounded measurements with explicit gaps, independent reviews and documentation gates; freeze plus decision counts as one changed task.
