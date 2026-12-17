# Task S-CLI: Cargo staging prototype

Canonical language: English. [Japanese pointer](../ja/S-CLI.md).
Full tier. Owner [mizar-driver](../../mizar-driver/en/00.crate_plan.md#task-index).
Ready on [S-PKG](S-PKG.md), [S-POL](S-POL.md), [S-IMPORT](S-IMPORT.md), [A1a](../../todo.md#a1a-boolean-execution-contract-and-crate-plan) and [A1b](A1b.md).

Apply [S-CLI](../../todo.md#ready-order), [§§23.0–5](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility),
[§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step), [chapter 22](../../../spec/en/22.error_handling_and_diagnostics.md)
and [Q3-3, Q5-7](../../spec_phase4_19a_decisions.md).
Follow the [command and test boundary](../../mizar-driver/en/cli.md#cargo-staging-prototype) and [isolated runtime](../../mizar-driver/en/driver.md#local-boolean-runtime).
[Locked identity](../../mizar-build/en/planner.md#cargo-package-identity), Session, [imports](../../mizar-resolve/en/imports.md#published-import-view), validation then [proof](../../mizar-proof/en/policy.md#claim-closure).
Preserve resolution, policy, trust, evidence, diagnostics, intent, schemas and trace.
Keep [§23](../../spec_coverage_audit.md#coverage-matrix) partial.

## Matrix and exit
[Driver process tests](../../../../crates/mizar-driver/tests/cli.rs), six groups maximum. Start with [computation](../../../../tests/fixtures/a-bool/computation.miz) and real [Base](../../../../tests/fixtures/x-base2026/foundation/src/boolean.miz).
Evaluate every call locked/offline without build.rs. Build consumes OUT_DIR, preserves inputs, refuses recursion, repeats warm and rebuilds changed exports.
Reject bad flags, unsupported selection, legacy/missing/stale locks, Cargo failure and mid-build drift even after success.
Reject [wrong return](../../../../tests/fixtures/a-bool/wrong-literal.miz) at validation and wrong goal at Proof before compilation.
Preserve runtime/boolean_validation controls including cancellation/corruption/isolation/policy.
Require independent intent, specialist and combined reviews, planning, links, fmt, Clippy, policies, Driver, Boolean and full solver regression.

## Local theorem dispatch
[M1a](M1a.md) §§16.2/5, 21.7. Require one complete locked module and snapshot, matching development decision and source/policy/Cargo freshness throughout.
Retain M1a limits. Five groups plus [M1a tests](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
Check [subset](../../../../tests/fixtures/x-base2026/foundation/src/subset.miz) and [local theorem](../../todo.md#first-source-pairs-to-freeze) offline without build.rs. Repeat renamed.
Remove one inclusion for Vampire non-proof. Reject missing citation before search, extra statements, stronger minima despite overrides and unsupported allowances.

## Workspace dispatch
Four groups plus [Cache Store](../../mizar-cache/en/cache_store.md) tests. Verify locked offline virtual math/Boolean members before compilation within member limits.
Reject sibling failure before build and drift during build. Test selection, determinism, obsolete authority and proof-free formatting.
Clean only selected validated Cache blobs. Preserve siblings, sources and native outputs. Reject redirects/corruption before unlink.
Under [#30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7751623880) and §21.7.5 extend existing groups and one presentation test.
Distinguish BatSat/LRAT per member in both formats, mixed workspaces and suppression without current success.
[S-SCALE next57](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7787684091) pairs the [Codegen Nat control](../../mizar-core/en/tracer_computability.md#finite-operations-from-pilot_pair-to-pilot_reference_terms) with [locked single-source local intake](../../mizar-resolve/en/imports.md#locked-source-interfaces). Measure [both selections](../../performance_optimization_roadmap.md#cargo-workspace-freshness) at equal work per member. Keep three rechecks, refusals and cache/acceptance boundaries.

## Watch dispatch
Three groups. Test initial/repeated checks, source/policy/lock refusal/repair, exact selection, idle suppression and bounded exit.
Change an import mid-check. Report only current results without compilation.

## Analysis and refinement registration
[18F-012](../../phase4/successor-index.tsv), [§§23.9–12](../../../spec/en/23.package_management_and_build_system.md#239-citation-refinement), two groups. Register seven tools once.
Check discovery, options/defaults, unavailable services (human/JSON), untouched inputs and no build. Reject duplicates, conflicts, missing/invalid values, foreign flags and --rdeps.
S-DEPS owns graph/API results, S-REFINE rewrites/rechecks. No semantic credit.

## Same-package Algorithm imports
Full for [A-CALL](A-CALL.md) integration (§§12.1–6, 20.1.1, 20.4.1, 20.7.2, 20.9.2, 20.13.1, 23.0–5).
Capture one fresh executable closure with original visibility and identities. Stage Boolean dependencies and prove all computation theorems before build. No assumptions, rule changes or nested E5.
For [Formal #60](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7787433638) check nested paths/references without Base. Require linked verification and admitted representations pre-build.
Two groups. [Caller](../../../../tests/fixtures/a-bool/caller.miz) and [helper](../../../../tests/fixtures/a-bool/negation.miz) offline, both values.
Test transitive calls, homonym origins, repeatability/drift. Refuse private/missing callees, wrong arity, cycles, disconnected sources, failed child contracts, assumptions and failed computations pre-build.
Pair two-file set identity with unresolved and arity mutations. Keep gates/import controls. Separate Formal full/prefix check/build from comparisons.

## Public set transfers (next59)
Full after #150/#151 for [transfers](../../mizar-driver/en/cli.md#public-set-transfers) and [linked calls](../../mizar-core/en/elaborator.md#static-source-algorithm-lowering). [R5](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7787684091), [reductions](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7791225896), §§3.0/5,11–12,20.0–2/4/9/13,23.0–5.
≤3 CLI/[import](../../../../crates/mizar-test/tests/module_imports.rs) groups. Two-file transfers first. Compare [Formal #94](https://github.com/aabaa/mizar-evo-formal/pull/94) full/prefix and nullary caller separately. Test unconditional `equals`, original slots, zeroes, tags, arity-two refusal and mutation. No proof or implicit implementations.
next61 §§5.0/7,12,20.1 (2 CLI groups). Native forwarding/set-field projections reject wrong types/fields, skipped obligations and private targets. Comparison slots require unique lookups even off-sequence, exact ordinal length and ordered concatenation. Invalid inputs yield empty.
[next64](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7799024714) full §§11.1.6,12,16,20.0–5,23 (5 CLI/2 import groups). Check imports, independent roots, mixed [M-DEF](M-DEF.md) prefixes, all Algorithms, grouped sets, Structure returns, copy loops, equality contracts. Reject unused failures, unimplemented Functors, shadowing, staleness, wrong order/types/guards and unproved clauses. Separate references/execution/R.
[assert-obligation](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7806590680) full §§12,15.3,16,20.4/9.7,23. [Prove](../../mizar-checker/en/source_sequent.md) straight-line assertions pre-execution (≤4 import/2 CLI groups). Unary keep passes absent/reflexive, typed disequality fails Kernel. Test copies, assumptions, guards, public theorem replay, versions, stale/missing/wrong dependencies, scope, build refusal and [extracted/intact](https://github.com/aabaa/mizar-evo-formal/pull/101) Algorithms separately.
[next66](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7805462299) full §§16,20.2/4/5. [VCs](../../mizar-vc/en/generator.md), ≤4 CLI groups. Check entry/preservation/progress/exit, assertions, calls, native results, imported Base witnesses. Refuse mutations/unsupported existence pre-build.
