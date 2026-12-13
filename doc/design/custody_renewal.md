# Custody renewal protocol

**Historical proposal only.** The [Owner stop order](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7665708638)
and [draft hold](https://github.com/aabaa/mizar-evo/pull/34#issuecomment-7665711312)
retire this entire plan and its single-owner follow-up. The proposal App,
brokers, separate authority services, hosted lab, one-use migration,
atomic publication experiments, delegation and first-publication Class A
demo have no delivery milestones. Preserve the records below. Follow the
[receipt model](ci_receipt_model.md) for active controls and the proposed replacement.

## Decide who may renew

Compare the entire actual prior-main commit B to the proposed final commit S
and compare installed custody to both. Check ancestry, file modes and contents,
generated inputs, effective build and test selection, including transitive effects.
Apply every applicable requirement. C takes precedence over B, then A.
Stop on missing evidence, ambiguity or unclassified drift. An ordinary change
with no renewal follows existing admission.

| Class | Eligibility | Required decision before use |
|---|---|---|
| A | Only new active tests and the deterministic inventory mirror produced by custody. No deletion, rename, replacement, weakened expectation, ignore or change to existing behavior. | After delegation is activated, independent intent and diff review plus independent custody verification permit autonomous renewal. No per-renewal owner decision. |
| B | Solver, toolchain, dependency graph, lock, cache, platform or environment pins within unchanged trust and verification rules. | Owner approves the exact old and new inputs, provenance and reconciliation. |
| C | Trust boundary, verification or selection policy, signing identity or keys, runner logic, delegation, exclusions or changes to existing test obligations. | Dedicated independent trust review of the concrete change and procedure, then explicit owner approval. |

Candidate and control authors cannot review, provision or admit their changes.
Muse may mechanically assemble the reviewed inputs. Independent reviewers check
intent, expected failures and coverage against the authority for the tests.
An independent custodian reconstructs the inputs outside the checkout. Only
Muse can admit. Reject weakening or an unexplained skip even with approvals.
A key proposed for rotation cannot establish its own authority.

## Why Phase 5a needs a separate decision

The [runner](../../.github/ci-receipts/admit.py#L94-L106) requires policy bytes
from B to equal independent custody. The [verifier](../../.github/ci-receipts/verify.py#L269-L293)
requires one exact policy, inventory, ignored set and environment. Installed
custody has 5,873 names. Main at `092f6fc3` has a 5,885-name policy after
138 moves and 12 additions. Neither permits ignores. Its source already adds
198 names, including three opt-ins, and has known failures. The repaired
source adds three active R-TRUST cases. A policy-only commit cannot pass
either inventory. A receipt cannot satisfy two unequal policy hashes.

Treat this as C including B. Keep all 5,885 identities and all 201 additions.
Require exactly 6,083 passes and three ignored out of 6,086. Preserve only
the [three qualified identities](../../phase5a-transition.md#why-the-base-must-change-under-owner-control)
in their original scope. Each was introduced as a measurement.

| Origin | Retain as opt-in | Scope that must remain intact |
|---|---|---|
| [SMT-05](https://github.com/aabaa/mizar-evo/commit/f98aa42690190b598d7eb16d64c20fc7c691656a) | `measure_smt_sessions` | Matched isolated or batched sessions with explicit pinned CVC5 |
| [PERF-D03](https://github.com/aabaa/mizar-evo/commit/a3607f0017f992fbc0faa0184a8caefa56db745f) | `instance_finder_geometric_profile` | Geometric search budgets and Kernel checks of returned evidence |
| [PERF-D01](https://github.com/aabaa/mizar-evo/commit/43ad3fec5ee457012cf662ee76590109df545441) | `perf_d01_fact_point_queries` | Timed point queries with status assertions and no timing threshold |

Retain their annotations and assertions. Separate runs do not count as active
passes. No pattern exemption. A scope change reopens C. Keep PERF-D07, PERF-D10
and PERF-A08 active. Independently classify their conditional benchmark paths
with the owner. An `ok` gives no credit for unobserved work. Stop on any
unexplained omission or missing required execution.

## Establish the authority before signing

Use a one-use owner decision outside Git to bind the transition **from B**.
This requires a new, independently reviewed custody entry point. It changes
who can designate the policy for this one edge. It cannot be invoked by a
candidate or selected as a fallback after ordinary admission fails.
The existing runner stays closed to mismatched bytes. Before any live use
the owner must name the custodian, authenticate the channel and approve
the independently tested entry point. With disposable credentials first prove
the Phase 5a transition and refusal on wrong anchors, mirrors, reviews, pins,
expiry, replay and failed runs. Test recovery after interrupted publication.
Keep legacy publication disabled and freeze unrelated provisioning.
Serialize the whole transaction outside individual script locks. Check immutable
inputs under lock before loading them and again at every handoff.

1. **Anchor.** Under exclusive custody, read actual remote main B and its
   tree, verifier and old policy P0. Compare byte for byte with separately
   authenticated historical copies. Record installed bytes independently.
   For Phase 5a require owner disposition of the exact installed-to-P0
   discrepancy, including the PERF-A02 map, before proceeding. Preserve old
   weekly attempts and failures against their actual source. Never assert
   that B ran against the repaired inventory or passed reconciliation.
2. **Prepare.** Independent custody derives successor policy P1 from P0
   and the reviewed delta. Freeze it and the complete external package in
   isolated storage without signing or publication capability. Muse assembles
   S descending from B with the repairs and exact tracked mirrors of P1 and
   weekly. Verify those copies against the independent bytes. S supplies no
   controls. Review the full B-to-S diff, including all planning changes.
3. **Reconcile.** On S independently list all and ignored tests, resolve
   repeated targets to their packages and check annotations and source intent.
   Run the required local checks and a clean signer-free unfiltered full run
   under the staged inputs. Exercise the weekly path separately on an isolated
   mirror of S. Both must match the expected names and outcomes exactly.
   Review the old failures against the fixes. Keep any scheduled real-main
   run separate. A rehearsal cannot discharge it.
4. **Authorize.** The owner authenticates a canonical transition record via
   a pre-established owner channel independent of S and the receipt signer.
   An external append-only register binds the decision to the exact record
   digest, approver, purpose, validity interval, unique sequence and unused
   state. An executor must authenticate that decision against independently
   provisioned authority before reserving it once. Missing authority stops use.

The record includes repository and ref, B and S commits and trees, old and new
control bytes by SHA-256, installed snapshot, class and itemized diff,
identity lists and dispositions, provenance, independent reviews and full
reconciliation evidence. Include the external admission implementation,
verifier, generator, plan, environment, runtime, effective nonsecret configuration,
weekly script and signer identity. Use strict canonical data with immutable
content references. Reject duplicate or unknown fields, substitutions,
revocation, expiry and replay. Keep this record separate from v1 evidence.

## Admit exactly one successor

1. Recheck the anchor, authorization, clean source, staged inputs, lock,
   live protections, independent code-owner approval, credential isolation,
   registration and activation canaries. Keep other publication disabled.
   Require both P0 equal to the authenticated predecessor copy and P1 equal
   to the authorized successor, independently provisioned custody and tracked
   mirror. Resolve P1 only from the external authorization for this B and S.
2. Muse runs a **fresh** sealed full gate on S with real base B. Apply
   [local custody](ci_receipt_model.md#local-gate-and-custody) and
   [solver preflight](ci_receipt_model.md#solver-preflight) to every full
   path. Require unchanged inputs, complete logs, actual zero exit and no
   failures, filters or self-skips of required work. Independently observe
   all 13 R-ENV controls in each run, including the partial CVC5 branch and
   zero launches for the bare-name refusal. Preserve evidence outside v1.
   Immediately before signing require those observations and recheck live
   refs, inputs, authorization and expiry. Confirm main and checked-out
   policy and script identity around each weekly run. The offline proposal
   lacks these controls. Any resulting pin change requires fresh review,
   reconciliation and authorization.
3. Require the existing authorized signature and unmodified **B verifier**
   with `--enforce` on the exact event, B, S and independently authorized P1.
   All [v1 checks](ci_receipt_model.md#receipt-and-transport) remain mandatory,
   including the single `cargo test` step and at most 24 hours from start.
   Preserve the Phase 5a signer, key, `mizar-local-full-v1` namespace and
   verifier. Bind the evidence ID to the reservation. Record P1 enforcement
   under the new selection rule. Never report acceptance by P0.
4. After separate publication authorization, recheck all bindings and
   freshness. Require fast-forward, one matching pending entry, unchanged B
   and absent remote tag. Only Muse may publish S and create `ci-receipts/<S>`
   atomically under an exact B lease. Read back both refs and evidence,
   finish the append-only ledger and consume the reservation. Use restricted
   custody transport only. Never waive a check or merge through the PR.
   Keep the reservation exclusive until readback, even across crashes.
5. Require actual main S and independent custody to match for the **next**
   ordinary admission. Activate P1 only after readback. For Phase 5a run
   immediate, separate exhaustive weekly reconciliation on actual S before
   further admission or R0. Preserve the independent weekly schedule.

On drift, failure or interruption, freeze publication and retain logs, pending
entries, previous packages, tags and counters. Reconcile uncertain remote
outcomes before any retry. Void unused authority on abort. Never reuse a
staged tag or pending receipt after invalidation. If either exists locally
on abort, require a fresh S. Refreeze changed bindings, renew the decision
and repeat affected reviews and runs. Restore only a verified matching installation.
After publication, repair forward under fresh authority without rewriting history.

## Class A automation and delivery

Use the same transaction after a separate C decision activates a bounded
standing delegation. Until then only the owner may provision. In place of
step 4 of preparation, a delegated service records a one-use decision.
Require a reconciled starting pair, authenticated independent review of the
exact diff and a separate custodian's authenticated derivation. The service
cannot certify its own output. For old identities I and additions D require
nonempty, disjoint D, exactly I union D, identical ignored set and unchanged
existing source, assertions, fixtures, execution paths and flags. Reject
collisions, ambiguous targets, changes to helpers, harnesses, discovery,
timeouts, filters or conditional compilation. Compare lists, per-case
outcomes and the full source diff. A name superset alone proves too little.
Only the canonical inventory and its digest may change in P1.
No delegation grants a push or transfers to another base. Prove a viable
independent [code-owner](../../.github/CODEOWNERS) approval route for the
protected mirror. A change to that protection requires separate C approval.

Muse can complete the one-use Phase 5a procedure independently of general
automation. Reuse its reviewed admission and reconciliation path. Develop
the classifier and delegated decision service separately under owner authority.
Before the **first Phase 5b publication**, independently exercise
the deployed Class A path end to end on disposable inputs. Show one approved
addition through matching successor readback and a subsequent ordinary
admission. Refuse before signing on removal, rename, ignore, same-name
weakening, ambiguous target, mixed B or C changes, missing or forged review
or stale authority. Exercise the transition failures above and block publication
on invalid evidence or moved refs. Hold autonomous use and that publication
until ready.

## Decisions reserved to the owner

- Ratify the exact predecessor and discrepancy, all names and each of the
  three retentions. Approve the corrected Vampire build, CVC5 launcher,
  executable and libraries, platform, Git, Rust, lock, cache and runtime pins.
- Approve the exact generator, plan, environment, configuration, weekly
  installation, external procedure and custodian after independent review,
  canaries and reconciliation. Authorize only the recorded transition.
- Decide main publication separately. Decide R0 only after signed admission,
  weekly success and resolution of every failure, baseline and trust issue.
  Phase 5b start and standing delegation each need separate authority.
