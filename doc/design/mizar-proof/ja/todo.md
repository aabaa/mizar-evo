# mizar-proof TODO

> 正本は英語です。英語版: [../en/todo.md](../en/todo.md)。

## 状態の凡例

- [ ] 未着手
- [~] 進行中
- [x] 完了

## モジュール実装

- [ ] [PROOF-DRAFT-DEPENDENCIES](../../task_contracts/ja/PROOF-DRAFT-DEPENDENCIES.md) — draft/open/assumed の発生源、sorry の局所義務、推移的依存とポリシー受理。

- [STEP6-FP](../../task_contracts/ja/STEP6-FP.md).
- [STEP7-REUSE](../../task_contracts/ja/STEP7-REUSE.md).

モジュール仕様は、それを引用する実装タスクより前に、専用の仕様タスクが
（英語と日本語を同じ変更で）執筆した。モジュール名は
[internal 07](../../internal/ja/07.crate_module_layout.md) の最小分割
（`policy`、`witness_store`）に、internal 04 の選択/状態射影を加えたものに
従う。task-19 layout はこれら public module boundary を保ち、crate-private
unit test を child module へ移動する。

| モジュール | 仕様 | ソース | 状態 |
|---|---|---|---|
| claim | [policy.md](./policy.md#claim-closure) | `src/claim.rs` | [x] |
| policy | `policy.md`（task 2） | `src/policy.rs`; private tests in `src/policy/tests.rs` | [x] |
| selection | `selection.md`（task 5） | `src/selection.rs`; private tests in `src/selection/tests.rs` | [x] |
| status | `status.md`（task 8） | `src/status.rs`; private tests in `src/status/tests.rs` | [x] |
| witness_store | `witness_store.md`（task 10） | `src/witness_store.rs`; private tests in `src/witness_store/tests.rs` | [x] |

`mizar-proof` は untrusted な証拠生産（`mizar-atp`、`mizar-vc` の
discharge）と信頼された検証（`mizar-kernel`）の間のポリシー層を所有する:
`ProofPolicyEvaluator`（候補クラス、外部認証の規則、
`require_kernel_certificates`、ビルドモードごとの open 義務の許容）、
portfolio 候補上の決定的な勝者選択、artifact 向けの証明状態射影
（`kernel_verified`、`discharged_builtin`、ポリシー管理の external と
open 状態）、artifact コミットに向けて stage される proof witness ストア。
ポリシーの結果は信頼された証明状態とは常に区別される: この crate は
何かを「より証明済み」にすることは決してない — 何を記録し、選択し、公開
するかを決めるだけである。

依存順序: `policy` → `selection` → `status` → `witness_store`。

以下の各タスクは意図的に小さくしてある — 1 つのモジュール仕様、または
1 モジュールの 1 挙動スライス — 。これにより、crate の残りを抱え込まずに
1 タスクを単独で実装・テスト・コミットまで自律的に完遂できる。

## crate の前提条件

この crate は `mizar-session`、`mizar-kernel`（`KernelCheckResult`、
証明書スキーマ）、`mizar-vc`（`VcId`、discharge 証拠）、`mizar-atp`
（portfolio 候補）、`mizar-artifact`（witness 参照スキーマ）に依存する。
kernel がこの crate に依存することは決してない。アーキテクチャ:
[08.reasoning_boundary.md](../../architecture/ja/08.reasoning_boundary.md)、
[15.kernel_certificate_format.md](../../architecture/ja/15.kernel_certificate_format.md)。
internal: [04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)。

## 解決済みおよび保留中の決定

- **ポリシー/信頼の分離: internal 04 により解決済み。** kernel はポリシー
  非依存の検証結果を返し、この crate がその上でポリシーを評価する。外部
  認証された証拠はポリシーで記録される証拠であって信頼された状態では
  決してなく、`require_kernel_certificates` の下では勝てない。
- **discharge 証拠の検証範囲: task 6 で解決済み。**
  `DischargedBuiltin` は proof-obligation `KernelPolicyInput` から作られた
  `TrustedKernelEvidence` を通じてだけ trusted selection に入る。public caller は real
  `KernelCheckResult` と明示的 origin から `KernelPolicyInput` を構築できるが、trusted
  selection は、その result が accepted、untainted、proof-obligation evidence である
  場合だけ受け入れる。したがって pre-ATP discharge は kernel replay されるか、
  accepted proof-obligation kernel primitive evidence として表現されなければならない。
  Accepted consistency check と uncheckable discharge は diagnostic / policy evidence の
  ままであり、trusted `used_axioms` を publish できない。
- **ポリシー fingerprint の表面: task 2 で解決済み。task 3 で実装する。**
  `policy.md` は `PolicyFingerprint` に入る設定を定義する。将来の cache
  integration は `mizar-cache` task 2 と調整する。

## 順序付きタスク一覧

各タスクの後で `cargo test -p mizar-proof` を成功状態に保つこと
（[推奨検証](#推奨検証)を参照）。

### Protocol prerequisite

0. **Crate plan と task ledger。** [x]
   - paired crate plan と ledger を追加した:
     [00.crate_plan.md](./00.crate_plan.md) と
     [task_ledger.md](./task_ledger.md)。
   - 状態: kickoff として完了。この docs-only task を review、verify、commit
     した後に task 1 から実装を開始する。

### ポリシー

1. **crate の足場と lint 方針のガード。** [x]
   - `mizar-session`、`mizar-kernel`、`mizar-vc`、`mizar-atp`、
     `mizar-artifact` に依存する workspace メンバー `mizar-proof` を追加
     し、`mizar-frontend` のガードに倣った `tests/lint_policy.rs` を追加
     する。
   - テスト: lint 方針ガードが通る。workspace がビルドできる。
   - 依存: `mizar-kernel` task 1、`mizar-atp` task 1。仕様: internal 04。
   - 状態: scaffold crate と lint-policy guard を追加した。policy、selection、
     status、witness-store module は、後続 task で paired spec が追加されるまで
     unavailable のままである。

2. **仕様: `policy.md`。** [x]
   - ポリシーの仕様を執筆する（英語と日本語、コードなし）: verifier
     ポリシー設定、`CandidatePolicyClass`、外部認証の許可規則、
     `require_kernel_certificates`、ビルドモードごとの open 義務の許容、
     「ポリシーの結果は信頼された状態と区別される」規則。
   - 依存: 1。仕様: [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)
     「Proof Policy Evaluator」、アーキテクチャ 08。
   - 状態: paired spec を追加した。実装は task 3 で開始する。

3. **ポリシー評価器。** [x]
   - `ProofPolicyEvaluator` を実装する: 候補分類、
     `can_schedule_kernel_check`、`policy.md` が定義する policy fingerprint の射影。
     将来の cache integration は `mizar-cache` task 2 と調整したままにする。
   - kernel result と明示的な evidence origin を対にする、この crate ローカルの
     normalized policy input wrapper を定義する。`KernelCheckResult` だけから
     origin を推測してはならない。
   - この task の external evidence support は base classifier shape のみにする。
     完全な admission matrix と安定した rejection diagnostic は task 4 に残す。
   - テスト: 証拠種別ごとの分類フィクスチャ。fingerprint はポリシーに
     関係する設定が変わったときだけ変わる。
   - 依存: 2。仕様: `policy.md`。
   - 状態: `src/policy.rs` に normalized kernel-origin input、base external
     classifier shape、schedulability check、deterministic policy fingerprint、
     focused test を実装した。

4. **外部認証された証拠の扱い。** [x]
   - 外部認証された証拠の許可とラベル付けを実装する: プロファイルが
     許せば開発証拠として記録可能、`require_kernel_certificates` の下では
     決して勝てない、信頼された `used_axioms` を決して生まない。
   - テスト: プロファイルごとの許可マトリクス。安定した拒否診断。
   - 依存: 3。仕様: `policy.md`（外部認証された証拠の節）。
   - 状態: `ExternalEvidenceAdmission`、具体的な publication label、安定した
     policy diagnostic、policy-tainted kernel result routing、profile/requirement
     matrix test を実装した。

### 選択と状態

5. **仕様: `selection.md`。** [x]
   - 勝者選択の仕様を執筆する（英語と日本語、コードなし）: 決定的な
     順序クラス（active policy を満たす kernel 検証済み → discharged
     built-in → ポリシーが許す external → policy assumption → 最良の説明を持つ
     open）、タイブレークキー（backend プロファイル優先度、証明書
     フォーマット優先度、エンコード済み problem ハッシュ、プロファイル id、
     安定した candidate id）、reuse validation へ export
     される選択済み proof witness hash または deterministic discharge hash、
     完了時刻の使用禁止。
   - 依存: 2。仕様: [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)
     「Winner Selection」。
   - 状態: paired spec を追加した。実装は task 6 で開始する。

6. **勝者選択。** [x]
   - `ProofEvidenceSet` 上の決定的な勝者選択を実装する。built-in
     discharge 証拠がどのクラスに入るかを定める discharge 証拠の検証範囲
     決定を（`mizar-kernel` とともに）解決し記録する。
   - テスト: クラスとタイブレークをまたぐ順序フィクスチャ。候補到着を
     シャッフルしても勝者は変わらない。
   - 依存: 3、5、`mizar-kernel` task 16。仕様: `selection.md`。
   - 状態: `src/selection.rs` に required stable candidate id、trusted-kernel
     evidence marker、deterministic winner/rejection ordering、no-selectable
     diagnostic outcome、reuse metadata、focused test を実装した。

7. **artifact proof selection のマージ。** [x]
   - portfolio の結果と phase 12 の built-in discharge の結果を `VcId`
     ごとにマージし、`kernel_verified` / `discharged_builtin` の選択に
     する。external と open の状態は区別可能なまま保つ。
   - テスト: 組み合わせごとのマージフィクスチャ。どの状態も別の状態に
     潰れない。
   - 依存: 6、`mizar-vc` task 12。仕様: `selection.md`（マージの節）、
     [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)
     「Artifact Proof Selection」。
   - 状態: `merge_artifact_proof_selections` に canonical `VcId` ordering、
     duplicate-source rejection、trusted class precedence、source/class compatibility
     validation、後続 status projection のための non-trusted outcome preservation
     を実装した。

8. **仕様: `status.md`。** [x]
   - 状態射影の仕様を執筆する（英語と日本語、コードなし）: artifact と
     診断に向けた証明状態モデル、信頼された `used_axioms` の伝播
     （kernel が受理した証拠からのみ）、open/拒否された義務の
     explanation 参照。
   - 依存: 5。仕様: [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)
     「Proof Witness and Artifact Flow」、アーキテクチャ 19、アーキテクチャ 22。
   - 状態: paired `status.md` spec を追加し、projection input、selection から status
     への mapping、trusted `used_axioms` boundary、diagnostic/explanation reference、
     artifact projection limit、proof reuse metadata、deferred/external dependency gap
     を定義した。

9. **証明状態の射影。** [x]
   - artifact と診断のための状態射影を実装する。信頼された
     `used_axioms` の抽出境界を含む。
   - テスト: 選択結果ごとの射影フィクスチャ。`used_axioms` は accepted
     proof-obligation kernel evidence からのみ。
   - 依存: 7、8。仕様: `status.md`。
   - 状態: `src/status.rs` に status projection input、projected/internal status
     class、現在の artifact publication availability、accepted proof-obligation kernel
     result だけから導出される trusted used-axiom reference、architecture-22 reuse
     metadata、selected outcome ごとの fixture を実装した。

### witness ストア

10. **仕様: `witness_store.md`。** [x]
    - witness ストアの仕様を執筆する（英語と日本語、コードなし）:
      stage/publish のフロー（コミット前に `stage`、artifact manifest が
      witness を参照した後にのみ `publish_ref`）、proof witness hash として
      使う安定した内容ハッシュ、来歴メタデータ。
    - 依存: 2。仕様: [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)
      「Proof Witness Store」。
   - 状態: proof witness draft input、stage/publish state transition、
     stable artifact-framed hashing、committed manifest reachability 後の
     publication reference、provenance metadata、cache/reuse boundary、
     deferred な `DischargedBuiltin` artifact-witness support を覆う paired
     `witness_store.md` spec を追加した。

11. **witness ストアの実装。** [x]
    - `mizar-artifact` の witness 参照スキーマに対する
      `ProofWitnessDraft` の stage と公開を実装する。
    - テスト: stage/publish のラウンドトリップ。committed manifest-reachability
      proof 前の公開失敗。コミット前のハッシュ記録。non-trusted evidence が
      trusted witness を publish できないこと。artifact schema support が存在するまで
      `DischargedBuiltin` が unsupported/external-dependency gap のままであること。
    - 依存: 9、10、`mizar-artifact` task 9。仕様: `witness_store.md`。
   - 状態: `src/witness_store.rs` に status projection と opaque な kernel-derived witness
     metadata からの `ProofWitnessDraft` construction、`ProofWitnessStagedRef`、
     `KernelVerified` 用の unpublished `ProofWitnessRef` candidate、opaque な
     `CommittedWitnessPublicationProof` publication token、`publish_ref` reachability
     validation、stable witness payload artifact hashing、provenance/status consistency
     check、invalid schema/path rejection、`DischargedBuiltin` unsupported-witness gap を実装した。

12. **portfolio early-stop のポリシーフック。** [x]
    - ATP portfolio が early stop に使うポリシークエリ（これ以上良い
      クラスが不可能かの判定）を提供する。終了の決定はポリシー駆動で
      あり、時間駆動ではない。
    - テスト: ポリシーごとの early-stop フィクスチャ。停止しても完走
      した場合と選択される勝者が変わらない。
    - 依存: 6、`mizar-atp` task 18。仕様: `policy.md`、
      [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md)
      「Early Stop and Cancellation」。
   - 状態: `src/policy.rs` に `PortfolioEarlyStopInput`、
     `PortfolioEarlyStopDecision`、`PortfolioEarlyStopClass`、stable な
     `PortfolioEarlyStopReason` を実装し、policy-driven な
     `best_possible_early_stop_class` normalization と class-level finality decision を
     追加した。pending の selectable class が同一または上位なら rank により
     early stop を block し、kernel certificate が要求される場合は external evidence を
     block したままにし、policy-tainted kernel output は non-trusted のままに保つ。
     selector equivalence test と public API test が stable surface を覆う。downstream
     `mizar-atp` adoption、process cancellation wiring、live backend-state summary は
     deferred な `external_dependency_gap` work のままである。

### 強化と横断フォローアップ

13. **決定性スイート。** [x]
    - 同一の証拠集合が、到着順をシャッフルしても同一の分類、勝者、状態、
      witness 参照を生むことのプロパティ的検証。
    - 依存: 11、12。仕様: [20.test_strategy.md](../../architecture/ja/20.test_strategy.md)。
   - 状態: `tests/determinism_suite.rs` を追加し、public API 経由の policy
     classification、early-stop normalization、deterministic selection、status
     projection、reuse metadata が shuffled candidate order で安定することを覆った。
     `witness_store.rs` unit coverage では、既存の crate-private publication-token
     fixture を使って staged/published witness reference determinism を検証し、
     artifact boundary の opacity を維持した。

14. **公開 enum の前方互換性ポリシー。** [x]
    - 各公開 enum に `mizar-frontend` task 25 の手続きを適用する。状態
      enum はさらに artifact 互換性ポリシーに従う。
    - 依存: 11。仕様: 全モジュール仕様。
   - 状態: `policy`、`selection`、`status`、`witness_store` が所有する
     26 個の public enum をすべて監査した。exhaustive な public enum 例外は
     認めない。`SelectionInputError` と `ArtifactProofSelectionError` に欠けていた
     `#[non_exhaustive]` marker を追加し、各 enum を paired module spec に記録し、
     status-facing enum には artifact compatibility review requirement を明記した。
     さらに、すべての `src/**/*.rs` file と EN/JA spec の enum-policy drift を検出する
     lint guard を追加した。

15. **ソース/仕様対応監査。** [x]
    - モジュール仕様の全公開 API と約束された挙動を実装とテストへ
      トレースする。すべてのモジュール仕様がポリシー/信頼の分離を再掲
      していることを検証する。
    - 依存: 14。仕様: 全モジュール仕様と本 TODO。
    - 状態: paired
      [`source_spec_audit.md`](./source_spec_audit.md) docs を追加した。
      audit は policy、selection、status、witness-store の public API group を
      owning module spec と test coverage に trace し、各 module の policy/trust
      split を検証した。blocking な `spec_gap`、`test_gap`、`design_drift`、
      `source_drift`、`boundary_violation`、`repo_metadata_conflict` はない。
      Focused unit tests は empty candidate source id、empty obligation identity
      field、required canonical witness payload bytes を覆う。残作業は task-17
      cache-facing reuse export、`DischargedBuiltin` artifact witness support、
      artifact publication token、copy 済み kernel metadata、payload canonicality
      validator、downstream ATP early-stop integration の deferred または
      `external_dependency_gap` として分類した。

16. **二言語ドキュメント同期監査。** [x]
    - `doc/design/mizar-proof/en/` の各英語正本と日本語版を比較し、内容を
      同期する。
    - 依存: 15。仕様: リポジトリのドキュメント方針。
    - 状態: paired
      [`bilingual_sync_audit.md`](./bilingual_sync_audit.md) docs を追加した。
      audit は、すべての English canonical file に Japanese companion があり、
      Japanese placeholder が残っておらず、trust-boundary と deferred-gap wording が
      synchronized していることを確認した。必要な sync edit は crate plan、TODO、
      task ledger の task-local metadata update だけだった。

17. **proof-reuse metadata export 契約。** [x]
    - `mizar-cache` が消費する proof-reuse metadata を公開する:
      compatible verifier-policy fingerprint、`ObligationAnchor`、canonical VC、
      local-context、dependency-slice fingerprint、選択された proof witness hash
      または deterministic discharge hash、matching proof-evidence identity、
      dependency artifact/schema compatibility、evidence class、selected-candidate
      provenance、selection reason。この metadata は `status.md` と architecture 22
      に従う reuse validation predicate であり、trusted proof status ではない。
    - テスト: export された reuse component のいずれかが変わると reuse
      predicate が変化または無効化される。candidate arrival をシャッフルしても
      同じ metadata が export される。外部認証された証拠は外部認証された
      証拠のままであり、metadata reuse によって昇格しない。
    - 依存: 6、7、9、11、13。仕様:
      [22.incremental_verification_contract.md](../../architecture/ja/22.incremental_verification_contract.md),
      [internal 04](../../internal/ja/04.atp_portfolio_and_kernel_check_integration.md),
      [11.artifact_and_incremental_build.md](../../architecture/ja/11.artifact_and_incremental_build.md)。
    - 状態: selection/status metadata に selected-candidate provenance、
      stable selection reason、proof-evidence identity、dependency artifact/schema
      compatibility、proof-reuse validation hash を追加した。
      `cache_reuse_predicate_complete` は class-aware であり、`KernelVerified`
      は selected witness hash、`DischargedBuiltin` は deterministic discharge hash
      を要求し、non-trusted class は metadata のままである。cache lookup、
      cache authority、trusted-status promotion、external-evidence upgrade は
      追加していない。

18. **architecture-22 フォローアップ監査。** [x]
    - task 17 の reuse-metadata export 契約について、ソース/仕様対応監査と
      二言語ドキュメント同期監査を再実行する。残る trust-boundary、
      witness-hash、deterministic discharge、policy-selection gap を
      フォローアップタスクとして記録する。
    - 依存: 17。仕様: 全モジュール仕様、本 TODO、リポジトリの
      ドキュメント方針。
    - 状態: paired
      [`architecture_22_audit.md`](./architecture_22_audit.md) docs を追加した。
      audit は task-17 reuse metadata が proof authority ではなく validation
      contract のままであることを確認し、cache、artifact witness、committed
      publication、kernel metadata、ATP integration、non-blocking branch coverage
      gap を記録し、`mizar-atp` closeout guard mismatch を本 task では修復せず
      `repo_metadata_conflict` として報告する。

19. **module 境界リファクタリング gate。** [x]
    - crate を下流 consumer 向けに完了扱いにする前に、source layout を監査し、
      oversized file、混在した責務、module table と module spec 境界に沿って
      分割すべき private helper を洗い出す。review bottleneck になった実装
      ファイルは、公開 API、診断、決定的 rendering、artifact-facing schema、
      consumer-visible behavior を変えずに private module へ分割する。
    - 分割後は必要に応じて本 module table / source path を更新し、移動した
      API について source/spec 対応監査と二言語ドキュメント同期監査の範囲を
      再実行する。挙動 cleanup や API 公開を移動と混ぜない。それらは独立した
      spec task を要求する。
    - 依存: 18。仕様: 本 TODO、
      [internal 07](../../internal/ja/07.crate_module_layout.md)、全モジュール仕様。
    - 状態: paired
      [`module_boundary_audit.md`](./module_boundary_audit.md) docs を追加し、
      large inline unit-test module を `src/policy/tests.rs`、
      `src/selection/tests.rs`、`src/status/tests.rs`、
      `src/witness_store/tests.rs` の private child module へ move-only split
      した。parent production module は `#[cfg(test)] mod tests;` を宣言し、
      public API と deterministic behavior は変えていない。lint-policy の
      source-tree guard は task-19 layout change としてこれら private test
      submodule だけを許可する。追加の production helper split は、task 20 または
      downstream consumer が concrete review bottleneck を見つけるまで deferred
      のままである。

20. **crate exit report と quality review。** [x]
    - hard gate、quality score、verification result、全 task commit、deferred
      item、`repo_metadata_conflict` status、next-phase handoff を記録する。
    - 依存: 19。仕様: 本 TODO、
      [autonomous crate development](../../autonomous_crate_development.md)、
      全 module spec と audit。
    - 状態: paired
      [`crate_exit_report.md`](./crate_exit_report.md) docs を追加した。closeout は
      `mizar-proof` を proof-policy milestone として complete、quality score 94/100
      と記録する。Closeout 中に見つかった stale `mizar-atp` task-28
      `repo_metadata_conflict` は focused metadata correction commit `36d1a9c` で
      解消済みであり、その後の full-workspace verification は clean である。

### kernel 健全性監査との整合(2026-07-03)

kernel 受理境界の監査
([soundness_argument.md](../../mizar-kernel/en/soundness_argument.md))は
kernel の拒否語彙と evidence 契約を訂正した。policy 層はその両方を消費する
ため、整合タスク 1 件をここで所有する。

21. **訂正済み kernel 拒否分類への policy 整合(kernel F1、F2)。** [x]
    - proof-policy 評価と status projection を監査後の kernel 契約に整合
      させる: `invalid_sat_refutation`、`context_mismatch`、
      `missing_provenance`、およびレガシー path gate は terminal な証明
      エラーであり、policy はこれらを upgrade したり、受理へ retry したり、
      policy-open へ再分類したりしてはならない。selection/status reuse metadata は
      accepted proof-obligation evidence の goal polarity を記録し、reuse consumer が
      検証できるようにする。evidence class の upgrade は行わない
      (IV-005 を維持)。
    - 受け入れ条件: public kernel evidence API から利用可能な source-backed
      corrected rejection reason（`invalid_sat_refutation`、goal-polarity
      `context_mismatch`、`missing_provenance`）が policy 評価を通って failed
      status に至る Rust regression を持つ。legacy unsupported-certificate gate は
      real kernel record が供給されたとき terminal のままでなければならないが、
      proof-side real-payload regression coverage は public kernel legacy-certificate
      fixture または source runner が利用可能になるまで `external_dependency_gap` である。
      polarity を運ぶ selection/status reuse metadata fixture が task-17 の reuse
      export を round-trip する。
    - 検証: `cargo test -p mizar-proof`、
      `cargo clippy -p mizar-proof --all-targets --all-features -- -D warnings`。
    - 依存: mizar-kernel tasks 30-31; mizar-test の soundness registry
      フォローアップ(kernel F7)と調整。仕様: architecture 15(監査後)、
      19; soundness_argument.md の拒否分類。
    - 状態: complete。`KernelPolicyInput` は accepted proof-obligation kernel result
      に対してだけ accepted goal polarity を公開する。policy decision は rejected
      kernel-evidence check kind を保持し、selection は trusted winner に accepted
      polarity を記録する。source-backed corrected terminal kernel rejection は
      otherwise-open fallback を置き換えられるが、trusted accepted、
      policy-permitted external、policy-assumed evidence を上回らない。
      target-binding `context_mismatch` と consistency-check goal-polarity
      mismatch は ordinary rejected diagnostic のままで、policy-open fallback を
      置き換えない。Legacy unsupported-certificate real-payload coverage は
      `external_dependency_gap` として分類する。focused fixes 後の review は
      finding なしで、full workspace verification は passed。spec coverage
      ownership、traceability metadata、owner crate、deferred coverage status は
      変わらないため `doc/design/spec_coverage_audit.md` は unchanged。
22. **Vacuous statement diagnostic (W0104)。** [ ]
    - 診断専用。kernel に新しい入口が必要なら利用者への相談が要る。契約: [AIREV-W0104-VACUOUS-STATEMENT](../../task_contracts/ja/AIREV-W0104-VACUOUS-STATEMENT.md)。

23. **通常の by/built-in acceptance と witness publication。** [~]
    - [PROOF-DISCHARGE-ACCEPTANCE](../../task_contracts/ja/PROOF-DISCHARGE-ACCEPTANCE.md)。実 source theorem-reflexivity の bounded [Builtin publication](witness_store.md#publication-references) は実装済み。一般 ATP/by とより広い built-in acceptance/publication は保留。Artifact task 25 が witness support を所有し、完全 emission は Artifact task 17 に残る。

24. **[Fresh source candidate checking](../../task_contracts/ja/PROOF-SOURCE-CANDIDATE-CHECK.md).** [x] — 通常 Kernel 検査と既存 policy 分類。汎用 integration/publication は保留。

25. **[Fresh source-bound winner selection](../../task_contracts/ja/PROOF-SOURCE-CANDIDATE-SELECTION.md).** [x]

26. **[Fresh source discharge checking](../../task_contracts/ja/PROOF-SOURCE-DISCHARGE-CHECK.md).** [x] — direct-premise の分類のみ。汎用受理・公開は未完了。

27. **[Raw source discharge metadata](../../task_contracts/ja/PROOF-SOURCE-DISCHARGE-METADATA.md).** [x] — Same-call data association only; trusted tokens and publication remain open.

28. **[実 source の built-in 選択](../../task_contracts/ja/PROOF-SOURCE-DISCHARGE-SELECTION.md).** [x]

29. **[実 source の未公開 built-in witness 投影](../../task_contracts/ja/PROOF-SOURCE-DISCHARGE-WITNESS-PROJECTION.md).** [x]

30. **[同一実行の実 ATP source candidate raw metadata](../../task_contracts/ja/PROOF-SOURCE-CANDIDATE-METADATA.md).** [x]

31. **[実 source の未公開 ATP witness 投影](../../task_contracts/ja/PROOF-SOURCE-CANDIDATE-WITNESS-PROJECTION.md).** [x]

32. **[実 source の canonical component 組立](../../task_contracts/ja/PROOF-SOURCE-CANONICAL-COMPONENTS.md).** [x]

33. **[Genuine source candidate anchors](../../task_contracts/ja/SOURCE-REGISTRATION-CANDIDATE-ANCHORS.md).** [x]

34. **[Source VC-local dependency slices](../../task_contracts/ja/PROOF-SOURCE-DEPENDENCY-SLICE.md).** [x]

35. **[元 source の raw identity](../../task_contracts/ja/PROOF-SOURCE-ORIGINAL-IDENTITY.md).** [x] — 限定 field と不完全 VC-local slice 全体を組で保持し、汎用 identity・witness/reuse は未完了とする。

36. **[明示的な instance-search 上限](../../task_contracts/ja/PROOF-INSTANCE-SEARCH-LIMITS.md).** [x] — 任意 policy 設定のみ。finder の制限適用と全 ATP30 は未完了。

37. **[明示的な screen 済み source attempt](../../task_contracts/ja/PROOF-SOURCE-SCREENED-ATTEMPT.md).** [x]

38. **[実 theorem の canonical inputs](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANONICAL-INPUTS.md).** [x]

39. **[Source theorem original obligation identity](../../task_contracts/ja/SOURCE-THEOREM-ORIGINAL-IDENTITY.md).** [x]
40. **[Source theorem reflexivity check](../../task_contracts/ja/PROOF-SOURCE-THEOREM-REFLEXIVITY-CHECK.md).** [x]
41. **[Source theorem reflexivity selection](../../task_contracts/ja/PROOF-SOURCE-THEOREM-REFLEXIVITY-SELECTION.md).** [x]
42. **[Source theorem reflexivity status projection](../../task_contracts/ja/PROOF-SOURCE-THEOREM-STATUS-PROJECTION.md).** [x]
43. **[Source theorem reflexivity metadata and checked wire](../../task_contracts/ja/PROOF-SOURCE-THEOREM-REFLEXIVITY-METADATA.md).** [x]
44. **[Source theorem reflexivity witness projection](../../task_contracts/ja/PROOF-SOURCE-THEOREM-WITNESS-PROJECTION.md).** [x]
45. **[Source theorem reflexivity status with used axioms](../../task_contracts/ja/PROOF-SOURCE-THEOREM-USED-AXIOMS-STATUS.md).** [x]
46. **[Source theorem reflexivity trusted witness metadata](../../task_contracts/ja/PROOF-SOURCE-THEOREM-TRUSTED-WITNESS-METADATA.md).** [x]
47. **[Same-check trusted witness metadata and wire](../../task_contracts/ja/PROOF-SOURCE-THEOREM-TRUSTED-WITNESS-WIRE.md).** [x]

48. **[Genuine theorem internal witness draft](../../task_contracts/ja/PROOF-SOURCE-THEOREM-WITNESS-DRAFT.md).** [x]
49. **[Existing witness payload hash value](../../task_contracts/ja/PROOF-WITNESS-PAYLOAD-HASH-VALUE.md).** [x]
50. **[Original-source draft acquisition](../../task_contracts/ja/PROOF-ORIGINAL-SOURCE-WITNESS-DRAFT.md).** [x]
51. **[Genuine witness file candidate](../../task_contracts/ja/PROOF-SOURCE-THEOREM-WITNESS-FILE.md).** [x]
52. **[Genuine source return reflexivity](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-RETURN-REFLEXIVITY.md).** [x]
53. **[Genuine return canonical inputs](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-RETURN-CANONICAL-INPUTS.md).** [x]
54. **[Source algorithm return obligation identity](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-RETURN-IDENTITY.md).** [x]
55. **[Source algorithm return reflexivity status](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-RETURN-STATUS.md).** [x]
56. **[Explicit source theorem file staging](../../task_contracts/ja/PROOF-SOURCE-THEOREM-WITNESS-FILE-STAGING.md).** [x]

57. **[Fresh source state transitivity](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-TRANSITIVITY.md).** [x]
58. **[Original source state identity](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-IDENTITY.md).** [x]
59. **[Source algorithm state transitivity status](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-STATUS.md).** [x]
60. **[Source algorithm state witness draft](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-WITNESS-DRAFT.md).** [x]

61. **[Source theorem reflexivity original graph](../../task_contracts/ja/PROOF-SOURCE-THEOREM-REFLEXIVITY-ORIGINAL-GRAPH.md).** [x]

62. **[Fresh source theorem candidate check](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANDIDATE.md).** [x]

63. **[Fresh source theorem candidate selection](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANDIDATE-SELECTION.md).** [x]

64. **[Explicit-schema original theorem obligation identity](../../task_contracts/ja/PROOF-SOURCE-THEOREM-OBLIGATION-SCHEMAS.md).** [x]

65. **[Fresh source theorem candidate internal status](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANDIDATE-STATUS.md).** [x]

66. **[Source theorem candidate checked-wire metadata](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANDIDATE-METADATA.md).** [x]
67. **[Source theorem candidate internal witness draft](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANDIDATE-WITNESS-DRAFT.md).** [x]
68. **[Normal source theorem candidate witness file](../../task_contracts/ja/PROOF-SOURCE-THEOREM-CANDIDATE-WITNESS-FILE.md).** [x]

69. **[Bounded source state transitivity](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-TRANSITIVITY-SEARCH.md).** [x]

70. **[Optional bounded state status](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-TRANSITIVITY-SEARCH-STATUS.md).** [x]

71. **[Optional bounded state witness draft](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-TRANSITIVITY-SEARCH-WITNESS-DRAFT.md).** [x]

72. **[有限探索state証拠FILE候補](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-TRANSITIVITY-SEARCH-WITNESS-FILE.md).** [x]

73. **[state証拠FILE構造reader](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-WITNESS-FILE-READER.md).** [x]

74. **[state Draft/FILE staging対応](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-WITNESS-FILE-STAGING.md).** [x]

75. **[Committed source-theorem candidate reachability](../../task_contracts/ja/PROOF-COMMITTED-SOURCE-THEOREM-WITNESS.md).** [x] — 通常 KernelVerified candidate のみ。保持 token は currentness や FILE integrity の権限を更新しない。

- [Same-result reflexivity composition](../../task_contracts/ja/PROOF-REFLEXIVITY-SAME-RESULT-COMPOSITION.md) は実装済み。元の graph と不完全な dependency slice/MISS は不変。合成は witness/publication や service-binding の権限を追加しない。

## 推奨検証

各タスクの後で実行する:

```text
cargo test -p mizar-proof
cargo clippy -p mizar-proof --all-targets --all-features -- -D warnings
```

kernel、ATP、artifact の境界に触れるタスクでは追加で実行する:

```text
cargo test -p mizar-kernel
cargo test -p mizar-atp
cargo test -p mizar-artifact
```

proof-reuse metadata タスクでは追加で実行する:

```text
cargo test -p mizar-cache
```

テストが通ったらここでタスクにチェックを付ける。

## 備考

- ポリシーの結果は信頼された証明状態と区別される。この crate が証拠を
  昇格させることは決してない — 信頼の唯一の源は kernel の肯定的結果で
  ある。
- 勝者選択は決定的かつポリシー駆動である。生の完了時刻は記録されるが、
  何かを決めることは決してない。
- 外部認証された証拠は信頼された `used_axioms` を決して生まず、
  `require_kernel_certificates` の下では勝てない。
- witness は artifact manifest が参照して初めて公開到達可能になる。
  stage だけでは何も公開されない。

- [~] [MVM-R7-CERTIFIED-IMPORT-DESIGN](../../task_contracts/ja/MVM-R7-CERTIFIED-IMPORT-DESIGN.md) — [R7-A〜E 計算証拠変換設計](./mvm_computation_import.md)草案。独立レビュー・文書検査待ち。実装はブロック中。
- [ ] [AST-COMPUTE](../../task_contracts/ja/AST-COMPUTE.md).

## 性能改善の後続作業

- [性能改善ロードマップ](../../performance_optimization_roadmap.md): PERF-C03, PERF-D05 (accepted-evidence reuse and selection), PERF-D06 (Template proof evidence reuse; early design, genuine producer-gated implementation). 既存の producer と受理判定の責務境界を維持する。
- 永続保存・項検索の後続作業: PERF-E03, PERF-E05 (consumer; preserve witness identity and acceptance).

- 契約草案: [PERF-D08](../../task_contracts/ja/PERF-D08.md). PERF-D11, PERF-D12 (conditional follow-up).

- [PERF-C03](../../task_contracts/ja/PERF-C03.md): current module and VC reuse.
