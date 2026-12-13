# mizar-doc TODO

> [Current order](../../todo.md#ready-order) — S-DOC owns presentation. Retain compatible selection and naming from 16–17 only. Tasks 18–22 have no extraction authority. Execution moves to A1a/A-PACK.

- [ ] [EXEC-02](../../task_contracts/en/EXEC-02.md) / [EXEC-04](../../task_contracts/en/EXEC-04.md) — Coordinate shared executable semantics with tasks 16–22 (especially RuntimeIr 18 and backend decision 21); no mandatory common concrete IR or native prerequisite for MVM.

> Canonical language: English. Japanese companion: [../ja/todo.md](../ja/todo.md).

## Status Legend

- [ ] not started
- [~] in progress
- [x] done

## Module Implementation

Module specs are fixed in paired spec tasks before implementation. The first
published-input reader is owned by [artifact_reader.md](./artifact_reader.md); [doc_build.md](./doc_build.md) owns raw export indexing, optional published module-summary inputs and stored label-owner candidate queries. Full build/index and other module specs remain pending.
Per [internal 07](../../internal/en/07.crate_module_layout.md) this crate owns
both documentation rendering **and** extraction (earlier phase-16 drafts named
a separate `mizar-extract`, but architecture/internal docs now use the
`mizar-doc` module names); the
crate refines architecture 13 and internal 05.

| Module | Spec | Source | Status |
|---|---|---|---|
| artifact_reader | `artifact_reader.md` (task 2) | `src/artifact_reader.rs` | [x] |
| doc_build | `doc_build.md` (task 4) | `src/doc_build.rs` | [~] |
| comments | [comments.md](./comments.md) (adopted attachment/parsing definitions) | `src/comments.rs` | [x] |
| links | [links.md](./links.md) (adopted resolver handoff) | `src/links.rs` | [~] |
| math | [math.md](./math.md) (bounded opaque-client runtime adopted) | `src/math.rs` | [~] |
| render | [render.md](./render.md) (bounded handoffs/compositions adopted) | `src/render.rs` | [~] |
| extract_select | `extract_select.md` (task 16) | `src/extract_select.rs` | [ ] |
| runtime_ir | `runtime_ir.md` (task 18) | `src/runtime_ir.rs` | [ ] |
| extract_backend | `extract_backend.md` (task 21) | `src/extract_backend.rs` | [ ] |
| publisher | `publisher.md` (task 23) | `src/publisher.rs` | [ ] |

`mizar-doc` implements pipeline phase 16: verified artifacts and doc comments
in, rendered documentation, search indexes, and extracted runtime code out.
Phase 16 is a consumer phase: it reads published artifacts and never re-runs
semantic analysis, never influences proof validity, and its outputs can be
deleted and regenerated freely. Documentation may degrade gracefully on
presentation errors; extraction must instead reject unsupported runtime
constructs.

Dependency order: `artifact_reader` → `doc_build` → `comments` → `links` /
`math` → `render` (documentation strand), then `extract_select` →
`runtime_ir` → `extract_backend` (extraction strand) → `publisher`.

Each task below is deliberately small — one module spec, or one behavior slice
of one module — so that a single task can be implemented, tested, and
committed autonomously without holding the rest of the crate in flight.

## Crate Prerequisites

The crate depends on `mizar-session`, `mizar-artifact` (schemas/readers) and
`mizar-lexer` for optional native lexical input. Real end-to-end inputs need phase-15 emission
(`mizar-artifact` task 17); until then, fixture artifacts drive development.
Architecture: [13.documentation_and_extraction.md](../../architecture/en/13.documentation_and_extraction.md);
internal: [05](../../internal/en/05.documentation_extraction.md).

## Resolved And Open Decisions

- **Extraction lives in this crate: resolved by internal 07.** Earlier
  phase-16 drafts named `mizar-extract`; internal 07 consolidates rendering
  and extraction here, and architecture/internal docs now use `mizar-doc`
  module names. If extraction grows large, a split decision will be raised and
  registered at the top level then.
- **Doc-comment source: artifact projection approved.** [Q1](./comments.md#owner-q-decisions) selects emission-time projection; the implemented route supplies Doc7 attachment inputs. Task34 stays optional raw lexical input, without comment fallback.
- **First extraction target: open, resolved by task 21.** One target
  backend first, then generalize (architecture 13 adopted approach); choose
  the first target language and record the decision in
  `extract_backend.md`.

## Ordered Task List

Keep `cargo test -p mizar-doc` green after each task (see
[Recommended Verification](#recommended-verification)).

### Inputs

Tasks 1–3 form [DOC-PUBLISHED-ARTIFACT-READER](../../task_contracts/en/DOC-PUBLISHED-ARTIFACT-READER.md), with the reader contract reviewed before crate implementation.

1. **Crate scaffold and lint-policy guard.** [x]
   - Add the `mizar-doc` workspace member depending on `mizar-session` and
     `mizar-artifact`; add `tests/lint_policy.rs` mirroring the
     `mizar-frontend` guard.
   - Tests: lint-policy guard passes; workspace builds.
   - Deps: `mizar-artifact` task 11. Spec: architecture 13.

2. **Spec: `artifact_reader.md`.** [x]
   - Write the artifact-reader spec (English and Japanese, no code):
     validating reads of `VerifiedArtifact`s and manifests, schema
     compatibility handling, and the documentation-input projection
     (internal 05 "Artifact Documentation Reader").
   - Deps: 1. Spec: [internal 05](../../internal/en/05.documentation_extraction.md).

3. **Artifact reader.** [x]
   - Implement validating artifact/manifest reads with schema-version
     checks; fixture artifacts for tests.
   - Tests: valid/invalid artifact fixtures; incompatible versions fail
     cleanly with diagnostics.
   - Deps: 2. Spec: `artifact_reader.md`.

4. **Spec: `doc_build.md`.** [~]
   - [Definition proposal](../../task_contracts/en/DOC4-DOC-BUILD-PHASE16-DEFINITION.md) is approved with Q1–Q3 option ①; Q4 remains with Doc6.
   - Write the documentation build-plan spec (English and Japanese, no
     code): phase-16 requests, build planning over packages, the
     documentation index, determinism rules, and the consumer-phase rule.
   - Deps: 2. Spec: architecture 13 "Documentation Build Plan",
     [internal 05](../../internal/en/05.documentation_extraction.md).

5. **Documentation build planning and index.** [~]
   - [Bounded planning/index](../../task_contracts/en/DOC5-DOC-BUILD-PLANNING-INDEX.md) over selected published inputs and snapshot binding is implemented; broader Doc4/5 integration remains open.
   - Implement build planning and the documentation index over reader
     output.
   - Tests: plan fixtures over multi-package inputs; deterministic index
     ordering.
   - Deps: 3, 4. Spec: `doc_build.md`.

### Documentation strand

6. **Spec: `comments.md`.** [x]
   - [DOC6-COMMENTS-DEFINITION](../../task_contracts/en/DOC6-COMMENTS-DEFINITION.md): paired residual definitions completed; Q1–Q8 approved. Parsing and diagnostic adoption follow in Doc8.
   - Write the doc-comment spec (English and Japanese, no code):
     attachment targets, Markdown surface, diagnostics policy (degrade
     gracefully), and owner Q-decisions including the preserved doc-comment-source choice.
   - Deps: 4. Spec: architecture 13 "Step 2",
     [24.documentation_generation.md](../../../spec/en/24.documentation_generation.md).

7. **Doc-comment attachment.** [x]
   - [DOC7-COMMENT-ATTACHMENT](../../task_contracts/en/DOC7-COMMENT-ATTACHMENT.md): validated Q1 inputs, approved Q5/Q6 association and shared Documentation diagnostics; [consumer boundary](./comments.md#handoff-boundary).
   - Tests: attachment fixtures per item kind; unattached comments
     diagnosed, not dropped silently.
   - Deps: 5, 6. Spec: `comments.md`.

8. **Markdown parsing.** [x]
   - [DOC8-PARSING-CONFORMANCE](../../task_contracts/en/DOC8-PARSING-CONFORMANCE.md) implements pinned CommonMark/tag parsing over Doc7 attachments, retaining raw maps, graceful degradation and adopted presentation diagnostics.
   - Tests: pinned CommonMark conformance fixtures; malformed Markdown degrades without aborting
     the build.
   - Deps: 7. Spec: `comments.md`.

9. **Spec: `links.md`.** [x]
   - [Coherent adoption](../../task_contracts/en/DOC9-COHERENT-ADOPTION.md) fixes Doc9 Q1–Q10 ① and the Doc13 Q3 href interface in spec24.2; implemented handoffs are tracked in the [prerequisite gates](./link_prerequisites.md#ordered-readiness-gates-and-decisions).
   - Deps: 4. Spec: architecture 13 "Step 3"/"Documentation and Extraction
     Share Symbol Identity".

10. **Cross-reference resolution.** [x]
    - [DOC10-RESOLVER-INTEGRATION](../../task_contracts/en/DOC10-RESOLVER-INTEGRATION.md) integrates authenticated gates 1–4 for exact lookup, direct-by reversal and shared diagnostics from parser-neutral classified occurrences; rendering/publication and later gates remain open.
    - Resolve doc links against artifact symbol identity with deterministic
      unresolved-link diagnostics.
    - Tests: intra- and inter-package link fixtures; unresolved links
      diagnosed with positions.
    - Deps: 8, 9. Spec: `links.md`.

11. **Spec: `math.md`.** [~]
    - [Math-model definition proposal](../../task_contracts/en/DOC11-MATH-DEFINITION.md): bounded opaque-client Q6/Q7/Q12 portions are adopted; other owner choices remain unselected.
    - Write the math-rendering spec (English and Japanese, no code): LaTeX
      subset, formula rendering strategy, and determinism rules.
    - Deps: 4. Spec: architecture 13 "Step 3".

12. **Math rendering.** [~]
    - [Opaque-client prerequisites](../../task_contracts/en/DOC13-G4-OPAQUE-MATH-CLIENT-PREREQUISITES.md) implement only Doc8 math transport and local KaTeX execution; symbolic generation, annotations, numbering/references and remaining diagnostics stay open.
    - Implement deterministic LaTeX/formula rendering with graceful
      degradation.
    - Tests: formula fixtures; identical output across runs; malformed
      math degrades with diagnostics.
    - Deps: 8, 11. Spec: `math.md`.

13. **Spec: `render.md`.** [~]
    - [Auxiliary composition](../../task_contracts/en/DOC13-AUXILIARY-COMPOSITION.md): authenticated representable in-memory JSON only; owner gates remain.
    - [Reference encounter ordinals](../../task_contracts/en/DOC13-REFERENCE-ENCOUNTER-ORDINAL.md): authenticated traversal/results; auxiliary composition is separately bounded.
    - [Isolated search composition](../../task_contracts/en/DOC13-SEARCH-COMPOSITION.md) returns canonical in-memory JSON only; emission and coherent readiness remain gated.
    - [Render definition proposal](../../task_contracts/en/DOC13-RENDER-DEFINITION.md): bounded [fragment/Source/Modules expansion](./render.md) is implemented; remaining owner choices, full HTML/phase-16 rendering and coherent G4/G5 readiness stay gated.
    - [Prerequisite completion definitions](../../task_contracts/en/DOC13-PREREQUISITES-DEFINITION.md) have [bounded interface adoption](../../task_contracts/en/DOC13-PREREQUISITE-INTERFACE-ADOPTION.md); complete producers and coherent Doc13 readiness remain gated.
    - Write the rendering spec (English and Japanese, no code): static
      HTML site layout, search index format, and deterministic output
      rules.
    - Deps: 4. Spec: architecture 13 "Step 4",
      [24.documentation_generation.md](../../../spec/en/24.documentation_generation.md).

14. **HTML rendering.** [ ]
    - Emit the static site from the documentation index deterministically.
    - Tests: golden-file fixtures; byte-identical output across runs.
    - Deps: 10, 12, 13. Spec: `render.md`.

15. **Search index emission.** [ ]
    - Emit the search index alongside the site with canonical ordering.
    - Tests: index fixtures; deterministic ordering; entries trace to
      symbol identity.
    - Deps: 14. Spec: `render.md`.

### Extraction strand

16. **Spec: `extract_select.md`.** [ ]
    - Write the selection spec (English and Japanese, no code): the
      verified executable subset, selection rules, and rejection of
      unsupported runtime constructs (no graceful degradation here).
    - Deps: 2. Spec: architecture 13 "Step 1 (extraction)"/"Extraction
      Uses Verified Executable Subset".

17. **Extractable item selection.** [ ]
    - Implement selection over artifact metadata; unsupported constructs
      rejected with stable diagnostics.
    - Tests: selection fixtures; rejection cases per unsupported construct.
    - Deps: 3, 16. Spec: `extract_select.md`.

18. **Spec: `runtime_ir.md`.** [ ]
    - Write the `RuntimeIr` spec (English and Japanese, no code):
      target-neutral runtime representation, ghost/proof-only erasure
      rules, and traceability to source items and artifact hashes.
    - Deps: 16. Spec: architecture 13 "Step 2 (extraction)",
      [internal 05](../../internal/en/05.documentation_extraction.md).

19. **`RuntimeIr` construction.** [ ]
    - Build `RuntimeIr` from selected items.
    - Tests: construction fixtures; every node traceable to artifact
      hashes.
    - Deps: 17, 18. Spec: `runtime_ir.md`.

20. **Ghost and proof-only erasure.** [ ]
    - Erase ghost state and proof-only annotations; extracted code must
      contain neither.
    - Tests: erasure fixtures; ghost leakage fails the build.
    - Deps: 19. Spec: `runtime_ir.md` (erasure section).

21. **Spec: `extract_backend.md`.** [ ]
    - [Native strategy inputs](./extract_backend.md): comparison/refinement and measurement planning only; first-target selection remains open.
    - Write the target-backend spec (English and Japanese, no code):
      backend interface, determinism per `RuntimeIr` and target options,
      and the first-target decision.
    - Deps: 18. Spec: architecture 13 "Step 3 (extraction)".

22. **First target backend.** [ ]
    - Implement code emission for the chosen first target language.
    - Tests: golden-file fixtures; deterministic output; emitted code
      traces to source items.
    - Deps: 20, 21. Spec: `extract_backend.md`.

### Publication and follow-ups

23. **Spec: `publisher.md`, output publishing, and the phase-16 manifest.** [ ]
    - Write the publisher spec and implement atomic publication of docs,
      search indexes, extracted code, and the extraction manifest; outputs
      are deletable and regenerable without affecting proof validity.
    - Tests: interrupted publication leaves no mixed state; regeneration is
      byte-identical.
    - Deps: 15, 22. Spec: [internal 05](../../internal/en/05.documentation_extraction.md)
      "Output Publisher", architecture 13 "Step 4 (extraction)".

24. **Determinism suite.** [ ]
    - Property coverage that identical artifacts produce byte-identical
      sites, indexes, and extracted code.
    - Deps: 23. Spec: [20.test_strategy.md](../../architecture/en/20.test_strategy.md).

25. **Public-enum forward-compatibility policy.** [ ]
    - Apply the `mizar-frontend` task-25 procedure to each public enum.
    - Deps: 23. Spec: all module specs.

26. **Source/spec correspondence audit.** [ ]
    - Trace every public API and promised behavior in the module specs to
      implementation and tests; record gaps as follow-up tasks.
    - Deps: 25. Spec: all module specs and this TODO.

27. **Bilingual documentation sync audit.** [ ]
    - Compare each English canonical document under
      `doc/design/mizar-doc/en/` with its Japanese companion and
      synchronize content.
    - Deps: 26. Spec: repository documentation policy.

28. **Module-boundary refactor gate.** [ ]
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
    - Deps: 27. Spec: this TODO,
      [internal 07](../../internal/en/07.crate_module_layout.md), all module
      specs.

29. **Spec-coverage closure audit.** [ ]
    - After the module specs and implementation strands exist, compare
      `mizar-doc` behavior against spec chapters 20, 21, and 24 and
      [spec_coverage_audit.md](../../spec_coverage_audit.md). Confirm that
      documentation comments, cross references, formula rendering, HTML output,
      `@latex`, `@eval` presentation boundaries, extractable algorithm
      selection, `RuntimeIr`, ghost/proof erasure, target backends, and
      generated-output manifests are either covered by module specs/tests or
      explicitly deferred with owner links.
    - Deps: 28. Spec:
      [20.algorithm_and_verification.md](../../../spec/en/20.algorithm_and_verification.md),
      [21.source_code_annotation_and_atp.md](../../../spec/en/21.source_code_annotation_and_atp.md),
      [24.documentation_generation.md](../../../spec/en/24.documentation_generation.md),
      this TODO, and all `mizar-doc` module specs.

### Derived Input Prerequisite

30. **Published export metadata index.** [x]
    - [DOC-PUBLISHED-EXPORT-INDEX](../../task_contracts/en/DOC-PUBLISHED-EXPORT-INDEX.md); initial tasks4/5 subset, with full planning/index work remaining open.
    - Deps: 3. Tests: canonical raw metadata, full identity/duplicates, empty inputs and delegated refusal.

31. **Optional native Disk source content.** [x]
    - [DOC-NATIVE-DISK-SOURCE](../../task_contracts/en/DOC-NATIVE-DISK-SOURCE.md) fixes the reader's hash-checked text/maps prerequisite; deps 3 and existing Session native path/normalization/hash APIs. Full tasks4–7 remain open.

32. **Optional published module-summary index.** [x]
    - [DOC-PUBLISHED-MODULE-SUMMARIES](../../task_contracts/en/DOC-PUBLISHED-MODULE-SUMMARIES.md) exposes preserved label sidecars as a tasks4/5 input prerequisite; label association, full planning/rendering and Steps6–8 stay open.
    - Deps: 3 and existing hash-bound Artifact summary readers.

33. **Published label export candidates.** [x]
    - [DOC-PUBLISHED-LABEL-EXPORT-CANDIDATES](../../task_contracts/en/DOC-PUBLISHED-LABEL-EXPORT-CANDIDATES.md) fixes exact stored-record/owner-FQN queries; full planning/link resolution remains open.
    - Deps: 30, 32; no new producer or acceptance authority.

34. **Optional native lexical source.** [x]
    - [DOC-NATIVE-LEXICAL-SOURCE](../../task_contracts/en/DOC-NATIVE-LEXICAL-SOURCE.md); A tasks6/7 raw-input prerequisite; deps31 and existing Lexer preprocessing. Full attachment/rendering remains open.

### Audit review note (2026-07-06)

The July 2026 semantic, kernel-soundness, and template-encoding audits
([mizar-checker semantic_spec_audit.md](../../mizar-checker/en/semantic_spec_audit.md),
[mizar-kernel soundness_argument.md](../../mizar-kernel/en/soundness_argument.md),
[mizar-core template_encoding_audit.md](../../mizar-core/en/template_encoding_audit.md))
were reviewed against this crate's scope. No crate-owned task results: this
crate carries no semantic or proof authority, and every audit finding is
owned by the checker/kernel/vc/core/atp/proof/cache/artifact/test follow-up
tasks recorded in those TODOs and in the top-level roadmap. Integration
ordering for this crate is unchanged; consume the corrected contracts through
the owning producers when the paired tasks land.

## Recommended Verification

Run after each task:

```text
cargo test -p mizar-doc
cargo clippy -p mizar-doc --all-targets -- -D warnings
```

For tasks that touch artifact schemas, also run:

```text
cargo test -p mizar-artifact
```

Check the task off here once tests pass.

## Notes

- Phase 16 is a consumer phase: it never re-runs semantic analysis and is
  never a publication gate for proof validity.
- Documentation degrades gracefully on presentation errors; extraction
  rejects unsupported constructs instead.
- Ghost state and proof-only annotations must never appear in extracted
  runtime code; extracted code must be traceable to source items and
  artifact hashes.
- Outputs may be deleted and regenerated at any time; nothing downstream
  may treat them as authoritative.


## Performance follow-up

- [Performance roadmap](../../performance_optimization_roadmap.md): PERF-C06 (validated partial publication queries; presentation only).
