# Task DEF-OTHERWISE-REQUIRED: Require otherwise in conditional definientia
Canonical language: English; [Japanese companion](../ja/DEF-OTHERWISE-REQUIRED.md).
Status: planned. Owner: language specification and Parser; Checker/Core/VC consumers.
Authority: owner decision following [mizar-evo-formal PR #41](https://github.com/aabaa/mizar-evo-formal/pull/41), finding D2; existing EN06/09/10/16 and Appendix A.

## Language decision
- A conditional formula or term definiens (one or more `if` cases) MUST end in an explicit `otherwise` branch. Unconditional definientia remain legal and unchanged. Apply uniformly to all actual hosts of these productions; inventory them before editing.
- The declared domain remains the parameter type guards and explicit `assume` conditions, where supported. Case guards do not implicitly narrow that domain.
- Each explicit guard controls its branch independently. The fallback guard is the negation of the disjunction of all explicit guards. Preserve pairwise overlap agreement under the declared domain: term equality for `equals`, formula equivalence with the appropriate result binding for `means`. Never use first-match priority to excuse inconsistent overlapping branches.
- Coverage is structural by the required fallback, not a new correctness condition. Keep `consistency` for agreement; preserve all existing existence, uniqueness, typing, definedness, and other applicable obligations. Expansion policy controls unfolding, not the domain or coverage. No new keyword.
- This is an intentional Mizar-evo grammar/semantic restriction relative to legacy Mizar and the current optional EBNF. Do not change Algorithm match/if, unrelated `otherwise` syntax, or ordinary definitions.

## Implementation and acceptance
- First synchronize EN/JA Chapters 6, 9, 10, 16, Appendix A and all affected grammar/design references (including architecture 06); remove policy-dependent use-site coverage language. Check other actual hosts against the grammar, not assumed similarities.
- Update normative grammar and Parser to require the fallback; reject a missing fallback without treating a recovered AST as accepted. Preserve existing AST shape if sufficient, source order, ordinary forms, and all other diagnostics. No synthetic fallback.
- Reuse CHECKER257B4-GUARDED-FUNCTOR-DEFINIENTIA and existing guarded Core IR/VC owners. Confirm and preserve the bounded checker transport; reject malformed/incomplete guarded source handoffs before semantic publication. Later semantic lowering must use the full residual guard and retain agreement, typing/definedness and introduction prerequisites. Do not claim current Pending consistency is a proved VC or implement all deferred definition families in this syntax task; route remaining semantic integration to existing owners.
- Focused real-source parser regressions: one/multiple explicit cases with fallback (term and formula), missing fallback even with a tautological guard, missing/duplicate/malformed fallback, unconditional controls and unrelated Algorithm cases. Include each affected host as supported; preserve existing recovery behavior. For supported semantic routes check residual guard, overlap agreement and non-publication of rejected inputs; explicitly defer unavailable routes.
- Inventory affected MML migration and local fixtures. Do not invent default values, silently add assumptions, or change fixture semantics simply to pass. Report actual test/check scope; do not claim legacy Mizar unsoundness from static inspection. Coordinate formal reference updates with #14/#16 and later conditional definitions; keep the pinned formal revision explicit.
- Preserve active dispatch gates and existing deferred semantic work. No new crate, infrastructure, coverage keyword, or general refactor.
