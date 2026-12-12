# Internal Design Specifications

> Implementation order across crates: [todo.md](./todo.md).
> Crate-wide autonomous development protocol:
> [autonomous_crate_development.md](./autonomous_crate_development.md).
> Outer-orchestrator dispatch form:
> [codex_dispatch_template.md](./codex_dispatch_template.md).
> Phase 4 planning handoff (implementation remains on hold):
> [spec_phase4_handoff.md](./spec_phase4_handoff.md); approved design: [spec_phase4_19a_decisions.md](./spec_phase4_19a_decisions.md).

This directory contains implementation-facing design documents. English
documents are canonical; Japanese companions are provided where a language-pair
directory exists. For language behavior, `doc/spec/en/` and executable `.miz`
tests remain authoritative. Design documents refine that authority into crate
boundaries, APIs, data structures, algorithms, and task plans.

The [formal 1.0 release criteria](release_criteria.md) define the owner-directed
release decision across the processor, mathematical library and independent
formalization projects. They do not replace the implementation ordering.

## Research strategy (non-normative)

The following English-canonical documents guide long-term research, not
language semantics, proof acceptance or task dispatch:

- [Grand design](grand_design.md) — mission, positioning and principles.
- [Hybrid reasoning strategy](reasoning_strategy.md) — proof search and evidence.
- [Mathematical library strategy](library_strategy.md) — foundations and extension.
- [Research roadmap](research_roadmap.md) — hypotheses, evaluation and milestones.
- [Independent SAT evidence](sat_evaluation.md) — SAT-EVAL comparison and SAT-CHECK acceptance tests.
- [Japanese reference](strategy_ja.md).

## 1. Architecture Specifications (`architecture/`)

Cross-cutting design documents that span crates or compiler subsystems. They
define subsystem boundaries, protocols, artifact contracts, scheduling rules,
and design decisions that cannot be owned by one module.

```text
doc/design/architecture/<language>/<topic>.md
```

Typical topics include:

- pipeline phases and source/frontend boundaries
- IR layering, module/symbol/type resolution, and elaboration
- ATP, kernel, proof evidence, cache, artifact, and build protocols
- diagnostics, LSP, documentation extraction, scheduling, and failure semantics

See [architecture/README.md](./architecture/README.md) and
[architecture/en/README.md](./architecture/en/README.md) for the index and
template.

## 2. Internal Design Specifications (`internal/`)

Subsystem implementation designs that refine architecture specifications into
compiler services, APIs, data structures, and execution contracts.

```text
doc/design/internal/<language>/<topic>.md
```

Typical topics include:

- compiler driver and pipeline scheduler
- artifact store, cache keys, and manifest transactions
- diagnostics model and LSP bridge
- ATP portfolio and kernel check integration
- documentation extraction
- crate/module ownership layout

See [internal/README.md](./internal/README.md) and
[internal/en/README.md](./internal/en/README.md) for the index and template.

## 3. Crate Design Specifications (`<crate-name>/`)

Crate design documents describe crate responsibilities, APIs, data structures,
algorithms, task order, and implementation boundaries. They are derived from
`doc/spec/en/`, executable tests, architecture docs, and internal subsystem
docs; they are not independent language authority.

```text
doc/design/<crate-name>/<language>/<topic>.md  relates to  crates/<crate-name>/src/...
```

Every crate root listed below has at least an English TODO. Some completed or
active crates also have root README files, module specs, crate plans, audit
notes, and exit reports. English documents are canonical and Japanese documents
are companions when both are present.

### Active Workspace Crates

- [mizar-session](./mizar-session/README.md) - source identity, source maps,
  build snapshots, source loading, and snapshot retention; current milestone
  complete.
- [mizar-lexer](./mizar-lexer/README.md) - raw lexical scanning, lexeme runs,
  scope skeletons, lexical environments, and token disambiguation boundaries;
  current milestone complete.
