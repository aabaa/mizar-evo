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

## Phase 5a worker pin correction after reproduction

For issue 30 follow-up checks use the static Vampire 4.9 build marked
`mizar timer fix 1` at the same guarded path. Build from upstream
`5ad494e781908ce0661b28c9ca39d8c1e7f0918c` with its Z3 gitlink
`79bbbf76d0c123481c8ca05cd3a98939270074d3`. Before and after each run,
verify the ELF SHA-256 recorded in the commit introducing this section.
Keep the 1 ms clock running during global construction. Enable limit
checks at main entry before parsing arguments. Require independent pin
review, forced startup alarm delivery on probe and solve, internal timeout
enforcement and serial and parallel controls. Retain CVC5 1.1.2, all
refusals and the original reproduction evidence. This worker pin grants
no [custody activation](../../ci_receipt_model.md#activation-boundary).
