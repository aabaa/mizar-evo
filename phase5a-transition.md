# Phase 5a recovery and custody decision

**Historical decision packet.** Preserve these findings and opt-in identities. The [Owner stop order](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7665708638) retires the transition steps below. See the [local recovery proposal](doc/design/todo.md#ready-order).

**Draft for review. Keep R0 closed.** The owner authorized a separate transition on 13 December 2026 at 00:31 JST. This review combines the [planning work](report.md#recovery-and-first-dispatches), [predicate amendment](https://github.com/aabaa/mizar-evo/pull/33), [SAT design](https://github.com/aabaa/mizar-evo/pull/31) and [four repairs](https://github.com/aabaa/mizar-evo/issues/30). The earlier 20:19 decision did not identify a unique proposal. No earlier signature covers this source. Do not merge this draft, #28, #31 or #33 directly.

## Recovery findings

The unmodified reproduction stopped at ATP with 322 passes, two failures and two ignored. Its separate diagnostic run recorded 6,077 passes, three failures and three ignored. The combined worker observation before this report had 6,083 passes, three ignored and zero filtered. Keep these observations separate from the fresh checks reported on this draft and from any later sealed run.

| Repair | What to review |
|---|---|
| [R-WORD](doc/design/task_contracts/en/R-WORD.md) | Reconcile the 133 reserved words across Lexer, Session and Build. Preserve positive and refusal cases for names and the affected Claim and Snapshot corpus. |
| R-DIAG | Align E0104 and its six per-code checks with Chapter 22. Preserve the other five applicable reflection summaries. |
| [R-TRUST](doc/design/task_contracts/en/R-TRUST.md) | Keep BatSat re-search solver-trusted across import, publication and cache. Preserve independent non-SAT evidence. Refuse excessive complete premises with E0321 before ATP, without pruning. |
| [R-ATP](doc/design/task_contracts/en/R-ATP.md) | Isolate spool ownership and executable writers. Preserve crash, timeout and incomplete-result refusals. The original Driver termination had no recorded signal. Later SIGSEGV observations cannot identify it. The original held-pipe error has no confirmed ETXTBSY attribution. |

## Why the base must change under owner control

The comparison starts at [main 092f6fc3](https://github.com/aabaa/mizar-evo/commit/092f6fc3c688420c1fa8e80d789cb806d91ab37f). The [admission runner](.github/ci-receipts/admit.py#L94-L97) requires identical policy bytes on actual prior-main and in independent custody. The [verifier](.github/ci-receipts/verify.py#L269-L284) checks the exact inventory and input digests. Installing the current main policy alone would still fail. This branch leaves both controls unchanged.

| Stage | Qualified identities | Ignored | Explanation |
|---|---:|---:|---|
| Installed policy | 5,873 | 0 | Predates PERF-A02 |
| Main policy | 5,885 | 0 | 138 one-to-one moves and 12 additions |
| Reproduction | 6,083 | 3 | 198 additional identities, preserving all prior names |
| Combined | 6,086 | 3 | Three further R-TRUST cases |

Review the proposed canonical inventory digest `ae13ac823544c589cfb1a49f7fd5198ddfc04f44bf0265eef1ad1699e3095070`. The owner must decide each existing opt-in measurement below. All remain in inventory. No old case becomes ignored.

- `unittests src/lib.rs (mizar_atp)|backend::smt_model::tests::measure_smt_sessions`
- `unittests src/lib.rs (mizar_atp)|translator::tests::instance_finder_geometric_profile`
- `unittests src/lib.rs (mizar_checker)|type_checker::tests::perf_d01_fact_point_queries`

## Decisions in order

1. Review the exact external renewal package independently. Decide the inventory and all three annotations, Git and host changes, toolchain, lock and offline cache, [corrected Vampire 4.9](doc/design/task_contracts/en/R-ENV.md#phase-5a-worker-pin-correction-after-reproduction), CVC5 1.1.2 launcher, ELF and libraries, generator, environment, single-command plan and weekly installation. The installed runner paths stage only the old Vampire. The launcher alone cannot supply CVC5.
2. Identify the authorized origin and installation order for a matching trusted prior-main and independently provisioned policy. Require full local reconciliation before activation, independent review, protection readback and canaries. If the existing process cannot establish these inputs, stop. Preserve the signer, namespace, ledger and counters. Recheck the full comparison on any change of base, source or inputs.
3. Muse must reconcile weekly testing separately and obtain a [fresh signed full run](doc/design/ci_receipt_model.md#local-gate-and-custody) on the exact final commit, tree and base. Verify both real solvers, including the previously partial CVC5 case and intentional zero-launch bare-name refusal. Require every expected result, unchanged inputs and complete logs. Only after owner review and enforcing prior-main verification may custody publish main and its create-only evidence tag atomically.
4. Decide R0 only after resolving every failure, classification, baseline and trust question. Ordinary Phase 5b work needs explicit owner permission. No solver choice, proof credit, M1c readiness or schedule change follows from this review.
