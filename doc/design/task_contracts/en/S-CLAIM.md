# Task S-CLAIM: Guarantee-specific claim closure
Canonical language: English; [Japanese pointer](../ja/S-CLAIM.md). Full tier; status: implementation pending.
Primary owner: [Proof](../../mizar-proof/en/00.crate_plan.md).
Supporting owners: [Artifact](../../mizar-artifact/en/00.crate_plan.md), [Driver](../../mizar-driver/en/00.crate_plan.md), [Checker](../../mizar-checker/en/00.crate_plan.md), [Parser](../../mizar-parser/en/00.crate_plan.md).
Consumers: existing native artifact/current-input callers. Dependency: [S-POL](S-POL.md).
Authority: [ready-order S-CLAIM](../../todo.md#ready-order), [§23.0](../../../spec/en/23.package_management_and_build_system.md#230-rust-ecosystem-integration), [§23.5.1](../../../spec/en/23.package_management_and_build_system.md#2351-mizirjson-artifact-format), [§21.7](../../../spec/en/21.source_code_annotation_and_atp.md#217-atp-integration), Q2-5/Q5-2 in [decisions](../../spec_phase4_19a_decisions.md), §16.1/16.2/16.7.1.
Bootstrap: [genuine FILE/Artifact](DRIVER-GENUINE-REFLEXIVITY-FILE-ARTIFACT-CONSUMER.md), same-result Kernel receipt; existing `pass_proof_verification_theorem_status_open_assumed_001.miz` intent.
Gap: source_drift/test_gap in closure production, allowance admission and decision transport; local status/raw slices are insufficient authority.

## Boundaries

Owner invariants/test design: [Proof policy](../../mizar-proof/en/policy.md#claim-closure), [Artifact transport](../../mizar-artifact/en/manifest.md#claim-closure-transport), [Driver currentness](../../mizar-driver/en/frontend_adapter.md#current-claim-closure).
Proof authenticates fresh owners, binders/types, formulas/references and builtin-set guards; each theorem is a separate guarantee. Records use exact package/module/declaration identity and domain-separated, dependency-sensitive checked-meaning fingerprints; source association remains separate.
Ordinary records bind genuine same-result Core/VC/Kernel target/hash, polarity and method. BatSat stays solver-trusted: DischargedBuiltin, used_axioms and raw Open slices confer no independent/completeness credit. Development observation remains separate from strict consumer minima, preserving acquisition restrictions.
Assumed/open/draft guarantees traverse actual source assumption/unfinished authorities and checked builtin typing. Distinguish unfinished_open/unfinished_draft; internal node IDs never replace canonical guarantee identity/fingerprint approvals. Missing/stale/foreign/conflicting/incomplete authority refuses.
Dev discloses assumptions conditionally; publish/release require exact current consumer approvals. Reject duplicate/stale/unknown/ambiguous allowances; dependency approvals never authorize consumers. Approvals waive neither unfinished obligations, inadequate ordinary evidence nor native safety.
Traverse deterministic full paths; reject cycles/missing records. Builtin local hypotheses are not deliberate global assumptions. Reflexivity eliminates cited theorem premises: separate those citations from reliance edges. Independent replacement requires an actual independent producer.
Checker extends intake only for naked modified headers with original tokens and actual binder/equality typing. Parser adds Draft to existing theorem/visibility prefixes/synchronization; preserve distinct Draft status. No source rewriting or fabricated typed AST.
Correct only two naked open/assumed metadata refusals in existing `source_theorem_equality.rs`, adding actual types/status and unchanged Core/VC/Kernel refusal. Preserve justified-modified, reserved, recovered, malformed, foreign and unsupported-body negatives. Proved modified bodies/sorry extraction remain unsupported.
Build retains Cargo parsing; Driver resolves owning scoped allowances/targets and surrounds reconstruction/readback with captured source/Cargo/session currentness checks.
Artifact owns versioned finite data schema: per-export records/targets, source/policy binding, methods, dependencies, assumptions, unfinished paths and decisions. Use existing canonical binary/JSON and atomic manifest transport; development_artifacts carries audit data, never witness authority.
Require unique typed sidecar, exact module/export/target/hash/schema bindings and equality with fresh Proof evaluation. Missing/old/corrupt data gives no claim; fresh-root publication or explicit replacement prevents stale generations. No second store/acceptance engine.
Writes: bounded Parser/Checker prerequisite, Proof policy/closure, Artifact codec/transport, Driver consumers, tests and paired owner-boundary docs. Present public seams/>300 production lines before implementation.
Defer imported theorem-premise closure, registrations/implicit producers, Template/Reflection, native correspondence/computation, independent SAT, general runtime/CLI/cache authority and release permission; unsupported/mixed profiles fail closed.
Coverage audit remains partial; no language/spec change, corpus activation, existing trace-status promotion or semantic coverage credit.

## Matrix and exit

Seven groups maximum; establish genuine source-to-readable-claim setup before expanding:
1. Scheduled Disk/captured reflexivity: exact receipt/method/builtin context, dev decision through binary/JSON/manifest/readback; strict no_claim.
2. Multiple exported/selected guarantees: exact coverage/order, deterministic clean/edit/trivia/rename meaning/currentness distinctions.
3. Real assumption→builtin paths: dev conditional, strict missing-approval refusal, exact approval conditional; stale/duplicate/unknown/dependency-only refusal.
4. Real open and draft→builtin paths/readback: distinct origins, unfinished identities/full paths; no claim despite allowances.
5. Actual references: eliminated earlier citation separate; self/forward/cyclic/missing or unsupported implicit producers refuse; graph corruption supplements genuine-source coverage.
6. No trusted→independent laundering: source/VC/policy/target/receipt mutations, missing evidence, conflicting records and incomplete coverage refuse.
7. Codec/schema/hash/binary corruption, missing sidecar, partial writes/currentness failures/stale updates preserve valid publication.
Test-first `tests/miz/pass/parser/pass_parser_draft_theorem_001.miz`: parse-only sidecar and existing theorem-parser trace binding; no proof credit.
Require independent preimplementation specialist/intent review, actual-diff specialist and combined sufficiency/test-integrity/implementation/volume/consistency/nine-gate review. Freeze EN blob; compare staged blob.
Run fmt; affected/workspace all-target/all-feature Clippy -D warnings; both policy lints; affected Parser/Checker/Proof/Artifact/Driver/Build tests; original equality metadata; parser-standard and proof-verification corpora; real E2E; links/ledger/DAG; genuine-solver unfiltered full (trust/policy trigger), jobs4.
Retain complete external logs; reconcile inventory, three opt-ins, eighteen recovery cases, thirteen solver controls and pinned hashes against PR36. Exit requires seven groups, current reader decisions and all final gates passing.
