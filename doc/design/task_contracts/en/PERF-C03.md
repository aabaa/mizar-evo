# Task PERF-C03: current module and VC reuse
Canonical language: English; [Japanese pointer](../ja/PERF-C03.md).
Status: frozen. Tier: full. Owner: [Driver plan](../../mizar-driver/en/00.crate_plan.md), [Driver TODO](../../mizar-driver/en/todo.md); producer: [Proof plan](../../mizar-proof/en/00.crate_plan.md); consumer: [Cache proof reuse](../../mizar-cache/en/proof_reuse.md).
Purpose: compose [STEP6-FP](./STEP6-FP.md), [STEP6-COMPAT](./STEP6-COMPAT.md) and [STEP7-REUSE](./STEP7-REUSE.md) into positive, current-target module/declaration/VC reuse for the closed theorem-reflexivity profile.
Authority: specification [20.9.1](../../../spec/en/20.algorithm_and_verification.md#2091-the-mizar-virtual-machine-mvm), [23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility); architecture [18 dependency classes](../../architecture/en/18.dependency_fingerprint.md#dependency-slice), [22 reuse and completeness](../../architecture/en/22.incremental_verification_contract.md#dependency-slice-completeness); [roadmap](../../performance_optimization_roadmap.md).
Owner authorization: G-PERF-C03-REUSE-SCOPE option 1 authorizes additive production evidence, composed completeness, authenticated known-empty availability and current-target replay. Preserve wire/reference schemas and rejection guards.

## Scope and boundaries
Add opt-in Proof producer/replay operations in existing status.rs and an immutable retained module result. Preserve legacy APIs, their absent discharge metadata, raw incomplete VC slices, selection/status fields and evidence classes.
Authenticate the entire supported source arena/environment and exact owner/VC coverage. Reuse the existing complete semantic profile; imports, definitions, computation, recovery, incomplete information and unsupported profiles remain refused. Separate dependency classes; self-artifacts are not dependencies.
Produce a domain-separated deterministic discharge hash over authenticated discharge inputs/evidence, policy, profile and schema identities. No substitute hashes.
Retain proof evidence and match independently reconstructed owner/VC/context inputs. Cross-snapshot rebinding is limited to the same authenticated supported semantic/proof inputs: encode retained proof names against the rebuilt current handoff and replay through existing Kernel and policy checks. Never trust old target ids or acceptance; mismatch falls back to fresh checking or refusal.
Driver composes capture, frontend, edition, manifest/configuration/lock, toolchain, policy/build inputs and semantic evidence using STEP6-COMPAT's pre/post currentness guards. Missing phase coverage never becomes empty. A separate composed result owns reuse eligibility; raw slices stay incomplete.
Compare module inputs first, then eligible declaration/VC candidates; report actual fresh production and replay counts. Unchanged eligible inputs avoid proof-name production; local edits conservatively invalidate affected evidence and retain reusable unaffected candidates when identities permit. No Kernel skip or ATP scheduling change.
Cache adds an explicit producer-authenticated known-empty dependency path, preserving the legacy empty-list guard and assertion sites. Ordinary metadata, class, schema, policy, toolchain and completeness validation remains mandatory. Proof produces evidence; Driver supplies it to Cache; no Proof-to-Cache edge or mizar-test dev-dependency.
Separate witness publication. No language/specification intent, diagnostic, existing MIZ/expectation, trace/audit credit, owner-gated work, general Step 6/7 completion, AGENTS or protocol change; coverage audit unchanged.

## Gaps and artifacts
Classified source_drift/test_gap: complete semantic and current-input producers exist, but genuine source status lacks discharge metadata and composed reuse/current-target replay. Legacy Cache empty evidence must continue to miss.
Write scope: Proof status.rs; Driver source adapter/exports and source-load tests; Cache proof_reuse.rs; necessary paired Proof status, Driver source-service and Cache validation boundary documentation; owner plan/TODO contract links. Other owner documents change only if their acceptance/ownership boundary changes.
Relevant existing tests: Driver source_load current-native-module-input groups, native_theorem_kernel legacy reflexivity/STEP7 handoff groups, Proof status and Cache proof_reuse groups.

## Test matrix and exit
Case cap: six groups; establish genuine supported fresh then positive replay before expanding cases.
1. One/multiple closed theorems: fresh complete composed result, unchanged module reuse and per-VC replay; independent clean acceptance agrees; no proof-name regeneration on hits.
2. Independent captures, retained bytes and snapshot/source-origin changes: explicit current-target rebinding, exact current statuses, deterministic identities and dependency classes; raw slices and publication remain unchanged.
3. Comment, proof-only, statement/owner/visibility and additional-owner edits: correct module/local/contract invalidation, unaffected VC reuse where identities permit, fresh fallback; report actual counts.
4. Config/lock/toolchain/edition/policy/profile/target changes and unsupported profiles: incompatible evidence misses or refuses; no policy/class promotion.
5. Corrupt/mismatched retained evidence, target/context/policy/schema and incomplete compatibility/availability: fail closed; legacy Cache empty-list behavior and source assertions remain valid.
6. Foreign/missing capture, cancelled/superseded session, imports/dependency artifacts, unused unsupported declarations and malformed source: refuse without partial composed eligibility.
Independent intent, sufficiency, precision, volume/scope and source/documentation consistency reviews; full-tier protocol gates.
Verification: fmt; all-target/all-feature Clippy with warnings denied; both lint_policy suites; Proof and Cache owner suites; Driver source-load currentness/configuration, semantic footprint, native theorem Kernel and new genuine reuse groups; local links/fragments. Full cargo test only at protocol triggers.
Exit: reviewed contract freeze then implementation committed locally, positive reuse and refusal matrix pass with current Kernel acceptance and no broader completion claim.
