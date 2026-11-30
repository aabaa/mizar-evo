# Task EXEC-02: Executable IR architecture

Canonical language: English; [Japanese companion](../ja/EXEC-02.md).
Status: planned, design/measurement planning only.
Owner: [mizar-core](../../mizar-core/en/00.crate_plan.md) (sole design coordinator); existing implementation owners retain authority.
Sole design coordinator: [mizar-core](../../mizar-core/en/00.crate_plan.md); existing implementation owners retain authority.
Readiness: P0 design; relevant EXEC-01 decisions and R2/Core/CFG contracts; coordinate Artifact R3-Q1 and Doc 18/21 before their corresponding format/design freezes.
Authority: [Chapter 20 §§20.9–20.10](../../../spec/en/20.algorithm_and_verification.md), [MVM R3](MVM-R3-ARTIFACT-LOADER-DESIGN.md), [MVM R4](MVM-R4-EXECUTOR-DESIGN.md), [performance roadmap](../../performance_optimization_roadmap.md).

## Scope

- Owner direction: **option C** — common executable semantics and representation/refinement contracts, separate backend-specific instruction/serialization/emission formats. Evaluate how much typed executable IR/lowering can be shared from checked Core/CFG. Do not mandate a new common IR type, crate, unified on-disk format or completed Extraction as an R3/R4 dependency.
- Compare existing R3 alternatives (share extraction RuntimeIr vs separate MVM executable) under this direction. Preserve MVM partial-algorithm support and extraction's verified terminating subset; identify exact profile differences, calls/control flow, locals, primitive semantics, ghost/proof erasure, failure, resources and source/body lineage.
- Define ownership, correspondence from Core/CFG to shared semantics and each backend, version/compatibility boundaries, typed specialization opportunities and refinement obligations. Reuse actual owners and avoid duplicate source lowering or independent semantic authority. Freeze only the minimal R3/R4 slice first.
- R3-Q1's concrete representation remains open pending this design. Record the chosen sharing scope and rationale, explicit exclusions and positive/negative tests; retain R2 authentic body/call, R3 loader and R4/R6/R7 execution/admission boundaries. No proof by successful serialization or unchecked native execution.

- HOST-01 codec follow-up ([formal PR #45](https://github.com/aabaa/mizar-evo-formal/pull/45#issuecomment-7267387281), H1): identify the independently versioned value codec/ABI and trusted decoder boundary between the thin host and actual MVM/extracted runtime, reusing EXEC-01's abstract value correspondence. Distinguish backend-specific executable serialization, data transport and semantic records; share their mathematical contract, not necessarily their concrete format. Bind exact request/result, codec, runtime and executable revisions, and reject missing/mismatched bindings without semantic output. Preserve formal TR-01 framing and all source/AST validation, typing, FOL alignment and proof decisions inside the appropriate semantic consumer, never the Python host. Select a codec only with a genuine runtime round trip and reviewed correspondence; no codec ID, ABI, implementation or accepted evidence is invented by this design. Existing R3/R4 readiness and proof policy stay unchanged.

## Exit and restrictions

Reviewed compact EN/JA design, exact existing-owner handoff, unresolved questions and bounded later implementation/measurement contracts as needed. No code, new grammar, proof status, trusted primitive, backend selection by fiat or fabricated tests. Keep VC53-E1, P6/P13, P10, PERF-A01 and existing MVM execution/admission gates; no global dispatch gate or new independent queue. Review specification, trust/ownership, test sufficiency, scope and EN/JA consistency; run documentation/link checks before design closeout.
