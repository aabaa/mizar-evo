# Task PERF-E02: Parser checkpoints and lookup
Canonical language: English; [Japanese pointer](../ja/PERF-E02.md).
Status: frozen contract. Gate: full; internal parser optimization.
Owner: [parser plan](../../mizar-parser/en/00.crate_plan.md). Consumers: existing parser callers.
Dependencies: [roadmap PERF-E02](../../performance_optimization_roadmap.md#work-packages), [PERF-A01](PERF-A01.md) measurement method; ready under dispatch.

## Authority and scope

Authority: [Appendix A term/formula grammar](../../../spec/en/appendix_a.grammar_summary.md#a14-formulas), [formulas](../../../spec/en/14.formulas.md), [parser grammar](../../mizar-parser/en/grammar.md), [recovery](../../mizar-parser/en/recovery.md#purpose).
Gap: `source_drift` in performance only: `parse_parenthesized_formula_at` clones accumulated claimed-child and trivia state and repeatedly scans for a contextual closing parenthesis.
Preserve exact syntax, child ownership/order, ranges, diagnostics/anchors, recovery, trivia, operator activation and deterministic outputs. No specification or existing test-intent change.
Scope: private `mizar-parser` event/checkpoint state, parenthesized-formula lookahead, and existing parser test modules. Use the existing builder suffix checkpoint; journal newly claimed children with nested rollback. Successful speculation retains changes; silent failure rolls back; diagnostic/recovery-producing failure retains existing behavior.
Trivia writes always emit recovery nodes, so silent rollback cannot alter trivia; remove its speculative clone without adding a syntax-owner API.
Index only reserved parentheses and the exact existing depth-independent context-scan barriers, including `do` except reserved `do not`; bracket/brace tokens do not change this scan's matching rule. Build lazily per immutable parser request; preserve the unmatched/barrier outcome.
Forbidden: language, acceptance/soundness, diagnostic or recovery changes; syntax public seams, unrelated parser scans/refactors, owner-gated work, receipt inventory or full-test policy changes. Resolver/checker/proof ownership is unchanged.
Audit/trace impact: none; no semantic coverage or deferral changes. Existing `.miz` corpus and expectations remain unchanged.

## Test matrix and measurement

Case cap: six focused cases; existing owner suites remain mandatory.
1. Nested successful formula speculation: preserve ordered syntax and claims with no diagnostics.
2. Silent formula-to-term fallback after prior claims: restore only new claims and builder suffix, retain pre-existing claims and trivia; nested rollback and re-claim remain valid.
3. Diagnostic/recovery-producing speculative failure: preserve diagnostics, recovery and skipped-token trivia, including a following statement.
4. Indexed lookahead versus the old scan oracle on nested/unmatched parentheses, mixed brackets/braces, all context barriers, reserved-kind controls and `do not`: exact same close or absence.
5. Contextual formula groups in algorithm RHS, match and computation inputs: preserve bounded-tail classification and existing parser output.
6. Geometric nested formula/formula-to-term inputs with accumulated preceding items: identical before/after syntax snapshots, diagnostics and trivia; compare runtime and peak RSS on fixed inputs outside `doc/` using A01's pinned-build/separate-run method. Include small ordinary inputs to detect index overhead. No numeric speed gate or semantic credit.

## Reviews, verification and exit

Independent specification/test-intent, sufficiency, implementation precision, removable-only volume, source/docs consistency and final hard-gate/quality reviews. Stop on a language-intent decision or unavoidable out-of-scope policy change.
Freeze: both `lint_policy` suites (including links/fragments). Implementation: `cargo fmt --check`; `cargo clippy --all-targets --all-features -- -D warnings`; both mandatory lint suites; `bash tests/check.sh parser standard`; focused regressions and paired measurements. Use four Cargo jobs.
Full `cargo test` follows the existing cadence; bounded lane work with `push: no` has no dispatch trigger. Unchanged proof/evidence/cache heavy obligations defer to sealed integration.
Exit: minimal private optimization, exact output parity, recorded measurement limitations, required reviews and focused checks pass; freeze and implementation commits count as one task.
