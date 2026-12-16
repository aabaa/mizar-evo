# Task S-CLI: Cargo staging prototype

Canonical language: English. [Japanese pointer](../ja/S-CLI.md).
Full tier. Owner [mizar-driver](../../mizar-driver/en/00.crate_plan.md#task-index).
Ready on [S-PKG](S-PKG.md), [S-POL](S-POL.md), [S-IMPORT](S-IMPORT.md), [A1a](../../todo.md#a1a-boolean-execution-contract-and-crate-plan) and [A1b](A1b.md). Consumers are Cargo users and the later A-PACK integration.

Apply [S-CLI](../../todo.md#ready-order), [§§23.0–5](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility),
[§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step), [chapter 22](../../../spec/en/22.error_handling_and_diagnostics.md)
and [Q3-3, Q5-7](../../spec_phase4_19a_decisions.md). Close Cargo bootstrap and build script handoff gaps.
Follow the [command and test boundary](../../mizar-driver/en/cli.md#cargo-staging-prototype) and [isolated runtime](../../mizar-driver/en/driver.md#local-boolean-runtime).
Use [locked identity](../../mizar-build/en/planner.md#cargo-package-identity), Session capture and the [import view](../../mizar-resolve/en/imports.md#published-import-view).
Stage the validated executable before [proof](../../mizar-proof/en/policy.md#claim-closure).
No second resolver, new policy, trusted execution, retained evidence, source rewrite, public diagnostic, test intent, artifact schema or trace change. Keep [chapter 23](../../spec_coverage_audit.md#coverage-matrix) partial.
S-CLI retains general modules and tools. A-PACK owns distribution and S-CACHE cross-invocation reuse.

## Matrix and exit
Extend Driver CLI process tests (cap six groups). Establish [computation](../../../../tests/fixtures/a-bool/computation.miz) with real [Base](../../../../tests/fixtures/x-base2026/foundation/src/boolean.miz).
Preserve Driver runtime and mizar-test boolean_validation controls.
1. Locked offline check evaluates all calls without running client build.rs.
2. Build consumes the checked export through OUT_DIR, refuses recursive entry, preserves inputs and succeeds again warm. Change the export and observe rebuild.
3. Reject bad flags, unsupported selection and legacy or missing/stale lock authority.
4. Reject [wrong return](../../../../tests/fixtures/a-bool/wrong-literal.miz) during validation and a wrong goal at Proof before client compilation.
5. Reject Cargo failure and source drift during build, even after prior success.
6. Keep cancellation, sidecar corruption, policy and isolation refusals at their owners.

Require independent intent, soundness, specialist diff and combined final reviews.
Check planning, links, fmt, Driver and workspace Clippy, both policy suites, Driver, Boolean and genuine-solver full regression. Require all nine gates.

## Local theorem dispatch
Close the [M1a](M1a.md) check and process test gap under §§23.0–5, 16.2/5 and 21.7.
Use the same locked resolver and snapshot for the complete module. Require Proof's development decision for the checked target and current source, policy and Cargo inputs
through completion. Preserve M1a limits and trust. No imports, native build or publication.
Add up to five CLI groups. First check the [subset definition](../../../../tests/fixtures/x-base2026/foundation/src/subset.miz) and [local theorem](../../todo.md#first-source-pairs-to-freeze) offline without build.rs. Repeat renamed.
Delete one inclusion for Vampire non-proof. Refuse missing citation before search, extra statements,
stronger minima despite weaker settings and unsupported allowances. Retain all gates above plus [M1a tests](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).

## Workspace dispatch
Keep proof limits per member. Use [Cache Store](../../mizar-cache/en/cache_store.md) for blob identity. Retain all gates and run Cache tests.
Add up to four CLI groups. Establish a locked offline virtual workspace with the local theorem and Boolean client first. Verify both without host compilation.
Build only after all checks. Reject sibling failure before build and edits during build. Exercise package selection, deterministic
failure context, unsupported selection and obsolete authority. Check formatting
without writes or proof. Clean real selected blobs only, preserving siblings,
native outputs and sources. Refuse redirects and invalid blobs before unlink.
Under [#30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7751623880) and §21.7.5, extend existing CLI groups and one presentation test.
Distinguish BatSat from LRAT in per-member sequent reports. Check both formats, mixed workspaces and suppression without current success.
Measure workspace and package freshness costs at equal work per member for S-SCALE. No caching or acceptance changes.

## Watch dispatch
Close the Cargo watch and process test gaps under Q5-7. Keep verification limits, all gates above and partial §23 status. Add up to three CLI groups. Exercise
initial and repeated checks, refusal and repair after source, policy and lock
changes, exact selection, idle suppression and bounded exit. Force an imported
edit during a check and observe only the current result. No client build.

## Analysis and refinement registration
Close [18F-012](../../phase4/successor-index.tsv) command and process test gaps under Q5-7 and [§§23.9–12](../../../spec/en/23.package_management_and_build_system.md#239-citation-refinement).
Register the seven tools once in cargo-mizar. Follow [Driver CLI](../../mizar-driver/en/cli.md#cargo-staging-prototype).
Retain all gates and add up to two CLI groups. Check discovery, valid options and defaults,
unavailable services in human and supported JSON modes, untouched inputs and no build.
Reject duplicates, conflicts, missing or invalid values, foreign flags and deferred --rdeps.
S-DEPS owns graph and API results. S-REFINE owns rewrites and rechecks. No semantic credit.
