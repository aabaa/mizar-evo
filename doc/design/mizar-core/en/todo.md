# mizar-core TODO

- [A-GHOST](../../task_contracts/en/A-GHOST.md)
- [A-STATE](../../task_contracts/en/A-STATE.md)

- [ ] [EXEC-01](../../task_contracts/en/EXEC-01.md) / [EXEC-02](../../task_contracts/en/EXEC-02.md) / [EXEC-03](../../task_contracts/en/EXEC-03.md) — Coordinate value/refinement contracts, shared executable semantics and measured memory optimization; existing Core/CFG and R2 producers unchanged.

- [ ] [TRACER-COMPUTABILITY-REQUIREMENTS](../../task_contracts/en/TRACER-COMPUTABILITY-REQUIREMENTS.md) — Coordinate finite-data/iteration and mathematical-operation computability inventory with existing Core 44/49 and MVM owners; no new implementation gate.

> Canonical language: English. Japanese companion: [../ja/todo.md](../ja/todo.md).

## Status Legend

- [ ] not started
- [~] in progress
- [x] done

## Module Implementation

Module specs do not exist yet; each is written by its own spec task (English
and Japanese in the same change) before the implementation tasks that cite it.
Module names follow the minimum split of
[internal 07](../../internal/en/07.crate_module_layout.md); the crate refines
architecture 06 and 16.

| Module | Spec | Source | Status |
|---|---|---|---|
| core_ir | `core_ir.md` (task 2) | `src/core_ir.rs` | [x] |
| binder_normalization | `binder_normalization.md` (task 4) | `src/binder_normalization.rs` | [x] |
| elaborator | `elaborator.md` (task 7) | `src/elaborator.rs` | [x] |
| control_flow | `control_flow.md` (task 14) | `src/control_flow.rs` | [x] |

`mizar-core` implements pipeline phase 9 (elaboration) and phase 10
(control-flow preparation): `ResolvedTypedAst` in, `CoreIr` and
`ControlFlowIr` out. Elaboration is the last source-shaped boundary — core
representations are normalized for proof, verification, and kernel checking,
with soft types erased only through explicit type predicates. The binder
library it owns (architecture 16) is also the representation later replayed by
`mizar-kernel`'s substitution checker, so its invariants are
soundness-relevant.

Dependency order: `core_ir` data → `binder_normalization` → `elaborator`
(steps 1-6) → `control_flow`. The data and binder tasks (2-6) do not need
checker output and can proceed in parallel with `mizar-checker` waves.

Each task below is deliberately small — one module spec, or one behavior slice
of one module — so that a single task can be implemented, tested, and
committed autonomously without holding the rest of the crate in flight.

## Crate Prerequisites

The crate depends on `mizar-session`, `mizar-resolve` (symbol identities), and
`mizar-checker` (`ResolvedTypedAst`). Elaboration tasks (8-13) are gated on
`mizar-checker` task 28; the data and binder foundations are not.
Architecture: [06.elaboration_and_core_ir.md](../../architecture/en/06.elaboration_and_core_ir.md),
[16.substitution_and_binding.md](../../architecture/en/16.substitution_and_binding.md);
crate ownership: [internal 07](../../internal/en/07.crate_module_layout.md).

## Resolved And Open Decisions

- **Binder representation: resolved by task 4.** `binder_normalization.md`
  chooses a locally nameless representation with de Bruijn indices for bound
  variables and stable `CoreVarId`s for free, schematic, and generated
  variables. The kernel re-checks substitutions independently; the chosen
  representation preserves linear replay with explicit freshness witnesses and
  guard side conditions.
- **ControlFlowIr construction ownership: resolved by internal 07.**
  `mizar-core` owns control-flow preparation (phase 10) including
  `ControlFlowIr` construction; `mizar-vc` consumes `ControlFlowIr` for
  algorithm VC generation. Architecture 07's module list predates this split;
  `control_flow.md` (task 14) records the boundary.
- **Erasure policy: resolved by architecture 06.** Soft type annotations are
  erased only through explicit type predicates and assumptions; `elaborator.md`
  enumerates the erasure rules case by case, and elaboration never runs proof
  search or activates registrations.

## Ordered Task List

