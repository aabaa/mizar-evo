# Task STEP6-COMPAT: current module input compatibility producer
Canonical language: English; [Japanese pointer](../ja/STEP6-COMPAT.md).
Status: frozen. Tier: full. Owner: [Driver plan](../../mizar-driver/en/00.crate_plan.md), [Driver TODO](../../mizar-driver/en/todo.md); consumer: PERF-C03.
Purpose: produce authenticated current source/snapshot/configuration inputs and conservative invalidation reasons, composing the landed [STEP6-FP](./STEP6-FP.md) semantic producer.
Authority: specification [23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility); architecture [18](../../architecture/en/18.dependency_fingerprint.md#rebuild-triggers), [22](../../architecture/en/22.incremental_verification_contract.md#snapshot-scoped-results); [PERF-C03 roadmap](../../performance_optimization_roadmap.md).
Dependencies: protected native captures, registered snapshots, Driver lanes, Build configuration/lock content hashes and genuine Resolver/Checker/Proof checks are available.
Owner contracts: [capture/currentness](../../mizar-driver/en/request.md#native-source-capture), [source binding](../../mizar-driver/en/frontend_adapter.md#binding-and-execution), [configuration content](../../mizar-driver/en/frontend_adapter.md#disk-sourceload-service), [Proof footprint](../../mizar-proof/en/status.md#source-theorem-reflexivity-status-with-used-axioms).

## Scope and invariants
Add an immutable Driver-owned module-input result and opt-in producer on existing SourceLoadInputs. Reuse native Disk source binding and actual Build config/lock content validation; reconstruct Frontend, Resolver and Checker from retained bytes and invoke STEP6-FP with fresh existing Kernel/policy acceptance. No supplied semantic hashes or completeness flags.
Require exact session/capture/request/snapshot association, registered request currentness, current Driver lane and noncancelled/nonsuperseded state before and after work, including lower errors. Results are point-current observations; retaining a result does not retain live authority.
Admit only the existing STEP6-FP closed theorem-reflexivity profile, with no imported/dependency artifacts. Missing capture/content, unsupported/recovered input, failed acceptance, foreign association or obsolete session returns an error, never a compatible result.
Retain existing snapshot/configuration identities and explicit policy identity separately. Config content equality does not establish policy correspondence. No new mapping between configuration and Proof policy.
Compare produced results conservatively across captures. Report changes in selected source content/identity/edition, whole snapshot, configuration, lockfile, toolchain, policy, build profile/targets, semantic contracts and local proof implementation. Keep contract and implementation invalidation distinct; comment/source changes may invalidate local inputs without downstream semantic invalidation. Definition/execution dependencies retain STEP6-FP's proven-empty bounded meaning.
Ignore allocator/source/session ids and source origin version in content comparison; currentness is checked independently. Reuse existing canonical snapshot and policy identities instead of inventing a serialization. Absolute roots may conservatively invalidate whole-snapshot compatibility, never semantic contracts.
This result authorizes no cache Hit, Kernel skip, artifact publication, scheduling change, general Step 6/7 completion or full STEP6C equivalence. Broader profiles, persisted receipts, live editor authority and reuse integration remain deferred.

## Gaps and artifacts
`source_drift`/`test_gap`: existing native cache inputs and STEP6-FP do not jointly produce a current module input observation; existing Cache builders accept supplied data. Configuration-to-policy mapping remains unowned and explicitly unclaimed.
Write scope: Driver source adapter and its public export, genuine source-load regressions, paired source-service boundary documentation and this contract. Lower-stage ownership and existing APIs/refusals remain intact.
No language/specification intent, trust/acceptance policy, major architecture, existing MIZ/expectation, coverage/audit credit, AGENTS or protocol changes. Coverage audit unchanged.

## Test matrix and exit
Case cap: six groups; establish a genuine supported current positive before adding other groups. Use real native capture, planner/index, Frontend and STEP6-FP; no fabricated complete receipts.
1. One/multiple accepted reflexive theorems: genuine complete observation, exact semantic coverage, repeat comparison unchanged; retained bytes work after backing source removal.
2. Independent captures with different allocator ids/origins: content comparison stable; changing another captured source invalidates the whole snapshot alone; currentness remains independent.
3. Comments, proof-only and statement/owner/visibility edits: source/local versus semantic contract invalidation remain distinct.
4. Actual config/build config, lockfile, toolchain, edition, policy and profile/target changes: respective invalidation; inconsistent supplied content is refused.
5. Missing/foreign capture, wrong source/session/registry/lane, cancelled/superseded or replaced snapshot: refuse, including pre/post guard behavior.
6. Imports/dependencies, unused unsupported declarations, malformed/recovered source and denied proof policy: fail closed without partial compatible observations.
Independent intent, sufficiency, precision, volume/scope and source/documentation consistency reviews; full-tier protocol gates.
Verification: fmt; all-target/all-feature Clippy with warnings denied; both lint_policy suites; Driver source-load owner groups including native Disk/currentness/configuration and STEP6-FP regressions; new genuine end-to-end groups; changed-document links/fragments. Full cargo test only on protocol cadence.
Exit: reviewed frozen contract and implementation committed locally; bounded current-input comparison and refusal matrix pass without reuse/acceptance promotion.
