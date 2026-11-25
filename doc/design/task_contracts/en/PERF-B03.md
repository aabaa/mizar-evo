# Task PERF-B03: Resolver indexes and scope lookup
Canonical language: English; [Japanese pointer](../ja/PERF-B03.md).
Status: frozen; full tier. Primary owner: [resolver plan](../../mizar-resolve/en/00.crate_plan.md).
Purpose: implement [roadmap PERF-B03 / RES-01–RES-04](../../performance_optimization_roadmap.md#work-packages), preserving observable resolver behavior.
Consumers: Checker and Driver through unchanged SymbolEnv and source-variable APIs. Dependency: PERF-A01 measurement method and measured development/runtime baseline; no A01 code dependency.

## Authority and boundaries

Authority: specification [scope and visibility](../../../spec/en/11.symbol_management.md#112-scope-and-visibility), [variable scoping](../../../spec/en/04.variables_and_constants.md#46-scoping-and-shadowing), [proof scope](../../../spec/en/16.theorems_and_proofs.md#1642-scope-and-visibility), and [label scope](../../../spec/en/15.statements.md).
Derived owners: [environment indexes and determinism](../../mizar-resolve/en/env.md), [names and source-variable scope](../../mizar-resolve/en/names.md#step-5c1-variable-scope-resolution), [label resolution](../../mizar-resolve/en/labels.md), [declaration collection](../../mizar-resolve/en/symbols.md).
Classified source drift: env indexes repeatedly sort after insertion and linearly query; variable lookup scans all bindings and repeatedly scans AST-wide witness candidates. Existing contracts already require deterministic candidates and lexical visibility; this changes internal mechanisms only.
In scope: private ordered storage and secondary indexes for Symbol, Label, Definition, Overload, Registration, lexical summary, dependency, namespace graph, import/export, contribution and module-summary queries; remove repeated whole-table insertion sorts. Index source-variable bindings by spelling/scope and omitted-witness candidates once per resolver invocation.
Preserve APIs, stable IDs, duplicate retention and first-match selection, canonical iteration/debug/snapshot/equality, contribution projections, registration builder mutation, shadowing, declaration order, comprehension exceptions, RHS exclusions, recovery and profile differences.
Internal design: retain one authoritative payload per entry, use ordered keys/entry IDs for query indexes, and retain existing semantic predicates after narrowing candidate sets. Secondary indexes confer no authority.
Forbidden: specification or language-intent changes, proof/acceptance changes, diagnostics/recovery changes, owner-gated scope, Checker/IR storage changes, receipt/inventory/full-test policy changes, protected spec/.miz/expectation/trace/audit edits, protocol/AGENTS edits, or other worktrees.
No coverage, owner or semantic-deferral change. Lower-stage syntax, typing, registration firing and proof checking remain with their current owners.
Affected artifacts: resolver env.rs and names.rs, their existing private test modules, and this paired contract; owner documents only if an existing boundary statement becomes stale.

## Test matrix and measurement

Six case groups; extend only for an independently identified authority requirement:
1. Out-of-order insertion plus duplicate keys: Symbol/Label identity, FQN, namespace/spelling, export and contribution queries equal stable sorted-vector reference results, retaining first match and canonical order.
2. ID-bearing families: reverse-key insertion, repeated keys and missing IDs preserve direct-ID retrieval, keyed/contribution ordering and snapshot/equality; registration builder mutation remains visible to all queries.
3. Import/export and contribution effects: duplicate-preserving projections, sorted-unique effects and absent lookups retain old results.
4. Name/scope candidates: nested/sibling scopes, declaration-point and later declarations, duplicate rejection, reserves and comprehension mapper-before-generator retain exact winners and failures.
5. Omitted witnesses and profile controls: Given/Consider/named Witness shadow older Binder uses, own RHS exclusions and unaffected siblings preserve prior profile outcomes.
6. Recovery and integration: existing malformed/recovered resolver tests, declaration-symbol corpus and genuine Driver binding/refusal/edit-versus-clean cases retain outputs.
Reuse existing env/names/labels/symbols tests and active tests/miz/{pass,fail}/resolve fixtures without rebaselining. Add focused independent reference-oracle regressions in existing private test modules.
Measure fixed geometric index insert/query and supported source-scope workloads before/after on identical inputs; follow PERF-A01's separate build/run timing, fixed revision/toolchain/concurrency and raw-log method. Keep all measurements outside doc; no numeric speed gate or unsupported-route claims.

## Reviews, verification and exit

Independent specification/test-intent review before freeze; test sufficiency, implementation precision/trust, removable volume, source/documentation consistency and final quality after implementation.
Run cargo fmt --check; all-target/all-feature Clippy -D warnings; Checker and Test lint_policy (including links/fragments/volume); resolver crate tests; bash tests/check.sh resolver standard and resolver heavy. Standard includes short genuine end-to-end corpus/Driver checks; heavy covers affected lookup edit-versus-clean obligations. Unchanged proof/evidence/cache obligations defer to sealed integration cadence.
Full cargo test only on an existing named cadence trigger; this lane has push:no and counts on landing. Exit: frozen contract committed, indexed implementation preserves matrix results, required checks and reviews pass, implementation committed locally.
