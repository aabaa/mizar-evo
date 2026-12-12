# Autonomous Crate Development Protocol

This document defines the minimal protocol for specification-driven autonomous
development at crate scope. It applies when an agent is asked to inventory,
plan, implement, or finish a crate-wide body of work.

The goal is to keep human review focused on the language specification and
`.miz` tests while allowing agents to maintain derived design documents, source,
expectation files, and traceability metadata.

## Task Workflow

Apply the [declared tier](#gate-tiering). Full work follows these steps.
Adopt document and operational simplifications first. Each tooling-dependent
rule takes effect individually after implementation and verification; until
then retain its explicit fallback here or in the owning document.

1. Identify authority, test intent and owners. Use chat only for localized
   changes allowed below. Freeze the reviewed contract before implementation.
   Require independent specification and test-intent review, including
   soundness of ordinary semantics. Require a dedicated independent soundness
   review for important Kernel, evidence, trust-boundary or acceptance changes,
   or changes whose soundness is difficult to judge. Resolve findings before
   editing. Reuse a passed freeze
   review only while the contract and its authority remain unchanged.
2. Implement. Give two independent read-only reviewers the same immutable
   tree, base diff (including the freeze), contract and evidence. Start them
   in parallel without sharing conclusions. One checks sufficiency against
   the specification and source pass/fail matrix, including negative,
   wrong-phase, Kernel and determinism cases. The other checks implementation,
   regressions, ownership, design and ordinary semantic soundness. When step 1
   requires a dedicated soundness reviewer, have that reviewer examine the
   actual protected diff against the reviewed trust boundary.
   Authors cannot review their own work.
3. Wait for all assigned reports before editing. Apply the
   [volume and consistency rules](#volume-and-scope-review). Resolve findings
   under [Review Standards](#review-standards). Recheck tier and triggers on
   each delta. Repeat affected reviews on the new snapshot, both if impact
   overlaps or is unclear. Any changed authority or contract reopens step 1.
4. Apply [Verification Cadence](#verification-cadence) and the
   [independent final review](#final-review). Commit and report under
   [AGENTS.md](../../AGENTS.md#commits-and-push).

### Deferred tooling

Use the [delivery plan](todo.md#ready-order) for timing. Each change needs
its own independent verification before activation. Keep the fallbacks below
on missing or inconclusive evidence. Historical IDs confer no dispatch rights.

| Owner and earliest input | Change and activation check | Fallback |
|---|---|---|
| mizar-test, S-TRACE after R0 | Ship the [JA renderer and lint](#canonical-task-contracts) together after byte, link and drift tests. | Maintain paired files and check links manually. |
| Muse, external orchestration after R0 | Compare commit-derived reports and next dispatches with [checkpoints](../../AGENTS.md#commits-and-push) and actual landing, failure and publication records. | Assemble both manually. |
| Muse, external custody after R0 using R-ENV pins | Verify [solver preflight](ci_receipt_model.md#solver-preflight) automation against genuine jobs, missing tools and self-skips in sealed and weekly environments. | Check manually from R-ENV onward. No credit on failure. |
| Muse, external custody after R0 | Prove [signed-log lint equivalence](ci_receipt_model.md#reusing-a-signed-full-run) on authenticated matching and mismatched runs, including ambiguous target names. | Run both standalone lints. |
| mizar-test, S-PERF after R0 | Use [matched experiments](performance_optimization_roadmap.md#development-test-costs) for library and lint costs. Require measured gain and unchanged coverage and failure detection. | Keep current tests and costs. |

## Dispatch Boundary

An outer orchestrator (Muse, or the user acting in that role) dispatches one
unit per run to the parent agent (Codex): a single task contract, which may
bundle identical-shape slices. This section overrides every other clause of
this protocol on task selection, continuation, push timing, and parent
settings; `AGENTS.md` owns the dispatch fields and the final-response form,
and [codex_dispatch_template.md](./codex_dispatch_template.md) is the
orchestrator's fill-in form.

- Muse selects and sequences tasks, applies [Gate Tiering](#gate-tiering),
  carries verification state and controls integration and push timing.
  Use [batch integration](#batch-integration) for ready independent units.
- Dispatch freeze and implementation together by default. After independent
  review and documentation checks, pin the English contract's Git blob ID
  in the existing review packet before coding. Compare against the final
  staged blob and commit once. A mismatch blocks completion until refrozen
  and re-reviewed. If the contract requires a separate commit, a decision
  is needed or the pin cannot be retained, preserve a separate reviewed
  freeze commit. Only a pending owner decision calls for a freeze-only run.
  Count the pair once. Never implement past an unresolved decision.
- The parent owns only the dispatched unit and remains "the parent" for
  sub-agents, reviews, verification, and commits. It never selects another
  task; it commits, reports, and ends the run.
- Report to Muse if the contract is unidentified, a
  [stop condition](#autonomous-design-decisions-and-stop-conditions) applies
  or required verification cannot proceed. Do not select other work.
- The dispatch's model and reasoning setting take precedence over the defaults
  in [Delegation And Model Routing](#delegation-and-model-routing), whose table
  governs only sub-agents inside the task.

## Review Standards

Review-only sub-agents lead with findings ordered by severity, cite file and
line, state "no findings" explicitly, and report optional polish separately.
Excess is a finding of the same rank as a gap. "No findings" means no
unresolved blocking or high finding; medium findings are fixed or deferred with
a reason, owner and unblock condition. Allow at most two finding-specific
re-reviews per phase. Then the parent fixes or escalates remaining blockers
and may defer lesser issues as above. Missing evidence or an open hard gate
always blocks completion.

## Authority Order

For language behavior, use this authority order:

1. `doc/spec/en/`
2. `tests/**/*.miz`
3. `tests/coverage/spec_trace.toml`
4. `tests/**/*.expect.toml`
5. `doc/design/`
6. `crates/`

`doc/spec/en/` and `tests/**/*.miz` are the primary human-reviewed artifacts.
`doc/design/` and `crates/` are derived artifacts.

When derived artifacts disagree with higher authority artifacts, repair the
derived artifacts toward `doc/spec` and tests. Agents must not modify
`doc/spec`, existing `.miz` tests, or test expectations merely to match current
implementation behavior.

Changing `doc/spec` requires an explicitly authorized specification change.
Existing tests are maintained under the following specification-derived rule.

## Specification-Derived Test Maintenance

Within authorized task scope, agents may correct existing `.miz` and Rust
tests, expectation files, and snapshots without repeated user approval when
`doc/spec/en/` determines the required behavior unambiguously. This includes
incorrect pass/fail or diagnostic expectations and stale identity/hash vectors.
An old test intent that contradicts an explicit specification clause may be
corrected with its oracle; the specification remains authoritative.

Before editing, identify the exact clauses, each case's purpose, old/new
expected results, and the smallest affected fixture/assertion scope. Record
durable boundaries in the task contract or owner document; keep concrete
proposals and causal evidence outside `doc/` and reference them in the commit.
Independent specification and test-intent reviews must confirm the correction
from the specification, preserving unrelated assertions and required coverage.
Apply the dedicated soundness-review triggers in [Task Workflow](#task-workflow),
and independently recompute changed hashes from their owning algorithms. Observed implementation
output alone is never an oracle or authorization to rebaseline.

Apply only the reviewed correction and run the normal affected regressions,
negative controls, corpus checks, and required long/full verification. Do not
skip, delete, weaken, or deactivate cases merely to obtain passing results.
This permission does not authorize specification edits, trace activation,
coverage promotion, or another policy change.

Stop for ambiguous or contradictory specification requirements, behavior not
fixed by the specification, an unexplained causal delta, unrelated protected
metadata, or an explicit user restriction requiring separate approval.

## Test-First `.miz` Additions

Agents are expected to add `.miz` tests before implementation when an existing
`doc/spec/en/` requirement lacks coverage or the Crate Plan classifies a
`test_gap`. These additions are allowed because they make the specification
reviewable as executable intent before source changes.

Test-first additions must:

- be derived from existing `doc/spec/en/` requirements
- cite the relevant specification or traceability metadata
- include expectation and traceability metadata for new tests as appropriate
- express expected outcomes from the specification, not from current source
  behavior
- be included in the human review surface and Crate Exit Report

Agents must not edit or rebaseline existing `.miz` tests or existing
expectations merely to match current implementation behavior. If adding a test
requires deciding new language behavior, classify the issue as `spec_gap` and do
not invent the behavior.

## No Chat-Only Language Changes

Agents must not introduce or change the following only in chat or only in
implementation:

- syntax
- static semantics
- proof semantics
- type behavior
- name resolution behavior
- overload behavior
- diagnostics
- parser recovery behavior
- test expectations
- soundness-boundary behavior

Such changes must be represented in `doc/spec`, tests, or traceability metadata
as appropriate.

## Autonomous Design Decisions And Stop Conditions

Within an explicitly requested autonomous crate-development run, the parent
agent must not stop merely because more than one derived implementation design
is possible. It may choose module ownership, API names and shapes, immutable
data representation, validation order, task sequencing, private test matrices,
and documentation placement without additional user confirmation when all of
the following hold:

- the choice does not change language behavior, test intent, diagnostics,
  parser recovery, soundness boundaries, proof or acceptance policy, or another
  higher-authority requirement;
- the choice stays within the requested crate/task scope and existing
  responsibility boundaries;
- the relevant specification and tests are present and non-contradictory;
- the selected design is the smallest fail-closed implementation that satisfies
  the frozen acceptance criteria; and
- the decision is recorded in the paired task contract or owning design
  document and passes the required independent reviews.

Specification-derived test corrections follow
[Specification-Derived Test Maintenance](#specification-derived-test-maintenance)
when an old test intent or expected result must change.

When several derived designs remain valid, prefer the option that adds the
least semantic surface, preserves existing public artifacts, avoids premature
generalization, and defers unowned semantics explicitly. A bounded derived
`design_drift`, `source_drift`, or `test_gap` is work to resolve, not by itself
a reason to request a design decision from the user.

Stop and request user or human-authority input only when continued work would
require at least one of the following:

- resolving a `spec_gap` or contradiction by choosing language or proof
  behavior not fixed by current higher-authority artifacts;
- changing existing test intent or expectations outside
  [Specification-Derived Test Maintenance](#specification-derived-test-maintenance),
  trace status, public diagnostics, parser recovery, or a soundness/acceptance
  boundary;
- overriding a `repo_metadata_conflict`;
- overriding another protected artifact outside that reviewed test-maintenance
  scope;
- expanding to a materially different task, external system, permission, or
  destructive action not already authorized; or
- choosing among alternatives whose observable semantic consequences cannot be
  separated or safely deferred by a minimal fail-closed design.

If a later milestone has unowned semantics but a safe derived prerequisite or
documentation-only deferral decision is available, complete that bounded work
and continue fresh inventory instead of stopping at the first design fork.
Task sequencing and this continuation apply only inside the
[dispatched unit](#dispatch-boundary); stop requests go to the orchestrator.

## Crate Kickoff

Before crate-wide autonomous development starts, create or update:

```text
doc/design/<crate>/en/00.crate_plan.md
doc/design/<crate>/ja/00.crate_plan.md
```

English is canonical. Update the Japanese plan in the same change when the
component has a bilingual design tree. If the repository later uses a different
language/design layout, adapt the paths while preserving the same purpose and
logical synchronization.

The Crate Plan must include:

1. crate responsibility
2. relevant specification items
3. relevant tests
4. design/source inventory
5. known gaps and drift
6. expected `doc/design/spec_coverage_audit.md` impact
7. task decomposition
8. exit criteria

Do not begin implementation if the Crate Plan concludes that the crate is
blocked by missing or contradictory specification.

### Crate Plan Template

```md
# Crate Plan: <crate>

## Responsibility

Owned behavior:

Out of scope:

## Specification Items

| Spec ref | Requirement | Status |
|---|---|---|

## Relevant Tests

| Test path | Intent | Spec refs |
|---|---|---|

Planned test-first additions:

## Design And Source Inventory

Design files:

Source files:

Observed behavior:

## Known Gaps And Drift

| ID | Class | Evidence | Action |
|---|---|---|---|

## Specification Coverage Audit Impact

Expected updates to `doc/design/spec_coverage_audit.md`:

## Task Index

| Task | Contract |
|---|---|
| <ID> | [EN contract](../../task_contracts/en/<ID>.md) |

## Exit Criteria

Hard gates:

Verification commands:

Review expectations:
```

Tasks inside a crate should be decomposed by specification requirement or test
obligation, not merely by source module.

The crate plan is the ordered compact crate-level index. Every task placed in
that index has a paired contract: the English plan links the English contract
and the Japanese plan links `../../task_contracts/ja/<ID>.md`. Small localized
work that does not require a contract is not added as a crate-plan task row.
Do not copy purpose, task readiness, status, audit impact, or the complete task
contract into the plan; those facts belong to the contract. Crate-level
responsibility and readiness remain plan-owned.

Each task must update `doc/design/spec_coverage_audit.md` when it changes the
coverage status, design mapping, follow-up owner, or deferred rationale for any
`doc/spec/en/` chapter. If a task has no audit impact, leave the audit unchanged
and write nothing: silence is the no-impact record. Mention it in the final
response only when a reviewer asks.

## Source Observation

Agents may reverse engineer current source code only to inventory observed
behavior. Observed behavior is not normative.

Any behavior found in source but absent from `doc/spec` and tests must be
classified as `source_undocumented_behavior`. The agent must not convert
observed behavior into intended design unless it is supported by `doc/spec`,
tests, traceability metadata, or explicit human approval.

## Drift And Gap Classification

When artifacts disagree, classify the issue before editing:

- `spec_gap`: behavior appears necessary but is absent from `doc/spec`.
- `test_gap`: behavior is specified but lacks test coverage.
- `design_drift`: `doc/design` disagrees with `doc/spec`, tests, or source.
- `source_drift`: source disagrees with `doc/spec` or tests.
- `source_undocumented_behavior`: source implements behavior absent from
  `doc/spec` and tests.
- `test_expectation_drift`: `.expect.toml` or snapshot expectations disagree
  with `doc/spec` or test intent.
- `boundary_violation`: a crate implements behavior owned by another phase or
  crate.
- `repo_metadata_conflict`: repository metadata, license metadata, dependency
  policy, or release metadata appears inconsistent.

For `repo_metadata_conflict`, report only. Do not repair it automatically.

## Canonical Task Contracts

Author one English contract for any task that needs a freeze, crosses
owner documents or fixes an API, test, file, diagnostic, count or hash.
Track its generated Japanese pointer alongside the contract.

```text
doc/design/task_contracts/en/<task-id>.md
doc/design/task_contracts/ja/<task-id>.md
```

`<task-id>` must match `[A-Za-z0-9][A-Za-z0-9._-]*` and be identical in both
trees. Keep each file within the [budgets](#volume-and-scope-review).
On creation or authorized update, derive the JA file automatically from
the EN heading, ID and owner links in source order. Copy the complete
`# Task <id>:` heading. Follow it with `canonical English:` and a relative
link labelled `英語契約`, then one relative JA plan link per line labelled
with its owner crate.
Use the crate TODO where there is no plan. Label any required EN fallback
for unpaired owners. Omit consumer links. Retain the EN
`Canonical language: English` marker, reciprocal pointer and owner index
links. Reject ambiguous owners.

Use one renderer for automatic pre-freeze output and the in-memory
comparison in `mizar-test` contract lint. Require byte equality (UTF-8,
LF, final newline), paired paths, valid links, fragments and backlinks.
Fix drift at the EN source. This rule takes effect only after generation and
the lint comparison are implemented together and independently verified.
Until then the existing paired-file
requirements apply. Preserve unique legacy content and redirects under
[Migration policy](#migration-policy).

The contract cannot override language semantics, test intent, diagnostics
or soundness policy.

The contract must identify:

- task id, status, purpose, primary owner, consumers, dependencies, and
  readiness or blockers
- exact authority references and relevant existing or test-first tests
- classified gaps and drift with evidence
- in-scope and forbidden behavior, semantic deferrals, affected design/source/
  test artifacts, and lower-stage ownership
- stable links to owner-local API, invariant, runner, and test-design sections
  instead of copies of those sections
- `doc/design/spec_coverage_audit.md` impact when there is one
- required review roles, verification commands, and exit criteria
- the test matrix: each case's input shape and expected outcome, and a case
  cap; a sufficiency finding beyond the cap names the specification clause or
  `.miz` test that requires the extra case

A family contract covers slices sharing one producer and test pattern.
Use one `<task-id>`, one EN/JA pair and one ordered ledger under `tests/coverage/`
(one row per slice: slice, family, predecessor, status, note) linked from
the contract, and one crate-plan and crate-TODO link added when the family
opens. The contract lists the families and their exit criteria, not the
slices. Name each slice in the unit commit, including every bundled slice.
Adding or updating its ledger row is the only per-slice documentation
update unless an owner document's boundary changes. A boundary change is a
change to a public API, type, or field, a diagnostic class, an owner
module, an accepted-input rule, or an exit criterion; which route reads
which table, a fixture's suffix length, row count, or byte range, and a
list of checks that still hold are not boundaries and are not recorded.
When a slice makes an existing sentence stale, delete it rather than
rewrite it (the `fixture_constants` ratchet in the doc volume ledger
refuses new byte ranges, `-byte` sizes, and Surface row counts). Module,
harness, and plan documents are otherwise updated when the family opens and
closes, not per slice.

Keep run evidence and handoff out of contracts. The
[task checkpoint](../../AGENTS.md#commits-and-push) references the logs.
Preserve the [documentation ratchet](#documentation-volume-ledger).

### Single-owner documentation rule

Each derived fact has one live owner. The task contract owns orchestration and
indexes owner-local details; it does not become a second copy of module design.
The synchronized English/Japanese pair counts as one logical derived owner.
Module documents own durable public/private API, invariants, validation,
ownership, and module-local test design; harness documents own only their
private routes and consumer deltas; traceability documents own manifest relationships,
coverage audits own coverage status and follow-up ownership, boundary audits
own module-layout decisions, bilingual audits own parity evidence, and todo
documents own concise sequencing status. Crate-plan task entries contain only
the ordered task/contract links; the other mandatory crate-level plan sections
continue to own responsibility, specification/test inventory, gaps, audit
expectations, readiness, and exit criteria.

Update only documents whose owned state changes. There is no required fan-out
file count, and repeated boilerplate is not synchronization evidence. Measured
verification counts and hashes stay outside design documents. Leave
unaffected audits untouched.
Contracts link to owner documents; module, harness, audit, and traceability
documents never link back to a contract. A contract is linked only from
`doc/design/todo.md`, crate plans, crate todos, and the coverage audit.

Stable module inventories and public-enum policies remain in their existing
owner documents when required by repository lint.

### Migration policy

Apply the contract structure to new tasks. Historical task appendices are
frozen logs and need not be rewritten. An ordinary semantic task does not
rewrite them. Migrate an active or reopened task only as a separate
documentation task: first move every unique contract, API, test-intent,
classification, deferral, traceability, and verification fact to its designated
owner; then replace duplicate blocks with links; finally run an equivalence and
EN/JA review. Git history is not a substitute for a live owner.

An explicitly user-authorized legacy-evidence compaction may migrate multiple
completed tasks in one logical documentation task only when fresh inventory
proves that they are one coherent duplication family. Before deletion, its
paired migration contract freezes:

- every source section and its language-local destination owner
- exact source-section/file/line baselines and the allowed plan/index deltas
- the per-task paired historical contracts that retain shared evidence
- owner-local API, invariant, runner, audit, traceability, coverage, bilingual,
  and sequencing sections that must remain
- protected specification, `.miz`, expectation, trace, source, diagnostic,
  active-result, count, and hash surfaces
- equivalence, EN/JA, local-link/fragment, and hard-gate verification

Replace only mapped shared evidence with links. Current-state plans, TODOs, and
audits remain concise replace-in-place summaries; module documents remain
durable product contracts. Preserve frozen historical evidence.
The batch must be behavior- and coverage-neutral, separately reviewed and
committed, and bounded enough that every removed fact has a live owner. It does
not authorize a wholesale repository history rewrite or let semantic work
absorb unrelated cleanup.

After a whole-section batch is committed, declare it in the versioned
`doc/design/task_contracts/legacy_compactions.tsv` ledger. Its generic lint
consumer validates exact explicit source paths, forbidden raw H2-H6 headings,
language-local completion redirects and fragments, nearest same-or-higher
heading anchors, paired task/batch contracts, owning Task Index rows, declared
counts, and the canonical expanded-inventory hash. Extend the data ledger for
later batches; do not add historical task/file lists to lint-policy Rust.

Ledger schema version 2 represents only replacement of a complete ATX heading
section through the next heading of equal or higher level. One global `task`
row remains the sole historical-contract owner. A later batch may declare a
`task_ref` only to an existing task owned by another batch, and only when every
batch for that task has a disjoint source-file set. The reference participates
in the declaring batch's task count and expanded-inventory hash; redirects
resolve through the canonical task row, and historical Task Index ownership is
not repeated. A second same-task section in one source file, or a section that
mixes shared completion evidence with owner-local API, invariant, runner,
audit, traceability, coverage, bilingual, or sequencing facts, must remain
intact until a separately reviewed schema/ownership prerequisite defines a
safe occurrence or paragraph-level migration. The ledger records and enforces
a migration already authorized by paired contracts; it cannot itself authorize
deletion or change semantic/coverage ownership.

## Economical Review Packets

Share one snapshot across the assigned roles. The review packet contains

- canonical authority and exact specification/test references
- the frozen English contract identity, companion pointer and diff
- linked owner-document and implementation/test diffs
- gap classifications, scope exclusions, audit/traceability impact, and
  verification status
- the single review question and, for a re-review, the prior finding ids

Prefer independent no-history review agents when supported, with self-contained
packets and an explicit read-only or bounded write scope. Exclude implementer
conclusions and unrelated history. Point to exact source sections and diffs;
reviewers may expand to dependencies and authorities.
Use a finding-specific follow-up after fixes, including the new diff and any
newly affected requirements. Any authority ambiguity,
semantic choice, public-API expansion, lower-stage change, or soundness issue
returns to the parent agent at the dispatch's or user's requested reasoning
setting.

The parent's context is re-sent with every request, so the parent keeps it
small:

- Locate with `rg -n` and read bounded line ranges. Never print a whole large
  source, test, or log file; read logs through failure markers or `tail`.
- Delegate broad inventories to a deterministic-inventory sub-agent that
  returns conclusions, not file dumps.
- Wait on a background long test with one blocking wait on its process, and
  on sub-agents with one long blocking wait, not repeated sleeps or log
  polling; every poll re-sends the whole parent context.

## Volume And Scope Review

Check both concerns on every diff. The implementation reviewer (combined
reviewer for pattern, equivalence reviewer for light) covers each in the
existing report unless a separate read-only reviewer is required below.
Apply each trigger independently. Uncertainty requires separate review.

- **Volume.** Require separate review for any budget overrun, new file
  other than a routine contract, generated pointer or ordinary test file,
  public type, field or API, suspected single-use abstraction, duplicate
  representation or documentation fan-out. Retain the pattern sampling
  rule below. Remove lines, files, tests or paragraphs unsupported by
  the specification, `.miz` test, expectation or frozen contract.
  Those routine additions alone never trigger separate review; all other
  triggers still apply. Confirmed excess blocks completion. Prior approval
  rules still apply.
- **Consistency.** Require separate review for semantic, trust or soundness
  work. Otherwise fold only when the parent compares changed paths and the
  contract with owner documents and the reviewer confirms no change to
  durable public or private invariants, accepted inputs or refusals,
  diagnostics, owner or consumer boundaries, exit criteria, trust effects,
  trace or coverage (including ownership and deferrals). Review affected
  source, owner text, bilingual links and audit together. Apply the
  [single-owner rule](#single-owner-documentation-rule).

Check these budgets against the actual diff and `volume:` totals.

| Measure | Limit without prior user approval |
|---|---:|
| task-contract length, per language | 60 lines and 660 words |
| documentation lines added per task, all commits | 200 |
| documentation added versus production added | 2 : 1; test-only exception below |
| production lines added per task | 300 without a presented plan |

For a task with changes confined to tests, fixtures, test infrastructure outside
production code, and necessary derived documentation, replace the ratio with a
60-line derived-documentation cap. Documentation-only tasks are excluded. All
other frozen scope, contract/ledger, single-owner, authority, review, and
verification requirements remain unchanged.

## Documentation Volume Ledger

`tests/coverage/doc_volume_baseline.tsv` is a ratchet consumed by
`cargo test` (`lint_policy.rs`). It records, per file or contract, the ceiling
that existing documents already exceed. Rows may only be lowered or removed;
raising a row or adding one for a new file requires explicit user approval
recorded in the commit body. Files without a row are held at the default.

| Kind | Scope | Default |
|---|---|---:|
| `ceremony_tokens` | `doc/design/**/*.md` except `archive/` and this protocol. The lint rejects evaluation marks, gate tallies, routing tokens and digests. | 0 |
| `contract_lines` | each `doc/design/task_contracts/{en,ja}/**/*.md` | 60 |
| `contract_words` | each task contract: whitespace-separated words, so long lines cannot evade `contract_lines` | 660 |
| `contract_fanout` | files outside `task_contracts/`, `todo.md`, crate plans, crate todos, and `spec_coverage_audit.md` that link a contract | 0 |
| `fixture_constants` | `doc/design/**/*.md` except `archive/` and this protocol: lines with a byte range `<n>..<n>`, a `<n>-byte` size, or `<n> Surface rows` | 0 |

## Verification Cadence

Separate review tier from regression frequency. Use `CARGO_BUILD_JOBS=4`
and serialize builds sharing a target directory. Before full or solver
checks apply the [solver requirements](ci_receipt_model.md#solver-preflight),
including their activation boundary.

- **Each changed task.** Use the commands in [AGENTS.md](../../AGENTS.md#verification).
  Run fmt, Clippy, both `lint_policy` suites, new and changed regressions,
  affected owner, unit and corpus checks and a short real E2E for executable
  changes. For documentation alone (including a freeze), run both lints,
  affected ledger checks and local link/fragment checks. For pattern use
  [Pattern gates](#pattern-gates-bounded-repeat-of-a-reviewed-family).
  Every tier remains subject to the triggers below.
- **Relevant changes:** run the affected long tests immediately when their
  obligations are changed: proof/kernel/acceptance, evidence participants,
  policy, identity/hash, canonical bytes/schema, snapshot/cache/replay,
  broad recovery, or test harness/selection. If impact cannot be bounded,
  run the full suite. Dependency reachability alone does not make every long
  matrix mandatory for a localized parser change; select by test obligation.
- **At most ten changed tasks:** full `cargo test` must pass before completing
  the tenth task since the last full success. Count repository-changing tasks,
  including documentation changes; exclude read-only investigation and review
  retries. Task splitting, conversation restarts, and branch changes do not
  reset the outstanding count or discard inherited unverified changes.
  Under two-lane operation the count is the orchestrator's count of
  tasks landed on local `main`; a lane-branch unit counts when it lands
  there. When a landing makes the count ten the orchestrator dispatches
  no further changing unit to `main` and seals that revision; one unit
  already awaiting integration may land first, so a sealed batch holds
  ten or eleven tasks. Muse requests publication at this cadence and
  verifies that exact sealed revision.
- **Integration and exit:** full `cargo test` must pass on the tree being
  integrated before any push, merge, release, crate exit or milestone
  exit, even when fewer than ten tasks have accumulated. A local
  intermediate task commit may remain pending full regression.
  Landing a local lane branch on unpushed local `main` by rebase and
  fast-forward is a task landing, not a merge under this clause: it
  owes the per-task checks on the integrated tree, and the full run
  when the unit and the commits it was rebased over changed the same
  file, when the rebase needed conflict repair, or when a
  relevant-change trigger applies.
- **Failure or missing state:** stop adding feature changes after full failure;
  investigate from the last full success, repair, and obtain full success.
  Missing or ambiguous full-success/count evidence blocks further feature
  work and deferral until full success covers all outstanding changes.
  Only such a success resets the count.
- **Policy change:** a change to verification policy or test selection
  requires full `cargo test` immediately.
- **Other work.** Name the trigger or report focused checks with full
  regression pending. A review round alone never triggers full regression.
  Name any unbounded obligation. Keep reasons and deadlines for deferred
  heavy groups in the [checkpoint](../../AGENTS.md#commits-and-push).

### Batch integration

Muse may stage several reviewed tasks from isolated worktrees for one
integration point. Use existing dependency order and commit IDs. Require
compatible contracts, independent write sets and passing task gates.
Retain each task's tier, reviews, checkpoint and count. A family bundle
inside one dispatch is one task. A batch of N tasks still counts N.

Assemble commits in order on an isolated local integration branch.
Cut the batch at any immediate trigger or cadence boundary. Split out
conflicts and dependencies for affected review. Same-file rebases and
conflict repairs still require full testing. Review interactions across
the base-to-tip diff. New semantic or trust effects require full promotion;
apply the dedicated soundness-review triggers in [Task Workflow](#task-workflow).

For one local fast-forward, run the union of all per-task landing checks
and interaction tests once on the final tip before landing. Deduplicate
only identical checks under [Evidence reuse](#evidence-reuse). If any
intermediate revision lands separately it owes its own checks. Never
pool results from different trees. A merge still requires full regression.

Seal the final source and base once for publication. Apply
[local admission](ci_receipt_model.md#verification-stages) to that exact
result. On failure, stop, isolate the offending change from the last good
revision and recheck the repaired integration. Recompute coverage after
any change of base, tree or inputs. No partial publication or count reset.

### Evidence reuse

Reference a successful result instead of rerunning a check only for the
same Git tree with identical execution conditions. Include the exact
snapshot of any pending edits and untracked inputs in the tree identity.
Compare lockfile, dependencies, toolchain, host/target, profile, features,
flags, environment, solver pins and probes, resource and thread settings,
command, selection, policy and test inventory. Require an immutable snapshot,
complete matching log, expected cases and actual successful exit.
If evidence is missing, stale, ambiguous
or different, run the check anew. A build cache hit proves no result.

After a fix, reassess the affected obligations and check the resulting
tree. Reuse across reviewers or simultaneous triggers never extends a
result to another tree. The sole cross-command exception is
[lint coverage within a signed full run](ci_receipt_model.md#reusing-a-signed-full-run).
Compare the actual target invocations and conditions in that case.
Keep distinct corpus commands, assertions, fmt, Clippy and E2E.
A worker full run can satisfy local cadence only. Publication and weekly
reconciliation retain their own custody requirements.

### Focused selection

Select function and cost independently with
`bash tests/check.sh <scope> [quick|standard|heavy]` from the workspace root.
Only the combinations below are supported. Omitted cost keeps existing
commands compatible: `resolver` and `evidence` mean `heavy`; all others mean
`standard`. Prefer an explicit cost in new task plans.

| Scope | `quick` | `standard` | `heavy` |
|---|---|---|---|
| `docs` | — | `mizar-test` lint only. Also run Checker lint and applicable links/ledgers. | — |
| `parser` | syntax/parser/frontend library tests | all three crates, parse-only/syntax-smoke corpus, short Driver publication | — |
| `verifier` | checker/kernel/proof/VC library tests | all four crates, proof-verification corpus, Driver positive/refusal cases | — |
| `resolver` | resolver library tests | resolver crate, declaration-symbol corpus, genuine Driver binding/refusal cases | edit-versus-clean matrix |
| `evidence` | — | single metadata wire/Kernel agreement and mixed/unsupported/denied inputs | snapshot/policy and participant/name-byte matrices |
| `declaration`, `type`, `formula` | — | corresponding declaration-symbol, type-elaboration, or formula-statement corpus | — |
| `cache` | — | cache crate, native lookup/rebinding, changed-input misses and binding/currentness refusals | — |
| `full` | — | unfiltered `cargo test` | — |

`quick` is for edit-loop feedback, not task completion. `standard` sets are
functional starting sets, not coverage certificates. `heavy` selects additional
matrices only: it does not include `standard`. Cost labels describe selection
breadth, not a time guarantee; measure build and execution time separately on
identified trees and keep measurements outside `doc/`.

Before implementation, record in the task evidence the affected functions,
the selected checks, and which heavy obligations run or defer. A changed
obligation runs its heavy matrix immediately regardless of cost; a matching
dependency or the word "identity" alone does not require unrelated matrices
or full tests. Defer only bounded, unaffected obligations, naming the group,
the reason, and its periodic/integration deadline. New/changed regressions and
unclassified affected tests run explicitly. Corpus commands and extra
assertions need their own evidence even when other checks are reused.

Formatting and Clippy run separately as `AGENTS.md` requires; these commands
select tests only. A regression first found by periodic full testing becomes a
focused check for that change class. Exact representative tests must exist; a
renamed or missing test makes the command fail rather than pass zero tests.

Keep ordinary `cargo test` exhaustive under the
[receipt model](./ci_receipt_model.md). Never add `#[ignore]` or omit cases
to implement this cadence.
`TestProfile::Fast` selects corpus cases, not ordinary Rust tests; Rust target/
case filters need explicit selection, and `--skip` still compiles its binary.

## Gate Tiering

Declare the tier before implementation in the contract or dispatch.
Use the final diff to check continued eligibility.

### Full gates (default)

Apply [Task Workflow](#task-workflow) and all nine
[hard gates](#crate-exit-gates) to changes in verification policy, test
selection, trust, semantic or coverage credit, language behavior,
`doc/spec`, `.miz` tests, expectations, trace status, production Rust
behavior, diagnostics, parser recovery, public API of a semantic authority,
soundness or fail-closed boundaries, or activation of inactive cases.
Allow only the bounded pattern exception below. If unsure, use full gates.

### Pattern gates (bounded repeat of a reviewed family)

Require a named full-tier predecessor in the same family, the same
producer/test pattern, owner module, runner consumer and tests, and no
new public type, field, API, diagnostic, refusal or semantic class.
Exclude changes to `doc/spec`, `.miz` intent, expectations, trace status
or coverage credit. A new fixture of that same family may be activated.
Bundle small identical-shape slices (about thirty production lines each
or less) without exact-profile or baseline-row retirement. Three to five
is illustrative. Use one review sequence and commit with a row per slice.

Within a family that has a completed full-tier predecessor, the next slice is
pattern tier by default. Declaring it full tier requires naming the specific
pattern criterion above that it fails. Any of these qualifies: a new owner
module, consumer, refusal class, public seam, or semantic credit, or a protected
surface. Calling the slice an "extension", caution, or a large test plan does
not qualify. Before starting a slice, compare the next open ledger candidates
for identical shape and bundle them under the rule above.

Pattern-tier requirements (all mandatory):

1. identify the predecessor and each added shape in the contract or ledger,
2. one independent combined implementation and test-sufficiency review
   for the unit. A departure from the pattern requires full promotion,
3. apply the [conditional checks](#volume-and-scope-review). Require a
   separate volume review at least once per three slices and with each
   bundle, earlier on a trigger. Retain independent consistency review
   for changes to owner documents,
4. required verification under [Verification Cadence](#verification-cadence),
   which for a pattern slice is `cargo fmt --check`, Clippy, the owner
   module's test group, the family's oracle and metamorphic cases, and the
   ledger lints; the corpus, Driver, and documentation groups run once per
   three pattern slices or with separate volume review, whichever comes first, and
   with every bundle. The family's focused checks bound the impact, so full
   `cargo test` follows the cadence triggers only;
5. one task commit naming the tier, predecessor and all included slices.

### Light gates (zero-credit structural transport)

A task qualifies for the light tier only when it moves, links, archives,
re-indexes, or re-formats existing text or metadata without changing any
behavior, test intent, expectation, trace status, or semantic/coverage
credit. Examples: documentation compaction batches under
[documentation_compaction_rules.md](./documentation_compaction_rules.md),
archive splits of frozen logs, pointer-stub conversions, mechanical ledger
updates, and link/fragment repairs.

Light-tier requirements (all mandatory):

1. the authority order is untouched: no edit to `doc/spec`, `.miz` sources,
   expectations, `spec_trace` rows/status, or production Rust behavior;
2. every removed or moved fact retains exactly one live owner (single-owner
   rule), with language-local redirects where the rulebook requires them;
3. one independent equivalence review with [conditional checks](#volume-and-scope-review)
   and finding-specific re-review as needed,
4. required verification under [Verification Cadence](#verification-cadence)
   passes, including affected doc/ledger and local link/fragment checks;
5. a task-only commit with the tier named in the contract or commit body.

### One-way promotion rule

Tiering is monotonic toward safety. The moment a pattern- or light-tier
task gains semantic credit, adds a public seam, or touches a protected
surface — however small — it is promoted to full gates for its entire
remaining scope, including work already done under the lower tier, which
must be re-reviewed at the full tier. A full-gate task is never demoted
mid-task, and a pattern- or light-tier declaration never authorizes the
protected edits listed above.

## Crate Exit Gates

A crate-wide autonomous development task (full tier) is complete only when
all hard gates pass:

1. no blocking/high specification inconsistency remains
2. no source behavior remains that is absent from `doc/spec` and tests
3. milestone-owned specification items have existing or test-first `.miz`
   coverage, or explicit deferred reasons
4. test expectations were not changed merely to match current implementation
5. `doc/design` and source are synchronized within the target crate scope
6. crate responsibility boundaries are not violated
7. `doc/design/spec_coverage_audit.md` is updated for any changed spec/design
   coverage, follow-up ownership, or deferred coverage status (unchanged
   coverage leaves the file and every other document untouched)
8. required verification under [Verification Cadence](#verification-cadence) passes
9. remaining risks are classified as deferred, out of scope, or human-owned

## Final Review

Use gate decisions in place of numeric quality ratings for all future
work, including older exit instructions. Preserve historical evidence.
For full work, an independent read-only reviewer decides pass or open
on each hard gate against the final tree and the frozen scope. Check the
review dispositions, budget and verification evidence, including any full
trigger. Record residual risks with reason, owner and unblock condition.
Blocking or high findings, expectation drift, unapproved semantic or
trust changes, missing reviews or checks, unapproved excess, misplaced
run evidence or a changed freeze leave the task open. Only intermediate
tasks without a due trigger may leave periodic regression pending.
Reassess any changed result before closing.

## Crate Exit Report

At crate exit render one report from the existing checkpoints and evidence.
Link it from the response and pull request. Keep it outside `doc/`.

- Identify the candidate, milestone, inclusions, exclusions and decision.
- Link each hard gate to its pass/open disposition and evidence. Include
  the exact-tree full run, signed evidence and corpus plan
  (`cargo run -p mizar-test -- plan --tests-root tests --manifest tests/coverage/spec_trace.toml`).
- Identify human review paths in `doc/spec/en/` and `tests/**/*.miz`.
  Summarize changed expectations by test, intent, outcome, phase,
  diagnostics and specification references.
- Link residual risks, open questions, constraints and handoff. Any open
  gate means incomplete. [Release criteria](release_criteria.md) still apply.

## Delegation And Model Routing

Default parent: `gpt-6.1-sol`, `high`; a dispatch's settings take precedence,
then explicit user settings. The table below routes sub-agents inside a task.
The parent retains authority interpretation, specification/test intent,
soundness boundaries, public API ownership, semantic acceptance, and final
disposition. Delegation never transfers these decisions or relaxes gates.
When delegation is authorized, the parent selects available sub-agent models
and effort without repeated confirmation, using these routes and
[official guidance](https://learn.chatgpt.com/docs/agent-configuration/subagents):

| Work | Model | Effort |
|---|---|---|
| Deterministic inventory, counts/hashes, link/manifest checks | `gpt-6-luna` | `low`–`medium` |
| Frozen-contract local implementation, compaction, focused verification, first-pass review | `gpt-6-luna` | `xhigh` |
| Test implementation from a contract-fixed test matrix | `gpt-6-luna` | `high`; `xhigh` only after a sufficiency finding attributed to effort |
| Cross-module implementation, precision review, escalated findings | `gpt-6.1-sol` | `high` |
| Additional analysis of difficult semantics, soundness, or trust boundaries | `gpt-6-astra` | `high`; `xhigh` with measured gain |

Sub-agents escalate specification gaps, disputed semantics/findings, scope
expansion, and lower-stage changes to the parent without unauthorized edits;
they must not invent semantics or derive new test intent.

Sub-agent lifecycle: start each sub-agent from a fresh packet for one review
phase or one implementation packet of one task. Close it once the parent has
integrated its result, and never reuse it for a later task. Only the parent
delegates; sub-agents do not spawn sub-agents. Replace a sub-agent that needs
compaction with a fresh one holding a narrower packet.

Broaden routes or raise effort only after representative repository trials
against one lower setting compare success, missed findings, repair loops, gate agreement,
tokens, latency, and cost. Do not routinely use `max`.

If a model is unavailable, use the closest eligible route. Without model
selection, retain the parent setting for authority/soundness decisions, use
`high` for bounded implementation/review and `medium` or lower only for
mechanical checks. All reviews, verification, and commit rules still apply.
Record routing and next-task advice once in the
[checkpoint](../../AGENTS.md#commits-and-push). Only this section may
document durable routing policy under `doc/`.

## PR Type Guidance

Keep these changes separate when practical:

```text
Crate Plan PR:
  crate inventory, readiness, task split, exit criteria
  no implementation

Spec/Test PR:
  doc/spec and .miz tests
  human review target

Implementation PR:
  doc/design, crates, .expect.toml
  agent review and local verification
  includes Crate Exit Report
```

This is guidance, not a requirement to create unnecessary PRs.
