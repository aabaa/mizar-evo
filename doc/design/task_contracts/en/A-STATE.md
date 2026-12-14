# Task A-STATE: Boolean state and outcomes

Canonical language: English. [Japanese pointer](../ja/A-STATE.md).
Full tier, Phase 5b, ready after A1a and S-FRONT. Owner
[mizar-core](../../mizar-core/en/00.crate_plan.md). Authority
[ready order](../../todo.md#ready-order), [Q4-3](../../spec_phase4_19a_decisions.md),
[§20.1–2,4,6–7,9,13](../../../spec/en/20.algorithm_and_verification.md),
[§5.0,2,5,7–8](../../../spec/en/05.structures.md) and Appendix A.20.
Source drift in single clauses, bare failure and identity-only validation.
Test gap for state transitions and compiled non-identity.

Extend [Parser](../../mizar-parser/en/grammar.md), [Resolver](../../mizar-resolve/en/names.md)
and [Checker](../../mizar-checker/en/type_checker.md#static-source-algorithm-checking)
on [A-BOOL](A-BOOL.md)'s authenticated local unary Boolean path. Conjoin repeated
requires and plain ensures over parameters and the returned result, including
negated equality. Keep unsafe ensures and unsafe termination explicitly assumed,
separate from proved clauses and unavailable for import. Reject attached checks.
Use initialized top-level const/var, immutable inputs, once-evaluated pure reads,
fixed complete Boolean storage guards, nested if, writes, return and literal failure.
Refuse unsupported shapes even on unselected paths.

[Lower](../../mizar-core/en/elaborator.md) into existing Core and [CFG](../../mizar-core/en/control_flow.md).
Bound aggregates to a local automatic Structure with two Boolean stored fields.
Resolve its named constructor and actual owning selectors. Justify construction,
projection, extensionality, normalization and unchanged fields on the full finite
domain using TG pairing and extensionality. For two distinct mutable scalar targets
use the ordinary Kuratowski set term with certified unique decomposition.
Freeze all reads before simultaneous publication. Component lowering must retain
root/field correspondence, old copies and complete MayWrite across normal joins.
No intermediate observation, aliases, dependent views, assumed library operations,
undeclared bracket notation or new axiom. Wider mappings, types, loops and calls
remain with A-VIEW, A-DATA, A-LOOP and A-CALL.

[VC](../../mizar-vc/en/generator.md) authenticates original inputs and exact replay.
Keep relational returns under the complete domain. [Kernel](../../mizar-kernel/en/checker.md#bounded-boolean-normal-return)
checks guarded finite transitions and all static clauses on normal exits.
Retain failure outside normal exits. Require actual normal return on every admitted
input for verified termination. Reject missing writes, stuck or unsupported paths.
Keep [A1b](A1b.md) proof import restricted to its original profile. Codegen follows
validated control flow and [Driver](../../mizar-driver/en/driver.md#local-boolean-runtime)
distinguishes semantic failure from panic and incomplete execution.

Extend mizar-test boolean_validation from tests/fixtures/a-bool and owner tests,
cap 24 new functions. First establish source negation through verification, Rust
emission, compilation and both opposite results. Replay deterministically.
Repeated requires restrict entry including E4. Reject out-of-domain invocation.
False later plain ensures and stale saved-value equality fail Kernel E2. Unsafe
clauses survive only as assumptions, with no extra proof or E5 import.
Compile swap, field update, saved reads and both join edges. Require exact
values and unchanged siblings. Partial fail executes as semantic failure.
Reachable verified terminating fail refuses at Kernel E4, unreachable passes.
Bare/malformed fail refuses at Parser for missing literal form. Obsolete ghost
writes, immutable/repeated targets and wrong fields refuse syntax or Checker
shape/mutability as applicable. Missing writes fail CFG replay or Kernel frame
checking. Correct stale parser and P8 controls under specification-derived maintenance,
preserving recovery, cache, CFG and negative obligations. Update affected owner
pairs and [audit](../../spec_coverage_audit.md) without trace promotion.
Require independent intent and Kernel review, actual-diff and integrity review,
fmt, affected/workspace Clippy, policies, links, planning, affected corpus, E2E
and exact-tree genuine-solver full regression with identity reconciliation.
