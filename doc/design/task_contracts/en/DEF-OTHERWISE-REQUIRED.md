# Task DEF-OTHERWISE-REQUIRED: Require otherwise in conditional definientia
Canonical language: English; [Japanese companion](../ja/DEF-OTHERWISE-REQUIRED.md).
Status: frozen. Tier: full. Owner: language specification and [Parser](../../mizar-parser/en/00.crate_plan.md); Checker/Core/VC consumers.
Authority: owner decision following [mizar-evo-formal PR #41](https://github.com/aabaa/mizar-evo-formal/pull/41), finding D2; existing EN06/09/10/16 and Appendix A.

## Language decision
- A conditional formula or term definiens (one or more `if` cases) MUST end in an explicit `otherwise` branch. Unconditional definientia remain legal and unchanged. Apply uniformly to all actual hosts of these productions; inventory them before editing.
- The declared domain remains the parameter type guards and explicit `assume` conditions, where supported. Case guards do not implicitly narrow that domain.
- Each explicit guard controls its branch independently. The fallback guard is the negation of the disjunction of all explicit guards. Preserve pairwise overlap agreement under the declared domain: term equality for `equals`, formula equivalence with the appropriate result binding for `means`. Never use first-match priority to excuse inconsistent overlapping branches.
- Coverage is structural by the required fallback, not a new correctness condition. Keep `consistency` for agreement; preserve all existing existence, uniqueness, typing, definedness, and other applicable obligations. Expansion policy controls unfolding, not the domain or coverage. No new keyword.
- This is an intentional Mizar-evo grammar/semantic restriction relative to legacy Mizar and the current optional EBNF. Do not change Algorithm match/if, unrelated `otherwise` syntax, or ordinary definitions.

## Implementation and acceptance
- Synchronize EN/JA06/09/10/16, Appendix A and affected grammar/design references (including architecture 06); remove policy-dependent coverage language and inventory actual hosts.
- Require the fallback in normative grammar and Parser; a recovered AST is not acceptance. Preserve AST shape, source order, ordinary forms and unrelated diagnostics; no synthetic fallback.
- Reuse CHECKER257B4 and guarded Core IR/VC owners; reject incomplete handoffs before semantic publication. Later lowering must retain full residual guards, agreement, typing/definedness and introduction prerequisites. Pending consistency is not a proved VC; broader semantic families remain deferred.
- Inventory MML/local fixtures; invent no defaults or assumptions and preserve fixture semantics. Report actual scope without claiming legacy Mizar unsoundness. Coordinate formal references with #14/#16; retain the existing formal pin.
- Preserve active dispatch gates and existing deferred semantic work. No new crate, infrastructure, coverage keyword, or general refactor.

## Frozen boundary and test matrix
- Authority: EN/JA06/09/10/16, Appendix A shared definiens grammar, and the duplicated EN/JA07 grammar; property implementations reuse the shared productions. Hosts are attribute/predicate/functor definitions and redefinitions, plus property `means`/`equals`; mode bodies use their own grammar.
- Gaps: optional-fallback specification/design drift and parser acceptance drift; real-source refusal coverage is a test gap. Retain existing optional AST accessors for recovery, add existing malformed formula/term diagnostics without consuming the host delimiter, and never synthesize a fallback.
- Keep [guarded checker transport](../../mizar-checker/en/source_functor_definition.md) bounded by [CHECKER257B4](CHECKER257B4-GUARDED-FUNCTOR-DEFINIENTIA.md); broader source semantic lowering stays with its existing owners. Advance the parser cache version for changed same-token diagnostics; preserve key shapes. No audit/trace or semantic-credit promotion.
- Matrix A (six families): term and formula one/multiple cases with fallback; missing fallback including tautological guards; missing fallback body; duplicate fallback; malformed fallback; unconditional and Algorithm controls; prior-version cache invalidation. Require diagnostics on refusals, preserved source order and recovery of following content.
- Matrix B (six families): attr, pred, func `means`, func `equals`, redefinitions, and property implementations, with explicit-fallback positive and omission negative controls for each supported production. Reuse real frontend fixtures.
- Semantic controls reuse the guarded source fixture and existing checker/Core/VC tests for full residual exclusions, overlap consistency and refusal before publication. The old missing-fallback source mutation changes from frontend-clean/checker-refused to frontend-diagnosed/checker-refused under the synchronized grammar; other mutations retain their oracles. Case cap: these twelve families plus existing semantic controls.
- Retain [formal owner](../../mizar-core/en/runtime_values.md) pin `919022dad3b927b0e8ff11da2bd009c9e494df93` as reference only; no pin advance or external comments.
- Exit: independent specification/test-intent, sufficiency, precision, removable-volume and consistency reviews; fmt, workspace Clippy, both lint_policy suites (including links/fragments/volume), parser/frontend owners, affected source-functor and guarded Core/VC groups, and representative Driver/CLI checks. Full regression follows cadence only; freeze and implementation count as one unit.
