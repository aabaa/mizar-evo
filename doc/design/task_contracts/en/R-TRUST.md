# Task R-TRUST: Contain solver trust and enforce the premise budget

Canonical language: English. [Japanese pointer](../ja/R-TRUST.md).
Full tier, ready under issue 30 §1 after [R-ENV](R-ENV.md).
[mizar-proof](../../mizar-proof/en/00.crate_plan.md#task-index) owns containment.
ATP owns translation. Driver, Cache, Artifact and test consumers feed R0.

## Boundary

Repair C18C-013 and 18E-SAT-01 against [Kernel evidence](../../../spec/en/21.source_code_annotation_and_atp.md#2171-minimum-kernel-architecture-and-de-bruijn-criterion),
§21.7.5 and [verification and reuse](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility)
§§23.0, 23.5.1. Current accepted formula checks re-search with BatSat.
[Policy](../../mizar-proof/en/policy.md#candidate-policy-classes),
[selection](../../mizar-proof/en/selection.md#winner-classes) and
[direct E2](../../mizar-proof/en/status.md#native-e2-body-correctness) can
mistake local success for independent proof. Require strict refusal even
with changed origin or weaker switches. Inspect imports, witness publication,
module replay and [cache](../../mizar-cache/en/proof_reuse.md#validation-predicate).
Keep native independent checks and legacy audit-only refusal.
Repair C18C-008 against [assembly](../../../spec/en/21.source_code_annotation_and_atp.md#2172-problem-translation-pipeline-translator),
§21.4.1 and [E0321](../../../spec/en/22.error_handling_and_diagnostics.md#2245-atp-timeout-and-computation-limit-handling).
[Ranking](../../mizar-atp/en/problem.md#structured-local-ranking) currently
truncates before failure. Enforce the complete authorized set at VC translation
and the existing budget API. Keep suggestions advisory.
No policy composition, new solver, witness format, general lowering, registry,
specification, .miz, expectation, trace, audit credit or custody changes.

## Rust matrix (six families maximum)

1. Real BatSat success under each origin retains solver-trusted development
   status. Release, publish and stricter requirements refuse, including
   direct selection, early stop and weaker fallback mutations.
2. Imports, bad polarity, invalid SAT, taint and legacy evidence never upgrade.
   Reject strict reuse of development witnesses, projections and cached results.
3. Preserve genuine theorem, registration and algorithm SAT positives under
   explicit development, retaining identity, scheduling and negative controls.
   Strict fails before publication or activation.
4. Strict native structural checks still pass. SAT-dependent direct E2 and
   retained adoption refuse strict, including whole-return composition.
5. Complete, permuted or restricted premises above explicit or default cap
   produce E0321 with zero launches. At or below cap retain all identities.
6. Preserve wrong-target refusal and genuine CVC5 distinct-model checks with
   separately authored inputs. Never derive a runnable subset on excess.

## Exit

Follow the [workflow](../../autonomous_crate_development.md#task-workflow).
Require independent intent and soundness before edits, then sufficiency,
precision, soundness, consistency, volume and final review. Check links, DAG,
both lint_policy suites, fmt, Clippy, affected owner and corpus tests,
Driver E2E and preflighted cargo test. Keep admission with Muse.
