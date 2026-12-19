# Task X1-STAGE1-PREP: candidate production and parallel observation preparation

Canonical language: English. Japanese pointer: [../ja/X1-STAGE1-PREP.md](../ja/X1-STAGE1-PREP.md).

Status: preparation only; full tier. Primary owner: [Stage 1 design](../../x1_stage1_preparation.md).
Consumers: Checker/VC, deterministic producer, ATP, observation runner, Kernel and Proof.
Owner indexes: [Kernel](../../mizar-kernel/en/00.crate_plan.md), [Proof](../../mizar-proof/en/00.crate_plan.md).
Authority: Owner directive 2026-12-20 ④ and [Stage 0 adoption](https://github.com/aabaa/mizar-evo/pull/213#issuecomment-7870263012)
of [the common contract](https://github.com/aabaa/mizar-evo/blob/7ea9808230f16b2f3a211e832a8a77f2473d7b30/doc/design/architecture/en/08.reasoning_boundary.md#staged-evidence-handoff-x1-design-proposal),
subject to [§21.7](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion).

Scope: specify candidate inputs/production/lifecycle, observation comparisons and disagreements,
entry/exit, bounded resources, later audit evidence and non-goals. The Stage 1 design owns these
details and projects the common twelve-family matrix onto production/observation outcomes.
Gap: Stage 0 lacks dispatchable Stage 1 observation detail; integrated production remains future work.
No existing test, expected outcome, trace/coverage status or spec coverage audit credit changes.
Native, handoff, translator and backend owner links are indexed in the Stage 1 design.
Lower-stage authority gaps block later implementation; they are not permission to expand its scope.

Forbidden: implementation, existing-behavior changes, Kernel authentication, inference/axiom/semantics/
TCB/acceptance changes, default enablement and merge. Implementation and enablement require
separate Owner decisions. No Formal C4 completion or independent-proof credit follows.

Review: dedicated independent trust/soundness specialist and combined independent review of
intent/sufficiency, consistency, ownership, volume, links, limits and final evidence.
Verification: prose-only exception on each commit and whole PR versus current main; check facts,
links/fragments, EN/JA pointer, document limits and `git diff --check`. No builds or solver runs.
Exit: reviewed English blob equals staged blob; task-only commit, Draft PR to main and summary
on Issue #30. Preserve existing evidence under NO-RETEST; record defects as exceptions separately.
