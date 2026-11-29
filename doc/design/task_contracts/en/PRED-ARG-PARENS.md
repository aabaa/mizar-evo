# Task PRED-ARG-PARENS: Optional parentheses around predicate argument lists

Canonical language: English; [Japanese companion](../ja/PRED-ARG-PARENS.md).
Status: planned; owner-approved extension direction, grammar details pending review.
Owner: [parser](../../mizar-parser/en/00.crate_plan.md); coordinate lexer, syntax, frontend, resolver/checker and test owners as needed.
Authority: owner decision 2026-11-29; motivation: [mizar-evo-formal PR #30](https://github.com/aabaa/mizar-evo-formal/pull/30).

## Scope
Introduce a Mizar-evo-specific surface syntax extension permitting optional round parentheses around nonempty argument lists on either side of ordinary user predicate symbols, including prefix, postfix and infix notation. Preserve all existing unparenthesized forms. Examples: `P(x,y)`, `(x,y) P`, `(x,y) R (z,w)`. Parentheses must not change argument order, arity, symbol identity, overload selection or logical meaning. Do not introduce tuple values or predicate-valued terms. Built-in predicates and inline predicates retain their existing rules unless separately justified and approved.

## Specification prerequisite
Review Chapter 9, Chapter 14 and Appendix A in EN/JA together. Candidate rule (not yet normative): predicate_arguments ::= term_list | "(" term_list ")" . Examine predicate_chain_segment, template arguments, negation, parenthesized individual terms/formulas, functor applications, bracket notation, comma boundaries and existing tuple-like syntax. Resolve overlapping parses explicitly; preserve the interpretation of every previously valid form. Do not introduce empty argument lists or alter nullary notation without separate approval. If compatibility cannot be preserved, report the concrete counterexample for owner decision before implementation. Update normative grammar and prose together before implementation.

## Acceptance criteria
- Positive syntax cases for left/right/both grouped lists, mixed grouped and ungrouped sides, unary and multiargument predicates, nested functor terms, negation, templates and existing chains where applicable.
- Negative cases for malformed delimiters, missing/extra arguments, and ambiguity controls; distinguish syntax from arity/type errors.
- Compare grouped and ungrouped forms at the resolved argument/identity and FOL lowering boundary on supported semantic routes; no new semantic rules or overload preference. Preserve source ranges and diagnostics; inspect cache/version implications only where affected.
- Reproduce the PR #30 predicate-use probe and recheck the FOL draft as a downstream syntax consumer when available. Do not claim type checking or proof from parsing.
- Run affected parser/frontend/syntax and semantic regression tests, existing corpus and repository-required gates; record actual results. No unrelated refactor or new framework.

## Sequencing
Specification review first, then dependency-ready implementation. Preserve the active VC53-E1 chain and existing dispatch gates; no preemption of current work is authorized by this registration.
