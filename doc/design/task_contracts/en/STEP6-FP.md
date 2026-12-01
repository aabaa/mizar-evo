# Task STEP6-FP: accepted-module semantic dependency producer
Canonical language: English; [Japanese pointer](../ja/STEP6-FP.md).
Status: frozen. Tier: full. Owner: [Proof plan](../../mizar-proof/en/00.crate_plan.md), [Proof TODO](../../mizar-proof/en/todo.md); consumers: [Driver plan](../../mizar-driver/en/00.crate_plan.md), PERF-C03.
Purpose: produce genuine, conservatively complete semantic-owner module footprints for the currently accepted closed theorem-reflexivity profile, with explicit incomplete outcomes elsewhere.
Authority: specification [20.9.1](../../../spec/en/20.algorithm_and_verification.md#2091-the-mizar-virtual-machine-mvm), [23](../../../spec/en/23.package_management_and_build_system.md); architecture [18](../../architecture/en/18.dependency_fingerprint.md#dependency-slice), [22](../../architecture/en/22.incremental_verification_contract.md#dependency-slice-completeness).
Definition dependencies: [Proof status](../../mizar-proof/en/status.md#source-theorem-reflexivity-status-with-used-axioms), [Cache footprint contract](../../mizar-cache/en/dependency_fingerprint.md#dependency-footprint-completeness).
Execution prerequisites: genuine Resolver/Checker source receipts and existing fresh reflexivity Kernel checks. These are available; structural Artifact fields alone are insufficient.
Contract dependency: [PERF-C03 roadmap](../../performance_optimization_roadmap.md); later Driver composition/reuse and Step 7 producers remain separate from this producer and [STEP6C](./STEP6C-REAL-SERVICE-EQUIVALENCE.md).

## Scope and invariants
Add a Proof-owned immutable result and producer in existing `status.rs`, with a bounded Resolver profile projection in `symbols.rs` if needed. No caller-supplied completeness, dependency hashes, acceptance flags or public mutable receipt fields.
Authenticate the entire source arena and complete symbol environment, including unused declarations. Admit only nonempty closed modules of normal, unmodified theorem reflexivity over builtin set variables; require exact owner/VC coverage and fresh existing Kernel/policy acceptance for every obligation.
Complete means all semantic dependencies of this bounded owner operation are covered at whole-module granularity. It is not the composed architecture-22 cache/reuse footprint: lexical/parser, edition, manifest/lock/configuration, toolchain and live captured-source association remain their existing owners' obligations.
Keep contract, definition and runtime execution dependencies separate. Contract content binds normalized module/owner, visibility, canonical theorem statement and accepted guarantee. Definition and execution sets are known empty only after exhaustive profile validation; nonempty definitions, algorithms or computation remain unsupported. Retain proof syntax, policy and actual evidence separately as local implementation inputs; proof-body changes must not be reclassified as contract changes.
Deterministic canonical hashes exclude arena/source/snapshot ids, ranges, absolute paths, timing, scheduling and insertion order. Use existing owner canonical identities and domain-separated framed hashing; never reinterpret a diagnostic/debug serialization as semantic content.
Unsupported syntax, recovery, imports/reexports, external/augmented environments, definition/unfolding, registration/cluster/reduction, overload, algorithm/computation, missing coverage or failed acceptance must yield named incomplete reasons or a structural error. Missing information never establishes an empty dependency set.
Keep raw Core/Pending/Active/Open graphs and existing incomplete VC slices unchanged. The result grants no acceptance promotion, cache Hit, Kernel skip, artifact publication, currentness, general Step 6/7 or full STEP6C completion.

## Gaps, artifacts and deferrals
`source_drift`/`test_gap`: Cache accepts supplied fingerprints, while genuine theorem checks expose no complete module semantic inventory. Existing source theorem syntax identities include proof bodies and cannot serve alone as statement-only contracts.
Write scope: Proof `status.rs`, Resolver `symbols.rs`, genuine Driver source-load regressions and necessary paired owner boundary documentation. Existing public APIs and all refusals remain intact; no new general module representation or service.
Broader imported/definition/runtime profiles and composed cache eligibility are explicit producer gaps, not empty successes. No language/proof/trust policy, diagnostic, spec, existing MIZ/expectation, trace/audit status, AGENTS or protocol changes. Coverage audit remains unchanged.

## Test matrix and exit
Case cap: six groups, reusing genuine Driver capture/Frontend/Resolver/Checker/Kernel fixtures; establish the complete positive before expanding tests.
1. Single and multiple supported theorems: complete semantic footprint, exact coverage, nonempty contract/local implementation identities, explicitly empty definition/execution classes; independent fresh checks agree.
2. Independent captures, source identities, trivia and ordering controls: deterministic content hashes with complete owner coverage.
3. Statement/owner/visibility edits versus proof-only edits: contract and implementation invalidation follow their respective content, with unchanged raw graphs/slices.
4. Unsupported imports, unused definitions, registrations and algorithm/computation declarations: named incomplete outcomes; no dropped declarations.
5. Recovered/malformed source, foreign or augmented environment and missing/mismatched Checker owners: incomplete/error, never complete.
6. Disabled policy or unaccepted obligation among supported owners: incomplete/error; no partial accepted module and no cache eligibility.
Independent intent, sufficiency, precision, volume/scope and source/documentation consistency reviews; full-tier protocol gates.
Verification: fmt; all-target/all-feature Clippy with warnings denied; both required lint_policy suites; Proof and Resolver owner tests; new genuine Driver groups and existing theorem Kernel/source publication regressions; changed-document links/fragments. Full `cargo test` only at protocol cadence.
Exit: a genuine complete supported positive and fail-closed matrix, reviewed frozen contract and implementation committed locally; broader producer/composition gaps remain explicit.
