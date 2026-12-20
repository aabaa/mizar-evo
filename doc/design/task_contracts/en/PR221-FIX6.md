# Task PR221-FIX6: Preserve template bindings and validate lexer requests
Canonical language: English. [Japanese companion](../ja/PR221-FIX6.md).
Full tier, ready after independent review. Owner
[mizar-parser](../../mizar-parser/en/00.crate_plan.md), consumer
[mizar-frontend](../../mizar-frontend/en/parsing.md#public-api).
The [audit](https://github.com/aabaa/mizar-evo/pull/221#issuecomment-7885432273)
and round 6 dispatch extend [round 5](PR221-FIX5.md) with a new validation
boundary and template routing cases.

## Scope
- EN §§2.4–2.7, 2.9, 12 lines 164–186, 16 lines 44–47 and Appendix A
  lines 439–457, 695–698. Source drift and test gaps in
  [grammar](../../mizar-parser/en/grammar.md#responsibilities) and
  [recovery](../../mizar-parser/en/recovery.md#responsibilities).
- Recognize the exact rejected modifier before either role in first-content
  template lookahead, with or without visibility, in lexer mode alone.
  Preserve annotation handling and check sibling decisions.
- Enforce stream-wide lexer invariants before enabling source recovery.
  Reuse mizar-lexer spelling rules. Fall back to parse on any violation.
  No backing text or environment is available to authenticate provenance.
  Preserve direct parse, seam routing, lexer, language, pins, coverage,
  Kernel and proof policy. Keep v38 and flag output changes for allocation.

## Acceptance
- In frontend determinism, cross binary and prefix imports with both roles,
  all three visibility choices, clean and twice faulted (24 cases). Require the
  shadowing template binding, enclosing definition and Good/Outer ranges,
  no binding skip, and only the modifier errors (visibility on public or private,
  unexpected otherwise). Clean hosts remain accepted and unchanged.
- In parser_recovers, the genuine definition with conditional lemma A,
  Good and end rejects only the modifier and skips A. Require exact parse
  equality for up to 20 single faults including overlap, zero width,
  wrong numeral, Unknown, extended end, empty punctuation, foreign source,
  reversed range and impossible kinds or spellings.
- Inventory all public routes and role decisions. Compare the dispatch §4
  direct and seam sets, 176 original lexer calls, 283 frontend inputs,
  tests/miz and 388 synthetic hosts, the 42 audit pairs and proof pair.
  Require unchanged supplied results and clean hosts. Account for every
  first-content template change. All 12 cascades must retain the clean
  binding and only two modifier errors. Preserve ordinary uses and cache behavior.
- Update paired owner notes. Require independent intent and combined final
  review, fmt check, offline all-target all-feature Clippy denying warnings
  and offline tests for parser and frontend. Draft limits apply, with
  integration regression and cache allocation left to Muse before merge.
