# Task PERF-D02-TEMPLATE-LOCAL-EVALUATION-REUSE: Local template evaluation reuse

Canonical language: English; [Japanese pointer](../ja/PERF-D02-TEMPLATE-LOCAL-EVALUATION-REUSE.md).
Status: frozen contract. Gate: full, first local evaluation reuse family.
Owner: [Checker plan](../../mizar-checker/en/00.crate_plan.md); consumers: unchanged source overload pipeline.
Dependencies: [roadmap D02](../../performance_optimization_roadmap.md#work-packages), landed A01/B04/B06; native direct-template producer.

## Authority and bounded design

- [Type actuals](../../../spec/en/18.templates.md#1822-type-parameters), [functor templates](../../../spec/en/18.templates.md#187-template-for-functors-func), and [functor declarations](../../../spec/en/10.functors.md), and [overload rules](../../../spec/en/19.overload_resolution.md) govern unchanged behavior.
- Owners: [source boundary](../../mizar-checker/en/source_overload.md#boundary), [overload engine](../../mizar-checker/en/overload_resolution.md), and unchanged consumers: [harness](../../mizar-test/en/00.crate_plan.md).
- `test_gap`: existing native template coverage has one use, not repeated equivalent uses. Establish two distinct equivalent uses through `SourceOverloadHandoff::from_source` using existing SourceFixture support before expanding tests. If this unchanged-language setup fails, stop with the exact producer gap.
- Assess only successful evaluation/substitution preparation within one collection/expansion invocation and its normalized type context. Eligible inputs are collected unary direct templates with one explicit set/object actual and empty inference/constraint collections. All other inputs retain the existing evaluator and refusal precedence.
- Any private reuse identity compares declaration/template, formal, normalized actual and signature data affecting preparation. Ownership confines local type IDs to one invocation. Public occurrence keys never serve as reuse keys.
- Create occurrence candidates, expansions, diagnostics and acceptance decisions separately. Preserve exact substitutions, roots, ordering/debug text, source ranges/provenance, source installation and final TypedAst/ResolvedTypedAst projections.
- Measure before retaining reuse; a measured no-reuse decision is a valid bounded outcome. Do not force optimization when key/lookup or retained-memory costs outweigh saved preparation.
- Production ownership: `crates/mizar-checker/src/overload_resolution.rs`; `source_overload.rs` only for a necessary small authenticated adjustment. Tests use existing Checker expansion/source-overload/refusal modules and fixture support. Preserve `type_checker.rs` and `resolved_typed_ast.rs` unless a reviewed task-local necessity arises.
- No spec, corpus expectation, coverage-credit, Driver, Proof, Kernel or Core production changes. No public API/signature-storage change, cross-module/session reuse, generalized templates, proof reuse or automatic reduction memoization. Remaining D02 roadmap scope stays deferred; audit/trace ownership is unchanged.
- Only this contract pair, required Checker plan index links and affected paired Checker boundary documents may change. No module-document update is needed without a boundary change.

## Acceptance matrix

Case cap: six groups, using existing controls where sufficient.
1. Two equivalent native uses both expand with equal semantic actuals and separate candidate/site/key/provenance identities; compare uncached outputs.
2. Different declarations/formals and explicit actuals cannot collide; separate calls and changed source start fresh within their own normalized tables.
3. Compare complete expansion/signature/substitution tables, canonical debug output, source installation and final projections to the uncached path without changing expectations.
4. Inference, constraints, qua and non-unary shapes retain all existing outcomes through the unchanged evaluator, including accepted controls; rejected/deferred cases preserve diagnostics and refusal order. Reuse grants no authority.
5. Mixed eligible/ineligible, accepted/rejected/deferred and ordinary candidates retain per-occurrence behavior and deterministic ordering; existing source refusal/determinism coverage stays active.
6. Measure identical geometric repeated-use, all-distinct and mixed native workloads before/after, separating build/runtime. Keep raw logs outside doc with revision/patch, dimensions, concurrency, wall/CPU/RSS and observable evaluation/reuse counts. Allocation/cache-memory claims require a real method; mark unavailable counters explicitly. Output equality and bounded lifetime are mandatory; fewer evaluations alone establishes no speed or signature-memory win.

## Reviews, verification and exit

Independent specification/test-intent review precedes freeze; sufficiency, precision/trust, removable-only volume/scope, source/docs consistency and final quality reviews cover the whole unit. No language-intent decision is delegated or authorized.
Freeze: both `cargo test -p mizar-checker --test lint_policy` and `cargo test -p mizar-test --test lint_policy`, including link/fragment checks.
Implementation: `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; both lint suites; complete `cargo test -p mizar-checker`; affected `cargo test -p mizar-test type_elaboration`; short genuine source-to-artifact Driver check selected from existing owner tests. Keep `CARGO_BUILD_JOBS=4`, one owned target and admitted heavy-job slot.
Full `cargo test` follows named protocol cadence/integration/push triggers; this no-push bounded unit has none. Relevant identity/evidence obligations run immediately if changed.
Exit: fixture setup established, matrix and measurements support the retention/no-reuse decision, unchanged public behavior and scope verified, reviews resolved, required checks pass. Freeze and implementation commits count as one changed task.
