# Local verification and signed receipts

## Status and authority

Owner decisions `MIZAR-CI-ABOLISH` and `MIZAR-CI-FULLRUN-REMOVAL`
(2026-11-23, with the weekly amendment) require local verification.
GitHub Actions is off by default; its only permitted use is verifying the
signature on a locally produced test execution record. Run all tests and builds
locally, including focused, full and weekly checks. Do not add other required
Actions checks or a new workflow. Receipt acceptance grants no language or proof credit.
The [Owner decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7665708638)
stops [renewal development](custody_renewal.md) immediately. The
[amendment](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7666279006)
revises the [proposed local rules](https://github.com/aabaa/mizar-evo/pull/35#issuecomment-7666277131).
Preserve all artifacts, logs and failures. The
[local GO](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7666804102)
activated the simplified workflow, approved local R0 and lifted the local
development hold. The
[publication decision](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7671590226)
and [post-merge follow-up](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7672393498)
separate development main from formal releases under the stages below.
Preserve historical signed receipts and counters. No signing, deployment,
protection change, bypass or formal release follows from local GO.
References: [OEIS D9 receipt](https://github.com/aabaa/oeis-semantic-atlas/blob/39d91933161509fbe95312efd017bdcf38f39621/docs/D9_LOCAL_TEST_RECEIPT.md),
[D9 sanity](https://github.com/aabaa/oeis-semantic-atlas/blob/39d91933161509fbe95312efd017bdcf38f39621/docs/D9_CI_RECEIPT_SANITY.md),
[FCL D1](https://github.com/aabaa/formal-cad-language/blob/939342784b0efac84c51035c401029e32869be4a/docs/core-local-receipts.md).

## Local development

Follow the [ready order](todo.md#ready-order). The Owner accepted the reviewed
unsigned full success on S
`c098c7af44493c8e847f7d7c4c67de1c1d5490a0` (tree
`7fbb157e8c3b5ec7f51bcdbf8554322186c51823`) as the local R0 baseline.
Retain the matching recovery logs and count subsequent
landings separately. This result covers S alone and leaves the historical
signed count unchanged.

After GO, Muse assigns an AI implementer and a separate AI reviewer.
Review the actual code and test diff against the specification, including
fixtures, assertions, failure stages, thresholds and selection. Preserve
Kernel and proof acceptance rules. Apply [Task Workflow](autonomous_crate_development.md#task-workflow)
for combined review and specialist scrutiny. Record commit, tree, commands,
outcomes, failures and review in Git and existing run logs. Routine fixes,
implementation and pure active additions need no individual Owner approval,
policy renewal or signed receipt. Local evidence lacks independently signed
provenance. Never describe it as signed or published.

Compare focused results with the expected selection and review any removal. At full regression
compare the listing and observed outcomes by target and qualified case name,
including multiplicity, against the last reviewed integration. Account for
moves and renames one to one. Review additions and preserve existing obligations
even when names, counts and passing results stay identical. Stop on
unexplained loss, any failure, unexpected filtering or skipping, incomplete
logs or missing solver work.
Refer weakened obligations, new exclusions and trust or pin changes to the
Owner before proceeding. Keep the [three exact opt-ins](../../phase5a-transition.md#why-the-base-must-change-under-owner-control),
all 18 historical failure checks and 13 solver execution controls. Advance the
comparison baseline only after independent review and successful integration.

## Verification stages

For local integration and development main, apply the [documentation-only exception](autonomous_crate_development.md#verification-cadence) before selecting checks below. Record the scope and focused checks in the PR.

| Stage | Owner and required result | Limit |
|---|---|---|
| Task and local integration | Worker, then Muse. Apply [Verification Cadence](autonomous_crate_development.md#verification-cadence). | Check the combined tip with focused and interaction tests. Require full success when due. |
| Development main | Independent AI review and test-integrity review, unfiltered local full success on the exact candidate against the current base, and Muse publication under the [standing Owner authorization](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7673813676) and [follow-up](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7674361218). Reserved changes and mixed PRs require individual Owner approval. Record commit/tree, inputs, checks and logs on the PR. | A second human, signed admission and an atomic evidence tag are not required. Where required, the pre-merge full run is independent of local cadence. Follow effective GitHub protections without administrator override, self-approval, force-push or deletion. Workers do not change live settings. |
| Formal release | Retain the [three release gates](release_criteria.md), signed evidence and separate Owner authorization. | The release-tag procedure remains a separate Owner decision. Development-main readiness grants no release permission. |
| Weekly reconciliation | Muse runs the unfiltered suite independently on the current local integration tip and keeps its identity, logs and failures. Preserve scheduled main checks. | No substitution in either direction, even on identical inputs. |

### Solver preflight

Automated preflight takes effect only after its implementation and independent
verification. Until then check the same solver requirements manually and retain
the evidence; absent tools or execution evidence keep the gate open.

Before any full run (including weekly), require both pinned executables
under `.tools/provers/`, `vampire-4.9/vampire` and `cvc5-1.1.2/cvc5`.
Before focused solver work check each required backend. In the test environment
verify the approved toolchain and each executable's path, hash and exact
version with bounded probes. Reject unexpected overrides, including a
`MIZAR_CVC5_1_1_2` resolving elsewhere. Check genuine invocation on a known
input and retain probe results with the log. Bind these inputs to the
reviewed environment and plan. Verify unchanged inputs after execution.

Missing, mismatched or unresponsive tools, missing evidence of required
backend execution or a self-skip block credit even with a green summary.
Stop before expensive work if preflight fails. Preserve failures, restore
the approved environment and rerun the required gate. Never change tests,
ignored lists or expectations to accommodate a missing solver.

### Reusing a signed full run

This substitution takes effect only after authenticated target identification
and condition comparison are implemented and independently verified. Until then
run both standalone lint commands; documentation adoption grants no credit.

Apply [evidence reuse](autonomous_crate_development.md#evidence-reuse)
to a signed run only after enforcing verification of the complete receipt.
For standalone lint credit, require the authenticated log and trusted
inventory to identify **both** `mizar-checker` and `mizar-test`
`lint_policy` binaries unambiguously, with matching effective build and
runtime conditions, all expected cases, separate passing summaries and
no skipped, filtered, ignored or failed cases in either. Aggregate counts,
binary order or a shared target name alone are insufficient.

If either target or equivalence is uncertain, run both standalone commands.
Do not delay a due check hoping for a later receipt. A failed, partial,
expired or invalid run grants no credit. Focused passes cannot cure a
failed full run or authorize publication. Never add steps to a v1 manifest.

## Local gate and custody

This section and the remaining sections preserve the existing signed-receipt
controls for separately authorized formal-release use. They do not gate local
development or development-main publication. The release-tag procedure still
requires a separate Owner decision; preserving this machinery does not activate
it for a release. Local integration and R0 require neither remote publication,
a receipt tag nor new services.

After lane integration, the orchestrator seals source commit S and its exact Git tree.
Its fixed, reviewed generator runs outside worker checkouts from orchestrator-owned storage;
workers cannot select its implementation, plan, environment, signer or success values.
Use a dedicated clean checkout, exclusive execution and a controlled environment; disable
ambient Cargo/Rust configuration and unreviewed wrappers, and bind dependencies to Cargo.lock.
Preflight and postflight verify HEAD, tracked/untracked cleanliness and unchanged inputs.
The generator itself launches one unfiltered `cargo test`, captures complete stdout/stderr,
waits for its actual exit status and records test summaries, including ignored tests.
No filters, extra arguments, skips, synthetic counts or worker-provided result files qualify.
Failure, timeout, concurrent mutation or incomplete capture cannot produce a passing receipt.
A failed or invalidated gate needs a new successful gate.

The plan binds exact commands, Rust/Cargo versions, host/target, relevant environment,
dependency-lock identity and generator source identity. Expected environment and test-inventory
rules are custody-selected, versioned inputs, never learned from the candidate receipt.
Toolchain/dependency drift or removed/ignored tests require reviewed baseline renewal
and full local reconciliation before the renewed baseline can authorize receipts.
Local Linux execution is a signer observation, not independent Ubuntu-host equivalence.

## Receipt and transport

Use versioned strict canonical UTF-8 JSON: fixed keys/types, no duplicate/unknown keys,
floats or trailing bytes; deterministic sorted compact encoding with a terminal newline.
Bind repository identity, S/tree, comparison base, trusted policy/plan and generator hashes,
environment/inventory identities, ordered steps/commands, UTC start/end, durations, actual
exit statuses, pass/full scope, counts/ignored names and log SHA-256/size.
All mandatory steps must succeed; an empty or partial test inventory cannot qualify.
Sign exact manifest bytes with OpenSSH Ed25519 namespace `mizar-local-full-v1`.
The private key and generator stay outside Git and worker access; custody pins the
authorized identity/public key and generator/plan identities from trusted policy.
Freshness is at most 24 hours from execution start, with ordered times and no future times.
Key rotation/revocation and plan renewal are owner-controlled trust changes;
renewed pins require successful full local reconciliation before authorizing receipts.

Keep evidence outside S: create one evidence commit with fixed regular blobs
`manifest.json`, `manifest.sig`, `cargo-test.log`, referenced by create-only tag
`ci-receipts/<S>`. The source commit never acquires its own receipt or a post-test amendment.
Publish evidence and S together; retain full logs and an append-only custody publication ledger.
The verifier derives S from the event, fetches only the exact tag and bounded blobs, verifies
signature before interpreting claims, then schema/identities/log hash/size/freshness.
Never execute evidence or select a source revision/key/plan from its claims.
Missing, malformed, forged or mismatched evidence fails enforcing sanity,
with no older-receipt fallback. Revoked or expired evidence cannot authorize a shortcut.

## CI routing and trust exceptions

Formatting, all-feature Clippy, dependency and corpus-plan validation run locally.
The signed admission route below is separate from development-main publication.
The installed [admission runner](../../.github/ci-receipts/admit.py) is custody-owned,
not executed from candidate code. It loads the verifier and policy from the exact
prior-main base into isolated storage and verifies the staged signed evidence before
publication. Missing independent controls, invalid evidence or a changed base refuses.
Publication checks fast-forward ancestry, uses an exact-base lease and atomically
creates the evidence tag with the sealed source. Legacy generator publication is disabled.

For signed admission, V1 covers all changes; path classification confers no semantic credit.
Trust-control changes still require independent review; candidate policy, signer,
generator or runner cannot authorize itself. GitHub requires no Actions status checks.
Respect the main-update restriction, independent owner-review rule, stale-approval
dismissal, force-push and deletion guards. AI review cannot supply GitHub
approval. If compliant publication is unavailable, hold publication without
using an administrator exception. Administrators and their credentials are trusted: GitHub does not independently
verify receipt signatures. Administrative compromise remains outside this assurance.

Classify the entire prior-main-to-source delta with ancestry checked, never just its
latest slice. The exact final integration commit/tree requires its own receipt;
PR/head receipts cannot authorize a different merge tree. Moved refs invalidate admission.
Follow the separate weekly schedule in [Verification stages](#verification-stages).

## Activation boundary

Keep the receipt activation canaries, independent custody review, live
protection readback and local weekly registration. Fixtures cannot establish
external controls. Rollback halts publication for local repair and reconciliation.

Activate each tooling-dependent rule only after its own implementation,
verification and independent review. Before relying on solver or lint evidence,
independently review the generator, environment and weekly provisioning against
these requirements. Other implemented rules need not wait for these tools.
Reconcile changed pins or test inventories through the existing owner
renewal process and successful local full testing. Until then leave
unproved gates open.

Receipts attest a trusted signer's observation, not proof certificates or independent
execution; host/signer compromise and unobserved inputs remain outside their assurance.

## Bootstrap operation

The orchestrator stores `generate.py`, `admit.py`, `weekly.sh` and `custody.json`
at `~/orchestration/ci-receipts/`; keys and the append-only publication ledger stay there.
Only the owner provisions custody and reviewed tool, environment and inventory pins.
The generator uses Linux namespaces, read-only Git/toolchain inputs, an isolated
checkout/cache, offline dependencies and a bounded log pipe; inotify and pre/postflight
checks reject source mutation. Exact test names, ignored names and counts must match
the reviewed baseline. The admission runner checks signatures and publishes only a
pending custody receipt; custody configuration disables the former `--publish` route.
The weekly local timer invokes `weekly.sh` under the same exclusive custody lock,
with a clean source checkout and retained local logs; it creates no substitute receipt.
Run the disposable matrix with `python3 -m unittest discover -s tests/ci_receipts -v`;
generator tests use external custody, or `CI_RECEIPT_CUSTODY` for a disposable copy.
