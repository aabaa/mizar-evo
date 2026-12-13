# Task S-FRONT: Predicate syntax and retirement of obsolete surface forms

Canonical language: English. [Japanese pointer](../ja/S-FRONT.md).
Full tier, ready after local R0. [mizar-frontend](../../mizar-frontend/en/00.crate_plan.md#task-index)
leads Lexer, Parser and Syntax for the [surface cutover](../../todo.md#ready-order).
Resolve, Checker and the [runner](../../mizar-test/en/harness.md#runner-modes)
consume syntax. No resolution, proof, execution or coverage promotion.
S-LOCAL/S-IMPORT own visibility and imported roles, M-DEF/M-ROOT own
admission and selection. Preserve unsupported semantic refusals.

## Controls and exit

Source drift and test gaps in [the handoff](../../spec_32_tg_membership.md#handoffs-before-changing-any-contract)
and [R-WORD](R-WORD.md) require six parameterized groups. Use Appendix A
with the chapters below. Extend existing parse-only fixtures first.
Reconcile paired owner text and [audit](../../spec_coverage_audit.md#coverage-matrix)
for syntax only. Keep trace IDs, stages, statuses and diagnostics outside
the reviewed corrections.

1. [§2.5](../../../spec/en/02.lexical_structure.md#252-user-defined-symbolic-names),
   §§2.4, 2.9–10. Refuse embedded double colons in local and exported
   [symbols](../../mizar-lexer/en/raw_lexer.md#symbol-and-identifier-boundary).
   Preserve single colons, quoted markers, scanner precedence, original spans,
   comments, documentation and unterminated-block recovery.
2. [§9.10](../../../spec/en/09.predicates.md#910-complete-syntax-ebnf),
   §§11.1/6, 12.3/7. Accept reserved in as ordinary predicate, including
   alias and qualified original or redefinition. Isolate a typed positive.
   Remove only the obsolete in-pattern error from predicate_definitions_recovery.
   Reject qualified new names, fixed declarations and func in. Never register
   reserved in or its loci. Activate predicate aliases after completion.
3. §§2.5.3, 13.2, 16.6, 18.6, 20.2.4. Preserve explicit logical predicate
   actuals including Schema[miz_core.in], selectors and loop delimiters.
   Distinguish primitive bracket terms, active Template suffixes and forced
   grouped terms. Preserve complete functor and Binder readings.
4. [§14.2.1](../../../spec/en/14.formulas.md#1421-predicate-applications),
   §§14.5/8, 16. Retain [written segments](../../mizar-parser/en/grammar.md#task-13-atomic-formulas),
   lists, signs and shared boundary once. Move x divides y = z and the
   three mixed grouped controls to positives. Exercise repeated equality,
   membership and inequality. Keep atomic_formula_mixed_chain negative by
   omitting z. Reject missing boundaries, marked or list equality and
   missing operands. Preserve following theorem, outer commas and iterative steps.
   Require whole-formula semantic refusal for unsupported chains in both
   orders, including a supported equality prefix. No subset VC or evidence.
5. [§20.6](../../../spec/en/20.algorithm_and_verification.md#206-state-capture-and-mathematical-guarantees),
   A.20. Retire snapshot and claim productions even on synthetic reserved
   tokens, raw kinds 159/161 and wire tags. Keep identifiers and malformed
   recovery. Isolate historical Step 5C.14 inputs in tests, preserving
   capture, dependency, VC, seal and mutation controls without a production grammar.
   Construct historical fixtures only in tests outside caches. In-memory
   remnants cannot serialize or deserialize, even as disconnected nodes.
6. [Q5-5](../../spec_phase4_19a_decisions.md), §§23.5/7. Bump
   [AST storage](../../mizar-syntax/en/ast.md#publication-storage) to v2 and
   [parser cache](../../mizar-frontend/en/parsing.md#tests) to v34, token keys to v8.
   Check canonical round trips, old versions, retired and unknown payload
   refusal or rebuild, cold/warm/edit equivalence and cancellation.

Require independent intent, soundness and combined final review, passing
fmt, Clippy, both policy lints, affected crates, parser, resolver, cache
and proof regressions, E2E and full tests under [cadence](../../autonomous_crate_development.md#verification-cadence).
