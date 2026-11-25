# Task PERF-A03: Generic corpus execution and admission
Canonical language: English; [Japanese pointer](../ja/PERF-A03.md).
Status: frozen. Tier: full (runner admission boundary).
Owner: [mizar-test plan](../../mizar-test/en/00.crate_plan.md); consumers: existing corpus commands.
Dependency: PERF-A01 measurement method; PERF-A02 compilation-target work remains independent.
Readiness: existing Frontend and resolver producers are available; no new Driver producer is required.

## Authority and boundary
The [roadmap](../../performance_optimization_roadmap.md) PERF-A03 and TEST-03/TEST-04 rows own this infrastructure change.
Preserve [stage rules](../../mizar-test/en/staged_model.md#stage-rules), [runner modes](../../mizar-test/en/harness.md#runner-modes), and the [module bridge](../../mizar-test/en/harness.md#module-declaration-corpus-bridge).
Language authority: [modules](../../../spec/en/12.modules_and_namespaces.md), particularly import resolution and private local visibility; existing module `.miz` sources and their expectations under `tests/miz/{pass,fail}/resolve/` remain unchanged.
Relevant Rust tests: `runner/tests/declaration_symbol.rs` Step-5C.6 outcome, admission, provenance and fixture-boundary tests; existing parse-only, type and formula corpus regressions.
Gap: `design_drift`: repeated stage loops/assertions and module execution selected by fixture identity despite source-driven resolver producers.

## Frozen scope
Share ordered admitted-case execution, failure diagnostic collection and deterministic sorting across existing corpus runners; preserve each stage's admission-error execution behavior.
Share pass/fail detail assertions without weakening ordered vector equality, pass payload checks, AST requirements or snapshots.
Declare module-import and private-theorem-visibility capabilities through existing sidecar domains `modules.import` and `modules.visibility` at declaration-symbol/resolve, with the active declaration tag.
Execute these capabilities using actual Frontend AST, declaration collection, import candidates/resolution and authenticated private-label lookup. Reject unsupported `modules.*` domains and unsupported assertion surfaces rather than falling through to symbol-only success.
New identities and source/layout variants can use these real generic routes. Retire fixture-ID execution selection only for these routes; retain exact legacy admission, cross-stage guards and required-row inventories.
The fixture import index stays restricted to its existing readable testdata modules; no imported typing, proof validity or later acceptance is implied.
Internal design choices belong to mizar-test; lower-stage owners and their APIs are unchanged.
Forbidden: language intent, diagnostics, existing `.miz`/expectations, trace/coverage credit, receipt inventories, full-test policy, AGENTS/protocol edits, owner-gated routes, synthetic success, new compilation targets or broad runner rewrites.
Deferral: fixture-specific semantic routes without an available generic producer retain their existing guards.
Artifacts: `crates/mizar-test/src/runner.rs`, `runner/shared.rs`, `runner/{declaration_symbol,type_elaboration,formula_statement,parse_only}.rs` as needed, existing runner Rust tests, paired harness boundary and this contract.
Audit/trace ownership, status and deferrals do not change.

## Test matrix
Cap: six test groups; expand only with an authority-backed sufficiency finding.
1. Renamed/path/layout-varied module imports: branch import passes; duplicate alias and unknown module preserve exact resolver keys.
2. Renamed private theorem visibility: real later citation passes; missing/foreign citation is refused without proof credit.
3. Capability metadata: wrong stage/phase/tag, unsupported module domain/assertion and reserved legacy identity drift fail admission; no symbol-only fallback.
4. Producer failures: malformed/recovered source and missing fixture index fail, preserving lower-stage diagnostics.
5. Shared execution/assertions: plan order and ordinals, failure collection/sorting, existing admission short-circuit differences, vector mismatch, payload and snapshot failures remain observable.
6. Existing active corpus: unchanged selected IDs, outcomes and diagnostics across affected stages, including special parse-only exceptions.
Use existing fixture setup; prove one real renamed import reaches resolver before expanding the matrix.

## Review, verification and exit
Independent specification/test-intent, sufficiency, precision, removable-only volume, source/docs consistency and final quality reviews are required.
Freeze: both `lint_policy` suites including tracked link/fragment and volume checks.
Implementation: fmt, all-target/all-feature Clippy with warnings denied, both lint suites, mizar-test owner tests and affected corpus commands; short executable corpus check.
Run affected long harness/selection obligations immediately. Existing full-test cadence and receipt policy remain unchanged; no lane cadence trigger or push is introduced.
Exit: generic capabilities accept unrelated identities through genuine owner stages, retired execution routing has no ID selector, all existing admission/failure/coverage contracts survive, required checks and reviews pass, freeze then implementation are committed locally as one changed task.
