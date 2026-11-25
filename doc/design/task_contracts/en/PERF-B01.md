# Task PERF-B01: Retain genuine IR instead of replaying source at storage boundaries

Canonical language: English; [Japanese pointer](../ja/PERF-B01.md).
Status: frozen for implementation. Full tier: changes private semantic-owner storage behavior.
Owner: [Driver plan](../../mizar-driver/en/00.crate_plan.md). Consumer: existing IR storage/publisher.
Dependencies: PERF-A01 measurement method and PERF-A06 genuine singleton pipeline baseline; reuse their pending-lane evidence without importing unrelated implementation.

## Authority and scope

Preserve [proof checking](../../../spec/en/16.theorems_and_proofs.md), [algorithm verification](../../../spec/en/20.algorithm_and_verification.md), [build semantics](../../../spec/en/23.package_management_and_build_system.md), and [immutable IR ownership](../../architecture/en/01.ir_layers.md#irs-are-immutable-snapshots).
The [Driver storage boundary](../../mizar-driver/en/frontend_adapter.md#process-local-native-ir-storage) owns the mechanism; [IR storage](../../mizar-ir/en/storage.md) and [publisher](../../mizar-ir/en/publisher.md) retain their validation and lifetime contracts.
Gap: performance `source_drift`: live theorem publication encoders recompute genuine producer outputs to save them, and blob decoders replay them again. No language or coverage gap is claimed.
Migrate ModuleResolve theorem pairs, TypedAst, registration closure, metadata, Core, preparation, VC, discharge, candidate and candidate-check publication in stage order. Retain exact existing storage, semantic, side-table and lineage bytes/identities.
Use private framing of already-authenticated genuine outputs, including the Resolver-owned existing module-pair wire format after whole semantic-pair equality and exact-byte-bound process-local retained decoders. Keep standalone public replay codecs and their rejection/rebinding behavior. Algorithm Core/VC publishers are retired; inventory and regression-check their standalone codecs without inventing a live route.
Preserve all actual production, parent/source/module/snapshot/schema/policy authentication, semantic association, currentness, cancellation, publication authorization, independent Kernel checks and final guards. Parent validation that reconstructs semantic association remains outside this storage optimization.
No generic IR API, disk format, public seam, cache authority, artifact schema, receipt/full-test policy, owner-gated scope, specification, diagnostic, expectation or coverage change. No new semantic producer. Retained payloads remain resident through decoder closures and clone on blob reads; sharing/residency work belongs to PERF-B02/C02.
Affected source: Driver frontend_adapter/{publication,resolver,checking,core,vc,candidate}.rs and existing private tests. Update only paired Driver boundary documentation and owner-plan links. No audit/trace status change.

## Test matrix and measurement

Reuse genuine existing source_load fixtures before expanding tests. Cap: six groups below; extra cases require an authority-based sufficiency finding.
1. For all ten live theorem stages, normal publication framing equals the public codec bytes and retained reads equal the genuine producer output in resident and forced-blob placement.
2. Repeated encode/get for those stages performs no storage-induced upstream production; observe direct Driver-codec producer invocations with test-only counters and public replay controls. ModuleResolve uses owner byte/value oracles and source review; no lower-owner call count is claimed.
3. Exact-byte mismatch refuses retained decoding; existing malformed/truncated/extra bytes and foreign source/module/snapshot/schema/policy controls retain public-codec behavior.
4. Existing stale/collected/unauthorized/wrong-kind parent, captured-source and Disk/OpenBuffer controls preserve outcomes and publication targets.
5. Existing algorithm Core/VC public-codec roundtrip, rebinding and refusal cases preserve behavior; no new publisher.
6. Genuine singleton source-to-artifact success/rejection and readback remain unchanged; compare before/after on identical A06 workloads using A01 resource method, separately reporting wall/RSS and unavailable clone/allocation metrics outside doc. No numeric speed gate.

## Reviews, verification and exit

Independent specification/test-intent/trust review precedes freeze commit. Then sufficiency, implementation/precision, removable-volume, source/EN-JA consistency and final quality reviews cover the whole unit.
Run both lint_policy suites and link/fragment checks for freeze. Implementation: fmt, all-target/all-feature Clippy -D warnings, both lint_policy suites, Driver source_load/owner tests, IR tests and representative source-to-artifact checks. Snapshot/replay/refusal matrices run because this boundary changes; unrelated evidence-participant and edit-versus-clean matrices remain for sealed integration.
Full cargo test only on the protocol cadence trigger; this push:no lane adds one task on landing. Exit: all ten stages migrated, public replay compatibility and fail-closed boundaries verified, measurements reproducible, task-only local commits. A language-intent or unavoidable receipt/full-test-policy change stops this unit for Muse.
