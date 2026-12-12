# Task R-ENV: Restore solver execution and reproduce regressions

Canonical language: English. [Japanese pointer](../ja/R-ENV.md).
Full tier, ready under Phase 5a AUTH. Muse owns [reproduction](../../todo.md#ready-order)
with [mizar-atp](../../mizar-atp/en/00.crate_plan.md#task-index) for solver fixtures.
Consumers are R-WORD, R-DIAG, R-TRUST and the R0 admission owner.

## Boundary

Follow [solver preflight](../../ci_receipt_model.md#solver-preflight) on the exact
owner-pinned planning tree. Missing tools obscure failures and permit self-skips.
Check [backend roles](../../../spec/en/21.source_code_annotation_and_atp.md#2173-backend-provers-vampire-e-cvc5-z3),
[guarded Vampire](../../mizar-atp/en/evidence.md#executable-provisioning) and
[CVC5 model values](../../mizar-atp/en/backend.md#cvc5-model-values).
Provision ignored local executables only. Track this pair and index links.
No source, test, exclusion, coverage, audit, proof, policy or custody changes.

## Existing checks only

- Bound both version and genuine input probes. Reject missing or changed
  executables, overrides, wrong responses or unverified execution.
- Trace the five Vampire and eight CVC5 checks identified by Phase 4 final
  review Minor 1 in mizar-atp backend tests and smt_model tests. Include
  the partial check. Require real jobs and preserve refusals.
- Keep unfiltered `cargo test` separate from diagnostic `cargo test --no-fail-fast`.
  Classify each failure against source and specification, including historical
  solver failures. Distinguish ignored tests, skips and executed checks.
- Compare the complete target-qualified list and ignored identities with
  prior-main policy, preserving multiplicity. Report every delta and the
  [renewal path](../../ci_receipt_model.md#bootstrap-operation). Stop on drift
  for independent review and owner approval. Never derive trusted pins here.

## Exit

Require independent intent review before execution, then sufficiency,
implementation and final reviews under the [workflow](../../autonomous_crate_development.md#task-workflow).
Check links, the Phase 4 DAG and both lint_policy suites. Record identities,
logs, timings, tokens and unresolved holds outside the checkout. Reproduction
grants no publication or admission credit. Keep repairs in separate dispatches.
