# Task PRED-ARG-PARENS: Optional parentheses around predicate argument lists

Canonical language: English; [Japanese companion](../ja/PRED-ARG-PARENS.md).
Status: implemented; owner-approved extension direction.
Gate tier: full (normative syntax extension).
Owner: [parser](../../mizar-parser/en/00.crate_plan.md); coordinate lexer, syntax, frontend, resolver/checker and test owners as needed.
Authority: owner decision 2026-11-29; motivation: [mizar-evo-formal PR #30](https://github.com/aabaa/mizar-evo-formal/pull/30).

## Scope
Introduce a Mizar-evo-specific surface syntax extension permitting optional round parentheses around nonempty argument lists on either side of ordinary user predicate symbols, including prefix, postfix and infix notation. Preserve all existing unparenthesized forms. Examples: `P(x,y)`, `(x,y) P`, `(x,y) R (z,w)`. Parentheses must not change argument order, arity, symbol identity, overload selection or logical meaning. Do not introduce tuple values or predicate-valued terms. Built-in predicates and inline predicates retain their existing rules unless separately justified and approved.

## Specification prerequisite
Chapter 9, Chapter 14 and Appendix A are reviewed in EN/JA together; Appendix B links the disambiguation rule. `predicate_arguments ::= term_list | "(" term_list ")"` applies only to ordinary predicate sides and chain segments. Chapter 14 §14.2 owns precedence: existing complete term/functor/formula interpretations win, recursively within new grouped applications, with complete enclosing constructs required. Classification is syntactic, never driven by arity/types/overload retry. Preserve individual parentheses, functor and Binder continuations, outer commas, brackets, templates, negation and chain sharing. No empty lists, nullary changes, tuples, built-in or inline changes. Stop before implementation if any existing interpretation cannot be preserved. Update normative grammar and prose together before implementation.

## Acceptance criteria
- Positive syntax cases for left/right/both grouped lists, mixed grouped and ungrouped sides, unary and multiargument predicates, nested functor terms, negation, templates and existing chains where applicable.
- Negative cases for malformed delimiters, missing/extra arguments, and ambiguity controls; distinguish syntax from arity/type errors.
- Compare grouped and ungrouped forms at the resolved argument/identity and FOL lowering boundary on supported semantic routes; no new semantic rules or overload preference. Preserve source ranges and diagnostics; inspect cache/version implications only where affected.
- Reproduce the PR #30 predicate-use probe and recheck the FOL draft as a downstream syntax consumer when available. Do not claim type checking or proof from parsing.
- Run affected parser/frontend/syntax and semantic regression tests, existing corpus and repository-required gates; record actual results. No unrelated refactor or new framework.

## Implementation boundary
Reuse existing segment/head nodes with delimiter tokens. [Parser grammar](../../mizar-parser/en/grammar.md#predicate-argument-parentheses) owns the surface boundary. Repair only the grouped postfix-functor parsing needed by compatibility; its unsupported checker route stays deferred. Existing supported predicate semantic routes must remain equivalent. No new AST kind or semantic acceptance rule.

## Test matrix
1. Parser positives: prefix/postfix/infix; left/right/both and mixed lists; unary/multiple arguments; nested functors, brackets, templates, negation and chains.
2. Compatibility: `P (x) + y`, `P (x), y`, `(x), y R z`, `P (x,y) f` for a postfix functor; nested new grouping with term continuations; `f(x,y) P z`, `P(x) = y`, template functor equality, `(x P y)` and Binder heads.
3. Parser negatives: empty/malformed/missing delimiters, malformed commas with no complete legacy interpretation (e.g. `P(x,y),z`), formulas as terms, mixed built-in chains; preserve inline/nullary controls. Keep syntactic rejection distinct from valid syntax with arity/type errors.
4. Semantics: establish one existing genuine predicate fixture first; compare grouped/plain ordered arguments, resolved predicate/overload identity, negation/chain edges and FOL on supported routes; reject missing/extra arguments at their existing semantic stage.
5. Preserve delimiter/source ranges, localized diagnostics and unchanged syntax outside predicates; update affected parser cache version and derived dependency vectors, preserving dependency encodings.
6. Reproduce PR #30 predicate-use probe and unchanged FOL draft with available original bytes; syntax observations grant no type/proof credit.

## Verification
Run fmt, all-target/all-feature Clippy, both lint-policy suites, parser standard, affected semantic owner/formula corpus and short proof E2E. Cache/replay heavy matrices run only if their obligation changes; a parser behavior-version change uses focused version/key invalidation checks. Full regression follows cadence; this no-push lane starts from main outstanding 0.

## Sequencing
Specification review first, then dependency-ready implementation. Preserve the active VC53-E1 chain and existing dispatch gates; no preemption of current work is authorized by this registration.