Keep `cargo test -p mizar-core` green after each task (see
[Recommended Verification](#recommended-verification)).

### Core IR and binder foundation

1. **Crate scaffold and lint-policy guard.** [x]
   - Add the `mizar-core` workspace member depending on `mizar-session`,
     `mizar-resolve`, and `mizar-checker`; add `tests/lint_policy.rs`
     mirroring the `mizar-frontend` guard.
   - Tests: lint-policy guard passes; workspace builds.
   - Deps: `mizar-checker` task 1. Spec: architecture 06.

2. **Spec: `core_ir.md`.** [x]
   - Write the `CoreIr` data-shape spec (English and Japanese, no code):
     `CoreItem`, core terms/formulas, `CoreDefinitionTable` with stable
     expansion boundaries, `CoreProofTable`, `CoreSourceMap` with
     `GeneratedFrom` markers, and the obligation-seed reference shape,
     including anchor-ready local proof/program paths, labels, normalized
     semantic origins, and source/core provenance consumed by `mizar-vc`.
   - Deps: 1. Spec: architecture 06 "Interface Definitions",
     [01.ir_layers.md](../../architecture/en/01.ir_layers.md).

3. **Implement `core_ir` data shapes.** [x]
   - Implement the core item/term/formula/proof structures and the source
     map per task 2, plus a deterministic debug rendering.
   - Tests: construction round-trips; every node reachable from items maps
     back to source or carries `GeneratedFrom`; rendering stability.
   - Deps: 2. Spec: `core_ir.md`.

4. **Spec: `binder_normalization.md`.** [x]
   - Write the binder spec (English and Japanese, no code): representation
     decision (with rationale and kernel-replay implications),
     alpha-equivalence, capture-avoiding substitution API, free-variable
     conditions, and normalization rules.
   - Deps: 3. Spec:
     [16.substitution_and_binding.md](../../architecture/en/16.substitution_and_binding.md),
     `core_ir.md`.

5. **Binder representation and substitution.** [x]
   - Implement the chosen representation and capture-avoiding substitution
     over core terms/formulas.
   - Tests: substitution fixtures including shadowing and capture cases;
     substitution composition laws. Include the review-audit
     `defpred P(n be Nat) means n < m` shadowing case and malformed
     capture-producing substitution regressions before marking substitution
     coverage complete.
   - Deps: 3, 4. Spec: `binder_normalization.md`.

6. **Alpha-equivalence and normalization utilities.** [x]
   - Implement alpha-equivalence checking and binder normalization with
     deterministic canonical forms.
   - Tests: property tests (equivalence is reflexive/symmetric/transitive;
     normalization idempotent; equal canonical forms iff alpha-equivalent).
   - Deps: 5. Spec: `binder_normalization.md`.

### Elaboration (phase 9)

7. **Spec: `elaborator.md`.** [x]
   - Write the elaboration spec (English and Japanese, no code) with named
     sections the implementation tasks cite: core context preparation,
     type/fact lowering and the case-by-case erasure rules, term/formula
     lowering, definition lowering with expansion boundaries, proof-skeleton
     lowering, and algorithm-shell lowering.
   - Deps: 2, 4. Spec: architecture 06 "Step 1"-"Step 6".

8. **Core context preparation.** [x]
   - Implement Step 1: canonical symbol identities, definition boundary
     registry, and the elaboration context over `ResolvedTypedAst`.
   - Tests: context fixtures; canonical ids never raw spellings.
   - Deps: 3, 7, `mizar-checker` task 28. Spec: `elaborator.md` (context
     section).

9. **Type and fact lowering.** [x]
   - Implement Step 2: lower soft types and type facts into explicit type
     predicates and assumptions per the erasure rules.
   - Tests: each erasure rule has a fixture; no silent erasure (every
     dropped annotation is justified by a rule).
   - Deps: 8. Spec: `elaborator.md` (erasure section).

10. **Term and formula lowering.** [x]
    - Implement Step 3: lower resolved terms and formulas, including
      inserted `qua` views, into binder-normalized core forms.
    - Tests: lowering fixtures per surface form; failed semantic sites stay
      explicit error nodes, never valid core terms. Include stable-choice and
      comprehension review cases: stable `the T` lowers to generated
      `Apply(choice_T(...))` symbols, and Fraenkel comprehensions retain
      required sethood evidence.
    - Deps: 9. Spec: `elaborator.md` (terms/formulas section).

11. **Definition lowering.** [x]
    - Implement Step 4: lower definitions with stable expansion boundaries
      (no eager inlining), including correctness-condition bodies.
    - Tests: expansion boundary fixtures; definition unfolding is explicit,
      never accidental. Record exported definition choices as generated
      dependencies so the later explicit unfolding surface reuses
      definition-owned symbols rather than regenerating them.
    - Deps: 10. Spec: `elaborator.md` (definitions section).

12. **Proof-skeleton lowering.** [x]
    - Implement Step 5: lower proof structures (`proof`/`now`/`per cases`,
      conclusion steps, citations) into core proof trees with thesis
      tracking.
    - Tests: skeleton fixtures per proof form; thesis transitions recorded;
      citation references preserved symbolically; invalid citations, missing
      or wrong-owner proof items, malformed error roots, active path formulas,
      terminal-goal back-references, and external dependency citations covered.
      Include theorem/lemma propositions that own their stable choice symbols.
    - Deps: 11. Spec: `elaborator.md` (proofs section).

13. **Algorithm-shell lowering.** [x]
    - Implement Step 6: lower algorithm bodies to core items (no CFG yet),
      preserving contracts and ghost annotations for phase 10.
    - Tests: shell fixtures; ghost/runtime distinction preserved. Include
      executable algorithm statement `the` sites lowering to `Pick` bindings
      and ghost-only `Pick` sites staying marked for later erasure.
    - Deps: 12. `mizar-parser` tasks 32-34 coverage remains an external
      source-to-checker extraction gap for this task. Spec: `elaborator.md`
      (algorithms section).

### Control-flow preparation (phase 10)

14. **Spec: `control_flow.md`.** [x]
    - Write the `ControlFlowIr` spec (English and Japanese, no code): basic
      blocks, local binding tables, contract sets, ghost-effect tables,
      termination measures, and the core→CFG construction contract;
      record the internal-07 ownership boundary with `mizar-vc`.
    - Deps: 2, 13. Spec: architecture 06 "Step 6", architecture 07 "Step 1",
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md).

15. **`ControlFlowIr` construction.** [x]
    - Build control-flow graphs from core algorithm items: blocks, edges,
      local binding information, minimal contexts, statement placement/source
      maps, and structural diagnostics required to form valid flow.
    - Tests: straight-line flow; CFG fixtures per control construct (`while`,
      `if`, `match`, `break`/`continue`); deterministic block ordering and
      debug rendering; local/source-map fidelity; fallthrough, break, loop
      carry, and unreachable-join context regressions.
    - Deps: 13, 14. Spec: `control_flow.md`.

16. **Contracts, ghost effects, and termination measures.** [x]
    - Attach preconditions, postconditions, assertions, invariants,
      ghost-effect tracking, and termination measures to the CFG.
    - Tests: attachment fixtures; ghost state never leaks into runtime
      effect tables.
    - Deps: 15. Spec: `control_flow.md`.

17. **Flow diagnostics.** [x]
    - Implement use-before-assignment and unreachable-code diagnostics over
      the CFG.
    - Tests: pass/fail fixtures per diagnostic; stable diagnostic order.
    - Deps: 15. Spec: `control_flow.md`,
      [22.error_handling_and_diagnostics.md](../../../spec/en/22.error_handling_and_diagnostics.md).

### Hardening and cross-cutting follow-ups

18. **Obligation-seed handoff contract.** [x]
    - Define and implement the obligation-seed output consumed by `mizar-vc`
      (seeds only; concrete `VcId`s are assigned by phase 11), covering
      existing theorem bodies, correctness conditions, checker-initial
      obligations, generated/deferred/error traceability rows, and
      flow-derived algorithm contracts, termination, and ghost-erasure sites.
      Seeds must carry anchor-ready local proof/program paths, labels,
      normalized semantic origins, source/core provenance, and local CFG site
      metadata, while leaving cross-edit reuse identity to `mizar-vc`.
    - Tests: seed coverage fixtures; seeds reference `CoreIr`/`ControlFlowIr`
      nodes, source ranges, local proof/program paths, labels, and provenance.
    - Deps: 12, 16, coordinated with `mizar-vc` tasks 2 and 4. Spec:
      `core_ir.md` (seed section), architecture 06 constraints.

19. **Snapshot dumps and corpus contributions.** [x]
    - Record deferred corpus snapshot baselines for deterministic
      `CoreIr`/`ControlFlowIr` renderings at stages `type_elaboration` and
      `proof_verification` until `mizar-test` exposes those snapshot runners and
      source-derived payload seams.
    - Deps: 12, 15. Spec: [staged_model.md](../../mizar-test/en/staged_model.md),
      [snapshot.md](../../mizar-test/en/snapshot.md).

20. **Determinism suite.** [x]
    - Property-style coverage that identical public-API core fixtures produce
      identical core items, binder numbering, CFGs, obligation-seed handoff, and
      renderings. Full source-derived `ResolvedTypedAst` determinism remains
      deferred until source-to-checker extraction exists.
    - Deps: 18. Spec: [20.test_strategy.md](../../architecture/en/20.test_strategy.md).

21. **Public-enum forward-compatibility policy.** [x]
    - Apply the `mizar-frontend` task-25 procedure to each public enum;
      record decisions in the owning module specs. Current result: every
      public `mizar-core` enum is downstream forward-compatible and must remain
      `#[non_exhaustive]`; no exhaustive exceptions are owned by this crate.
    - Deps: 18. Spec: all module specs.

22. **Source/spec correspondence audit.** [x]
    - Trace every public API and promised behavior in the module specs to
      implementation and tests; record gaps as follow-up tasks. Current result:
      `source_spec_audit.md` records item-level public API groups, no remaining
      `source_undocumented_behavior` for the current public surface, and
      CORE-AUDIT follow-up records for external/deferred seams.
    - Tests: lint-policy audit guard for EN/JA module sections, public-item
      mentions, gap id/class synchronization, and non-empty follow-up details.
    - Deps: 21. Spec: all module specs and this TODO.

23. **Bilingual documentation sync audit.** [x]
    - Compare each English canonical document under
      `doc/design/mizar-core/en/` with its Japanese companion and
      synchronize content. Current result: `bilingual_sync_audit.md` records
      the current paired file set, allowed language-specific differences, and
      no blocking bilingual documentation drift.
    - Tests: docs-only diff checks.
    - Deps: 22. Spec: repository documentation policy.

24. **Module-boundary refactor gate.** [x]
    - Before treating the crate as ready for downstream consumers, audit the
      source layout for oversized files, mixed responsibilities, and private
      helpers that should be split along the module table and spec boundaries.
      Split any review-bottleneck implementation files into private modules
      without changing public APIs, diagnostics, deterministic renderings,
      artifact-facing schemas, or consumer-visible behavior.
      Current result: `module_boundary_audit.md` records large but cohesive
      module-owned source files and no current review-bottleneck requiring a
      source split before closeout.
    - After any split, update this module table/source paths as needed and
      re-run the source/spec and bilingual documentation audit scopes for the
      moved APIs. Do not mix behavior cleanup or API exposure into the move;
      those require their own spec tasks.
    - Deps: 23. Spec: this TODO,
      [internal 07](../../internal/en/07.crate_module_layout.md), all module
      specs.
    - Tests: docs-only diff checks because no Rust source is moved.

25. **Closeout report and quality review.** [x]
    - Add the English/Japanese `crate_exit_report.md` pair, backfill task
      commit hashes in the ledgers, resolve the closeout bilingual audit row,
      run broad verification, and record the final quality review score.
    - Tests: `cargo fmt --check`,
      `cargo clippy --all-targets --all-features -- -D warnings`,
      `cargo test`, `git diff --check`, and staged `git diff --cached --check`.
    - Deps: 24. Spec:
      [autonomous_crate_development.md](../../autonomous_crate_development.md),
      this TODO, and the crate exit criteria.

### Template-encoding audit follow-ups (2026-07-05)

[template_encoding_audit.md](./template_encoding_audit.md) audited the spec
18.10 FOL encoding of templates and recorded findings F1-F8 plus a 4-seed
reject-first encoding corpus under `tests/miz/fail/templates/`
(`spec.en.18.templates.encoding_soundness.semantic`). The spec text for
F1-F6 and F8 was patched in the same change (`cef7e109`: spec 03, 05, 13,
17, 18), and task 26 records the remaining F7 spec decision; what remains here
after task 26 is the elaborator implementation and payload-bearing execution
work. Every finding maps to a task or a recorded disposition:

| Finding | Disposition |
|---|---|
| F1 (structure-view collapse) | spec patched; task 27 implements explicit-payload elaborator reduct-view lowering; kernel-side re-audit is completed by [mizar-kernel task 35](../../mizar-kernel/en/todo.md); member-identity coordination is [mizar-checker task 36](../../mizar-checker/en/todo.md); source-derived runner/extraction remains external |
| F2 (type-actual inhabitation) | spec patched (§17.3.4 gating row); checker task 43 completed the built-in/base-shape inhabitation table; elaborator gating is task 28 |
| F3 (`type extends M` object/schema conflation) | spec patched (§18.10.2); explicit-payload bounded-view lowering is covered together with F1 in task 27 |
| F4 (functor guards, actual signature compatibility) | spec patched (§18.10.4, §18.9); explicit-payload implementation completed in task 29 |
| F5 (type-parameter sethood) | spec patched (§18.10.2 sethood paragraph); explicit-payload plumbing completed in task 30; source-derived extraction remains external |
| F6 (schemes applied inside template bodies) | spec patched (§18.10.3 paragraph); explicit substitution-composition metadata implementation completed in task 29 |
| F7 (inference determinism over widening) | spec patched by task 26; implementation remains deferred to payload-bearing inference/elaboration work |
| F8 (partial-algorithm functor actuals) | spec patched (§18.8.4); explicit diagnostic-only rejection completed in task 29 |
| corpus seeds (6) | inactive `advanced_semantics` seeds: the original 4 encoding seeds plus the task 26 F7 inference-determinism seeds. Activated with the runner via [mizar-checker task 48](../../mizar-checker/en/todo.md) and the mizar-test runner work |

26. **Spec decision: template argument inference determinism (F7).** [x]
    - Decide the §18.2.7 inference algorithm over the widening lattice. The
      audit's recommendation: infer omitted `[T]` at the arguments' declared
      types after mode unfolding; residual multiple candidates are an
      ambiguity error even when the instances would be logically equivalent.
      Determinism only — any well-formed instance is sound post-F1-F5.
      Update spec 18 §18.2.7 (English and Japanese) and coordinate with the
      overload tie-break decision
      ([mizar-checker task 37](../../mizar-checker/en/todo.md)) so template
      inference and overload selection use one comparison story. Checker task
      37 records the Phase B overload tie-break decision; this task records
      the Phase A omitted-template-argument inference rule and must not infer
      missing source payloads.
    - Acceptance: §18.2.7 names the comparison type and the ambiguity
      diagnostic; an ambiguity `.miz` seed with sidecar and
      `spec_trace.toml` entry pins the residual-candidates case.
    - Verify: `cargo test -p mizar-test`.
    - Deps: mizar-checker task 37 records the Phase B tie-break decision; this
      task records the Phase A inference-determinism decision. Refs:
      template_encoding_audit.md F7.
    - Completed by task 26: spec 18 §18.2.7 now infers omitted func/pred
      template type parameters from mode-unfolded declared argument types only.
      It does not search widening ancestors, apply cluster expansion, or infer
      `qua` views; residual distinct declared-type candidates are an ambiguous
      template instantiation even when their closures are equivalent. Added
      inactive seeds `fail_template_inference_declared_type_ambiguity_001` and
      `fail_template_inference_requires_explicit_qua_view_001`, plus trace row
      `spec.en.18.templates.inference_determinism.semantic`. This closes the
      F7 spec decision only; no checker/core source semantics or payload bridge
      behavior changed.

27. **Reduct/view lowering (F1, F3).** [x]
    - Implement the reduct-view encoding in elaboration: emit `view_{D→B}`
      terms for `qua` on renamed or multi-path inherit edges and for
      bounded-type-parameter instantiation; emit attribute atoms and field
      selections against view terms, not the flattened instance; preserve
      explicit exact-instance guard formulas on reduct terms (§5.8.5) while
      leaving source-derived extensionality emission to the checker/runner
      bridge. Cover the
      §18.10.2 object-level story for `type extends M` (view-typed schema
      parameter, `T.binop` lowering). This touches the type/fact and
      term/formula lowering surfaces (tasks 9-10) and the recently landed
      builtin type bridge / typed-AST elaboration seams.
    - Acceptance: the diamond example (Ring → AddGroup/MulMonoid → Magma
      with renaming) lowers without deriving `add(R) = mul(R)`; the
      `fail_template_qua_view_attribute_leak_001` seed's rejection is
      derivable from the lowered forms (attribute evidence on one view does
      not discharge a bound on another); Rust fixtures cover renamed-edge,
      multi-path, and explicit exact-instance guard preservation.
    - Verify: `cargo test -p mizar-core`,
      `cargo clippy -p mizar-core --all-targets -- -D warnings`;
      `cargo test -p mizar-checker` for the shared boundary.
    - Deps: 10, 11; mizar-checker task 36 (member-identity decision) for
      the identity rule; notify mizar-kernel task 35 when landing. Refs:
      spec 05 §5.8.3/§5.8.5, 13 §13.8.7, 18 §18.10.2;
      template_encoding_audit.md F1, F3.
    - Completed by task 27: `ReductViewSeed` / `ReductView` carry the
      checker-owned `QuaPathKey` and ordered explicit reduct functors.
      `CoreTermSeedKind::Qua` now reuses the base term only for no-reduct
      identity/cluster views and lowers explicit reduct payloads to ordered
      `Apply` view terms. Rust fixtures cover renamed diamond views,
      composed/multi-path views, template-bound facts/field selections on the
      final view term, exact-instance guard preservation on reduct terms, and
      empty reduct payload rejection in both type/fact and term/formula
      lowering. No `doc/spec`, existing `.miz`, expectation, source-derived
      runner, or fake checker payload was changed.

28. **Template type-actual inhabitation gating (F2).** [x]
    - Consume checker-owned §17.3.4 inhabitation-evidence gate results for
      template `type_expression` actuals: a schema context may assume
      `∃x. is_T(x)` for each type parameter, and in exchange every
      instantiation site must have a checker result satisfying the
      built-in/base-shape table; attributed actuals require an existential
      registration. Emit the per-parameter inhabitation fact into the schema
      context during lowering, without re-running checker registration
      semantics.
    - Acceptance: `fail_template_type_actual_missing_existential_001`'s
      rejection is derivable (unsatisfiable attribute-chain actual is
      rejected at the instantiation site, and no `ex y st y is hollow set`
      style axiom is ever emitted); pass fixtures show gated actuals with
      evidence lowering cleanly.
    - Verify: `cargo test -p mizar-core`, `cargo test -p mizar-checker`.
    - Deps: 27; consume mizar-checker task 43's built-in/base-shape
      inhabitation table and task 20 gate surface. Refs: spec 07 §7.8,
      17 §17.3.4, 18 §18.10.2; template_encoding_audit.md F2.
    - Completed by task 28: `TemplateTypeParameterInhabitationSeed` lowers
      checker-supplied witness binders to schema-context `∃x. is_T(x)`
      assumptions. `TemplateTypeActualGateSeed` preserves checker
      existential-gate status plus registration, base-evidence, guard-fact,
      and diagnostic backrefs. Non-satisfied gates emit only core diagnostics;
      they do not create actual-side existential axioms or proof obligations.
      Rust fixtures cover accepted registration/base/fact evidence,
      missing-existential rejection for an actual, and invalid gate payloads.
      No `doc/spec`, existing `.miz`, expectation, traceability metadata,
      source-derived runner, or fake checker payload was changed.

29. **Scheme-actual signature compatibility, guard obligations, and functor-actual validation (F4, F6, F8).** [x]
    - Implement the §18.10.4/§18.9 rules for `defpred`/`deffunc` actuals:
      contravariant domain / covariant codomain widening checks; functor
      guards are proof obligations discharged at instantiation, never
      asserted as axioms (no `deffunc shrink(x be Nat) -> Integer` false
      axiom). Implement the §18.10.3 rule for schemes applied inside
      template bodies with the enclosing template's parameters as actuals
      (F6). Reject partial (unpromoted) algorithm actuals for `func(...)`
      parameters — only `deffunc`, template functors, and promoted
      `terminating` algorithms denote FOL function symbols (F8).
    - Acceptance: `fail_template_func_actual_result_widening_001`'s
      rejection is derivable; guard obligations appear as obligation seeds
      (task 18 surface), not asserted axioms; a partial-algorithm actual is
      rejected with a stable diagnostic; nested scheme application uses the
      enclosing parameters soundly per the substitution-lemma
      reconstruction.
    - Completed by task 29: `TemplateSchemeActualSeed` / `TemplateSchemeActual`
      preserve checker-owned scheme-actual rows for type, predicate, and
      functor parameters. Predicate/functor rows keep directional widening
      evidence (schema domain to actual parameter, actual result to schema
      codomain for functors), accepted functor rows emit `Skipped`
      checker-initial guard seeds as traceability instead of axioms or active
      VCs, partial/void/unsupported actuals are diagnostic-only, and enclosing
      template parameters preserve substitution-composition metadata without
      creating fresh symbols or source-derived closure expansions. Source
      extraction and active corpus execution remain external/deferred.
    - Verify: `cargo test -p mizar-core`, `cargo test -p mizar-vc` (seed
      handoff), `cargo test -p mizar-test`.
    - Deps: 27; obligation seeds flow through task 18. Refs: spec 18
      §18.9/§18.10.3/§18.10.4/§18.8.4; template_encoding_audit.md F4, F6,
      F8.

30. **Sethood plumbing for type parameters (F5).** [x]
    - Key Fraenkel-comprehension gating inside template bodies to
      bound-inherited or constraint-supplied sethood per the §18.10.2
      sethood paragraph: a bare type parameter carries no sethood, so a
      comprehension ranging over it is rejected unless the bound or an
      explicit constraint supplies sethood evidence.
    - Acceptance: explicit payload fixtures derive the same rejection as
      `fail_template_fraenkel_over_type_param_001` (no Russell-style
      comprehension over `para[set]`), preserve bound-inherited and
      constraint-supplied sethood in generated Fraenkel origins, keep ordinary
      non-template Fraenkel evidence unchanged, and fail closed for malformed
      or duplicate cross-reference payloads. Source-derived extraction and
      active corpus execution remain external/deferred.
    - Verify: `cargo test -p mizar-core`, `cargo test -p mizar-checker`.
    - Deps: 28; consume mizar-checker task 43's parameterized sethood form
      (SSA-013). Refs: spec 13 §13.4.2, 18 §18.10.2;
      template_encoding_audit.md F5.

31. **Exact source-derived contradiction theorem lowering.** [x]
    - With mizar-test Tasks 266 and 268 complete, consume only their checker-owned
      theorem owner, checked contradiction formula, proof-status/skeleton, and
      explicit terminal-goal payload using the exact mapping selected by Task
      267. Produce source-derived `CoreIr` and its theorem-obligation data with
      complete source/provenance identity; pair it with the prepared
      mizar-test Task-10 type-elaboration snapshot consumer.
    - Task 268 provides the required explicit checker proof/status/terminal
      tables and is no longer a dependency gap. This task is now executable;
      it must still validate rather than reconstruct that payload.
    - The selected mapping is one public structurally `Valid` theorem item,
      one `False`, one `PendingAutomaticProof`, one direct terminal, and one
      Active `TheoremProof` seed at `proof/0`. Implement it through the narrow
      transactional exact adapter and its complete pre/postcondition without
      relaxing generic checker-owned provenance.
    - Acceptance: deterministic item/formula/proof/obligation identity and
      fail-closed missing/duplicate/reordered/mismatched payload tests; no core
      raw-syntax inspection, synthesized proof status/terminal goal, theorem
      acceptance/discharge, broader formula/proof support, CFG/VC generation,
      or expectation rebaseline.
    - Encoder tests cover non-ASCII FQN byte length, empty and populated
      structural paths, decimal/no-leading-zero spelling, and Node-vs-Role
      rejection for S/T. Adapter tests inject failures at preflight, generic
      lowering, exact enrichment, and postvalidation and assert `Err` with no
      partial `CoreIr` or source map at every phase.
    - Deps: mizar-test Tasks 266-268. Specs: 14-16; architecture 06.
    - Complete: `lower_exact_task180_handoff` accepts only the complete exact
      checker bundle, uses a private draft and the existing generic lowering
      stages, enriches and exact-validates provenance transactionally, and
      returns no partial output on any typed failure. The existing active
      contradiction case now performs a deterministic rerun and verify-only
      full-byte comparison against its committed CoreIr baseline. No `.miz`,
      pass/fail intent, theorem acceptance/discharge, broader Core/CFG/VC
      family, or Steps 6/7 status changed.

32. **Remaining source-derived `CoreIr` and `ControlFlowIr` task
    decomposition.** [x]
    - Checker Task 247 is complete. Consume its accepted canonical graph in
      [checker payload_family_decomposition.md](../../mizar-checker/en/payload_family_decomposition.md)
      and perform a docs/traceability-only inventory of
      every remaining declaration/definition, attribute/type, term/formula,
      non-Task-180 proof, registration/activation/trace/overload, algorithm,
      hidden-local/contract, and `ControlFlowIr` source family. Give each one a
      bounded checker-to-core producer/lowering task, prepared mizar-test
      snapshot consumer, dependency, and explicit forbidden scope.
    - Reconcile CORE-AUDIT-G001/G002/G005. Do not create synthetic `CoreIr` or
      CFGs, infer source payloads inside core, implement behavior, change
      fixtures/expectations/trace status, or promote coverage. Deps: checker
      Task 247. This task is now dependency-authorized; checker Tasks 248-264
      and 269-279
      do not need to be implemented first, but every blocked gate and forbidden
      boundary in the accepted graph must be preserved.

    - Complete: [source_family_decomposition.md](./source_family_decomposition.md)
      assigns Core 33-53, five prepared Task-10 consumers, exact gate and
      call/substitution boundaries, and one-logical-task/one-commit exits.
      Deferred trace rows change ownership wording only; no source, fixture,
      expectation, status, test list, runner, or coverage credit changes.

33P. **C4C8 Core-context documentation prerequisite.** [x]
    - The paired [task contract](../../task_contracts/en/CORE-SOURCE-CONTEXT-33P.md)
      records the user-selected zero-semantic direction: Core 33 owns the
      future authenticated item/graph association and fresh Core-variable
      allocation through a reserved standalone immutable seam. It freezes no
      API, destination, allocator mapping, semantic route, test/trace credit,
      or Task 277B credit.
33C4C8. **C4C8 Core capture-context association.** [x]
    - The paired [task contract](../../task_contracts/en/CORE-FRAENKEL-CAPTURE-CONTEXT-33C4C8.md)
      freezes the adopted zero-semantic implementation. Task33C is the sole
      checker capability; Core 33 owns the exact owner-item association and
      fresh `x,y` Core variables in authenticated capture order. It creates no
      Core35 semantics, parameters/arguments, `GeneratedOrigin`, active route,
      coverage credit, or Task277B readiness.
33LB. **Standalone source local-binder context prerequisite.** [x]
    - The paired [task contract](../../task_contracts/en/CORE-SOURCE-LOCAL-BINDER-CONTEXT-33LB.md)
      freezes the user-adopted zero-semantic seam. Core consumes a complete
      checker `BindingEnv`, preserves exact binding/context identity order, and
      owns fresh `CoreVarId` allocation plus the immutable association.
    - Completed: replaced the reserve runner's numeric `BindingId`/`CoreVarId`
      reinterpretation and exercised Checker-248 Profile A without changing any
      source, expectation, trace, active route, or coverage state. General Core
      33 item ownership and `MT10-CIR-TE` remain open.
33I259. **Task259 predicate item context prerequisite.** [x]
    - Completed the frozen [task contract](../../task_contracts/en/CORE-SOURCE-PREDICATE-ITEM-CONTEXT-33I259.md):
      consume complete 33LB, Task-248 Profile-B, and active Task-259 handoffs;
      follow the exact context link to one containing source item and join the
      retained whole predicate `SymbolId` to one existing Core item.
    - Multi-definition blocks, Task-260+ families, Core 34/35/36 semantics,
      snapshots, diagnostics, trace/coverage credit, and Task277B deferred.
33I260. **Task260 functor item context prerequisite.** [x]
    - [Task contract](../../task_contracts/en/CORE-SOURCE-FUNCTOR-ITEM-CONTEXT-33I260.md)
      implementation, verification, and exact task-only commit `f8e9fc21` are complete.
    - Task-260-specific two-row Core association remains zero-semantic/zero-credit;
      production installation, active `MT10-CIR-TE`, Core 34--36 semantics,
      diagnostics, coverage, and Task277B readiness remain deferred.
33I261. **Task261 attribute item context prerequisite.** [x]
    - [Task contract](../../task_contracts/en/CORE-SOURCE-ATTRIBUTE-ITEM-CONTEXT-33I261.md)
      implementation and verification are complete; final reviews have no
      findings; committed in `4c6ecafc2a9bee7a4eb6e3f27336733fc672bd57`.
    - Core owns one exact typed `SourceAttributeDefinitionId` association row for
      the ordinary public attribute item, with zero semantic/execution/coverage
      credit. Production installation, generic API/slot/installer, Core 34--36,
      `GeneratedOrigin`, active `MT10-CIR-TE`, diagnostics, and Task277B readiness
      remain deferred/not-ready.
33I262. **Task262 mode item context prerequisite.** [x]
    - The frozen [task contract](../../task_contracts/en/CORE-SOURCE-MODE-ITEM-CONTEXT-33I262.md)
      is implemented and verified; final reviews have no findings after
      documentation repairs and the task-only commit is `5c048838`. It consumes
      complete 33LB, exact Task-248
      Profile-B context, and the active Task-262 mode-definition handoff; the
      exact context link and whole `SymbolId` admit one public Core `Mode` item
      and one typed source-ordered association row.
    - This remains zero semantic/execution/coverage credit with no checker-doc
      change, production route/installer, `.miz`, expectation, trace, metadata,
      diagnostic, or `MT10-CIR-TE` change. Task-259--261 are protected
      precedents, not inputs; Core 34--36 and Task277B remain deferred/not-ready.
33I263. **Task263 structure item context prerequisite.** [x]
    - The [task contract](../../task_contracts/en/CORE-SOURCE-STRUCTURE-ITEM-CONTEXT-33I263.md)
      is complete on its task-only commit: all reviews and verification pass,
      with hard gates `9/9` and valid quality `98/100`. It consumes only a
      prepared Core context and the active
      exact Task-263 handoff, admitting two public Core `Structure` items and
      two typed source-ordered association rows.
    - The user-selected direct inheritance materializes exactly one local
      Derived-to-Base item dependency. Task-248/33LB, member/view/constructor/
      coherence semantics, production installation, coverage, `MT10-CIR-TE`,
      and Task277B readiness remain absent or deferred.
33I264. **Task264 same-source carrier item context prerequisite.** [x]
    - The paired [task contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-CARRIER-ITEM-CONTEXT-33I264.md)
      is implemented and verified. A prepared one-item Core context and the
      committed Task264 checker handoff join only the retained whole
      `Task264Carrier` symbol to one public valid Core `Structure` item and
      retain one private scalar item association after complete postvalidation.
    - Exactly two private Task264 Core probes pass. No shell/member item,
      selector alias, dependency, semantics, installation, trace, or coverage
      credit was added. Task34I264 has since authenticated the property
      selector/type edge and IR264 supplies its authenticated owner value;
      Core36 remains blocked on Core35 and body/correctness inputs.
34I264. **Task264 selector/member-type authentication prerequisite.** [x]
    - The paired [task contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-SELECTOR-TYPE-CONTEXT-34I264.md)
      is implemented and verified. It retains the complete Task33I264 carrier
      context and exact Task249PI source-type handoff, then derives the sole
      checker-authenticated `marker` property/return-member association after
      full replay validation. It does not join `carrier` field to member 0
      because no lower authenticated edge exists.
    - This is zero-credit authentication only. No selector/member item,
      Core type/fact/term/formula/`CoreDefinition` row/body, or production route
      was added. IR264 now supplies the owner value; Core35/36 remain separate.
34D264. **Task264 domain/return type input prerequisite.** [x]
    - The completed [Task34D264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-DOMAIN-RETURN-TYPE-34D264.md)
      extends the complete Task34I264 capability with one private immutable
      parameter-binding/application/root/carrier-item domain association. It
      retains the existing property return member/root association and does
      not invent normalized types or guards.
    - This is the Core34 owner for domain/return type identity. Core35 remains
      term/formula lowering, and Core36 definition/correctness stays deferred.
33P264. **Task264 parameter Core context prerequisite.** [x]
    - [x] Freeze the exact complete selector-context plus source-context inputs,
      Task33LB reuse, association `0/0/0`, public API/debug/default-deny order,
      two-test scope, and zero-credit boundary in the paired
      [Task33P264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-PARAMETER-CONTEXT-33P264.md).
    - [x] Complete independent pre-source specification/API and bilingual/
      boundary reviews with no blocking finding.
    - [x] Implement only the frozen association and two existing-leaf private
      Task264 tests; keep Core35/36, `it`, semantics, routes, and protected
      artifacts deferred.
    - [x] Complete post-source reviews and hard gates with no remaining finding,
      `9/9` PASS, and valid uncapped `100/100`.
    - [x] Prepare the exact task-only commit; record clean postcommit proof and
      fresh next-prerequisite inventory in the operational handoff rather than
      the self-referential task commit.
35E264. **Task264 equals selector seed-input prerequisite.** [x]
    - [x] Freeze the complete Task33P264 + Task264D inputs, IR264 property
      owner, exact ordered `Var(0)`/`Select(field, seed0)` graph, provenance,
      private API, two-test scope, and zero-credit boundary in the paired
      [Task35E264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-EQUALS-SELECTOR-SEEDS-35E264.md).
    - [x] Complete independent pre-source specification/API and bilingual/
      boundary reviews with no blocking finding.
    - [x] Implement only the frozen two-seed handoff and private tests. Do not
      call generic lowering, substitute carrier item ownership, or publish
      `CoreTermId`, means `it`, Core36, routes, or coverage.
    - [x] Complete post-source reviews and hard gates, and prepare the exact
      task-only commit. Record clean postcommit proof and fresh owner-aware-
      lowering inventory in the operational handoff.
35L264. **Task264 equals selector term lowering.** [x]
    - [x] Freeze the complete Task35E264 input, delegated IR264 owner, exact
      local two-term table, seed/term/root association, term-only source map,
      two-test scope, and unattached zero-credit boundary in the paired
      [Task35L264 contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-EQUALS-SELECTOR-LOWERING-35L264.md).
    - [x] Complete independent pre-source specification/API and bilingual/
      boundary reviews with no blocking finding.
    - [x] Implement only the specialized pure-term lowerer and two private
      tests. Do not modify generic owner semantics, substitute carrier item
      ownership, install CoreIr, attach Core36, or add active route/coverage.
    - [x] Complete post-source reviews and hard gates and prepare the exact
      task-only commit. Clean postcommit proof belongs to the operational
      handoff; the user-directed checker CI repair precedes any Core36 work.
IR264. **Authenticated structure-property definition owner.** [x]
    - The paired [task contract](../../task_contracts/en/CORE-STRUCTURE-PROPERTY-DEFINITION-OWNER-IR264.md)
      is implemented, verified, and independently reviewed with hard gates
      `9/9` and valid uncapped quality `100/100`. Private-field `CoreDefinitionOwner`
      preserves ordinary item owners and lets only the Task34I264 handoff mint
      the exact source/module/carrier/`marker` property form.
    - CoreIR validates structure/status/symbol/environment/alias invariants and
      preserves legacy item debug bytes. This is zero-credit owner compatibility:
      no property item, field owner, definition row/body, semantics, route, or
      coverage is added; Core35/36 remain deferred.
36P264. **Task264 Core owner disposition.** [x]
    - The frozen [task contract](../../task_contracts/en/CORE-SOURCE-PROPERTY-IMPLEMENTATION-OWNER-36P264.md)
      records that the context-only property-implementation shell has no
      symbol/definition identity and therefore cannot own a Core-33 item.
      Target-selector aliasing, a speculative item kind, and carrier identity
      reconstruction are forbidden.
    - Committed Task264C now supplies Task264's same-source carrier/member
      identities and Task33I264 owns the carrier/Core association. Task263's
      different-source context is not an input. Task264 remains a Core-36
      definition-lowering input only after applicable Core35 inputs and a
      reviewed property body/correctness seed exist. Task34I264 and IR264 now
      provide the authenticated selector/type edge and definition-owner value.
      No shell item or unreviewed semantic change is authorized.
33. **Source-derived Core context, items, binders, and source maps.** [ ]
    - The [P20 contract](../../task_contracts/en/CORE-SOURCE-BASELINE-33.md)
      owns the production predicate identity-shell baseline and retained binder
      context. General Core33 and other source families remain open.
    - Consume checker 248 through `MT10-CIR-TE`; no type/proof/algorithm body.
      For C4C8, checker 248 remains insufficient; Task 33C4C8 owns only the
      separately authorized capture-context prerequisite. The general Core-33
      source family remains open.
34. **Source-derived type, attribute, evidence, coercion, and view lowering.** [ ]
    - Consume checker 249-251 and Core 33 through `MT10-CIR-TE`; reusable
      conversion only, while source `reconsider` remains Core 37.
35. **Source-derived term and formula lowering.** [ ]
    - Consume checker 252-257 and Core 33-34 through `MT10-CIR-TE`; no truth,
      proof closure, implicit evidence/view, or algorithm `Pick`.
36. **Source-derived definition lowering.** [ ]
    - Consume checker 259-264 and Core 33-35 through `MT10-CIR-AS`; correctness
      remains an obligation reference, never an accepted proof.
37. **Source-derived statement, proof-local, `reconsider`, and non-Task-180
    proof lowering.** [ ]
    - Consume checker 258/269-272, parser 47, and Core 33-35/34 conversion API
      through `MT10-CIR-FS`; no search, acceptance, discharge, or premise fact.
38. **Source-derived direct template, overload, and redefinition lowering.** [ ]
    - Consume checker 277-279 through `MT10-CIR-AS`; missing scheme/theorem
      roles remain outside this task under Core 41/Gate S1.
39. **Source-derived pending registration intake.** [ ]
    - Consume checker 273 through `MT10-CIR-AS`; no accepted status, activation,
      trace, artifact, `VcId`, or discharge.
40. **Accepted registration activation and cluster/reduction traces.** [blocked]
    - Reserved for checker 274-276 and `MT10-CIR-AS`; Gate A1 and MC-G004 must
      first name the accepted status producer/schema/authentication/tests.
41. **Missing scheme/theorem-role-dependent Core slices.** [blocked]
    - Reserved under Gate S1 until canonical parser/syntax/resolver ownership
      names the roles; checker 277/Core 38 do not synthesize them.
42. **Algorithm header, locals, assignment, and `Pick` CoreIr.** [~]
43. **Algorithm structured conditional, while, and jump CoreIr.** [~]
44. **Range and collection loop CoreIr.** [~]
    - [P10 bounded source shell](../../task_contracts/en/P10-CORE-FOR-SHELL.md).
45. **Match pattern, capture, and exhaustiveness CoreIr.** [ ]
46. **Algorithm contract, call-request, recursion, and termination metadata.** [~]
47. **Snapshot and claim CoreIr.** [~] — bounded void-claim profile implemented; broader captured state deferred.
    - Tasks 42-47 are separate Chapter-20 joint vertical tasks from mizar-test
      AST extraction through syntax-free checker projection and Core lowering,
      each paired with `MT10-CIR-ALG`. Actual call/result substitution, VCs,
      promotion, MVM, extraction, and guessed parser/resolver identities are
      forbidden.
48. **Basic source-derived ControlFlowIr.** [~]
    - [P5: cycle-safe CFG use collection](../../task_contracts/en/P5-CORE-CFG-CYCLE-USES.md).
    - [P8: conditional and bare-failure shells](../../task_contracts/en/P8-CORE-IF-FAIL.md) — bounded source If/Fail, signed normal joins and internal return-or-fail checking; broader Tasks 43/48/53 remain partial.
49. **Range and collection-loop CFG attachment.** [ ]
50. **Match CFG attachment.** [ ]
51. **Snapshot and claim flow state.** [~] — bounded empty-interface claim CFG and flat snapshot capture implemented; nested snapshots and claim links deferred.
52. **Contract, call, ghost, and termination CFG attachment.** [~]
53. **Complete source-derived flow diagnostics.** [~]
    - [Step 5C.14](../../task_contracts/en/STEP5C14-ALGORITHM-SEMANTICS.md) owns bounded header/local/typed-assignment/assert/return/break lowering, static break/ghost/immutable-write observations, and contract placement; the complete families and CFG snapshot baseline remain deferred.
    - Tasks 48-53 are separate phase-10 tasks paired with `MT10-CFG-PV`.
      Task 48 adds `SnapshotKind::ControlFlowIr` only with its first real
      baseline. Concrete substitution/VCs, public-code invention, proof/artifact
      status, MVM, extraction, and empty infrastructure commits are forbidden.
    - Exact dependencies, payloads, corruption matrices, consumers, and exit
      boundaries for Tasks 33-54 are canonical in
      [source_family_decomposition.md](./source_family_decomposition.md).
    - [ ] Task 54 constructs definitional-algorithm defining equations:
      [ALGDEF-CORE54-DEFINING-EQUATIONS](../../task_contracts/en/ALGDEF-CORE54-DEFINING-EQUATIONS.md).
      Task 48 owns return-or-fail exhaustiveness; Task 53 owns forbidden
      failure placement and ghost reports. Task 46 owns contract self-reference.

55. **[Source registration formula payloads](../../task_contracts/en/CORE-SOURCE-REGISTRATION-FORMULA-PAYLOADS.md).** [x]
56. **[Source theorem formula payloads](../../task_contracts/en/CORE-SOURCE-THEOREM-FORMULA-PAYLOADS.md).** [x] — Bounded local content; full VC/context identity remains open.

57. **[Source theorem Core semantic payload](../../task_contracts/en/CORE-SOURCE-THEOREM-SEMANTIC-PAYLOAD.md).** [x]
58. **[Source algorithm formula payloads](../../task_contracts/en/CORE-SOURCE-ALGORITHM-FORMULA-PAYLOADS.md).** [x]
59. **[Source algorithm Core semantic payload](../../task_contracts/en/CORE-SOURCE-ALGORITHM-SEMANTIC-PAYLOAD.md).** [x]

## Recommended Verification

Run after each task:

```text
cargo test -p mizar-core
cargo clippy -p mizar-core --all-targets -- -D warnings
```

For tasks that touch the checker boundary or the corpus, also run:

```text
cargo test -p mizar-checker
cargo test -p mizar-test
```

For the obligation-seed handoff and architecture-22 anchor inputs, also run:

```text
cargo test -p mizar-vc
```

Check the task off here once tests pass.

## Notes

- `CoreIr` is backend-neutral: no ATP encoding decisions, no parser trivia,
  no unresolved names, no surface-only details.
- Elaboration never runs proof search and never activates registrations;
  failed semantic sites remain explicit error nodes or skipped items.
- The binder library is soundness-relevant: the kernel independently
  re-checks substitutions, so keep the representation replayable and the
  invariants property-tested.
- Phase 10 lives here per internal 07; `mizar-vc` consumes `ControlFlowIr`
  and never mutates it.

## MVM R2 design follow-up

- [~] [MVM-R2-CORRESPONDENCE-DESIGN](../../task_contracts/en/MVM-R2-CORRESPONDENCE-DESIGN.md) — [Core body/call design](./mvm_correspondence.md) drafted; independent reviews and documentation lint pending. R2 implementation remains blocked.

## AST specification implementation follow-up

- [ ] [AST-LOWER](../../task_contracts/en/AST-LOWER.md).

## Performance follow-up

- [Performance roadmap](../../performance_optimization_roadmap.md): PERF-B06. Pending owner-contract freeze and dependency readiness; no completion credit.
- Declarative inference follow-up: PERF-D08/D09/D11 (consumer; B08 retrieval and Algorithm/reflection ownership unchanged). A08 baseline and D08 review precede candidate implementation.
- Persistent storage/retrieval follow-up: PERF-B08 (retrieval primitives; coordinate B06).

## Conditional definiens specification follow-up

- [ ] [DEF-OTHERWISE-REQUIRED](../../task_contracts/en/DEF-OTHERWISE-REQUIRED.md) — consumer of mandatory residual branch and existing guarded-definition contract; no new lowering track.
