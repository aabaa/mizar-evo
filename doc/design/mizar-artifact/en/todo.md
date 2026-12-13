# mizar-artifact TODO

- [ ] [EXEC-01](../../task_contracts/en/EXEC-01.md) / [EXEC-02](../../task_contracts/en/EXEC-02.md) — Consumer: owner option C informs existing R3-Q1 value/format freeze; preserve executable/loader ownership and evidence gates.

> Canonical language: English. Japanese companion: [../ja/todo.md](../ja/todo.md).

## Status Legend

- [ ] not started
- [~] in progress
- [x] done

## Module Implementation

Module specs are written by their own spec tasks (English and Japanese in the
same change) before the implementation tasks that cite them. Completed spec
tasks add their files before the corresponding source task starts. Module names
follow the minimum split of
[internal 07](../../internal/en/07.crate_module_layout.md) (plus the summary
schemas the resolver and checker consume); the crate refines architecture 11
and 18 and internal 02 and 06.

| Module | Spec | Source | Status |
|---|---|---|---|
| store | `store.md` (task 2) | `src/store.rs` | [x] |
| module_summary | `module_summary.md` (task 4) | `src/module_summary.rs` | [x] |
| registration_summary | `registration_summary.md` (task 6) | `src/registration_summary.rs` | [x] |
| proof_witness | `proof_witness.md` (task 8) | `src/proof_witness.rs` | [x] |
| verified_artifact | `verified_artifact.md` (task 10) | `src/verified_artifact.rs` | [x] |
| claim | [manifest.md](./manifest.md#claim-closure-transport) | `src/claim.rs` | [x] |
| manifest | `manifest.md` (task 12) | `src/manifest.rs` | [~] |

`mizar-artifact` owns the stable external projections of the pipeline:
artifact schemas (`ModuleSummary`, `RegistrationSummary`, `ProofWitnessRef`,
`VerifiedArtifact`), the artifact store with atomic writes, and manifest
transactions (phase 15). It is deliberately a low-dependency schema/store
crate: producers (`mizar-resolve`, `mizar-checker`, `mizar-vc`,
`mizar-kernel`, `mizar-proof`) depend on it to construct projections, never
the reverse. It is built in two waves: **wave A** (schemas and readers) lands
early because cross-module resolution reuses `ModuleSummary` artifacts;
**wave B** (store, manifest transactions, full emission) completes phase 15
once proof outputs exist.

Dependency order: `store` foundations → summary schemas (`module_summary`,
`registration_summary`) → `proof_witness` / `verified_artifact` →
`manifest` / emission.

Each task below is deliberately small — one module spec, or one behavior slice
of one module — so that a single task can be implemented, tested, and
committed autonomously without holding the rest of the crate in flight.

## Crate Prerequisites

The crate depends on `mizar-session` only. Wave A has no other gates and can
start alongside `mizar-resolve`; wave B emission integration is gated on
kernel/proof outputs existing. Architecture:
[11.artifact_and_incremental_build.md](../../architecture/en/11.artifact_and_incremental_build.md),
[18.dependency_fingerprint.md](../../architecture/en/18.dependency_fingerprint.md);
internal: [02](../../internal/en/02.artifact_store_cache_key_and_manifest.md),
[06](../../internal/en/06.ir_storage_and_snapshot_handles.md).

## Resolved And Open Decisions

- **Dependency direction: resolved by internal 02/06.** This crate is a
  leaf schema/store crate; producer crates depend on it and the projection
  boundary of internal 06 assembles `VerifiedArtifact`s from
  producer-built projections. The compiler-internal IR never appears in
  schemas.
- **Cache ownership: resolved by internal 07.** Cache keys, dependency
  fingerprints, proof reuse validation, and cluster-db storage belong to
  `mizar-cache`; this crate owns artifact schemas, the artifact store, and
  manifest transactions. The two share the canonical-hash rules defined
  here (task 2).
- **Hash separation: resolved by internal 07 constraints.** Semantic hashes
  and diagnostic/development hashes are separate; locally variable fields
  (such as `verified_at`) are excluded from canonical hashes (task 2
  encodes both).
- **Kernel evidence witness format: resolved for artifact projection by task
  23.** `ProofWitnessRef` schema version `2.0` records
  formula/substitution/provenance/target-binding evidence hashes and rejects
  legacy certificate material in the normal trusted reader. General phase-15 emission remains deferred; see the
  [reassessment](phase15_emission_reevaluation.md) for bounded publication.

## Ordered Task List

Keep `cargo test -p mizar-artifact` green after each task (see
[Recommended Verification](#recommended-verification)).

### Wave A: canonical form and summary schemas

1. **Crate scaffold and lint-policy guard.** [x]
   - Add the `mizar-artifact` workspace member depending on `mizar-session`
     only; add `tests/lint_policy.rs` mirroring the `mizar-frontend` guard.
   - Tests: lint-policy guard passes; workspace builds.
   - Deps: none. Spec: architecture 11.

2. **Spec: `store.md`.** [x]
   - Write the store/canonical-form spec (English and Japanese, no code):
     store layout per internal 02, canonical UTF-8 JSON serialization with
     deterministic ordering, `schema_version` and compatibility checks,
     semantic-versus-diagnostic hash separation, hash-excluded local
     fields, and atomic-write requirements.
   - Deps: 1. Spec: [internal 02](../../internal/en/02.artifact_store_cache_key_and_manifest.md),
     architecture 11 "Deterministic Artifact Output"/"Atomic Writes".

3. **Canonical serialization and schema-version checks.** [x]
   - Implement canonical serialization, hashing rules, and schema-version
     compatibility checking shared by all schemas.
   - Tests: byte-identical serialization across runs/platforms; version
     mismatch detection; excluded fields do not affect hashes.
   - Deps: 2. Spec: `store.md`.

4. **Spec: `module_summary.md`.** [x]
   - Write the `ModuleSummary` schema spec (English and Japanese, no code):
     exported interface projection per architecture 03 "Module Summary",
     keyed by `interface_hash` (architecture 18), excluding bodies and
     proofs per the resident-set rules.
   - Deps: 2. Spec: architecture 03,
     [18.dependency_fingerprint.md](../../architecture/en/18.dependency_fingerprint.md).

5. **`ModuleSummary` schema, writer, and reader.** [x]
   - Implement the schema with writer and validating reader; this unblocks
     `mizar-resolve` task 24 (summary-backed resolution).
   - Tests: round-trips; deterministic canonical ordering; interface-hash
     stability under body-only/source-metadata changes; interface-hash changes
     for exported interface changes; incompatible-version reads fail cleanly;
     module and hash mismatch rejection.
   - Deps: 3, 4. Spec: `module_summary.md`.

6. **Spec: `registration_summary.md`.** [x]
   - Write the `RegistrationSummary` schema spec (English and Japanese, no
     code): exported registrations and cluster-trace artifact references
     per architecture 04 and 17.
   - Deps: 2. Spec: architecture 04,
     [17.cluster_trace_format.md](../../architecture/en/17.cluster_trace_format.md).

7. **`RegistrationSummary` schema, writer, and reader.** [x]
   - Implement the schema with writer and validating reader for checker
     cross-module reuse.
   - Tests: round-trips; trace references resolve by hash; deterministic
     ordering.
   - Deps: 3, 6. Spec: `registration_summary.md`.

### Wave A/B boundary: witnesses and the verified artifact

8. **Spec: `proof_witness.md`.** [x]
   - Write the proof-witness reference spec (English and Japanese, no
     code): witness files referenced by hash, kernel acceptance metadata,
     and the rule that witnesses stay external to the main artifact
     (resident-set discipline).
   - Deps: 2. Spec: [internal 02](../../internal/en/02.artifact_store_cache_key_and_manifest.md),
     [internal 04](../../internal/en/04.atp_portfolio_and_kernel_check_integration.md)
     "Proof Witness Store".

9. **`ProofWitnessRef` schema.** [x]
   - Implement witness references with hash validation.
   - Tests: round-trips; hash mismatch detection.
   - Deps: 3, 8. Spec: `proof_witness.md`.

10. **Spec: `verified_artifact.md`.** [x]
    - Write the `VerifiedArtifact` schema spec (English and Japanese, no
      code): exports, expression metadata, obligation statuses, witness
      references, projected diagnostics, and the compatibility policy.
    - Deps: 4, 8. Spec: architecture 11 "Verified Artifact Schema",
      [01.ir_layers.md](../../architecture/en/01.ir_layers.md).

11. **`VerifiedArtifact` schema and projection inputs.** [x]
    - Implement the schema and the projection-input contract that producer
      crates fill (stub producers in tests until the real ones land).
    - Tests: round-trips; schema-version compatibility; source-range
      validation; hash class/domain validation and hash participation;
      accepted witness references match the composite obligation fingerprint;
      schema rejects raw-IR-shaped payloads and ownership-boundary fields;
      projected diagnostics keep stable codes, nullable ranges, related entries,
      and order.
    - Deps: 9, 10. Spec: `verified_artifact.md`.

### Wave B: store, manifest, and emission

12. **Spec: `manifest.md`.** [x]
    - Write the manifest spec (English and Japanese, no code): package
      artifact manifest, manifest transaction protocol (begin/commit,
      reader visibility), and recovery from interrupted commits.
    - Deps: 2. Spec: [internal 02](../../internal/en/02.artifact_store_cache_key_and_manifest.md)
      "Manifest Transaction", architecture 11 "Artifact Manifest".

13. **Artifact store with atomic writes.** [x]
    - Implement the store: stable published artifact writes, schema-required
      hash-addressed published files such as witnesses, temp-and-rename
      atomicity, and corruption detection on read; interrupted writes never
      look like complete output. Internal cache blobs remain owned by
      `mizar-cache`.
    - Tests: kill-during-write fixtures leave no visible partial artifact;
      corrupted artifact or witness reads fail with positions.
    - Deps: 3, 12. Spec: `store.md`, `manifest.md`.

14. **Manifest transactions.** [x]
    - Implement transactional manifest updates with deterministic entry
      ordering and reader-side validation.
    - Tests: concurrent reader sees old-or-new, never mixed; replayed
      commits are idempotent.
    - Deps: 13. Spec: `manifest.md`.

15. **Provenance and reproducibility metadata.** [x]
    - Implement build provenance records (toolchain, edition, settings,
      dependency hashes) attached to emitted artifacts, with hash-excluded
      local fields handled per task 2.
    - Tests: provenance round-trips; canonical hash unaffected by local
      fields.
    - Deps: 11, 14. Spec: architecture 11 "VerifiedArtifact Is a
      Projection", [18.dependency_fingerprint.md](../../architecture/en/18.dependency_fingerprint.md).

16. **Interface/implementation hash inputs.** [x]
    - Compute and expose the interface-hash and implementation-hash inputs
      that `mizar-cache` fingerprints consume (architecture 18), with
      canonical ordering documented per hash.
    - Tests: interface hash stable under implementation-only edits; hash
      input ordering deterministic.
    - Deps: 15. Spec: architecture 11 "Interface Hashes and Implementation
      Hashes".

17. **Phase 15 emission integration.** [ ]
    - Wire full `VerifiedArtifact` emission from real producer projections
      once kernel/proof outputs exist; emit through the store and manifest
      transactions only.
    - Tests: end-to-end emission fixture over a small verified module;
      re-emission is byte-identical.
    - Deps: 14, 15, this crate's task 23, `mizar-kernel` task 28,
      `mizar-proof` task 11 (witness staging/publication). Spec:
      `verified_artifact.md`, `manifest.md`.
    - General emission remains deferred; bounded genuine publication and remaining
      gaps are owned by the [reassessment](phase15_emission_reevaluation.md).

### Hardening and cross-cutting follow-ups

18. **Determinism suite.** [x]
    - Property coverage that identical inputs produce byte-identical
      artifacts, manifests, and hashes across runs and platforms.
    - Deps: 16. Spec: [20.test_strategy.md](../../architecture/en/20.test_strategy.md).
    - Status: covered for the crate-owned artifact-facing surface; broader
      clean/incremental/parallel/cache-race/ATP-order and real-emission
      determinism remains an `external_dependency_gap` for upstream
      integration suites and task 17.

19. **Public-enum forward-compatibility policy.** [x]
    - Apply the `mizar-frontend` task-25 procedure to each public enum;
      schema enums additionally follow the artifact compatibility policy.
    - Deps: 16. Spec: all module specs.
    - Status: all current public artifact enums are documented and guarded as
      `#[non_exhaustive]` forward-compatible API surfaces; current readers still
      reject unknown serialized enum values unless a future schema revision says
      otherwise.

20. **Source/spec correspondence audit.** [x]
    - Trace every public API and promised behavior in the module specs to
      implementation and tests; record gaps as follow-up tasks.
    - Deps: 19. Spec: all module specs and this TODO.
    - Status: [source_spec_correspondence.md](./source_spec_correspondence.md)
      records no new `spec_gap`, `test_gap`, `source_drift`, or
      `design_drift`; remaining gaps are upstream `external_dependency_gap`s or
      task-22 source-layout deferrals.

21. **Bilingual documentation sync audit.** [x]
    - Compare each English canonical document under
      `doc/design/mizar-artifact/en/` with its Japanese companion and
      synchronize content.
    - Deps: 20. Spec: repository documentation policy.
    - Status:
      [bilingual_documentation_sync.md](./bilingual_documentation_sync.md)
      records that every English canonical document has a synchronized Japanese
      companion and that no unresolved synchronization placeholder remains.

22. **Module-boundary refactor gate.** [x]
    - Before treating the crate as ready for downstream consumers, audit the
      source layout for oversized files, mixed responsibilities, and private
      helpers that should be split along the module table and spec boundaries.
      Split any review-bottleneck implementation files into private modules
      without changing public APIs, diagnostics, deterministic renderings,
      artifact-facing schemas, or consumer-visible behavior.
    - After any split, update this module table/source paths as needed and
      re-run the source/spec and bilingual documentation audit scopes for the
      moved APIs. Do not mix behavior cleanup or API exposure into the move;
      those require their own spec tasks.
    - Deps: 21. Spec: this TODO,
      [internal 07](../../internal/en/07.crate_module_layout.md), all module
      specs.
    - Status: [module_boundary_refactor.md](./module_boundary_refactor.md)
      records the behavior-preserving split of inline unit-test blocks into
      private `tests.rs` modules. Public module roots, schemas, diagnostics,
      deterministic renderings, and API paths stayed unchanged; production
      roots remain intentionally aligned with the module/spec boundaries.

23. **Kernel evidence proof-witness schema update.** [x]
    - Update `proof_witness.md`, `verified_artifact.md`, and the schema code
      to store formula/substitution kernel evidence witness refs and hashes
      once the kernel schema exists. Keep backend proof methods and logs as
      diagnostic/provenance attachments, not trusted witness content.
    - Tests: schema round-trips, canonical hash stability, version mismatch
      rejection, and migration fixtures for legacy certificate references if
      compatibility is retained.
    - Deps: 22, `mizar-kernel` task 28, `mizar-vc` task 25, and
      `mizar-proof` witness publication tasks. Spec:
      [15.kernel_certificate_format.md](../../architecture/en/15.kernel_certificate_format.md),
      `proof_witness.md`, `verified_artifact.md`.
    - Status: task 23 updates `ProofWitnessRef` to schema version `2.0` with
      `formula_substitution_kernel_evidence`, formula/substitution/provenance
      and target-binding hashes, optional formula-context hash, and accepted
      result hash. The normal trusted reader rejects legacy certificate fields
      and schema-version `1.0` certificate references instead of treating them
      as trusted acceptance material. Concrete producer publication and phase 15
      emission remain `external_dependency_gap`s until real proof/producer
      outputs exist.

### Kernel soundness-audit alignment (2026-07-03)

24. **Proof-witness schema re-check against kernel audit follow-ups.** [x]
    - The task-23 `ProofWitnessRef` 2.0 schema predates the kernel audit
      follow-ups. When mizar-kernel tasks 30-31 (goal polarity binding,
      context-identity for non-imported source bindings) and mizar-vc tasks
      27-28 land, re-check `proof_witness.md` / `verified_artifact.md` and
      the schema code: witness refs must be able to carry (or hash over)
      the declared polarity and context-identity payload so published
      witnesses cannot be replayed against a different check kind or
      context. If the existing hashes already cover them via the handoff
      hash, record that analysis instead of adding fields.
    - Acceptance: a recorded schema decision (en+ja specs) with either new
      fields plus round-trip/version tests or a documented no-change
      analysis; legacy 2.0 refs remain readable per the version policy.
    - Verify: `cargo test -p mizar-artifact`,
      `cargo clippy -p mizar-artifact --all-targets -- -D warnings`.
    - Deps: 23; mizar-kernel tasks 30-31, mizar-vc tasks 27-28. Spec:
      architecture 15 (post-audit);
      [soundness_argument.md](../../mizar-kernel/en/soundness_argument.md).
    - Status: task 24 records a no-change schema decision. `ProofWitnessRef`
      remains schema version `2.0`; no `goal_polarity`, `context_identity_hash`,
      or proof-reuse validation-hash field is added. The corrected kernel
      contract is covered indirectly by producer-owned `obligation_fingerprint`,
      proof validation identity, accepted-result metadata, and existing
      kernel-acceptance hashes. Artifact readers still validate only projected
      hash shape, witness bytes when supplied, and witness/obligation
      consistency; source-derived producer/publication integration remains an
      `external_dependency_gap`.

25. **Distinct built-in discharge witnesses.** [~]
    - Artifact stage of [PROOF-DISCHARGE-ACCEPTANCE](../../task_contracts/en/PROOF-DISCHARGE-ACCEPTANCE.md);
      the [bounded genuine theorem-reflexivity path](phase15_emission_reevaluation.md#implemented-bounded-path) publishes matching accepted Builtin witnesses. Generic/state built-in publication, complete dependency slices and reuse remain open; full phase-15 emission remains task 17.

26. **[Explicit source built-in reference profile](../../task_contracts/en/PROOF-SOURCE-DISCHARGE-WITNESS-PROJECTION.md).** [x] — Unpublished projection only; task 25 publication remains open.

27. **[Explicit built-in enclosing profile](../../task_contracts/en/ARTIFACT-BUILTIN-ENCLOSING-PROFILE.md).** [x]

28. **[Retained manifest commit result](../../task_contracts/en/ARTIFACT-MANIFEST-COMMIT-RESULT-OPAQUE.md).** [x]
29. **[In-memory canonical bytes parsing](../../task_contracts/en/ARTIFACT-CANONICAL-BYTES-PARSE.md).** [x]

30. **[Statement-bearing normal Artifact and real source consumer](../../task_contracts/en/ARTIFACT-SOURCE-THEOREM-STATEMENTS.md).** [x]

## Recommended Verification

Run after each task:

```text
cargo test -p mizar-artifact
cargo clippy -p mizar-artifact --all-targets -- -D warnings
```

For tasks that change schemas consumed elsewhere, also run the consumers:

```text
cargo test -p mizar-resolve
cargo test -p mizar-checker
```

Check the task off here once tests pass.

## Notes

- Published artifacts are stable projections, never raw IR dumps; internal
  IRs may change between versions, schemas may not (without
  `schema_version` handling).
- All paths in portable artifacts are package- or workspace-relative;
  artifacts must be readable without compiler-internal cache records.
- Wave A is on the critical path of cross-module resolution; keep it small
  and land it early.
- Cache records, cache keys, and proof-reuse validation live in
  `mizar-cache`, not here; the shared canonical-hash rules are task 2's.
- Formula/substitution kernel evidence witness refs are defined by task 23.
  General witness publication remains deferred beyond the bounded route; see
  the [reassessment](phase15_emission_reevaluation.md). Do not add placeholder
  fields for resolution-trace certificates.

## MVM R3 design follow-up

- [~] [MVM-R3-ARTIFACT-LOADER-DESIGN](../../task_contracts/en/MVM-R3-ARTIFACT-LOADER-DESIGN.md) — [runtime export/loader design](./mvm_runtime_export.md) drafted; independent review/lint pending, implementation blocked on R2 authentic evidence and format decisions.

## AST specification implementation follow-up

- [ ] [AST-ARTIFACT](../../task_contracts/en/AST-ARTIFACT.md).

## Performance follow-up

- [Performance roadmap](../../performance_optimization_roadmap.md): PERF-E03, PERF-E05. Pending owner-contract freeze and dependency readiness; no completion credit.

- Draft design contract: [PERF-B07](../../task_contracts/en/PERF-B07.md).
