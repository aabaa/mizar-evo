# Codex Dispatch Template

Owner: the outer orchestrator (Muse, or the user acting in that role). This
file is the fill-in form and pre-dispatch checklist only. The rules live in
the protocol's [Dispatch Boundary](./autonomous_crate_development.md#dispatch-boundary)
and [Gate Tiering](./autonomous_crate_development.md#gate-tiering); the dispatch
fields and the final-response form live in
[`AGENTS.md`](../../AGENTS.md#dispatch-boundary).

## Before Dispatching

1. Select one unit under [Gate Tiering](autonomous_crate_development.md#gate-tiering).
   Identify any failed pattern criterion, eligible family bundle and
   applicable references or required freeze.
2. Use isolated worktrees, one writer per worktree. Identify dependencies
   and ready commits for [batch integration](autonomous_crate_development.md#batch-integration)
   from existing checkpoints. Lane workers never publish.
3. Carry forward the last covering result and count. Apply
   [Verification Cadence](autonomous_crate_development.md#verification-cadence)
   before dispatch. A batch never postpones an immediate trigger.

## Form

```text
# Dispatch from <orchestrator> (outer orchestrator)

This is a dispatch under the AGENTS.md Dispatch Boundary. Execute exactly this
one unit, then write the fixed-form final response and end the run.

- Unit: <freeze and implement | implement | decision freeze> <id and scope>
  <bundled slices or decision if applicable>.
- Authority paths: <specification and TODO row, reviewed contract or chat scope, ledger, dependencies>.
- Gate tier: <pattern | full: failed criterion | light>.
- Test matrix: <acceptance test references | intended cases and cap>.
- Verification state: <checkpoint reference or last full success and outstanding count>.
- Full trigger: <none | name>.
- push: <yes | no>
- Model and reasoning setting: <model>/<effort> (set by the launcher).

Codex agent を使い、AGENTS.md のワークフローに従って、完了まで進めてください。
```

Launch with `codex exec -m <model> -c model_reasoning_effort="<effort>"
-s workspace-write -o <run>/last_message.txt "$(cat <run>/dispatch.md)"` from
the workspace root. The Rust toolchain is already on the sandbox `PATH`; do
not add toolchain variables to the dispatch.
