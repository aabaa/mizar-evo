# Solver provenance on main 00bd5b1b

2026-12-20 · [Issue #217](https://github.com/aabaa/mizar-evo/issues/217) ·
[Owner AA6](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7872078784)

This record binds executable bytes to one bounded execution of the integrated
source-sequent verification path. Tested revision:
`00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72`, tree
`802e248d51e034b946e819f15eabfec0aa216d1e`. All source links below select that
revision. No production code, tests, solver pin, acceptance rule or trust boundary
changed. Executable-byte hashing is external observation; no runtime hash recorder
or enforcement was added. The [original post-merge evidence](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7870536192)
and [#205 audit](https://github.com/aabaa/mizar-evo/pull/205#issuecomment-7866665846)
retain their original scope, including historical failures and record exceptions.

## Executables and command identities

Both host paths below resolve to themselves. SHA-256 before and after the run:

| Executable | Resolved host path | SHA-256 |
|---|---|---|
| Vampire 4.9, commit 5ad494e, mizar timer fix 1 | `/data/project/worktrees/mizar/pr217-track/.tools/provers/vampire-4.9/vampire` | `d1d8a880d69d2b4efffc6ed426f8bde19c4ae6feec36e3aebb68f1f69d0ffe2c` |
| CaDiCaL 3.0.0 | `/data/project/mizar-cadical-compare-20261215/cadical/build/cadical` | `f28d79f766384944f45a195326b675aed768867ea464c4f573b0cddf7f7f65a8` |

Vampire was copied from the preceding post-merge worktree's audited executable to
this worktree's ignored `.tools/provers/vampire-4.9/vampire`. The expected SHA-256
was checked before any solver execution. CaDiCaL was used in place, selected by
`MIZAR_SAT_CHECK_CADICAL` for the optional live producer branch of the existing test.
No solver wrapper or replacement launcher was introduced.

The [Vampire argv constant](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-atp/src/backend.rs#L2321),
[source-sequent construction](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-atp/src/backend.rs#L2375),
[private problem argument](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-atp/src/backend.rs#L2928)
and [process spawn](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-atp/src/backend.rs#L3333)
produce the following representative exact command (PID 3034239, successful
`execve`); the remaining five commands differ only in the private input path:

```text
/data/project/worktrees/mizar/pr217-track/crates/mizar-atp/../../.tools/provers/vampire-4.9/vampire --mode vampire --input_syntax tptp --proof tptp --output_axiom_names on /tmp/mizar-atp-backend-70dd29e2509b5eb1547104a4a29278b41089a83a36aba4158ee7cbbf7c65d267/problem.input
```

The path containing `crates/mizar-atp/../..` resolves to the recorded host path.
Each search is preceded by that executable with the sole argument `--version`.
The production process clears its environment; the search wall timeout is 10 s.

The [test's optional live call](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-test/tests/module_imports.rs#L4331)
enters [the driver producer](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-driver/src/driver.rs#L92).
Its [command construction](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-driver/src/driver.rs#L131)
and [supervised spawn](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-driver/src/driver.rs#L311)
produce this exact outer command (PID 3034248, successful `execve`):

```text
/usr/bin/bwrap --unshare-all --unshare-user --disable-userns --new-session --as-pid-1 --die-with-parent --cap-drop ALL --clearenv --ro-bind /usr/lib /usr/lib --ro-bind /usr/lib64 /usr/lib64 --symlink usr/lib /lib --symlink usr/lib64 /lib64 --ro-bind /usr/bin/prlimit /limit --ro-bind /data/project/mizar-cadical-compare-20261215/cadical/build/cadical /producer --remount-ro / -- /limit --nproc=1:1 --cpu=4:4 --as=536870912:536870912 --nofile=32:32 --fsize=0:0 --core=0:0 -- /producer -q --no-witness --seed=0 --no-factor --lrat --no-binary - -
```

PID 3034252 successfully executes `/limit`, then `/producer` with exactly
`-q --no-witness --seed=0 --no-factor --lrat --no-binary - -`, and exits 20
(UNSAT). The traced read-only bind identifies `/producer` with the recorded
CaDiCaL host file. The [existing producer pin](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-driver/src/driver.rs#L218)
checks size and BLAKE3 before and after production; that pin is distinct from the
external SHA-256 reported here.

[ATP command_fingerprint](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-atp/src/backend.rs#L3744)
hashes semantic executable identity and configuration, not executable bytes.
Canonical path/argv guards and a Vampire 4.9 version-prefix check do not constitute
a SHA-256 record. This document supplies the requested external correspondence
without making a new runtime identity claim.

## Bounded correspondence run

Linux x86_64; Cargo/rustc 1.99.1; `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`,
`CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_INCREMENTAL=0`,
`CARGO_TARGET_DIR=/tmp/pr217-provenance-target`; the CaDiCaL override is the exact
host path above. No other `MIZAR_*` override was present.

```sh
timeout 240 strace -f -s 4096 -e trace=execve,wait4 \
  -o /tmp/pr217-provenance-evidence/correspondence.strace \
  cargo test --locked --offline -p mizar-test --test module_imports \
  strict_import_checks_the_citing_theorem -- --exact --nocapture
```

Exit 0; **1 passed, 0 failed/ignored, 84 deliberately filtered**, 0.66 s test
execution, 42.31 s including compilation/tracing. Successful `execve` records:
six Vampire searches, six Vampire version probes, one CaDiCaL `/producer` run.
The trace includes collection of solver exits. No CVC5 execution occurred.
[CVC5's separate model-test route](https://github.com/aabaa/mizar-evo/blob/00bd5b1bf7ce29ab970ef9944bb07bb57c9b3e72/crates/mizar-atp/src/backend/smt_model/tests.rs#L107)
is outside this selected path; this run grants it no verification credit.

Before the test, separate probes bounded at 10 s checked both versions, a Vampire
contradiction (exit 0, Unsatisfiable), and a CaDiCaL contradictory CNF (expected
exit 20, UNSATISFIABLE). The recorded resolved paths, SHA-256, device/inode, size
and modification timestamps were identical before and after all execution. There
was no observed substitution. These local unsigned observations do not provide
adversarial attestation against transient file mutation between observations.

An initial sandbox tracing probe of `/bin/true` was denied by ptrace permissions;
no verification test ran in that attempt. The single test above ran once with
approved tracing permission. The denial is retained as a console-derived tooling
exception. No full suites, audits, fmt, Clippy or lint-policy suites were rerun.

Raw logs, exact argv records, runner, identity snapshots and extracted successful
solver execs remain outside `doc/` at `/tmp/pr217-provenance-evidence/`. They are
local artifacts, not remotely archived or signed. Durable checksums:

| Artifact | SHA-256 |
|---|---|
| `correspondence.log` | `e76543c8a140539cc23a43358a9f9afa2528eab2b29a8665d304d26d89b68625` |
| `correspondence.strace` | `b47b5bec29b962f5fc15abaab5d5f6196e38dc073d2710b71bf1f6c4d97e74a5` |
| `before.json` and `after.json` (identical) | `9f2c31c02cd331dc6caa88f7b6fce747b50d0a53651aeb91095d168c99a61950` |

## Verification checkpoint reconstruction

The latest located reviewed full success that can anchor the integrated history
is `9b266be6d7fe0848bf4c5f0c2a35e84d8d72ac07`, tree
`6317645c3356c4d41dbc3bb317177b25c4745551`:
[independent #194 audit](https://github.com/aabaa/mizar-evo/pull/194#issuecomment-7863495751).
Its author's `/data/project/mizar-194integ-20261219/commands.jsonl` records an
unfiltered `cargo test`, exit 0, unchanged inputs and that exact tree. Reading
the existing `full.log` confirms 116 summaries totaling **6,447 passed, 0 failed,
3 ignored, 0 filtered**; SHA-256
`5d75b1098b396afd0de4b153d6610a5199ef8ad8637f58a21a850bd5b53150ff` matches the
commit trailer. This is record inspection, not another execution. The independent
audit separately reports its own full result; its log digest is different.

From this checkpoint to main `00bd5b1b`, first-parent landing diffs reconstruct
**four outstanding non-exempt tasks**, with no located covering reset:

| Landing | Count effect | Reason |
|---|---|---|
| #194 integration `feccac0b3` | 0 | Relative to tested `9b266be6`, only 238 design-document lines differ; the audit separately checked that documentation delta. |
| #201 `d2d73c488` | 0 | 72 design-document lines only. |
| #205 `28e602559` | +1 | ATP instrumentation and CLI tests. |
| #203 `2c3765270` | +1 | Adds executable `tests/s3` probes, runner and recorded results. |
| #210 `b3a088c8c` | 0 | 140 design-document lines only. |
| #200 `ed73d9f9e` | 0 | 69 design-document lines only; no Checker implementation lands here. |
| #206 `402a8b9b1` | +1 | Adds common integration tests. |
| #212 `00bd5b1bf` | +1 | Adds common tests and an isolated executable experiment. |

Branch-local full successes for #205, #206 and #212 cover their own trees, not the
combined six-PR main. The original post-merge checks and this one selected test
cannot reset the outstanding count. This prose report is exempt: **4 remains 4**.

Thus the available records replace the unknown inherited checkpoint with the
identified historical full success and a reconstructed count of 4. A full success
on main `00bd5b1b` itself remains unestablished: missing is an existing complete
unfiltered integrated-tree run record, its exact tree/environment/solver bindings,
inventory reconciliation and review, or a later Muse checkpoint carrying those
references. If such a later covering record exists outside the inspected history,
Muse must reconcile it before treating this reconstruction as the current global
checkpoint. NO-RETEST remains in force; this record repair schedules no full rerun
and grants no new full-run, publication-readiness or proof credit.
