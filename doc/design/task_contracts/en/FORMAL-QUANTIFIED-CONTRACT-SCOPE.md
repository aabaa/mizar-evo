# Task FORMAL-QUANTIFIED-CONTRACT-SCOPE: Quantified Algorithm scopes

Canonical language: English. [Japanese companion](../ja/FORMAL-QUANTIFIED-CONTRACT-SCOPE.md).

Status: frozen implementation contract. Gate: full.
Purpose: correct quantified Algorithm contract lexical scopes under existing syntax.
Owner: [Lexer plan](../../mizar-lexer/en/00.crate_plan.md).
Consumers: [Frontend plan](../../mizar-frontend/en/00.crate_plan.md),
[lexing](../../mizar-frontend/en/lexing.md). No dependency or readiness blocker.

Authority: [Chapter 14 §14.4](../../../spec/en/14.formulas.md#144-quantified-formulas),
[Chapter 20 §20.4.1](../../../spec/en/20.algorithm_and_verification.md#2041-preconditions-and-postconditions),
and [Appendix A algorithms](../../../spec/en/appendix_a.grammar_summary.md).
Gap: source drift in `crates/mizar-lexer/src/scope_skeleton.rs`: a later header
`do` is mistaken for a quantified `for` loop; nested binders and clause ends
need lexical scope regression coverage (`test_gap`).

Boundary: preserve [scope ownership and lifetimes](../../mizar-lexer/en/scope_skeleton.md#recognized-structure).
Classify collection/range loop heads separately from formula quantifiers;
recover formula binding ranges at clause, statement, or block boundaries,
retaining nested `for`/`ex` bindings without leaking into the next clause/body.
Keep Algorithm/header/body/definition `end` balance and loop-local bindings.
Advance the [token cache namespace](../../mizar-frontend/en/cache_key.md#data-structures)
for changed scopes/tokens; retain key shape, storage and parser version.
Parser remains the syntax authority; no type/proof acceptance, new syntax,
extra `end`, diagnostic suppression, scope widening, specification change,
or VC53-E1/M1/PERF sequencing change. No coverage-credit or audit-status change.

Test matrix (cap six groups, lexer unit cases plus syntax corpus):
1. Exact [upstream minimal source](https://github.com/aabaa/mizar-evo-formal/blob/eb2ff81fc71124788b36abf1bdc04b37cb101e63/tests/capabilities/quantified_contract.miz): no lexical/syntax diagnostics, balanced definition/Algorithm.
2. Quantified requires/ensures, nested for/ex with st/holds: bind within their formula only; historical token/derived AST keys differ.
3. Quantified loop invariant: formula-local quantifiers, preserved enclosing loop bindings.
4. Genuine collection/processed and range loops: loop-local binders and balanced blocks.
5. Malformed binder controls: retain existing lexical/parser rejection.
6. Missing/extra end controls: retain structural diagnostics.
Tests: existing `crates/mizar-lexer/src/tests/scope_skeleton.rs` and new `.miz`
syntax fixtures with expectations/trace metadata; no existing expectations rebaseline.
Cache regressions: existing `crates/mizar-frontend/src/cache_key.rs` tests.

Reviews: specification/test intent before freeze; sufficiency, precision,
volume/scope, and source/documentation consistency plus quality assessment.
Verification: both lint_policy suites and changed-link/fragment checks at freeze;
then fmt, all-target/all-feature Clippy with warnings denied, lexer tests,
`cargo test -p mizar-frontend cache_key::tests`,
`bash tests/check.sh parser standard` (including short Driver publication).
Full regression follows cadence; exit requires all scoped checks and reviews,
local freeze and delivery commits, and closure of this triage entry.