- [mizar-syntax](./mizar-syntax/README.md) - rowan-backed `SurfaceAst`, syntax
  trivia, recovery vocabulary, typed views, and current parser-facing syntax
  vocabulary; current milestone complete with parser Tasks 48/46 post-exit
  vocabulary increments and only deferred rustdoc summaries remaining.
- [mizar-parser](./mizar-parser/README.md) - grammar implementation, Pratt
  parsing, syntax recovery, and parse-only corpus execution; grammar coverage
  and parser-owned hardening are implemented through Tasks 1-48. Task 46 closes
  concrete operator-declaration syntax after its frontend trigger was found
  already satisfied; the historical post-Task-46 milestone passed all nine hard
  gates with a fresh independent read-only score of 99/100. The later bounded
  `PARSER-RECOVERY-B1B1P-P1` fallback-recovery prerequisite is implemented
  with independent test/implementation reviews reporting no findings. One nonblocking
  human-owned wording gap remains; the known overbroad frontend string-position
  heuristic is external to parser scope.
- [mizar-frontend](./mizar-frontend/README.md) - source loading and phase 1-3
  orchestration across session, lexer, syntax, and parser services; the paired
  `PARSER-RECOVERY-B1B1P-P1-FE` real-consumer regression is complete without
  frontend production or cache-version changes.
- [mizar-test](./mizar-test/README.md) - corpus layout, expectation sidecars,
  staged model, traceability, snapshots, and harness behavior; implementation
  exists and the TODO tracks formal gap-closing work.
- [mizar-build](./mizar-build/en/todo.md) - workspace planning and scheduling;
  scheduler milestone complete; real SourceLoad/Frontend edit/rebuild
  comparison is next,
  with cache-producer and later-phase equivalence still integration gaps.
- [mizar-lsp](./mizar-lsp/en/todo.md) - editor-facing range mapping and future
  server, snapshot, diagnostics, metadata, navigation, code-action, and
  explanation features; range conversion exists and the broader design remains
  planned.
- [mizar-resolve](./mizar-resolve/en/todo.md) - module graph, namespaces,
  symbols, labels, signatures, and resolver diagnostics; bounded semantic,
  parsed-import and theorem/variable-scope producers are implemented, while
  full ModuleResolver publication remains an integration gap.
- [mizar-checker](./mizar-checker/en/todo.md) - type checking,
  cluster/registration resolution, and overload resolution; current
  explicit-payload semantic milestone complete.
- [mizar-core](./mizar-core/en/todo.md) - elaboration, binder-normalized core
  logic, and control-flow preparation; current core/control-flow milestone
  complete.
- [mizar-vc](./mizar-vc/en/todo.md) - VC IR, VC generation, deterministic
  pre-ATP discharge, dependency slices, and kernel-evidence handoff; current
  milestone complete.
- [mizar-kernel](./mizar-kernel/en/todo.md) - trusted kernel evidence parsing,
  SAT-backed checking, and legacy certificate migration/audit handling; current
  milestone complete.
- [mizar-atp](./mizar-atp/en/todo.md) - ATP encoding, backend execution, and
  portfolio candidates; current candidate-evidence producer milestone
  complete.
- [mizar-artifact](./mizar-artifact/en/todo.md) - artifact schemas, store,
  summaries, and manifest transactions; schemas, store, manifest, and witness
  updates exist, while real phase-15 emission remains deferred.
- [mizar-driver](./mizar-driver/en/todo.md) - build requests, phase registry,
  CLI/watch/LSP entry points, and query orchestration; scheduled source/frontend
  and workspace lexical publication are implemented. Later services remain gaps.
- [mizar-ir](./mizar-ir/en/todo.md) - IR storage, snapshot handles, publishers,
  cache adapters, and artifact projections; current milestone complete.
- [mizar-proof](./mizar-proof/en/todo.md) - proof policy evaluation, status
  projection, witness selection, and evidence reuse metadata; current
  milestone complete.
- [mizar-cache](./mizar-cache/en/todo.md) - cache keys, fingerprints, proof
  reuse, and cluster-database storage; current internal-cache milestone
  complete.
