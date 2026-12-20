# Task PR221-FIX4: Separate constructed tokens from source modifier recovery
Canonical language: English. [Japanese companion](../ja/PR221-FIX4.md).
Full tier, ready for implementation after independent review. Owner
[mizar-parser](../../mizar-parser/en/00.crate_plan.md), consumer
[mizar-frontend](../../mizar-frontend/en/parsing.md#public-api).

## Boundary
- [Audit witness](https://github.com/aabaa/mizar-evo/pull/221#issuecomment-7883618684),
  Owner's round 4 decision, EN §2.4, §12 lines 164–186, §16 lines 44–48 and Appendix A lines 439–455, 695–698.
- Source drift and test gap in [recovery](../../mizar-parser/en/recovery.md#responsibilities).
  A token payload and range cannot distinguish different backing texts.
  Keep public parse(ParseRequest) compatible with the pre-PR parser for all
  constructed inputs. Add parse_lexed for frontend lexer output, sharing the
  [parser](../../mizar-parser/en/grammar.md#responsibilities) and limiting
  positional refusal to source identifier and user-symbol modifiers.
- No lexer, language, coverage, pin, Kernel or proof changes. Preserve source
  outputs and the current AST generation. No new semantic credit or deferrals.

## Acceptance
- Update the paired parser grammar and recovery notes and frontend parsing
  API above. The frontend calls parse_lexed only for lexer output with faithful
  kinds, text and spans. Direct parse never assumes this provenance.
- Cap the external matrix at 432 streams, 388 synthetic requests and 120
  sampled real inputs with populated-cache checks on up to 45 of them.
  Compare complete parser output, diagnostics, ordered items, ranges and stored
  syntax with the pre-PR baseline for every constructed and unaffected case.
- Through parse, check both roles across reserved aligned, mismatched and
  empty ranges, visibility, definitions, recovery, deletion twins and the four
  placeholder controls. Reserved prefixes belong to the following item.
  Identifier and user-symbol payloads over different bytes or empty ranges
  retain generic recovery at the head and both declarations. Preserve forward
  mismatches and non-name controls.
- In parser_recovers and misc retain all rejection checks through parse_lexed
  on identifiers and user symbols. Cover the former synthetic reserved cases
  through parse with baseline assertions, including missing semicolon before
  the reserved prefix after a broken theorem. Retain skipped-token assertions
  for the corresponding identifier. Cap additions at these three existing
  matrices plus both roles crossed with the seven reserved/name cases above.
- Real [frontend](../../mizar-frontend/en/parsing.md#tests) input must match
  round 3. Require local and imported user symbols and plain identifiers,
  module and definition, both roles, unmarked and visible, exact modifier
  errors and skips, including min-0 and min-1 error 51 cold and warm.
  Preserve ordinary uses, new-c and corpus samples.
- Exit requires zero deviations and an explicit v38 retention assessment
  supported by unchanged source results, independent intent and combined
  final review, cargo fmt --check, Clippy with all targets and features
  denying warnings, and cargo test for both affected crates. Draft checks
  only under the dispatch limit.
