# Task PR221-FIX5: Restore supplied streams at the frontend seam
Canonical language: English. [Japanese companion](../ja/PR221-FIX5.md).
Full tier, ready after independent review. Owner
[mizar-frontend](../../mizar-frontend/en/00.crate_plan.md). New consumer
routing in [orchestration](../../mizar-frontend/en/orchestration.md#algorithm--logic)
extends [round 4](PR221-FIX4.md) under the Owner's round 5 decision.

## Scope
The [audit](https://github.com/aabaa/mizar-evo/pull/221#issuecomment-7884501090)
identifies source drift and a test gap in the [parser seam](../../mizar-frontend/en/parsing.md#public-api).
Route every public MizarParserSeam.parse request to mizar_parser::parse.
Only orchestration can supply the internal argument for the generic seam's
lexer dispatch. Default to the existing parse method for custom and stub
seams. The real seam forwards original lexer output to parse_lexed.
Preserve EN §2.4, §12 lines 164–186, §16 lines 44–48 and Appendix A
lines 695–698. No origin inference, request changes, new language behavior,
coverage credit, pins, Kernel or proof changes.

## Acceptance
- Add seven parsing.rs cases to the [seam tests](../../mizar-frontend/en/parsing.md#tests).
  1. Audit small, definition with empty identifier range before lemma,
     yields placeholder then lemma with no errors.
  2. Audit tiny, empty identifier range then bare lemma at EOF, yields
     generic unexpected token followed by missing semicolon at EOF.
  3. At module head before lemmas A and OK, Identifier and UserSymbol
     carrying conditional over conditioned each skip only the prefix
     with the generic error and retain both lemmas.
  4. Repeat both name kinds with empty ranges. Require a zero-width
     generic skip and error followed by both lemmas.
  5. A reserved conditional prefix at the same head belongs to lemma A.
     Keep lemma OK and require no diagnostics.
  Keep all existing tests including direct parser recovery and frontend determinism.
- Inventory all public entries. Compare full outputs to 00bd5b1b on the
  audit's 432 direct and 384 seam rows, 55 additions and two reductions
  each, and 388 synthetic direct calls. Require exact equality.
- Compare 176 original lexer calls to real orchestration. Check both name
  kinds and visibility errors, including min-0/1 cold and with a populated
  store. Sample up to 120 further sources including ordinary uses, new-c
  and corpus controls against baseline. Require unchanged source results
  since round 4 and assess v38 reuse.
- Update paired parsing notes. Require independent intent and combined
  final review, fmt check, all-target all-feature Clippy denying warnings
  and offline tests for both crates under the Draft dispatch limit.
