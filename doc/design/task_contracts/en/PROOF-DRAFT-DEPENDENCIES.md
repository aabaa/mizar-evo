# Task PROOF-DRAFT-DEPENDENCIES: Draft theorem proof holes and automatic dependency admission

Canonical language: English; [Japanese companion](../ja/PROOF-DRAFT-DEPENDENCIES.md).
Status: owner-approved specification amendment; freeze actual implementation slices at dispatch.
Owner: [mizar-proof](../../mizar-proof/en/00.crate_plan.md); Lexer/Parser, Resolver, Checker, Core, VC, Kernel, Artifact, Build, Cache, Doc, Test and Formal consumers.
Authority: [Chapter 16 §16.2](../../../spec/en/16.theorems_and_proofs.md#162-syntax-of-theorem-declarations), Chapter 2, Chapter 15, Chapter 18 and Appendix A.

## Scope

Implement source modifiers draft/open/assumed and scoped sorry, remove conditional as theorem modifier, and compute transitive assumption/hole dependencies independently of source modifiers. Draft/open without justification records a whole-proposition hole; supplied proofs are checked except explicit holes. Warn on redundant draft/open. Assumed forbids justification. Ordinary proof failure is never a hole. Reject sorry outside an owning draft/open theorem/lemma proof, including in definition/registration correctness and algorithm obligations. Do not relax type, scope, inhabitation, definition introduction or algorithm admission. Unsafe native bindings are a separate owner decision.

## Owner dispatch

- Synchronize maintained grammar/token lists, parser/AST, source schema, diagnostics and all affected spec-derived fixtures. Audit old conditional modifier uses; migrate to ordinary theorem/lemma without changing the proposition, proof or true dependency intent. Preserve other uses of conditional as a mathematical/implementation term. Check new reserved-word collisions.
- Bind each explicit hole to its authentic owning item, exact scoped goal, guards, binders and context; a nested proof or case may not export local variables or witnesses. Retain source order and template instantiation. Do not convert failed checking into a hole.
- Reuse current premise provenance, Kernel evidence, Proof policy, STEP6-FP/STEP7-REUSE and artifact/cache owners. Track actual transitive dependencies or sound conservative supersets through implicit premises, imports, templates and cache reuse. Distinguish verified inference relative to assumptions from unconditional acceptance; no fabricated trusted receipt, used-axiom list or clean status. A permissive policy may admit holes; strict policy rejects unfinished obligations and separately controls intentional assumptions, independently of computed/external-evidence policies. Freeze concrete policy/schema migration and reporting before enabling admission. Unsupported routes fail closed.
- Validate/report the actual origins and affected items. On discharge, source/context change or policy change, revalidate dependent evidence before removing dependencies; do not require downstream source edits. Coordinate independent Formal model; no claim that production support is already present.

## Acceptance

Test genuine source/evidence paths: (1) draft/open whole and nested holes versus assumed no-proof and normal auto-proof; (2) reject ordinary/definition/algorithm holes, no-goal and ill-typed examples; (3) ordinary transitive citation in permissive versus strict policy, including imports/templates/implicit premises; (4) actual bulk-premise use versus unused candidates, conservative fallback; (5) hole discharge and stale artifact/cache/policy mismatch; (6) conditional migration and reserved-word collisions. Keep prior accepted clean proofs and theorem dependency behavior independent of unrelated open items. Preserve existing admission gates and active sequencing; no global gate or duplicate trust subsystem. Run both lint_policy suites, owner tests and actual end-to-end checks at the relevant executable slices; review scope and evidence before promotion.
