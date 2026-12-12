# Task Ledger: mizar-vc

> [現行の順序](../../todo.md#ready-order) — VC 32–60 全体の完了は待たない。M-SEQ/M1a と A-BOOL/A-STATE は実際の束縛を必要とし、追加の義務は各機能が担う。

> 正本は英語です。英語版:
> [../en/task_ledger.md](../en/task_ledger.md)。

この ledger は自律 `mizar-vc` crate work の再開地点である。task を開始する前に
`git status`、`git log`、この表、[todo.md](./todo.md) を確認する。task は、
commit が履歴に存在し、最終 review outcome、verification result、deferred
理由が判明して初めて完了である。commit は自分自身の最終 hash を同じ commit
内に含められないため、自己 hash は次 task 開始前に `git log` で確認し、後続の
記録ポイントまたは closeout task で backfill する。

| Task | 状態 | Commit | Reviews | Verification | Deferred / notes |
|---|---|---|---|---|---|
| 0. Crate plan | complete | `9697036b0f012cfc578a015dc5a0d6f37bf85143` | Spec/doc review: medium registration-correctness と derived-doc authority findings を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: no findings。Full implementation review: low future-link と stale task-scope findings を修正し、final re-review は no blocking/high/medium findings。Source/doc consistency review: medium task-15 と conditional-verification findings を修正し、final re-review は no blocking/high/medium findings。 | `git diff --check` は明示 staging 前に passed; `git diff --cached --check` は明示 path staging 後に passed。 | Docs-only。初期 `spec_gap`、`test_gap`、`design_drift`、`source_drift`、`external_dependency_gap`、`deferred` rows を `00.crate_plan.md` に分類し、現在の runner / verification gap と registration-style correctness seed scope に合わせて todo wording を同期する。crate source は作らない。 |
| 1. Crate scaffold and lint-policy guard | complete | `adfff1cbc3ebce9db13e73d4d29bfd9b1ac1971d` | Spec/doc review: no blocking/high/medium/low findings。Test sufficiency review: low private-scope guard finding を修正し、final re-review は no findings。Full implementation review: guard 強化後 no findings。Source/doc consistency review: no blocking/high/medium/low findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Scaffold-only。workspace member、lockfile entry、minimal crate manifest、documentation-only `src/lib.rs`、lint guard を追加する。semantic VC API、module source file、`.miz` fixture、expectation、`doc/spec`、module spec は変更しない。 |
| 2. Spec: `vc_ir.md` | complete | `ac778b008be75ea21eda4d2e69c7713a88b0d4ea` | Spec/doc review: medium seed-accounting、generated-goal、status-name、expansion-index findings を修正し、final re-review は ledger-status bookkeeping のみ残り、それも修正済み。Test sufficiency review: medium task-8 seed-bijection wording を修正し、final re-review は no blocking/high/medium findings。Full implementation review: medium status-name、proof-hint、algorithm-subkind、ledger-status findings を修正。Source/doc consistency review: medium todo seed-accounting drift を修正し、final re-review は no blocking/high/medium findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Spec-only。英語/日本語 `vc_ir.md` を追加し、task 2 と task 8 の todo wording を seed accounting / explicit concrete cardinality に同期する。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata は変更しない。proof-verification runner、ATP/kernel/proof/cache consumer、source-derived payload の external gaps は deferred のまま。 |
| 3. Implement `vc_ir` data shapes | complete | `c32d767368ef9d16fdcf92620c2b2afecb13fc9d` | Spec/doc review: medium `ModuleId`、expanded-index/rendering、incomplete-anchor、quantified-binder findings を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium rendering、seed-accounting、status/context coverage findings を修正し、final re-review は no blocking/high/medium findings。Full implementation review: medium seed-mapping、nested-reference、anchor-completeness、quantified-binder findings を修正し、final re-review は no blocking/high/medium findings。Source/doc consistency review: medium `PolicyOpen` no-VC mismatch を修正し、low module-link finding も修正; final re-review は no blocking/high/medium findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。`src/vc_ir.rs` を追加し、`pub mod vc_ir;` だけを expose し、spec-backed module 用に lint guard を更新し、validation と deterministic debug rendering tests を追加する。seed intake、generator logic、status transition、discharge、dependency slice、ATP translation、proof/cache reuse、kernel acceptance、`.miz` fixture、expectation、`doc/spec`、traceability metadata は deferred/out of scope のまま。 |
| 4. Obligation-seed intake | complete | `ba20db550cf92979bdb8809e9f64fbe5cd193c1b` | Spec/doc review: medium missing source-map documentation finding を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium origin-preservation coverage finding を修正し、final re-review は no blocking/high/medium findings。Full implementation review: follow-up 後 no blocking/high/medium findings。Source/doc consistency review: follow-up 後 no blocking/high/medium findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。`ObligationSeedHandoff` 上の pre-`VcId` `SeedIntakeTable` を追加し、handoff order と origin を保持し、duplicate `(canonical_key, origin)` row と missing source-map entry を拒否し、skipped/deferred/error/missing-goal row を visible no-VC mapping として表す。concrete VC generation、generator normalization、final `VcId` assignment、discharge、dependency slice、ATP translation、proof/cache reuse、kernel acceptance、`.miz` fixture、expectation、`doc/spec`、traceability metadata は deferred/out of scope のまま。 |
| 5. Spec: `generator.md` | complete | `e324beab799f972dcf78e897b163aebd9414725e` | Spec/doc review: high generated-core ownership、medium Pick non-emptiness、medium module-table findings を修正し、verification/staging 後の final re-review は no blocking/high/medium findings。Test sufficiency review: medium theorem-status、sethood/non-emptiness、call/return coverage findings を修正し、final re-review は no blocking/high/medium findings。Full implementation review: medium module-table finding を修正し、final re-review は no blocking/high/medium findings。Source/doc consistency review: medium module-table finding を修正し、final re-review は no blocking/high/medium findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Spec-only。英語/日本語 `generator.md` を追加し、local-context construction、theorem/definition generation、generated core obligation、explicit registration-style correctness payload handling、Pick non-emptiness を含む algorithm VC families、controlled unfolding、task-8 normalization/classification handoff を記録する。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、proof-verification runner activation、利用不能な dedicated registration/redefinition/reduction payload は deferred/out of scope のまま。 |
| 6. Theorem, definition, generated core, and registration-style correctness VCs | complete | `b5634eb878b39558b981bcbba972e8b36c3203c9` | Spec/doc review: high registration-style boundary と medium theorem-status gap findings を修正し、staged-verification 記録更新後の final re-review は no blocking/high/medium findings。Test sufficiency review: medium definition-family、theorem-status、registration-negative、no-candidate、determinism findings を修正し、final re-review は no blocking/high/medium findings。Full implementation review: high stale/partial intake findings と medium unfold、context-sort、schema、terminal-goal、diagnostic-wording findings を修正し、final re-review は no findings。Source/doc consistency review: high/medium marker、schema、sort-key、unfold、lint-message、GEN-G005 wording findings を修正し、final re-review は no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。task 5 hash を backfill し、`src/generator.rs` を追加し、`pub mod generator` を expose し、task-6 seed family 向けの pre-normalized `CoreGenerationCandidateSet` を実装し、handoff に対する full seed-intake table equality を強制し、registration-style、theorem-status、terminal-proof、unfold behavior の explicit `CoreProvenance` marker を保持し、local context を canonicalize し、lint guard を拡張する。後続 algorithm VC、final `VcId` assignment、status transition、discharge、dependency slice、ATP/kernel/proof/cache/corpus integration、未提供の dedicated registration/redefinition/reduction payload field は external/deferred に保つ。 |
| 7. Algorithm VCs | complete | `a15a2ee3e21974727fab2f8406b2e161b3f3c2f7` | Spec/doc review: high seed-intake conflict と medium broad-scope wording findings を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium AlgorithmAssertion、partial/ghost、unavailable-family、metadata、determinism findings を修正し、final re-review は no blocking/high/medium findings。Full implementation review: medium flow/algorithm mismatch と site-membership findings を修正し、final re-review は no blocking/high/medium findings。Source/doc consistency review: medium eligible-intake、site-validation、planned-test drift findings を修正し、final re-review は no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。task 6 hash を backfill する。requires、ensures、assertions、supported loop-invariant entry/preservation/break/continue site 向けの goal-bearing flow-derived algorithm candidate を追加する。eligible deferred `FlowDerived` `AlgorithmContract` row は seed status を保持したまま candidate-eligible になるよう seed intake を更新する。flow id、algorithm id、site table membership、goal、placement metadata を検証する。missing site/data、term-only termination、partial termination、ghost erasure、unavailable algorithm family、incomplete loop metadata は visible no-candidate/deferred record として記録する。`ControlFlowIr` fixture の `SymbolId` 構築だけのため test-only `mizar-resolve` dev-dependency を追加する。 |
| 8. Normalization, classification, and `VcId` assignment | complete | `6b4a7ef661886d6339f8ac24e21ad68e9f7ac302` | Spec/doc review: medium stable-kind-order と task-gap-classification findings を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium full-rank coverage と status-boundary findings を修正し、final re-review は no blocking/high/medium findings。Full implementation review: no findings; test 修正後の final re-review も no findings。Source/doc consistency review: no findings; test 修正後の final re-review も no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。`VcNormalizationInput` と candidate-set から final `VcSet` への normalization を追加し、documented `VcKind` classification rank、candidate sort key、handoff id の順で snapshot-local dense `VcId` を割り当て、sorted final no-VC/one-VC seed accounting を構築し、deferred flow seed status と既存 VC status を保持し、normalization provenance だけを追加し、duplicate candidate sort key と duplicate seed ownership を拒否する。expanded mapping は `VcSet` validation 経由の validation-only に保つ。Status transition、discharge、dependency slice、ATP translation、kernel/proof/cache/corpus integration、`.miz` fixture、expectation、`doc/spec`、traceability metadata は deferred/out of scope のまま。 |
| 9. Status and policy model | complete | `30c8e303c2c88d70a0dd69295ec001280471519a` | Spec/doc review: medium todo discharge-scope finding を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium multi-VC default/override、policy-action provenance、invalid generated-marker findings を修正し、final re-review は no blocking/high/medium findings。Full implementation review: no findings; test 修正後の final re-review も no findings。Source/doc consistency review: no findings; test 修正後の final re-review も no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。immutable deterministic status-policy projection 用に `VcStatusPlan`、`VcStatusAction`、`VcStatusOverride`、`VcSet::try_with_status_plan` を追加する。preserve、`NeedsAtp`、`PolicyOpen`、`AssumedByPolicy` を support し、VC order、context、premise、proof hint、anchor、generated formula、seed accounting、ATP-bound obligation を保持し、実際の status change だけに `StatusPolicy` provenance を追加し、duplicate/unsorted/missing override を拒否し、invalid assumption marker は `VcSet` validation 経由で fail closed する。Discharge evidence、dependency slice、ATP translation、kernel/proof/cache/corpus integration、`.miz` fixture、expectation、`doc/spec`、new generator payload family は deferred/out of scope のまま。 |
| 10. Spec: `discharge.md` | complete | `18c86f9b03318c28e39311162ae3e89adc0e2d2a` | Spec/doc review: medium discharged-evidence unavailable-trace wording を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium positive discharge-class coverage finding を修正し、final re-review は no blocking/high/medium findings。Full implementation review: no findings。Source/doc consistency review: no findings; planned-test 修正後の final re-review も no findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Spec-only task。英語/日本語 `discharge.md` を追加し、deterministic pre-ATP discharge scope、fail-closed supported rule classes、limit model shape、evidence/explanation requirements、status interaction、no-erase ATP boundary、task-11/task-12 planned tests、`spec_gap` / `source_drift` / `test_gap` / `external_dependency_gap` / `deferred` classifications を記録する。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、ATP/kernel/proof/cache/corpus integration、dependency slice、active runner support は変更しない。 |
| 11. Deterministic discharge engine | complete | `d4643a7f1078ec330640e63021942bc245d9a609` | Spec/doc review: medium task-slice/gap-classification finding を修正し、final re-review は no blocking/high/medium findings。Test sufficiency review: medium reflexivity/ref-normalization、local fact family、trace family、definitional negative gating、marker-only fail-closed findings を修正し、final re-review は no findings。Full implementation review: high marker-only trace/unfold/computation erasure findings を修正し、final re-review は no blocking/high/medium findings。Source/doc consistency review: medium default-limit、evidence-boundary、planned-test、status-bookkeeping findings を修正し、final re-review は no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。`src/discharge.rs` を追加し、`pub mod discharge` を公開し、lint-policy coverage を更新し、`VcIr` に表現済みの explicit task-10 classes 向けに deterministic pre-ATP discharge を実装する。goal-linked tautology/reflexivity/ref-normalization、local contradiction、explicit type/sethood/non-emptiness/checker/local fact、goal-linked support を持つ explicit trace ref、goal-linked support を持つ policy-gated definitional reduction、explicit goal-linked result support を持つ bounded computation だけを discharge する。default computation policy `task-11-computation-step-limit` と `max_steps = 64` を記録し、最小の stable `DischargeEvidenceRef` を使い、order/context/proof hint/anchor/generated formula/seed accounting を保持し、unsupported、marker-only、limit-exceeded case では stable `NeedsAtp` explanation を返す。詳細な evidence serialization、dependency slice、ATP/kernel/proof/cache/corpus integration、`.miz` fixture、expectation、`doc/spec`、traceability metadata、active runner support は deferred/out of scope のまま。 |
| 12. Discharge evidence and explanations | complete | `57c4e247ca13cdcf05e92d9854e41f60fa5e0f49` | Spec/doc review: high pre-existing `Discharged` ambiguity と medium artifact/kernel/round-trip/computation-step wording findings を修正し、final re-review は no findings。Test sufficiency review: medium multi-discharged-output、replay-input、non-evidence-status、clone coverage findings を修正し、final re-review は no findings。Full implementation review: no findings。Source/doc consistency review: no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。structured in-memory `DischargeEvidenceRecord`、`DischargeEvidenceSource`、input/replay/computation evidence data、`DischargeOutput::evidence_records`、deterministic `DischargeOutput::debug_text` を追加する。新しく discharged された VC には preserved input ref、policy input、unfold request、computation hint、limit tuple data を持つ `NewlyProduced` evidence record を付ける。入力に既に存在した `Discharged` status には status evidence をコピーし、欠けた replay data を再構築しないことを明示する `PreExistingStatus` record を付ける。policy、assumed、skipped、deferred、error、unsupported、marker-only、limit-exceeded output は explanation を保持するが discharged evidence を持たない。`VcStatus::Discharged` は最小の `DischargeEvidenceRef` のまま保つ。artifact serialization、dependency slice、kernel/proof/cache validation、ATP integration、`.miz` fixture、expectation、`doc/spec`、traceability metadata は deferred/out of scope のまま。 |
| 13. Spec: `dependency_slice.md` | complete | `6238217eedc55e76ec277ab14bd1d78a3b57c6a6` | Spec/doc review: medium `VcId` fingerprint-boundary と task-14 bookkeeping findings を修正し、final re-review は no findings。Test sufficiency review: medium core-formula/definition/unfold と `VcId`/unknown-marker fingerprint test-boundary findings を修正し、final re-review は no findings。Full implementation review: no findings。Source/doc consistency review: no findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Spec-only task。conservative per-VC dependency classification、snapshot-local `VcId` を除外する stable cross-edit slice fingerprint、unknown coverage handling、Task-14 planned coverage、downstream cache/reuse boundary の英語/日本語 dependency-slice contract を追加する。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、ATP/kernel/proof/cache/corpus integration、dependency-slice implementation は変更しない。 |
| 14. Dependency-slice computation | complete | `26e5fea26769e1bf7ccb47e99d814709f035801f` | Spec/doc review: medium completeness/cache-miss surface と mismatched discharge-output test-scope findings を修正し、final re-review は no findings。Test sufficiency review: medium status-boundary、discharge-input、broad assertion、anchor-hash fingerprint coverage findings を修正し、final re-review は no findings。Full implementation review: high snapshot-local discharge hash fingerprint と binder/context recursion findings、および medium provenance finding を修正し、final re-review は no findings。Source/doc consistency review: medium evidence-hash boundary wording を修正し、final re-review は no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc dependency_slice` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source task。`src/dependency_slice.rs` を追加し、`pub mod dependency_slice` を公開し、lint-policy coverage を更新し、`dependency_slice.md` に従う deterministic dependency-slice computation を実装する。slice は VC order と source status を保持し、`VcId` を owner/order metadata として保ち、local context/generated/core/definition/import/trace/policy/anchor/discharge/seed dependency を収集し、`Complete` vs `IncompleteUncacheable` と `requires_cache_miss` を公開し、mismatched `DischargeOutput`/`VcSet` を拒否し、provenance と stable anchor hash bytes を含め、snapshot-local discharge evidence hash は reusable fingerprint から正規化し、binder/context recursion は unknown coverage として fail closed する。`.miz` fixture、expectation、`doc/spec`、traceability metadata、ATP/kernel/proof/cache/corpus integration、artifact serialization、future proof-evidence validation gate は deferred/out of scope のまま。 |
| 15. Corpus runner record for `proof_verification` | complete | `beee07a8009245e2bc0096d98df3968ea1212ac3` | Spec/doc review: initial medium Task-7 audit-scope finding を修正し、final re-review は no findings。Test sufficiency review: no findings。Full implementation review: no findings。Source/doc consistency review: no findings。 | `git diff --check` passed; `cargo run -p mizar-test -- plan --tests-root tests --manifest tests/coverage/spec_trace.toml` passed; `cargo test -p mizar-test` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Deferred-record task。fake active fixture は追加せず、mizar-test に active proof_verification runner/tag gate がなく、`.miz` corpus input から source-to-core/source-to-VC extraction seam が未提供であり、downstream ATP/proof/kernel/artifact consumer が mizar-vc output に未接続で、task-7 algorithm VC audit payload family が upstream ControlFlowIr/obligation handoff data からすべては露出していないことを concrete external_dependency_gap reason として記録する。mizar-vc proof_verification corpus obligation と task-7 algorithm VC review-audit obligation の traceability metadata を更新する。`.miz` fixture、expectation、runner code、Rust source、`doc/spec`、active proof_verification coverage は追加しない。 |
| 16. Determinism suite | complete | `8b183e538fa4007e82b0c2b2af058ebe566fca22` | Spec/doc review: low Task-15 hash consistency finding を修正し、final re-review は no findings。Test sufficiency review: no findings。Full implementation review: medium status-projection-to-discharge/slice boundary finding を修正し、final re-review は no blocking/high/medium findings。Source/doc consistency review: low Task-15 hash consistency finding を修正し、final re-review は no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc --test determinism_suite` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Test task。`crates/mizar-vc/tests/determinism_suite.rs` を追加し、同一 seed/handoff input を seed intake、candidate generation、normalization、status projection、deterministic discharge、dependency-slice computation へ通す public integration determinism suite を実装する。suite は VC set/debug text、dense `VcId`、kind order、status projection、discharge output/debug text/evidence、slice output/debug text、slice id、slice fingerprint を比較する。Source behavior は変更しない。`.miz` fixture、expectation、`doc/spec`、runner support、ATP/kernel/proof/cache integration、external dependency wiring は追加しない。 |
| 17. Public-enum forward-compatibility policy | complete | `f65ff56d9a3a555586cf21189780aaaa1017359d` | Spec/doc review: no findings。Test sufficiency review: no findings。Full implementation review: no findings。Source/doc consistency review: no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc vc_public_enums_are_forward_compatible_and_documented` passed; `cargo test -p mizar-vc --test lint_policy` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Test/docs task。`vc_ir`、`generator`、`discharge`、`dependency_slice` の現在のすべての public enum を owning EN/JA module spec で downstream forward-compatible `#[non_exhaustive]` surface として分類し、mizar-vc が exhaustive public enum exception を所有しないことを記録し、`tests/lint_policy.rs` で missing attribute、新しい nested/re-export enum surface、missing policy section、exact source/spec enum-list drift を guard する。Source behavior は変更しない。`.miz` fixture、expectation、`doc/spec`、runner support、ATP/kernel/proof/cache integration、external dependency wiring は追加しない。 |
| 18. Source/spec correspondence audit | complete | `373e943b43e2c17b5a1cad282160e71c4c51de89` | Spec/doc review: no findings。Test sufficiency review: no findings。Full implementation review: no findings。Source/doc consistency review: no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc vc_source_spec_audit_covers_public_modules_and_deferred_gaps` passed; `cargo test -p mizar-vc --test lint_policy` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Audit/docs task。paired EN/JA `source_spec_audit.md` report を追加し、`vc_ir`、`generator`、`discharge`、`dependency_slice` の public module、public API family、約束された挙動、source file、test evidence を trace する。新しい source/spec drift や repo metadata conflict は記録しない。proof-verification runner/extraction、downstream ATP/kernel/proof/cache consumer、不完全な upstream payload family、Task 20 reuse identity、Task 21 architecture audit、Task 22 module-boundary gate、closeout について既存の `external_dependency_gap` / `deferred` follow-up を保持する。audit coverage marker 用の lint-policy smoke guard も追加する。Source behavior は変更しない。`.miz` fixture、expectation、`doc/spec`、runner support、ATP/kernel/proof/cache integration、external dependency wiring は追加しない。 |
| 19. Bilingual documentation sync audit | complete | `f36852c74d5f1d0724514f7ecda0b1a539ab6561` | Spec/doc review: medium semantic-parity scope finding を修正し、final re-review は no findings。Test sufficiency review: no findings。Full implementation review: medium self-inventory finding を修正し、final re-review は no findings。Source/doc consistency review: no findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Audit/docs task。paired EN/JA `bilingual_sync_audit.md` report を追加し、現在の英語正本 design document と日本語 companion の全ペアについて、file pairing、companion link、実質的な semantic parity、task status、gap/deferred classification、audit inventory、planned tests、public enum policy table を比較する。Task 18 commit hash を backfill し、paired todo で Task 19 を完了にする。Source behavior は変更しない。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、runner support、ATP/kernel/proof/cache integration、external dependency wiring は追加しない。 |
| 20. Obligation anchors and cross-edit reuse identity | complete | `2f3eb323be8080bf231e1b69dfc9e9e729bb45f9` | Spec/doc review: high proof-evidence、raw-id fingerprint、`VcId` 由来 discharge-hash findings、および medium generated-formula / bookkeeping findings を修正し、final re-review は no findings。Test sufficiency review: medium independent input と unresolved-payload coverage findings を修正し、final re-review は no findings。Full implementation review: high raw row-id と dense owner-id reuse findings を修正し、final re-review は no findings。Source/doc consistency review: medium quantified-binder finding を修正し、final re-review は no findings。 | `cargo fmt --check` passed; `cargo test -p mizar-vc cross_edit_reuse_key_survives_vc_id_shift_only_with_required_inputs` passed; generator focused tests passed; unresolved-payload focused tests passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets -- -D warnings` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Rust source/docs task。source-shape `ObligationAnchor` hash、fail-closed な canonical goal/context hash marker、`CanonicalVcFingerprint`、`LocalContextFingerprint`、cross-edit stable deterministic discharge evidence hash、diagnostic row id を除外する reuse 可能な dependency-slice seed fingerprint payload、complete anchor / current matching slice / policy fingerprint / newly produced replayable deterministic discharge evidence を必須にする proof-reuse candidate key を接続する。obligation 前挿入 reuse coverage と、generated-formula-id-shift、stale-slice、policy-change、local-context-change、generated-goal-change、unresolved-payload、pre-existing-evidence、incomplete-anchor check を追加する。Proof-witness hash、ATP/kernel/proof/cache validation、artifact consumer、source-derived runner support、upstream missing payload family は `external_dependency_gap` / `deferred` のまま。 |
| 21. Architecture-22 follow-up audit | complete | `a8243c3498249fe75d3619fbbe4f5a2dc94b86a2` | Spec/doc review: high audit-artifact mismatch と medium remaining-gap、bookkeeping、stale pair-inventory findings を修正し、final re-review は no findings。Test sufficiency review: no findings。Full implementation review: medium stale bilingual/ledger finding を修正し、final re-review は no findings。Source/doc consistency review: low public-surface bucket finding を修正し、final re-review は no findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Docs-only audit task。paired `architecture_22_audit.md` を追加し、Task 20 後の source/spec audit と bilingual sync audit report を更新し、Task 20 hash を backfill し、paired todo で Task 21 を完了にする。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、runner support、ATP/kernel/proof/cache validation、artifact consumer、source-derived payload integration は変更しない。残る architecture-22 gap は `external_dependency_gap` / `deferred` として明示的に分類する。 |
| 22. Module-boundary refactor gate | complete | `76f286f9a3d1e6d6f096b84be7b5f38873e48d42` | Spec/doc review: medium stale source/spec、bilingual audit、task-state findings を修正し、final re-review は no findings。Test sufficiency review: no findings。Full implementation review: medium ledger-status finding を修正し、final re-review は no findings。Source/doc consistency review: no findings。 | `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Docs-only audit task。paired `module_boundary_audit.md` を追加し、Task 21 hash を backfill し、source/spec audit と bilingual sync audit report を更新し、paired todo で Task 22 を完了にする。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、runner support、downstream ATP/kernel/proof/cache integration、public API、diagnostic、deterministic rendering、artifact-facing schema は変更しない。必須の move-only split は見つからず、大きい module 内の任意の private helper / test split は実施する場合の deferred maintenance task として残す。 |
| Closeout. Crate exit report and quality review | complete | `0996ad28c57298bd68024eb1f9a6638ef7e37108` | Spec/doc review: no findings。Test sufficiency review: no findings。Full implementation review: no findings。Source/doc consistency review: no findings。Read-only crate quality review: hard gates pass、score 94/100。 | `cargo fmt --check` passed; `cargo clippy --all-targets --all-features -- -D warnings` passed; `cargo test` passed; `git diff --check` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Docs-only closeout task。paired `crate_exit_report.md` を追加し、plan/todo/audit ledger を更新し、Task 22 hash を backfill し、すべての task commit、broad verification、残る `external_dependency_gap` / `deferred` item を記録し、proof-verification runner/extraction または downstream ATP/kernel/proof/cache work の次 owner へ handoff する。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、runner support、ATP/kernel/proof/cache consumer、public API、diagnostic、deterministic rendering、artifact-facing schema は変更しない。 |
| 24. Spec: kernel evidence handoff | complete | `c33c583d107c8211c22efcbb89d88144f32d163c` | Spec/doc review: initial high premise-selection wording と medium imported-context finding を修正し、final re-review は blocking/high/medium finding なし。Test sufficiency review: findings なし。Full implementation review: initial medium envelope-shape と stale next-handoff finding を修正し、final re-review は blocking/high/medium finding なし。Source/doc consistency review: findings なし。 | `git diff --check` passed; `cargo test -p mizar-vc --test lint_policy --offline` passed; 明示 path staging 後の `git diff --cached --check` passed。 | Docs-only post-closeout correction task。paired `kernel_evidence_handoff.md` を追加し、`mizar-kernel` task 23-29 後の状態に合わせて plan/todo/audit/exit-report classification を更新し、task-25 handoff を記録する。Rust source、`.miz` fixture、expectation、`doc/spec`、traceability metadata、runner support、SAT solving、kernel call、ATP backend、backend proof method、resolution trace、legacy certificate acceptance、捏造した formula/substitution/provenance payload は変更しない。 |
| 25. Kernel evidence handoff builder | complete | `0ed1bc23e2bc7f66d2f4f53a8e289721d47105b9` | Spec/doc review: initial high ledger/task-state inconsistency と medium discharge-record / fingerprint-algorithm findings を修正し、final re-review は blocking/high/medium finding なし。Test sufficiency review: initial medium generated-premise/provenance と missing-payload coverage findings、follow-up medium proof-hint/discharge identity、generated/imported fail-closed、context-canonicalization findings、および low ordering/API-name guard findings を修正し、final re-review は findings なし。Full implementation review: initial high imported-fingerprint mismatch、medium proof-hint target-binding、context canonicalization、substitution side-condition、status-evidence target、premise-order findings、および low role/diagnostic findings を修正し、final re-review は findings なし。Source/doc consistency review: initial medium task-state と stale-handoff finding を修正し、final re-review は findings なし。 | `cargo fmt --check` passed; `cargo test -p mizar-vc kernel_evidence_handoff --offline` passed; `cargo test -p mizar-vc --test lint_policy --offline` passed; `cargo test -p mizar-vc --offline` passed; `cargo clippy -p mizar-vc --all-targets --all-features -- -D warnings` passed; `cargo test -p mizar-core --offline` passed; `cargo test -p mizar-kernel --offline` passed; `cargo test -p mizar-artifact --offline` passed; `cargo test -p mizar-checker --offline` passed; explicit staging 前の `git diff --check` passed。 | Rust source/docs task。`src/kernel_evidence_handoff.rs` を追加し、module を expose し、lint-policy guard を登録し、explicit formula/substitution/provenance/target-binding payload 向けの immutable producer-side handoff package を実装する。SAT solving、kernel call、ATP backend call、backend proof method、resolution trace、legacy certificate acceptance、caller-supplied instantiated formula、捏造 payload は追加しない。Downstream ATP/proof/cache/artifact consumer は `external_dependency_gap` / `deferred` のまま。task 26 が reuse-hash integration を所有する。 |
| 26. Dependency-slice and proof-reuse identity update | complete | `9c86900451068553a8e96938c420872b047c1d62` | Spec/doc review: initial medium task-ledger と stale-gap findings を修正し、final re-review は blocking/high/medium finding なし。Test sufficiency review: initial high selected-VC target-binding coverage と medium lint-boundary findings を修正し、final re-review は blocking/high/medium finding なし。Full implementation review: blocking/high/medium finding なし。Source/doc consistency review: initial high premature completion state と medium stale handoff / bilingual-inventory findings を修正し、final re-review は blocking/high/medium finding なし。 | `cargo fmt --check` passed; `cargo test -p mizar-vc dependency_slice --offline` passed; `cargo test -p mizar-vc --test determinism_suite --offline` passed; `cargo test -p mizar-vc --test lint_policy --offline` passed; `cargo test -p mizar-vc --offline` passed; `cargo clippy -p mizar-vc --all-targets --all-features -- -D warnings` passed; `cargo test -p mizar-core --offline` passed; `cargo test -p mizar-kernel --offline` passed; `cargo test -p mizar-artifact --offline` passed; `cargo test -p mizar-checker --offline` passed。 | Rust source/docs task。kernel evidence handoff identity を dependency-slice class と proof-reuse key input として追加し、`KernelEvidenceDependencyInput` と `try_compute_dependency_slices_with_kernel_evidence` を導入し、`VcKernelEvidenceHandoff::targets_vc` による selected-VC target-fingerprint validation を追加し、current kernel handoff identity がない legacy `proof_reuse_key_for` は fail closed にする。Duplicate、unknown-VC、selected-VC mismatch、stale-slice、missing-handoff、incomplete-anchor、newly produced でない evidence path は fail closed。kernel call、SAT solving、ATP backend call、proof/cache/artifact consumer、resolution trace、backend proof method、legacy certificate acceptance、trusted instantiated-formula payload は追加しない。Downstream ATP/proof/cache/artifact consumer は `external_dependency_gap` / `deferred` のまま。 |
| 27. Explicit goal polarity in the kernel evidence handoff | complete | `2d167bde40ccf7788b6de49cc9e324e7e7879987` | Spec/doc review: initial medium mizar-kernel soundness-argument finding を修正し、final re-review は findings なし。Test sufficiency review: initial medium fail-closed ordering と current-`VcKind` coverage findings を修正し、final re-review は findings なし。Full implementation review: initial medium missing ledger row と stale mizar-kernel TODO disposition findings を修正し、final re-review は findings なし。Source/doc consistency review: findings なし。coverage ownership、traceability status、deferred coverage classification は変わらないため `doc/design/spec_coverage_audit.md` は変更しない。 | `cargo fmt --check` passed; `cargo test -p mizar-vc kernel_evidence_handoff` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets --all-features -- -D warnings` passed; `cargo test -p mizar-atp` passed; `cargo clippy --all-targets --all-features -- -D warnings` passed; `cargo test` passed。 | Rust source/docs task。explicit `KernelEvidenceHandoffInput::goal_polarity` を追加し、現在の各 proof-obligation `VcKind` と nested kind family を package assembly 前に `AssertFalseForRefutation` に対して検証し、検証済み polarity を `final_goal.polarity` に記録し、consistency polarity を `GoalPolarityMismatch` で拒否する。Direct mizar-atp test call site は refutation polarity を明示的に渡す。paired EN/JA docs は producer-side F1 closure を記録する。trusted checker-side B4 acceptance binding は mizar-kernel task 30 で実装済みである。SAT solving、kernel call、ATP backend semantic change、proof row、placeholder runner、expectation change、checker/core semantic change、formula/substitution/provenance payload 捏造は追加しない。coverage ownership、traceability status、deferred coverage classification は変わらないため `doc/design/spec_coverage_audit.md` は変更しない。 |
| 28. 非 import ソース束縛の context-identity payload | complete | `ab23833f70f3e8a0733621453e283246c1b5b7d1` | Spec/doc review: initial high handoff-identity-boundary と medium row-level membership findings を実装前に修正; follow-up low kernel task-31 hash wording、medium task-ledger/handoff、low stale soundness wording findings を修正し、final re-review は findings なし。Test sufficiency review: initial medium isolated `context_identity_hash()` reuse participation と low imported-theorem exclusion findings を修正し、final re-review は findings なし。Full implementation review: initial medium task-ledger/handoff と generated-formula-id shift documentation findings、および low consistency-API finding を修正; follow-up low planned-test wording finding を修正し、final re-review は findings なし。Source/doc consistency review: initial medium public-constant inventory と low bilingual architecture-audit sync findings を修正し、final re-review は findings なし。coverage ownership、traceability status、owner crate、deferred coverage classification は変わらないため `doc/design/spec_coverage_audit.md` は変更しない。 | `cargo fmt --check` passed; `git diff --check` passed; focused `cargo test -p mizar-vc kernel_evidence_handoff`, `cargo test -p mizar-vc dependency_slice`, `cargo test -p mizar-vc context_identity`, `cargo test -p mizar-vc context_identity_hash_participates_independently_in_slice_and_reuse_key`, `cargo test -p mizar-vc --test determinism_suite kernel_evidence_reuse_key_requires_handoff_and_tracks_handoff_hashes` passed; `cargo test -p mizar-vc` passed; `cargo clippy -p mizar-vc --all-targets --all-features -- -D warnings` passed; `cargo clippy --all-targets --all-features -- -D warnings` passed; `cargo test` passed。 | Rust source/docs task。local-hypothesis、cited-premise、generated-VC-fact formula evidence binding 向けの stable `KernelContextIdentityPayload` row を追加し、それらを target VC と canonical evidence hash に bind し、`context_identity_hash()` を expose し、その hash を dependency-slice / proof-reuse identity に含める。Imported axiom/theorem entry は context identity の外に残る。kernel call、SAT solving、ATP backend semantic change、checker/core semantic change、source-derived bridge fabrication、proof row、placeholder runner、`.miz` fixture、expectation change、`doc/spec` edit は追加しない。Kernel-side trusted membership verification は `mizar-kernel` task 31 で実装済みであり、coverage ownership、traceability status、owner crate、deferred coverage classification は変わらないため `doc/design/spec_coverage_audit.md` は変更しない。 |

| 29. Imported-statement projection producer side | complete | `83ff33edda6c308018d0d499259631c9160708d3` | Spec/doc review: initial medium imported-statement algorithm / dependency-slice findings、follow-up medium ledger-row と low public-constant/plan/stale-wording findings を修正し、final re-review は findings なし。Test sufficiency review: medium unsupported projection formula algorithm、direct canonical/debug projection visibility、mapped-fingerprint slice coverage、import-unknown proof-reuse specificity findings、および low projection-payload assertion finding を修正し、final re-review は findings なし。Full implementation review: medium same-requirement conflicting projection finding を修正し、final re-review は findings なし。Source/doc consistency review: initial high missing task row、medium acceptance/public-constant findings、low dependency-slice coverage finding を修正し、final re-review は findings なし。coverage ownership、traceability metadata、owner crate、deferred coverage classification は変わらないため `doc/design/spec_coverage_audit.md` は変更しない。 | Focused `cargo test -p mizar-vc kernel_evidence_handoff::tests::imported_premise_requires_formula_context`, `cargo test -p mizar-vc dependency_slice::tests::imported_statement_projection_participates_in_slice_and_reuse_key`, `cargo test -p mizar-vc kernel_evidence_handoff`, `cargo test -p mizar-vc dependency_slice`, `cargo test -p mizar-atp imported` passed。Crate/broad verification passed: `cargo fmt --check`; `cargo test -p mizar-vc`; `cargo test -p mizar-atp`; `cargo clippy -p mizar-vc --all-targets --all-features -- -D warnings`; `cargo clippy -p mizar-atp --all-targets --all-features -- -D warnings`; `cargo test -p mizar-kernel`; `cargo test -p mizar-test`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test`; `git diff --check`。 | Rust source/docs task。`IMPORTED_STATEMENT_FINGERPRINT_ALGORITHM_ID` と `KernelImportedStatementProjection` を追加し、imported-statement fingerprint を kernel formula-tree fingerprint から分離して検証し、unsupported algorithm、stale/mismatched/empty/noncanonical/conflicting projection を拒否し、projection data を canonical evidence/debug/hash input に記録する。Dependency slice は imported-statement projection data を含み、statement/formula の変更とそれらの canonical projection payload が slice fingerprint に参加することを確認する一方、conservative imported coverage が proof-reuse key を引き続き block することも確認する。影響する mizar-atp test は imported-statement algorithm id と、duplicate source tuple 向けの shared projection を使うように更新した。Kernel-side trusted F6 validation/pass fixture は `mizar-kernel` task 33 で実装済み。SAT solving、kernel call、checker/core semantic change、source-derived bridge fabrication、`.miz` fixture activation、expectation rebaseline、`doc/spec` edit、`doc/design/spec_coverage_audit.md` edit は追加しない。 |

| 30. Source-derived VC integration contract/exhaustive task decomposition | complete | `d0e2f3a791647c38b9222e64846ac17fcfc4490d` | Spec/doc review: exact Task-180 mapping、exhaustive ownership、両 functor style correctness、concrete VC-37/39 trace-decoration target、bounded VC-53 admission-authority `spec_gap`、explicit-handoff-only `GeneratedSethood` finding を修正し、final re-review は findings なし。Test sufficiency review: per-family positive/zero/negative requirement、exact Task-31 admission/trace contract、expanded VC-33 branch、nonempty blocked VC-40 integration、VC-53 no-fabrication boundary、generated-sethood near miss を修正し、final re-review は findings なし。Full implementation-scope review: invented simplification-order/partial-termination/ghost-erasure VC、overlap definition owner、missing non-template `qua`/direct-template owner、trace naming、task-mixing risk を修正し、final re-review は findings なし。Source/doc consistency review: ledger/bilingual/top-level/Core-current-state drift、VC-53 rollup classification、admission-vs-transport wording、日本語 traceability inversion、historical deferred/no-candidate wordingを修正し、final re-review は findings なし。`spec_coverage_audit.md` は follow-up ownership/classification のため更新が必要だが coverage credit は追加しない。 | Focused VC/Core/checker/test lint-policy、mizar-test metadata、mizar-vc deferred-family documentation-contract test はpass。`cargo fmt --check`、`cargo clippy --all-targets --all-features -- -D warnings`、final workspace `cargo test` はpass。parallel mizar-test temp-directory の transient failure 2件は個別と272-test lib rerunでpassし、別のdocumentation-contract failureはfinal workspace pass前に修正。exact preservation oracle: CLI hash `0915fed1465c86f4b4d0420a35703fe93aed0cbb23b7304abff927195b4f5758` / `57d0fba9be95644890b80bfa4ec2cd992e47bb8ad4b67c130f5194ea73aa0273` / `08b00a9f6fe70d94fe2c1b2bdebbdb5603bcee39bf3ceb460abe53f403bba7b5` / `1dadbeabb219f5853c713ad53aa1cc7cd720a0e80abd7f882e9e0a5ea7802625`; active 96/4/188、plan 403/368、type 236/224、pass/fail 219/184、warnings/errors 23/0; raw/normalized 272-test-list hash `5e41e4dbfcc303322c246a612de61926a628957a168589b45864d0a5070bb07e` / `c0c2b80f8b4e6c84cd25d77573fda722c4d1846fed168cd4a478781cdb42775e`; production 17 paths/19,803 lines、path/content hash `b36d96fed3207b415c95de27be11ade57654c6573a2f0637aa2d0a3d56aca01d` / `5f9e716169964a861b71576957c05e2dc2538b5e0ff9d1025ef51a4bea6aa306`; `git diff --check` と explicit stage 後の `git diff --cached --check` はpass。 | Docs/traceability-only。paired `source_vc_decomposition.md`を追加し、exact VC Task-31/`MT10-VC-T180` authority、bounded VC/zero-VC integration Tasks 32-55、`MT10-VC-PV/VC<n>` consumerを固定し、existing trace `deferred_reason` string 2件だけを変更する。Rust、`doc/spec`、`.miz`、expectation、snapshot、runner、trace requirement/status/test、case、coverage credit、behaviorは追加しない。VC 40 は VC 37/39 と Core 40/A1 まで unavailable、VC 53 は bounded canonical-authority `spec_gap` の背後で unavailable、missing S1 role も unavailable のまま。 |

| 31. Exact Task-180 source-to-VC integration | task commit 時 complete | pending self-hash。次の bookkeeping commit で verify/backfill | Spec/doc review: initial exact-provenance、output-postcondition、current-state、unsupported downstream-gate findings を修正し、final re-review は findings なし。Test sufficiency review: initial provenance、corruption-matrix、runner-failure、trace-isolation、residual-table、outcome near-miss findings を修正し、final re-review は findings なし。Full implementation review: initial provenance-grammar、output-postvalidation、corruption-matrix findings を修正し、final re-review は findings なし。Source/doc consistency review: initial medium missing-ledger、global-priority、prospective-trace `design_drift` findings を修正し、final re-review は findings なし。exact source/spec/test/trace owner 1件が covered になるため `doc/design/spec_coverage_audit.md` を更新する。broad proof-verification row とその他すべての deferred family に credit は与えない。 | Focused exact Task-180 adapter、Task-31 runner、repository metadata、snapshot-path tests は pass。`cargo fmt --check`、`cargo clippy --all-targets --all-features -- -D warnings`、workspace `cargo test` は pass。plan/parse/declaration/type/proof CLI hash は `572873f4f678d446b5b383c3a466bd657df218590b088f1d32b10a98c87ce6ae` / `57d0fba9be95644890b80bfa4ec2cd992e47bb8ad4b67c130f5194ea73aa0273` / `08b00a9f6fe70d94fe2c1b2bdebbdb5603bcee39bf3ceb460abe53f403bba7b5` / `1dadbeabb219f5853c713ad53aa1cc7cd720a0e80abd7f882e9e0a5ea7802625` / `ccf3d2d4d0a3755e00989d97af369a7c560302f76798d0a185d57ec3891e8450`; plan 404/369、active 96/4/188/1、proof coverage 4/1、pass/fail 220/184、warnings/errors 23/0。raw/normalized 276-test-list hash は `967495e78e1068f592e64834ea3ffb9eac9c25692ea5cbd4f11006a679c66590` / `1be4ae09188b27a40814adc6597de4806dabb13bcac019b294154e1455072adf`; production は 18 paths/20,085 lines、path/content hash `63e4e770b0d10872415548410d417071c1901f3ffa5aea964a81d2dbbc572ed0` / `a7745e222032a5b6dfeda5ec7a90888c569270134d316166914c959a1684c14c`; commit 前に final diff checks が必要。 | Rust/source-corpus/docs task。private `generator/task180.rs` 上の public borrowed exact adapter、distinct proof-verification source/sidecar と complete `VcSet` baseline、exact runner/tag/guard 1件、narrow covered trace row 1件を追加する。marker-free structural Task-180 CoreIr / empty CFG / singleton ExistingCore handoff だけを受理し、`CanonicalGoalHash` だけを欠く incomplete anchor を持つ dense Open `TerminalProofGoal` 1件だけを emit する。broader theorem/VC family、discharge、`NeedsAtp`、ATP/kernel/proof acceptance、fact publication、existing type-sidecar reclassification、expectation rebaseline、Steps 6/7 promotion は含まない。 |

Task 31 commit preparation では required diff gate 2件、`git diff --check` と explicit
staged `git diff --cached --check` が pass した。

## Task 0 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 0
crate-plan commit. Before starting task 1, verify a clean worktree, confirm the
task 0 commit exists in git log, and re-read
doc/design/mizar-vc/en/00.crate_plan.md, task_ledger.md, and todo.md. Implement
task 1 only: add the mizar-vc workspace member, crate manifest, minimal
src/lib.rs, and lint-policy guard. Keep the scope scaffold-only; do not add
semantic VC APIs until vc_ir.md exists. Run cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 1 は workspace と Rust crate scaffold を変更するため、
manifest、lint policy、one-task-one-commit constraints を保つには `xhigh` が
適している。純粋に機械的な ledger typo 修正だけなら lower reasoning でもよい。
dependencies、lint policy、workspace membership に触れるなら `xhigh` を保つ。

## Task 1 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 1
scaffold commit. Before starting task 2, verify a clean worktree, confirm the
task 1 commit exists in git log, and re-read
doc/design/mizar-vc/en/00.crate_plan.md, task_ledger.md, and todo.md. Implement
task 2 only: write the English/Japanese vc_ir.md module spec with no Rust source
changes. Cover VcId, VcKind, LocalContext, symbolic PremiseRefs, goal formula,
ProofHint, VC status including NeedsAtp and policy statuses, the seed-intake
mapping rule, and the architecture-22 ObligationAnchor contract. Preserve the
task-0 design_drift classification around active seed intake versus skipped or
expanded obligations. Run git diff --check and git diff --cached --check after
explicit path staging, and use review-only agents for the required AGENTS.md
review phases.
```

Rationale: task 2 は semantic API が現れる前に central VC IR と anchor contract
を定義する。proof / identity boundary なので `xhigh` を保つ。typo-only の
documentation cleanup だけなら lower reasoning でもよい。

## Task 2 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 2
vc_ir.md spec commit. Before starting task 3, verify a clean worktree, confirm
the task 2 commit exists in git log, and re-read
doc/design/mizar-vc/en/vc_ir.md, 00.crate_plan.md, task_ledger.md, and todo.md.
Implement task 3 only: add src/vc_ir.rs and expose the vc_ir module from
src/lib.rs according to vc_ir.md. Implement data shapes, validation, and
deterministic debug rendering only; do not implement seed intake, generator
logic, discharge, dependency slices, ATP translation, cache/proof reuse, or
kernel acceptance. Add Rust tests for construction, symbolic premise refs,
status/context preservation, generated formula table behavior, incomplete
anchor markers, and rendering stability. Run cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 3 は `mizar-vc` 最初の semantic Rust surface であるため、
proof-boundary、identity、downstream ownership 禁止を保つには `xhigh` が適している。
documentation-only typo fix だけなら lower reasoning でもよい。

## Task 3 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 3
vc_ir data-shape commit. Before starting task 4, verify a clean worktree,
confirm the task 3 commit exists in git log, and re-read
doc/design/mizar-vc/en/vc_ir.md, 00.crate_plan.md, task_ledger.md, todo.md,
and crates/mizar-vc/src/vc_ir.rs. Implement task 4 only: consume
mizar_core::control_flow::ObligationSeedHandoff into a deterministic
seed-accounting table over the existing vc_ir data shapes. Preserve explicit
core/control-flow origins, reject duplicate handoff rows or duplicate canonical
seed ownership deterministically, represent skipped/deferred/error seeds with
visible no-VC mappings and reasons, and do not generate concrete VCs beyond the
data already present in eligible active seed rows. Do not implement generator
normalization, VcId assignment beyond deterministic table construction,
discharge, dependency slices, ATP translation, proof/cache reuse, kernel
acceptance, or active .miz proof_verification fixtures. Add Rust tests for
handoff order, duplicate rejection, no-VC reasons, active one-VC seed-accounting
rows where goals exist, and stable debug rendering. Run cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 4 は `mizar-core` から `mizar-vc` への最初の handoff boundary
である。seed accounting は proof-obligation completeness boundary なので
`xhigh` を保つ。typo-only の documentation cleanup だけなら lower reasoning でもよい。

## Task 4 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 4
seed-intake commit. Before starting task 5, verify a clean worktree, confirm
the task 4 commit exists in git log, and re-read
doc/design/mizar-vc/en/vc_ir.md, 00.crate_plan.md, task_ledger.md, todo.md,
and crates/mizar-vc/src/vc_ir.rs. Implement task 5 only: write the
English/Japanese generator.md module spec with no Rust source changes. Cover
local-context construction, theorem/definition VC generation, explicit
registration/redefinition/reduction correctness seeds when available,
algorithm VCs over ControlFlowIr, controlled definition unfolding, and
normalization/classification handoff to later tasks. Preserve the rule that
unavailable explicit registration payloads are external/deferred rather than
fabricated. Run git diff --check and git diff --cached --check after explicit
path staging. Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 5 は implementation task 6-8 の前に generation contract を定義する。
proof obligation、registration-style correctness boundary、algorithm-control-flow
VC category をまたぐため `xhigh` を保つ。typo-only の documentation cleanup だけなら
lower reasoning でもよい。

## Task 5 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 5
generator.md spec commit. Before starting task 6, verify a clean worktree,
confirm the task 5 commit exists in git log, and re-read
doc/design/mizar-vc/en/generator.md, vc_ir.md, 00.crate_plan.md,
task_ledger.md, todo.md, and crates/mizar-vc/src/vc_ir.rs. Implement task 6
only: theorem, definition, generated core, and registration-style correctness
VC generation over explicit mizar-core payloads. Generate theorem/proof-step
terminal goals, definition correctness candidates, generated non-emptiness,
generated sethood, and Fraenkel membership axiom candidates, and preserve
registration/redefinition/reduction correctness only when explicit core/checker
payloads exist. Missing dedicated registration-style payloads must stay
DeferredExternal or visible no-VC records; do not fabricate them from
registration activation or source syntax. Do not implement algorithm VCs,
normalization/final VcId assignment, status transitions, discharge, dependency
slices, ATP translation, proof/cache reuse, kernel acceptance, or active .miz
proof_verification fixtures. Add focused Rust tests for local contexts,
symbolic citations, theorem status dependency preservation, generated core
obligations, definition correctness families, registration-style payload
presence/absence, proof hints, and local unfold requests. Run cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 6 は最初の generator implementation slice であり、final `VcId`
assignment にはまだ進まないが proof obligation completeness に触れる。seed accounting、
registration-style correctness、generated core obligation boundary を保つため `xhigh` を
維持する。typo-only の documentation cleanup だけなら lower reasoning でもよい。

## Task 6 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 6
core-generation-candidate commit. Before starting task 7, verify a clean
worktree, confirm the task 6 commit exists in git log, and re-read
doc/design/mizar-vc/en/generator.md, vc_ir.md, 00.crate_plan.md,
task_ledger.md, todo.md, crates/mizar-vc/src/generator.rs, and
crates/mizar-vc/src/vc_ir.rs. Implement task 7 only: algorithm VC generation
for explicit goal-bearing flow-derived mizar-core ControlFlowIr /
obligation-seed payloads. Generate candidates for requires, ensures,
assertions, and supported loop-invariant entry/preservation/break/continue
sites when `ControlFlowObligationSite`, `ControlFlowOutput`, and a goal
formula are present. Keep unavailable call, branch, match, range-loop,
collection-loop, term-only termination, partial-termination, Pick, and
ghost-erasure payload families as external_dependency_gap/deferred visible
no-candidate rows. Keep the task-6 CoreGenerationCandidateSet pre-normalized
and do not implement normalization/final VcId assignment, status transitions,
discharge, dependency slices, ATP translation, proof/cache reuse, kernel
acceptance, corpus runner activation, or missing external ControlFlowIr
payloads. Do not fabricate control-flow facts from labels or source text. Add
focused Rust tests for goal-bearing preconditions, postconditions, assertions,
loop invariant entry/preservation/break/continue classification, missing flow
site/data no-candidate records, term-only termination, ghost/Pick deferred
records, deterministic sorting, and handoff/intake mismatch rejection. Run
cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 7 は generation の algorithm 側を追加し、task-6 の proof-obligation
accounting boundary に依存する。control-flow VC generation は範囲が広く proof gap を
静かに作り得るため `xhigh` を保つ。documentation-only typo fix だけなら lower
reasoning でもよい。

## Task 7 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 7
algorithm-candidate commit. Before starting task 8, verify a clean worktree,
confirm the task 7 commit exists in git log, and re-read
doc/design/mizar-vc/en/vc_ir.md, generator.md, 00.crate_plan.md,
task_ledger.md, todo.md, crates/mizar-vc/src/vc_ir.rs, and
crates/mizar-vc/src/generator.rs. Implement task 8 only: normalize task-6/7
generation candidates, classify them into final canonical order, assign dense
within-snapshot `VcId`s, build final `VcSet`/seed accounting, and reject
duplicate candidate keys or incomplete seed ownership deterministically. Preserve
the task-7 boundary: do not add new algorithm payload families, discharge,
status transitions beyond the task-8 classification contract, dependency
slices, ATP translation, proof/cache reuse, kernel acceptance, or corpus runner
activation. Add Rust tests for deterministic `VcId` assignment across repeated
runs, complete no-VC/one-VC/expanded seed mapping, deferred flow-derived status
accounting, duplicate rejection, generated formula table references, stable
debug rendering, and incomplete-anchor preservation. Run cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 8 は pre-normalized candidate を final `VcIr` に変換し、初めて `VcId`
を割り当てる task である。seed accounting と proof-obligation completeness のため
`xhigh` が適切である。typo-only documentation cleanup だけなら lower reasoning でもよい。

## Task 8 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 8
normalization/VcId-assignment commit. Before starting task 9, verify a clean
worktree, confirm the task 8 commit exists in git log, and re-read
doc/design/mizar-vc/en/vc_ir.md, generator.md, 00.crate_plan.md,
task_ledger.md, todo.md, crates/mizar-vc/src/vc_ir.rs, and
crates/mizar-vc/src/generator.rs. Implement task 9 only: the VC status and
policy model over the final normalized `VcSet`. Add deterministic status
transition APIs or helpers that reflect verifier policy into `Open`,
`NeedsAtp`, policy-open, and policy-assumed states without dropping local
contexts, premises, proof hints, anchors, seed accounting, or ATP-bound
obligations. Preserve task-8 normalization output and do not implement
discharge evidence, dependency slices, ATP translation, proof/cache reuse,
kernel acceptance, corpus runner activation, or new algorithm payload
families. Add focused Rust tests for status transitions, policy statuses that
retain context and proof hints, ATP-bound obligations that remain concrete, and
deterministic debug/rendering inputs. Run cargo fmt --check,
cargo test -p mizar-vc, cargo clippy -p mizar-vc --all-targets -- -D warnings,
git diff --check, and git diff --cached --check after explicit path staging.
Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 9 は normalized VC data と後続 pre-ATP discharge の境界である。
status の誤りは obligation を隠したり ATP-bound goal を弱めたりし得るため `xhigh`
を保つ。documentation-only typo fix だけなら lower reasoning でもよい。

## Task 9 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 9
status-policy commit. Before starting task 10, verify a clean worktree,
confirm the task 9 commit exists in git log, and re-read
doc/design/mizar-vc/en/vc_ir.md, generator.md, 00.crate_plan.md,
task_ledger.md, todo.md, doc/design/architecture/en/07.vc_generation.md,
crates/mizar-vc/src/vc_ir.rs, and crates/mizar-vc/src/generator.rs.
Implement task 10 only: write the English/Japanese `discharge.md` module spec
for deterministic pre-ATP discharge. Specify supported deterministic discharge
classes, computation limits, explanations, evidence references, status
interaction with `NeedsAtp` and policy statuses, and the no-erase ATP boundary.
Classify external gaps for ATP/kernel/proof/cache/corpus consumers and missing
source-derived fixtures. Do not write Rust source, create evidence, compute
dependency slices, translate ATP problems, change `.miz` fixtures,
expectations, `doc/spec`, or traceability metadata, or activate corpus runner
support. Run git diff --check and git diff --cached --check after explicit path
staging. Use review-only agents for the required AGENTS.md review phases.
```

Rationale: task 10 は implementation の前に phase-12 contract を定義する。
ATP boundary や evidence contract が曖昧だと discharge は obligation を隠し得るため
`xhigh` を保つ。typo-only documentation cleanup だけなら lower reasoning でもよい。

## Task 10 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
Continue mizar-vc autonomous crate development from the completed task 10
discharge.md spec commit. Before starting task 11, verify a clean worktree,
confirm the task 10 commit exists in git log, and re-read
doc/design/mizar-vc/en/discharge.md, vc_ir.md, generator.md,
00.crate_plan.md, task_ledger.md, todo.md, crates/mizar-vc/src/vc_ir.rs, and
crates/mizar-vc/src/generator.rs. Implement task 11 only: deterministic
pre-ATP discharge engine source and focused tests for the supported task-10
classes whose explicit inputs are already represented in `VcIr`. Preserve VC
order, contexts, proof hints, anchors, generated formulas, seed accounting, and
the no-erase `NeedsAtp` boundary. Add stable handling for limit-exceeded and
unsupported-rule cases. Use only replayable explicit facts/premise refs/policy
inputs; missing traces must fail closed. Do not implement dependency slices,
ATP translation, kernel/proof/cache/corpus integration, active `.miz` fixtures,
expectations, `doc/spec`, traceability metadata, or broad evidence
serialization beyond the minimal untrusted evidence refs required to represent
`Discharged` status. Run cargo fmt --check, cargo test -p mizar-vc,
cargo clippy -p mizar-vc --all-targets -- -D warnings, git diff --check, and
git diff --cached --check after explicit path staging. Use review-only agents
for the required AGENTS.md review phases.
```

Rationale: task 11 は最初の phase-12 source implementation である。deterministic
discharge は ATP-bound obligation を黙って消したり unavailable trace を信頼したりしては
ならないため `xhigh` を保つ。documentation-only typo fix だけなら lower reasoning でもよい。

## Current STEP 5 Handoff

Recommended reasoning: `xhigh`。

Prompt:

```text
completed VC Task 31 commit 後の autonomous STEP 5 development を継続する。最初に
`git log` で commit を確認し、clean worktree を要求し、top-level todo と
checker/Core/VC decomposition document を fresh inventory する。mizar-vc Task 32-55
には dependency-ready task がない。VC 32 はまず Core 33-35/37 を必要とし、Core 33 は
まず checker Task 248 を必要とする。top-level TODO は独立した parser Tasks 47-48 と
resolver Task 31 も authorize しているため、unique global priority を主張せず全件を
inventory する。Core-33-to-VC-32 chain を継続する場合は checker Task 248 を次の
prerequisite として選び、編集前に exact source-item/declaration-site/local-scope/ordinal/
reserve/default/`BindingEnv` payload contract、existing resolver input、`mizar-test`
Task-10 consumer、禁止される type/RHS/proof/global-resolution scope、test、coverage
impact、exit criteria を固定する。Core 33 や VC 32 を先行開始せず、payload を捏造せず、
Steps 6/7 を昇格せず、`repo_metadata_conflict` を自動修復しない。
```

Rationale: 次の安全な作業は source/checker ownership boundary を横断し、後続する複数の
Core/VC family を unblock する。`xhigh` を保つ。別途認可された documentation-only
typo fix だけなら lower reasoning でもよい。
