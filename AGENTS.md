# Codex Agent Workflow

Muse is the outer orchestrator; Codex executes one dispatched task per run.
This file is operational policy; the canonical protocol is
[`doc/design/autonomous_crate_development.md`](doc/design/autonomous_crate_development.md).
Where the two differ, the protocol wins, except on the Dispatch Boundary below.
Read the sections relevant to the task. Apply kickoff, exit and migration
procedures only to those kinds of work.

## Dispatch Boundary

A dispatch comes from Muse, or from the user acting in that role (including a
request ending with "Codex agent を使い、AGENTS.md のワークフローに従って、
完了まで進めてください。"). It covers one unit under the protocol's
[Dispatch Boundary](doc/design/autonomous_crate_development.md#dispatch-boundary).
Fix scope before implementation. A unit including a freeze counts once. Muse may
integrate several completed units together without combining dispatches.

A dispatch carries:

- the task id, scope and authority paths, including the applicable TODO row
  or contract and acceptance tests;
- the gate tier, when already decided; a full tier for a further slice of a
  family with a full-tier predecessor names the pattern criterion it fails;
- the previous verification checkpoint (last full success and outstanding
  changed-task count) and any full trigger,
- `push: yes|no`;
- the model and reasoning setting.

Derive missing fields from those references and `git log -5 --format=full`.
Name derived fields in the response. Never infer permission to push or
assume a clean verification state. Apply the missing-state rule in
[Verification Cadence](doc/design/autonomous_crate_development.md#verification-cadence).

- Muse owns task selection, cross-task sequencing, continuation, and push
  timing. Codex owns the dispatched unit: workflow, sub-agents, integration,
  verification, and commit.
- Never select another task or read `doc/design/todo.md` to find one. When the
  unit is committed or stopped, write the final response and end the run.
- Resolve implementation and test-infrastructure gaps autonomously under the
  existing specification, test intent, and scope. Stop only when a protocol
  [stop condition](doc/design/autonomous_crate_development.md#autonomous-design-decisions-and-stop-conditions)
  applies or the scope cannot be identified from the dispatch; then report
  instead of substituting other work.
- The dispatch's model and reasoning setting override every default. The
  protocol's routing table governs only sub-agents inside the task.

## Change Discipline

- Make the SMALLEST change that satisfies the frozen scope. Every changed line
  must trace to the task, `doc/spec/en/`, or a `.miz` test. No "while here"
  edits, refactors, renames, or reformatting of untouched code. If you write
  200 lines and it could be 50, rewrite it.
- Never add a file, public type, field, adapter, or abstraction for a single
  use. Inline first; abstract only at three or more real call sites.
- For changes exceeding 300 production lines or adding a public seam, present
  the plan first; this alone does not require approval.
- Apply the [single-owner rule](doc/design/autonomous_crate_development.md#single-owner-documentation-rule)
  in edited sections. Preserve the documentation ratchet.
- Declare the gate tier (full, pattern, or light) before implementation. A
  further slice of a reviewed family is pattern tier unless it fails a named
  pattern criterion. A slice updates its family ledger row; module and harness
  documents change only on a boundary change (protocol: "Gate Tiering",
  "Canonical Task Contracts").
- Never modify `doc/spec` or tests merely to match implementation behavior.
  Specification-derived test corrections follow the protocol's
  [Specification-Derived Test Maintenance](doc/design/autonomous_crate_development.md#specification-derived-test-maintenance).

## Task Workflow And Delegation

Follow the protocol's [Task Workflow](doc/design/autonomous_crate_development.md#task-workflow)
and [Review Standards](doc/design/autonomous_crate_development.md#review-standards).
Read the relevant specification, tests, and owner documents; do not load a
repository map or completed-task history by default. For migrations, also read
`doc/design/documentation_compaction_rules.md`.

Codex is the parent: it owns integration, final verification, staging, and
committing. Follow [model routing](doc/design/autonomous_crate_development.md#delegation-and-model-routing)
and give each sub-agent a self-contained [review packet](doc/design/autonomous_crate_development.md#economical-review-packets)
with a clear write scope and no pre-stated conclusion. A sub-agent serves one
review assignment or implementation packet, is closed after integration, and
never spawns sub-agents. Use one independent reviewer through final checks
for ordinary work. Keep the specialist and escalation rules in Task Workflow.
Keep the parent context small:

- `AGENTS.md` is already in context; do not print it. Locate protocol
  sections with `rg -n '^##'` and read only those the tier needs.
- Locate with `rg -n`, then read at most about 150 lines per range; cap each
  tool output at about 4,000 tokens.
- Delegate or split work when parallelism or context isolation helps. Give
  each writer a disjoint scope and test authors the full applicable matrix
  up front. Follow up only for findings or packet corrections.
- When every case of the test matrix depends on one shared fixture that no
  existing test constructs, establish that fixture and confirm that one case
  passes its setup before writing the other cases or starting a further test
  packet. If establishing it needs work outside the unit's scope, the
  protocol's stop conditions apply at that point: report it without writing
  the remaining cases.
- Wait for sub-agents with `wait_agent` and a timeout of at least 300 seconds,
  and for a long command with one blocking wait on its process; never loop
  `sleep` and log `tail`.

Run read-only commands (`rg`, `sed`, `cat`, `git diff/status/log`) inside the
sandbox. Request escalation only for a command that failed there for a
permission reason. If the sandbox itself cannot start (for example
`bwrap: loopback: Failed RTM_NEWADDR`), report it once; do not escalate every
command.

After automatic context compaction, continue the dispatched unit from the
worktree and commit log without asking for resume instructions. Respect user
stops, usage limits, and protocol stop conditions.

## Verification

Apply the [documentation-only exception](doc/design/autonomous_crate_development.md#verification-cadence) to each commit and the entire PR before selecting commands.

```sh
cargo fmt --check
cargo clippy -p "$crate" --all-targets --all-features -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p mizar-checker --test lint_policy
cargo test -p mizar-test --test lint_policy
cargo test
```

The Rust toolchain is on `PATH` in the default rustup homes. Do not search for
it or override `CARGO_HOME` or `RUSTUP_HOME`; if `cargo --version` fails,
stop and report it. Keep `CARGO_BUILD_JOBS=4`: more jobs do not shorten
builds here, because the `mizar-test` library test target dominates them.
Parent and sub-agents share `target/`, where Cargo serializes builds; do not
start a build whose result is not needed yet.

Use [Verification Cadence](doc/design/autonomous_crate_development.md#verification-cadence)
to select checks for each affected crate and integration, reuse evidence
and distinguish local blockers from publication-only failures.
Apply the [Owner's local rules](doc/design/ci_receipt_model.md#local-development)
and [solver preflight](doc/design/ci_receipt_model.md#solver-preflight).
Keep full logs outside `doc/`.

## Documentation

- English is canonical. Bilingual EN/JA maintenance is mandatory only for
  `doc/spec/{en,ja}` and `doc/design/architecture/{en,ja}`; module documents in
  existing paired trees keep their pairing; other `doc/design/` documents are
  English-only with pointer stubs. Details: `.claude/CLAUDE.md` and
  `doc/design/documentation_compaction_rules.md`.
- Follow [Canonical Task Contracts](doc/design/autonomous_crate_development.md#canonical-task-contracts)
  when a contract is required. Historical task sections are frozen logs
  migrated only through
  `doc/design/task_contracts/legacy_compactions.tsv`.

### Research evidence

For significant findings such as an ATP success rejected by the Kernel,
a performance change or a gap reported by Formal or MML, reuse the existing
issue or PR. Supply only missing details from the [research agenda](https://github.com/aabaa/mizar-evo-research/blob/main/research-agenda.md):
the tested SHAs, input, command, conditions, observed results before and
after where available, and limits. Link the regression case at a fixed
revision and cross-link the originating report and fix. No extra gate,
tracking issue or retrospective rewrite is needed.

## Commits And Push

Inspect the worktree; include only task-related changes and never revert
unrelated user changes. Use local Conventional Commits (`feat:`, `fix:`,
`refactor:`, `docs:` or `test:`). Follow the protocol's
[freeze rule](doc/design/autonomous_crate_development.md#dispatch-boundary).

Use one trailer block on the task commit. Resolve `self` as this commit
only when a successful full run covered its exact tree before commit.
Generate fields from the dispatch, review results, gate logs and diff.
Reference long records by path. Never amend a sealed commit to add evidence.

```text
Task: <id, tier, authority references or reviewed EN blob, predecessor/slices if applicable>
Reviews: <roles, dispositions, removals or triggered exceptions, residual risk reference>
Checks: <checked tree, command/result/log references, heavy decisions>
Verification: <last full revision or self, outstanding count, trigger, full result or pending>
Settings: <actual routing and next recommendation>
volume: prod +N test +N doc +N
```

Count additions from `git diff --numstat` for production `crates/**/src`,
tests including `.miz`/`.toml` fixtures, and `doc/`. Include both commits in
task budgets when a separate freeze is required. For a lane, reference the
inherited checkpoint and mark landing pending. Muse derives subsequent state
from landed tasks and the latest covering full result in its existing log.

`push: yes` requests publication through Muse under the
[standing Owner authorization](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7673813676)
and [publication controls](doc/design/ci_receipt_model.md#verification-stages).
Reserved changes and mixed PRs require individual Owner approval.
Lane dispatches carry neither push nor a batch cadence trigger. Report a
blocked requested push as incomplete.

## Final Response

Use the checkpoint and publication outcome. For a stop
without a commit, use the available run evidence and identify missing data.
Use one line per field and nothing else.

```text
result: done | stopped
commit: <hash> (pushed | local)
changed: <one sentence>
reviews: <phases, folded checks and material findings/removals>
verification: <passed/unrun commands; trigger>; full success <rev>; outstanding <n>
settings: parent <model/effort>; sub-agents <model/effort per role>
derived: <dispatch fields Codex filled in, or none>
next: <recommended task, model, effort>
blocker: <stopped runs only: reason and the decision Muse must make>
```
