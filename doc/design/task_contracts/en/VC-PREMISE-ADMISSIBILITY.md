# Task VC-PREMISE-ADMISSIBILITY: Audit premise admission across production verification

Canonical language: English; [Japanese companion](../ja/VC-PREMISE-ADMISSIBILITY.md).
Status: planned audit; no reproduced production defect.
Owner: [mizar-vc](../../mizar-vc/en/00.crate_plan.md); coordinate Checker, Core, ATP, Kernel, Proof, Driver, Artifact and Cache.
Authority: [formal PR #42 B1](https://github.com/aabaa/mizar-evo-formal/pull/42#issuecomment-7256558894); [FOL-OBLIGATION-EXPORT](./FOL-OBLIGATION-EXPORT.md), [KERNEL-LOGICAL-INDEPENDENCE](./KERNEL-LOGICAL-INDEPENDENCE.md).
Reuse VC 32–40, P6 and existing context/provenance/status/reuse contracts; do not duplicate their implementation.

## Initial static evidence at main 22d63fd
[ATP translator](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/crates/mizar-atp/src/translator.rs#L1160-L1290) checks projection source classes and bindings; [Kernel context check](https://github.com/aabaa/mizar-evo/blob/22d63fd0673b9b00e589ef4c363f67ca350277ec/crates/mizar-kernel/src/checker.rs#L2473-L2536) checks target, context hash and exact formula/source identity. Neither alone proves source-level premise admissibility. [VC generator contract](../../mizar-vc/en/generator.md) already requires scoped assumptions and excludes pending/failed registration correctness from downstream resolution. These checks are useful, not evidence of a bypass. Audit current local/head call paths before any fix.

## Scope and acceptance
- Trace actual supported source-derived premises from resolved source through Checker/Core, VC, ATP handoff, native/ordinary checking, Proof adoption and reuse. For each, identify semantic authority, exact formula/guard, lexical or path scope, variable/state assignment, signature/environment at the site, dependency IDs and status. Distinguish accepted imports/core, local hypotheses, type guards, earlier claims, licensed definitions/registrations and policy inputs.
- Check that earlier pending claims used in obligation generation remain conditional on all their required obligations and applicable contexts; clean publication requires their justified discharge. Pending registrations/definitions do not become accepted facts; obey existing source activation rules. Never accept an earlier row ID, producer hash or SAT UNSAT as proof of premise admissibility. Preserve legitimate falsum assumptions in their exact scopes.
- Check introduction edges with [DEF-INTRODUCTION-ORDER](./DEF-INTRODUCTION-ORDER.md). Report actual coverage, trust assumptions, deferred/unsupported paths and concrete findings. Export the same origins and support through FOL-OBLIGATION-EXPORT; do not redefine logical checking as source re-elaboration.
- Targeted regressions on genuine supported paths: invalid goal made vacuous by an unjustified false premise even with internally consistent identity metadata; premise laundering through a prior claim, scope/state/assignment leakage, dropped guards or transitive dependencies, wrong declaration/stage, premature axioms, pending/failed proof or stale cache. Include positive legitimate contradiction hypotheses and justified earlier conditional claims. Fixture-only or unsupported cases are labeled, not credited as end-to-end results.
- Reuse existing owners/tests; where a concrete defect or missing gate is established, propose a bounded paired implementation contract in its owning crate. If checks already suffice, document findings and missing tests only. No claim of verified source semantics or confirmed production unsoundness from this audit.

## Sequencing
Design/audit may be reviewed early; preserve VC53-E1, P6/P13, PERF-A01 and existing owner readiness. No extra mandatory pipeline, global gate or speculative refactor. Complete the mathematical correction in formal PR #42 separately; do not assume its unrevised definitions are normative.
