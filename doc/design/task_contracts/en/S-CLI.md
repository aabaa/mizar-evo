# Task S-CLI: Cargo staging prototype

Canonical language: English. [Japanese pointer](../ja/S-CLI.md).
Full tier. Owner [mizar-driver](../../mizar-driver/en/00.crate_plan.md#task-index).
Ready on [S-PKG](S-PKG.md), [S-POL](S-POL.md), [S-IMPORT](S-IMPORT.md),
[A1a](../../todo.md#a1a-boolean-execution-contract-and-crate-plan) and
[A1b](A1b.md). Consumers are Cargo users and the later A-PACK integration.

Apply the staging part of [S-CLI](../../todo.md#ready-order),
[§§23.0, 23.2–5](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility),
[§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step),
[chapter 22](../../../spec/en/22.error_handling_and_diagnostics.md)
and [Q3-3, Q5-7](../../spec_phase4_19a_decisions.md).
The [batch entry](../../mizar-driver/en/cli.md#stdio-lifecycle-host) lacks Cargo
bootstrap. The [isolated runtime](../../mizar-driver/en/driver.md#local-boolean-runtime)
lacks an outer command and a tested handoff to ordinary Cargo (source and test gaps).
Prototype external dispatch, isolated staging, reentry refusal and the build
script handoff before pinning this bounded contract.

Add the Driver binary and its exact source inventory entry. Follow the
[command and test boundary](../../mizar-driver/en/cli.md#cargo-staging-prototype).
Use [locked identity](../../mizar-build/en/planner.md#cargo-package-identity),
Session capture and the [import view](../../mizar-resolve/en/imports.md#published-import-view).
Stage the validated executable before [proof](../../mizar-proof/en/policy.md#claim-closure).
No second resolver, new policy, trusted execution, retained evidence, source
rewrite, public diagnostic, test intent, schema or trace change.
Keep [chapter 23 coverage](../../spec_coverage_audit.md#coverage-matrix) partial.
General workspace commands, watch and tool registration stay
with S-CLI. A-PACK owns distribution and S-CACHE cross-invocation reuse.

## Matrix and exit

Extend Driver CLI process tests, capped at six groups. First establish
[computation](../../../../tests/fixtures/a-bool/computation.miz) with the real
[Base](../../../../tests/fixtures/x-base2026/foundation/src/boolean.miz).
Preserve Driver runtime and mizar-test boolean_validation controls.

1. Locked offline check evaluates all calls without running client build.rs.
2. Build consumes the checked export through OUT_DIR, refuses recursive entry,
   preserves inputs and succeeds again warm. Change the export and observe rebuild.
3. Reject bad flags, unsupported selection and legacy or missing/stale lock authority.
4. Reject [wrong return](../../../../tests/fixtures/a-bool/wrong-literal.miz)
   during validation and a wrong goal at Proof before client compilation.
5. Reject Cargo failure and source drift during build, even after prior success.
6. Keep cancellation, sidecar corruption, policy and isolation refusals at their owners.

Require independent intent and soundness reviews, specialist diff and combined
final review, planning and links, fmt, Driver and workspace Clippy, both policy
suites, Driver, Boolean and genuine-solver full regression. Exit on the real
Cargo observations and exact refusal stages with all nine gates closed.

## Local theorem dispatch
Close the [M1a](M1a.md) check and process test gap under §§23.0–5, 16.2/5 and 21.7.
Use the same locked resolver and snapshot for the complete module. Require Proof's
development decision for the checked target and current source, policy and Cargo inputs
through completion. Preserve M1a limits and trust. No imports, native build or publication.
Add up to five CLI groups. First check the [subset definition](../../../../tests/fixtures/x-base2026/foundation/src/subset.miz)
and [local theorem](../../todo.md#first-source-pairs-to-freeze) offline without build.rs. Repeat renamed.
Delete one inclusion for Vampire non-proof. Refuse missing citation before search, extra statements,
stronger minima despite weaker settings and unsupported allowances. Retain all gates above plus [M1a tests](../../../../crates/mizar-test/tests/foundation_pin/m_seq.rs).
