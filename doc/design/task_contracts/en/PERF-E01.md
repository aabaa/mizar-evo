# Task PERF-E01: Lexical lookup and frontend token allocation
Canonical language: English; [Japanese pointer](../ja/PERF-E01.md).
Status: frozen contract; full tier (new optimization and context API, no pattern predecessor).
Owner: [Lexer plan](../../mizar-lexer/en/00.crate_plan.md); consumer: [Frontend plan](../../mizar-frontend/en/00.crate_plan.md).
Dependency: PERF-A01 measurement method; [roadmap](../../performance_optimization_roadmap.md) PERF-E01, with PERF-A06 component baselines where applicable.

## Authority and boundaries

Authority: [lexical specification](../../../spec/en/02.lexical_structure.md#23-tokens-and-lexicon), [symbolic names](../../../spec/en/02.lexical_structure.md#252-user-defined-symbolic-names), [Lexer environment](../../mizar-lexer/en/lexical_environment.md), [candidate selection](../../mizar-lexer/en/disambiguator.md#candidate-selection), [Frontend lexing](../../mizar-frontend/en/lexing.md).
Existing tests: `crates/mizar-lexer/src/tests/`, `crates/mizar-lexer/tests/lexical_corpus.rs`, `crates/mizar-frontend/src/lexing.rs` tests, and `tests/lexical/` fixtures.
Gap: bounded allocation/lookup cost, not missing language behavior. Local lookup scans declarations per cursor; contextual frontend builds and clones a one-token stream per raw token; private declaration pieces copy source substrings.
No specification/test-intent, diagnostic/recovery, acceptance, soundness, trace/audit credit, receipt-inventory or verification-policy changes. Parser, resolver, artifact and proof owners remain unchanged; owner-gated work is excluded.

## Scope and internal design

Build a private borrowed local-spelling index per disambiguation invocation from current public declaration vectors, retaining activation positions and exact declaration-site handling. Keep public mutable declaration representation and scan lookup APIs compatible; do not cache indexes across mutations.
Borrow private declaration-piece text from raw-token source ranges with existing absolute spans; own strings only when publishing declarations. Keep public raw/final token ownership and canonical wire formats unchanged.
Add one Lexer batch entry point taking a context callback at each raw token's absolute start. Existing uniform APIs delegate compatibly. Frontend uses the callback instead of per-token stream construction; context stays fixed within each raw token as before.
Preserve both disambiguation passes and all scope-skeleton builds, imported/local longest-match merging, candidate sorting, scope overrides, error payloads and ordering. Do not fuse passes without separate equivalence evidence; pass fusion and public source-backed tokens are deferred.
Affected artifacts: Lexer lexical_environment/disambiguator/lib and existing tests/benchmark; Frontend lexing and existing benchmark; paired module API documentation and owner-plan contract links only where necessary.

## Test matrix and measurement

Cap: six regression families, reusing existing fixtures and full owner suites; no new shared fixture is required.
1. Indexed versus public scan oracle: overlapping/duplicate local spellings, activation before/at/after, unsorted declarations, imported competition; exact complete candidates agree.
2. Declaration sites: exact head versus nearby positions, attribute suffix handling and constructor-name/identifier compatibility agree with existing tests and scan oracle.
3. Batch versus concatenated one-token calls: varying contexts, layout, split runs, rejected candidates, Unicode strings and recovery; complete tokens/diagnostics and absolute spans agree.
4. Borrowed declaration pieces: existing direct/alias/operator/quoted/comment declaration tests preserve complete outputs; private pieces retain source spans and borrow source text.
5. Frontend contextual pipeline: existing contextual string, symbol-kind, scope and raw-recovery controls preserve tokens/diagnostics, scope, local declarations and storage bytes.
6. Geometric local-declaration and contextual frontend workloads: genuine setup assertions; compare identical before/after cases using A01 process/resource method and A06 geometric sizes; report bounds and unmeasured counts without claiming unsupported speedups.
Use existing Criterion targets; compare the unchanged imported-symbol A06 route when available. Keep measurements and run evidence outside `doc/`; no new measurement framework.

## Verification and exit

Independent specification/test-intent, sufficiency, precision, removable-volume, source/document consistency and final reviews under the full-tier protocol.
Freeze: both `lint_policy` suites including link/fragment and documentation-volume checks.
Implementation: `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; both `lint_policy` suites; `cargo test -p mizar-lexer`; `bash tests/check.sh parser standard`; focused regressions and Criterion comparisons, with build jobs four.
Full `cargo test` follows existing cadence only; bounded lane with push disabled has no cadence trigger. Unchanged proof/evidence/cache heavy obligations defer to sealed integration. Exit: equivalence controls and owner checks pass, measurements identify the optimization's benefit or bounded tradeoff, task-only local commits.