- [mizar-diagnostics](./mizar-diagnostics/en/todo.md) - diagnostic registry,
  failure records, deterministic ordering, and rendering; current internal
  milestone and public E0220–E0224 import descriptors are implemented;
  broader public adoption remains planned.
- [mizar-doc](./mizar-doc/en/todo.md) - documentation rendering and extraction.

## 4. Canonical Task Contracts (`task_contracts/`)

New non-trivial autonomous tasks use one logically synchronized pair:

```text
doc/design/task_contracts/en/<task-id>.md
doc/design/task_contracts/ja/<task-id>.md
```

The English contract is canonical. The pair records task orchestration and
links the crate plan and owner-local design sections; it does not define
language behavior or duplicate module API, runner, traceability, audit, or todo
content. Those facts remain in their designated owner documents. Existing
historical task appendices remain valid by default. A migration is a separate
reviewed documentation task; an explicitly user-authorized batch may compact
one coherent legacy duplication family only with an exact redirect inventory,
paired per-task owners, preserved owner-local facts, local link/fragment
validation, and no specification, test-intent, trace-status, coverage, source,
or active-behavior change. Ordinary semantic tasks do not perform that cleanup.
Completed exact whole-section migrations are indexed by the versioned
[`legacy_compactions.tsv`](./task_contracts/legacy_compactions.tsv) ledger so
repository lint remains data-driven. The ledger enforces approved redirects;
it is not authority to delete mixed or owner-local content. Its schema-2
`task_ref` keeps one canonical historical-task owner while allowing a later
batch with a disjoint source-file set to reuse that owner; it does not permit a
second same-task section in one source file or duplicate Task Index ownership.

See
[autonomous_crate_development.md](./autonomous_crate_development.md#canonical-task-contracts)
for required fields, single-owner rules, review packets, and migration policy.

## 5. Frozen Archives (`archive/`)

Frozen historical logs — completed-task narratives, superseded audit waves,
closed checklists kept only as evidence — live under `doc/design/archive/`,
moved verbatim from their source documents with a dated header. Archive files
are English-only, never extended, and never sequencing authority; the live
document keeps a one-line pointer. Rules and the migration inventory:
[documentation_compaction_rules.md](./documentation_compaction_rules.md).

## Focused Design Document Template

For a focused design document, use this structure when it fits:

```markdown
# Design: <topic>

## Purpose
Brief description of the responsibility this design covers.

## Specification And Test Inputs
- Relevant `doc/spec/en/` requirements
- Relevant `.miz` tests and traceability records

## Public API
List public functions, structs, traits, and signatures when the design owns an
API surface.

## Dependencies
- Internal: which crates, modules, or design topics this depends on
- External: crate dependencies

## Data Structures
Detailed description of key types.

## Algorithm / Logic
Step-by-step description of the core logic.

## Error Handling
Expected error conditions and how they are handled.

## Tests
Key test scenarios that must pass.
```

## Relationship Between Layers

```text
doc/idea/                          Immature ideas, brainstorming
   v  (matured)
doc/spec/en/ and tests/            Language authority and executable intent
   v  (refined)
doc/design/architecture/<lang>/    Cross-cutting design decisions
   v  (refined)
doc/design/internal/<lang>/        Subsystem APIs, data structures, contracts
   v  (refined into crate design)
doc/design/<crate>/<lang>/...      Crate and focused implementation design
   v  (mapped through crate plan or TODO)
crates/<crate>/src/...             Rust source code
```

## Workflow

For crate-wide autonomous work, follow
[autonomous_crate_development.md](./autonomous_crate_development.md) first. It
defines the authority order for language behavior, the required crate plan, gap
classification, review gates, and crate exit criteria.

For ordinary focused changes:

1. Identify the canonical spec/test/design inputs.
2. Update the relevant focused design or TODO when behavior, ownership, or task
   order changes.
3. Implement the corresponding Rust source changes.
4. Run focused tests first, then broader workspace verification when the change
   crosses module or crate boundaries.
5. Keep design docs, source behavior, tests, and traceability metadata in sync
   within the authority order above.
