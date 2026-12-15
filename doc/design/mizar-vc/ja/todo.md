# mizar-vc TODO

**オーナー保留（2026-12-04）：** [Rust-first オーナーゲート](../../todo.md#owner-gate--rust-first-algorithm-transition-2026-12-04)を参照。旧インタプリタを前提とする R2–R8/ALG-MVM-EVALUATION/EXEC-01–03 とその利用側を旧実行契約のまま dispatch しない。バックエンド非依存の Core/VC・証拠作業は維持する。既存項目は整合用に保存し、dispatch の根拠としない。

- [ ] [EXEC-01](../../task_contracts/ja/EXEC-01.md) / [EXEC-02](../../task_contracts/ja/EXEC-02.md) / [EXEC-03](../../task_contracts/ja/EXEC-03.md) — 連携先：R4/R5実行、論理budget、R6/R7受理境界と調整。nativeや最適化をpilotの必須条件にしない。

- [ ] [TRACER-COMPUTABILITY-REQUIREMENTS](../../task_contracts/ja/TRACER-COMPUTABILITY-REQUIREMENTS.md) — Tracer実行要件調査の連携先。VC49・MVM-R4〜R7の既存検証/受理gateを維持。

- [x] [VC-PREMISE-ADMISSIBILITY](../../task_contracts/ja/VC-PREMISE-ADMISSIBILITY.md) — 前提許容条件監査。VC32–40/P6・既存handoff/status所有タスクを再利用し、必要な場合のみ限定修正。

> 正本は英語です。英語版: [../en/todo.md](../en/todo.md)。

- [ ] [FOL-OBLIGATION-EXPORT](../../task_contracts/ja/FOL-OBLIGATION-EXPORT.md) — Production証明義務の完全な出力境界。設計とproducerの網羅性レビューを先行する。

- [M-EXPORT](../../task_contracts/ja/M-EXPORT.md) で厳格検証向けの SubsetTrans の構文検査を管理する。

## 状態の凡例

- [ ] 未着手
- [~] 進行中
- [x] 完了

## モジュール実装

残るモジュール仕様は、それを引用する実装タスクより前に、専用の仕様タスクが
（英語と日本語を同じ変更で）執筆する。モジュール名は
[internal 07](../../internal/ja/07.crate_module_layout.md) の最小分割に従う。
この crate はアーキテクチャ 07、16、18、19 を精緻化する。

| モジュール | 仕様 | ソース | 状態 |
|---|---|---|---|
| vc_ir | `vc_ir.md`（task 2） | `src/vc_ir.rs` | [x] |
| generator | `generator.md`（task 5） | `src/generator.rs` | [x] |
| discharge | `discharge.md`（task 10） | `src/discharge.rs` | [x] |
| dependency_slice | `dependency_slice.md`（task 13） | `src/dependency_slice.rs` | [x] |
| kernel_evidence_handoff | `kernel_evidence_handoff.md`（task 24） | `src/kernel_evidence_handoff.rs` | [x] |

`mizar-vc` はパイプライン phase 11-12 を実装する。入力は `CoreIr` と
`ControlFlowIr`、出力は prover 非依存の `VcIr` であり、外部 prover の実行に
先立って決定的な pre-ATP discharge が証拠を生産する。Mizar 側の義務生成と
prover 側の翻訳の境界であり、`VcId` を割り当てる唯一の場所である。各
obligation seed は正確に 1 回だけ intake-accounted され、concrete VC cardinality
を明示的に記録する。`mizar-atp` は `NeedsAtp` 状態の正準 `VcIr` のみを受け取る。

依存順序: `vc_ir` データ → seed 取り込み → `generator`（定理、定義、
registration-style correctness、アルゴリズムの VC）→ 正規化/状態 →
`discharge` → `dependency_slice`。

以下の各タスクは意図的に小さくしてある — 1 つのモジュール仕様、または
1 モジュールの 1 挙動スライス — 。これにより、crate の残りを抱え込まずに
1 タスクを単独で実装・テスト・コミットまで自律的に完遂できる。

## crate の前提条件

この crate は `mizar-session` と `mizar-core`（`CoreIr`、`ControlFlowIr`、
binder ライブラリ、obligation seed）に依存する。生成タスクは `mizar-core`
task 18（seed の受け渡し）にゲートされる。アーキテクチャ:
[07.vc_generation.md](../../architecture/ja/07.vc_generation.md)、
[18.dependency_fingerprint.md](../../architecture/ja/18.dependency_fingerprint.md)。
crate 所有権: [internal 07](../../internal/ja/07.crate_module_layout.md)。

## 解決済みおよび保留中の決定

- **ControlFlowIr の所有権: internal 07 により解決済み。** `mizar-core` が
  `ControlFlowIr` を構築する（phase 10）。この crate はアルゴリズム VC の
  ためにそれを消費し、決して変更しない。
- **`VcId` の割り当て: アーキテクチャ 07 により解決済み。** `VcId` を
  割り当てるのは phase 11 のみである。seed は正確に 1 回 intake-accounted
  され、task 8 は no-VC / one-VC / expanded の明示 mapping を強制する。
- **discharge の計算上限: task 11 により解決済み。** pre-ATP discharge は
  deterministic `DischargePolicy` data を使う。engine default policy key は
  `task-11-computation-step-limit`、`max_steps = 64` である。呼び出し側は別の
  deterministic policy で上書きしてよい。
- **discharge 証拠の検証範囲: 未解決。`mizar-proof` task 6 が所有する。**
  task 12 の discharge 証拠を kernel が再生するか、ポリシーに従う
  決定的な built-in 証拠として受理するか。この crate はどちらの場合でも
  証拠が再生可能であることを保証する。トップレベルに登録済み。
- **kernel formula/substitution handoff: task-24 spec と task-25 builder は
  explicit producer payload 向けに完了。** `mizar-kernel` task 23-29 は
  checker-side formula/substitution evidence path を提供済みである。`VcIr` は
  prover-independent のままであり、task-25 builder は local context、premise、
  generated formula、substitution、imported fact requirement、discharge diagnostic、
  goal を backend trace、SAT clause、resolution trace、solver-specific proof method
  を追加せず kernel evidence schema へ写像する。
- **diagnostics レコード: `mizar-resolve` の決定に従う**
  （`mizar-diagnostics` 採用時期）。トップレベルに登録済み。

## 順序付きタスク一覧

各タスクの後で `cargo test -p mizar-vc` を成功状態に保つこと
（[推奨検証](#推奨検証)を参照）。

### VC IR と seed の取り込み

1. **crate の足場と lint 方針のガード。** [x]
   - `mizar-session` と `mizar-core` に依存する workspace メンバー
     `mizar-vc` を追加し、`mizar-frontend` のガードに倣った
     `tests/lint_policy.rs` を追加する。
   - テスト: lint 方針ガードが通る。workspace がビルドできる。
   - 依存: `mizar-core` task 1。仕様: アーキテクチャ 07。

2. **仕様: `vc_ir.md`。** [x]
   - `VcIr` のデータ形状仕様を執筆する（英語と日本語、コードなし）:
     `VcId`、`VcKind`、`LocalContext`、シンボリックな `PremiseRef`、goal
     論理式、`ProofHint`、VC 状態モデル（`NeedsAtp` とポリシー状態を
     含む）、seed accounting と concrete cardinality mapping の規則、
     architecture-22 の
     `ObligationAnchor` 契約。anchor 仕様には anchor-ready な局所 proof /
     program path、label role、正規化された semantic origin、source/core
     provenance を記録し、`VcId` と source range は snapshot-local に
     とどめる。task 20 は、discharge 証拠、依存スライス、決定性カバレッジが
     揃った後の編集横断 reuse 実装と regression gate を所有する。
   - 依存: 1。仕様: アーキテクチャ 07「VC IR」「VC Status」、
     [01.ir_layers.md](../../architecture/ja/01.ir_layers.md)。

3. **`vc_ir` データ形状の実装。** [x]
   - task 2 に従って `VcIr`、状態、コンテキスト構造を実装し、決定的
     debug レンダリングを加える。
   - テスト: 構築のラウンドトリップ。premise 参照はシンボリックのまま。
     レンダリングの安定性。
   - 依存: 2。仕様: `vc_ir.md`。

4. **obligation seed の取り込み。** [x]
   - `mizar-core` の seed 受け渡し（定理本体、correctness condition、
     checker の initial obligation、アルゴリズム契約）を決定的な seed
     テーブルへ取り込む（アーキテクチャ 07 Step 2）。
   - テスト: seed カバレッジのフィクスチャ。重複 seed の拒否。決定的な
     順序。
   - 依存: 3、`mizar-core` task 18。仕様: `vc_ir.md`（seed の節）。

### 生成（phase 11）

5. **仕様: `generator.md`。** [x]
   - 生成の仕様を、名前付き節とともに執筆する（英語と日本語、コード
     なし）: ローカルコンテキストの構築、定理/定義の VC（Step 3）、
     利用可能な場合の explicit registration/redefinition/reduction correctness
     seed、構造化制御フロー上のアルゴリズム VC（Step 4）、制御された定義
     unfold、正規化/分類（Step 5）。
   - 依存: 2。仕様: アーキテクチャ 07「Step 3」〜「Step 5」、
     [17.clusters_and_registrations.md](../../../spec/ja/17.clusters_and_registrations.md)、
     [16.theorems_and_proofs.md](../../../spec/ja/16.theorems_and_proofs.md)、
     [20.algorithm_and_verification.md](../../../spec/ja/20.algorithm_and_verification.md)。

6. **定理、定義、generated core、registration-style correctness の VC。** [x]
   - 定理の証明ステップ、引用、定義の correctness condition から、明示的な
     ローカルコンテキストを保持した VC を生成する。non-emptiness、sethood、
     Fraenkel membership axiom の explicit core-seed obligation を生成する。
     checker-initial または core correctness seed が registration、redefinition、
     reduction correctness を明示的に表す場合は、それを registration-style correctness VC として保持
     する。その explicit payload が利用できない場合は、registration activation
     や proof acceptance を捏造せず external/deferred gap として分類する。
   - テスト: 義務種別ごとの VC フィクスチャ。generated core seed fixture。
     ローカルコンテキストは明示的であり、グローバル状態に暗黙に依存しない。
     利用不能な explicit registration payload は deferred として記録する。
   - 依存: 4、5。仕様: `generator.md`（定理/定義の節）。

7. **アルゴリズムの VC。** [x]
   - explicit flow-derived `ControlFlowIr` handoff row から、goal-bearing な契約、
     assertion、不変条件の VC を生成する。利用不能な call、branch、match、
     range-loop、collection-loop、term-derived termination、Pick non-emptiness
     payload family と historical partial-termination/ghost-erasure data row は fabricated VC ではなく
     deferred/no-candidate record として visible に保つ。後のTask 30は後二者を
     evidence-admission/zero-VC/static boundaryと分類する。
   - テスト: goal-bearing precondition、postcondition、assertion、不変条件の
     entry/preservation、break/continue classification の candidate fixture。missing
     flow site、missing flow data、term-derived termination、partial termination、
     ghost erasure、old-state assignment、field-update alias identity、branch/match、
     `downto`/`step` range loop、ghost-only `Pick` erasure など利用不能な audit family
     の no-candidate/deferred fixture。
   - 依存: 6、`mizar-core` task 16。仕様: `generator.md`（アルゴリズムの
     節）。

8. **正規化、分類、`VcId` の割り当て。** [x]
   - VC を正規化・分類し（Step 5）、決定的な `VcId` を割り当てる。すべての
     seed が正確に 1 回 intake-accounted され、concrete cardinality が no VC /
     one VC / explicit expansion として表され、ほかの場所では id を割り当てない
     ことを強制する。
   - テスト: 実行をまたぐ id の決定性。seed accounting と seed-to-VC mapping の
     フィクスチャ。分類のフィクスチャ。
   - 依存: 7。仕様: `generator.md`（正規化の節）、`vc_ir.md`。

9. **状態とポリシーのモデル。** [x]
   - deterministic status-policy projection（`Preserve`、`NeedsAtp`、
     `PolicyOpen`、`AssumedByPolicy`）を実装し、ATP 行きの義務を消したり
     弱めたりせずに verifier policy を VC に反映する。Discharged evidence は
     discharge task に deferred のままにする。
   - テスト: 遷移のフィクスチャ。ポリシー状態がコンテキストを落とさない。
     status projection が discharge evidence を作らないこと。
   - 依存: 8。仕様: `vc_ir.md`（状態の節）、アーキテクチャ 07「Status and
     Policy Are Reflected in VCs」。

### pre-ATP discharge（phase 12）

10. **仕様: `discharge.md`。** [x]
    - pre-ATP discharge の仕様を執筆する（英語と日本語、コードなし）:
      Mizar 側で discharge する義務形（決定的または計算ベース）、計算上限
      モデル、説明可能性レコード、「ATP 行きの VC を消したり弱めたりしない」
      規則。
    - 依存: 2。仕様: アーキテクチャ 07「Step 6」「Pre-ATP Discharge Is
      Deterministic and Explainable」、
      [08.reasoning_boundary.md](../../architecture/ja/08.reasoning_boundary.md)。

11. **決定的 discharge エンジン。** [x]
    - `src/discharge.rs` を追加し、`pub mod discharge` を公開し、lint
      guard を更新し、`VcIr` に既に表現された explicit class 向けの
      task-11 discharge API を実装する。
    - engine default computation limit を記録する。discharged VC には最小の
      stable `DischargeEvidenceRef` を使い、詳細な evidence serialization
      は task 12 に残す。
    - テスト: tautology/contradiction、explicit local fact、explicit trace
      ref、policy-gated definitional reduction、bounded computation が discharge
      されること。limit exceeded または unsupported case は full `NeedsAtp`
      context と stable explanation を保持すること。
    - gap 分類: engine、module declaration、lint guard、focused tests について
      task-11 の `source_drift`/`test_gap` を解消する。dependency slice、
      ATP/kernel/proof/cache/corpus integration、`.miz` fixture、expectation、
      `doc/spec`、traceability metadata は deferred のままにする。
    - 依存: 9、10。仕様: `discharge.md`。

12. **discharge の証拠と説明。** [x]
    - 新しく discharge された各 VC について in-memory replayable evidence
      （適用規則、入力、explicit trace ref、policy input、computation hint、
      limit tuple が存在する場合はそれら）を記録し、入力に既に存在する
      `Discharged` VC には preserved-evidence record を記録する。
    - テスト: deterministic evidence render/clone/accessor coverage。discharge
      された出力 VC はすべて一致する evidence を持つ。policy/deferred/error
      VC は explanation を持つが discharged evidence は持たない。
    - 依存: 11。仕様: `discharge.md`（証拠の節）。

### 依存スライスとフォローアップ

13. **仕様: `dependency_slice.md`。** [x]
    - 依存スライスの仕様を執筆する（英語と日本語、コードなし）: 各 VC が
      依存する import 済み事実・registration・定義と、スライスが
      canonical dependency-slice fingerprint、proof reuse、増分再ビルドへ
      供給される方法。依存範囲が不完全または不明な場合は、consumer が
      cache miss を強制できるよう保守的に表現することを明記する。
    - 依存: 2。仕様:
      [18.dependency_fingerprint.md](../../architecture/ja/18.dependency_fingerprint.md)。

14. **依存スライスの計算。** [x]
    - local context、generated formula、premise、proof hint、anchor、status、
      seed accounting、policy input、trace 参照、task-12 discharge evidence/explanation
      から VC ごとの dependency slice を決定的に計算する。
    - テスト: slice fixture。local context/generated formula/core-goal
      formula/premise/proof hint/policy/anchor/seed/discharge-evidence dependency。
      definition/unfold dependency。trace ref。未使用 fact の除外。
      conservative unknown coverage。deterministic ordering と fingerprint/debug
      rendering。reusable fingerprint からの `VcId` 除外。unknown marker の
      fingerprint 参加。completeness/cache-miss intent の consumer-visible surface。
      mismatched `DischargeOutput`/`VcSet` の reject。status-boundary preservation。
    - 依存: 8、12、13。仕様: `dependency_slice.md`。

15. **stage `proof_verification` のコーパスランナー。** [x]
    - 編集前に `mizar-test` support を再評価する。active `proof_verification`
      runner と source-to-core extraction seam が存在するなら、
      `tests/miz/{pass,fail}/` のケースをハーネスに接続し、`spec_trace.toml`
      項目を付ける。生成と discharge のケースをシードする。task 7 に列挙した
      algorithm VC のレビュー監査ケースも含める。runner または extraction seam
      がまだない場合は、active fixture を捏造せず、具体的な
      external-dependency reason つきで corpus obligation を deferred 記録する。
    - 依存: 11。仕様: [staged_model.md](../../mizar-test/ja/staged_model.md)。

16. **決定性スイート。** [x]
    - 同一入力が同一の VC 集合、id、順序、状態、スライス、discharge 証拠を
      生むことのプロパティ的検証。
    - 依存: 14。仕様: [20.test_strategy.md](../../architecture/ja/20.test_strategy.md)。

17. **公開 enum の前方互換性ポリシー。** [x]
    - 各公開 enum に `mizar-frontend` task 25 の手続きを適用し、所有
      モジュール仕様に決定を記録する。
    - 依存: 14。仕様: 全モジュール仕様。

18. **ソース/仕様対応監査。** [x]
    - モジュール仕様の全公開 API と約束された挙動を実装とテストへ
      トレースし、ギャップをフォローアップタスクとして記録する。
    - 依存: 17。仕様: 全モジュール仕様と本 TODO。

19. **二言語ドキュメント同期監査。** [x]
    - `doc/design/mizar-vc/en/` の各英語正本と日本語版を比較し、内容を
      同期する。
    - 依存: 18。仕様: リポジトリのドキュメント方針。

20. **obligation anchor と編集をまたぐ再利用 identity。** [x]
    - task 2 の `VcIr` / seed 契約に対する編集横断 reuse 実装を完成させる:
      `ObligationAnchor`、canonical VC fingerprint、local-context fingerprint、
      dependency-slice fingerprint を生成済み obligation へ接続する。
      `VcId`、`SourceRange`、`SurfaceNodeId`、task-local id は snapshot-local な
      証拠にとどめ、編集をまたぐ proof-reuse identity にはしない。
    - テスト: 既存 obligation の前に proof step を挿入すると `VcId` ordering
      は変わるが、anchor、canonical VC fingerprint、local context fingerprint、
      dependency slice fingerprint、compatible verifier policy、選択された
      proof witness hash または deterministic discharge hash が一致する場合に
      限って再利用可能になること。
      Proof-witness branch は downstream の `external_dependency_gap` のままであり、
      Task 20 は現在利用可能な deterministic-discharge branch を対象にする。
    - 依存: 2、12、14、16。仕様:
      [22.incremental_verification_contract.md](../../architecture/ja/22.incremental_verification_contract.md),
      [07.vc_generation.md](../../architecture/ja/07.vc_generation.md),
      [18.dependency_fingerprint.md](../../architecture/ja/18.dependency_fingerprint.md)。

21. **architecture-22 フォローアップ監査。** [x]
    - task 20 の anchor、fingerprint、proof-reuse identity 契約について、
      ソース/仕様対応監査と二言語ドキュメント同期監査を再実行する。
      consumer がこの契約へ依存する前に、残る architecture-22 gap を
      フォローアップタスクとして記録する。
      Task 21 は focused paired `architecture_22_audit.md` artifact を記録し、
      proof-witness hash、ATP/kernel/proof/cache/artifact consumer、source-derived
      runner support、不完全な upstream stable payload family を classified
      `external_dependency_gap` / `deferred` follow-up として残す。
    - 依存: 20。仕様: 全モジュール仕様、本 TODO、リポジトリの
      ドキュメント方針。

22. **module 境界リファクタリング gate。** [x]
    - crate を下流 consumer 向けに完了扱いにする前に、source layout を監査し、
      oversized file、混在した責務、module table と module spec 境界に沿って
      分割すべき private helper を洗い出す。review bottleneck になった実装
      ファイルは、公開 API、診断、決定的 rendering、artifact-facing schema、
      consumer-visible behavior を変えずに private module へ分割する。
    - 分割後は必要に応じて本 module table / source path を更新し、移動した
      API について source/spec 対応監査と二言語ドキュメント同期監査の範囲を
      再実行する。挙動 cleanup や API 公開を移動と混ぜない。それらは独立した
      spec task を要求する。
      Task 22 は paired `module_boundary_audit.md` artifact を記録し、closeout 前に
      必須の move-only split はないと判断する。大きい implementation file 内の任意の
      private helper / test split は将来の maintenance work として残り、実施する場合は
      独立した move-only task にしなければならない。
    - 依存: 21。仕様: 本 TODO、
      [internal 07](../../internal/ja/07.crate_module_layout.md)、全モジュール仕様。

23. **Closeout report and quality review。** [x]
    - 英語/日本語 `crate_exit_report.md` pair を追加し、ledger で Task 22 commit
      hash を backfill し、closeout bilingual audit row を解決し、broad verification を
      実行し、final quality review score を記録する。
      現在の結果: crate development は quality score 94/100、すべての hard gate
      passing、broad workspace verification passing、残る `external_dependency_gap` /
      `deferred` item 記録済み、next-phase handoff 記載済みで complete である。
    - Tests: `cargo fmt --check`,
      `cargo clippy --all-targets --all-features -- -D warnings`,
      `cargo test`、`git diff --check`、staged `git diff --cached --check`。
    - 依存: 22。仕様:
      [autonomous_crate_development.md](../../autonomous_crate_development.md)、
      本 TODO、crate exit criteria。

### Kernel evidence handoff follow-ups

24. **仕様: kernel evidence handoff。** [x]
    - `VcIr`、local context、premise ref、generated formula、discharge record、goal
      を formula/substitution kernel evidence format へ写像する方法を定義する。
      prover independence を維持する: TPTP/SMT-LIB text、SAT clause、backend log、
      resolution trace、solver proof method を `VcIr` に入れてはならない。Task 24 は
      paired `kernel_evidence_handoff.md` spec を追加し、`mizar-kernel` task 23-29 が
      checker-side formula/substitution evidence path を提供済みであることを記録する。
      VC builder と downstream consumer は後続 work のまま。
    - テスト: docs-only verification (`git diff --check`、staged
      `git diff --cached --check`、docs sync review record)。
    - 依存: 23、`mizar-kernel` task 23-29。仕様:
      [kernel_evidence_handoff.md](./kernel_evidence_handoff.md),
      [15.kernel_certificate_format.md](../../architecture/ja/15.kernel_certificate_format.md),
      [08.reasoning_boundary.md](../../architecture/ja/08.reasoning_boundary.md)。

25. **Kernel evidence handoff builder。** [x]
    - 既存の `VcIr` data と explicit producer formula/substitution/provenance payload
      を kernel evidence input へ package する immutable handoff builder を実装した。
      substitution / provenance payload が不足する場合は fabrication せず、
      fail-closed または `external_dependency_gap` / `deferred` として分類する。
    - テスト: deterministic handoff rendering。local-context、premise、imported-fact、
      substitution、discharge-diagnostic、final-goal、prohibited-backend-material coverage。
      不足 payload は fail-closed のまま。
    - 依存: 24、`mizar-kernel` task 29。仕様:
      [kernel_evidence_handoff.md](./kernel_evidence_handoff.md)。

26. **Dependency-slice and proof-reuse identity update。** [x]
    - dependency slice と architecture-22 proof-reuse identity を、現在の task-25
      canonical kernel evidence handoff hash を含むよう拡張した。current handoff がない
      legacy reuse は fail closed する。proof-witness reuse は `mizar-proof`、
      `mizar-cache`、`mizar-artifact` が対応 schema を定義するまで external のままにする。
    - テスト: kernel-evidence hash が slice fingerprint と reuse key に参加すること。
      missing handoff、stale slice、duplicate handoff、unknown VC、selected-VC mismatch は
      fail closed。利用できない downstream consumer は `external_dependency_gap` /
      `deferred` のまま。
    - 依存: 25。仕様:
      [22.incremental_verification_contract.md](../../architecture/ja/22.incremental_verification_contract.md),
      `dependency_slice.md`。

### kernel 健全性監査フォローアップ(2026-07-03)

kernel 受理境界の監査
([soundness_argument.md](../../mizar-kernel/en/soundness_argument.md)、
所見 F1、F2、F6)は、kernel 向け契約 3 件の producer 側を本 crate に割り
当てる。所見→タスクの完全な処置表は
[mizar-kernel TODO](../../mizar-kernel/en/todo.md) にあり、以下はその対と
なる producer タスクである。

27. **kernel evidence handoff における明示的 goal polarity(kernel F1)。** [x]
    - task-25 の handoff builder が emit する goal polarity を明記し、証明
      義務に対する `AssertTrueForConsistency` を禁止する: 証明義務の
      handoff はすべて refutation polarity を明示的に宣言し、builder は
      証明義務に consistency polarity を組み合わせる呼び出し要求を
      fail-closed に拒否する。`kernel_evidence_handoff.md`(英日)を更新し、
      polarity 契約と対象義務の check kind への束縛(architecture 15
      「Goal Polarity Is Bound By The Target Obligation」)を記述する。
    - 受け入れ条件: builder 出力が常に明示的 polarity を運ぶ。証明義務への
      consistency-polarity 要求が安定した診断とともに拒否される Rust
      regression を持つ。spec が polarity フィールドを命名する。
    - 検証: `cargo test -p mizar-vc`、
      `cargo clippy -p mizar-vc --all-targets -- -D warnings`;
      kernel 側 task 30 が存在すれば `cargo test -p mizar-kernel`。
    - 依存: 25; 対: mizar-kernel task 30。仕様: architecture 15、
      `kernel_evidence_handoff.md`; soundness_argument.md F1。
    - Done in task 27: `KernelEvidenceHandoffInput` は explicit
      `goal_polarity` を運ぶようになり、現在の各 `VcKind` は
      `AssertFalseForRefutation` に対応し、proof obligation での
      consistency polarity は `GoalPolarityMismatch` で fail closed する。
      これは producer-side F1 handoff contract だけを閉じる。trusted
      check-service acceptance binding は引き続き mizar-kernel task 30 が所有する。

28. **非 import ソース束縛の context-identity payload(kernel F2)。** [x]
    - local-hypothesis / cited-premise / generated-VC-fact の束縛が本当に
      対象 VC に属することを kernel が検査するための検証データを生成する:
      evidence の local/VC-fact セクションを canonical な task-25/26
      kernel-evidence handoff hash(またはより良い記録済みスキーム)に束縛
      し、kernel が producer のラベルを信頼する代わりに帰属を検証できる
      ようにする。スキーマと同一変更で `kernel_evidence_handoff.md` と
      `dependency_slice.md`(英日)を更新する。
    - 受け入れ条件: handoff 出力がすべての非 import ソース束縛をカバーする
      context-identity payload を運ぶ。束縛の改変(例: goal を local
      hypothesis とラベルする)が payload 検査を破る。kernel task 31 の
      pass fixture がこの出力から構築できる。
    - 検証: `cargo test -p mizar-vc`; kernel task 31 到着後は
      `cargo test -p mizar-kernel` / `cargo test -p mizar-test` との joint
      fixture 検査。
    - 依存: 26; 対: mizar-kernel task 31。仕様: architecture 15
      「Context Identity Covers Non-Imported Source Bindings」;
      soundness_argument.md F2。
    - Done in task 28: `VcKernelEvidenceHandoff` は、すべての local-hypothesis、
      cited-premise、generated-VC-fact formula evidence binding 向け row を持つ stable
      `context_identity` payload を運ぶ。この payload は target VC と canonical evidence
      hash に bind され、`context_identity_hash()` を expose し、dependency-slice と
      proof-reuse identity に参加し、imported premise を除外し、canonical source binding が
      mutate されると stale になる。これは producer-side F2 payload だけを閉じる。
      trusted membership verification は mizar-kernel task 31 で実装済み。

29. **imported-statement projection の producer 側(kernel F6)。** [x]
    - kernel task 33 とともに、arch-18 の imported statement fingerprint
      から kernel evidence が引用する formula-tree fingerprint への
      projection を仕様化して emit し、formula fingerprint validation と
      imported-fact identity check を弱めずに imported fact を引用可能にする。
      kernel が検証する projection データを dependency slice が運ぶこと。
    - 受け入れ条件: projection された imported-fact 引用が handoff を
      round-trip し、対になる kernel 側 pass fixture に必要な projection payload を運ぶ。
      stale または不一致の projection は producer-side で fail-closed。
    - 検証: `cargo test -p mizar-vc`、`cargo test -p mizar-kernel`、
      `cargo test -p mizar-test`。
    - 依存: 28; 対: mizar-kernel task 33。仕様: architecture 15、18;
      soundness_argument.md F6。
    - Done in task 29: `KernelImportedFormulaPayload` は、architecture-18 の
      imported-statement fingerprint を kernel formula-tree fingerprint に写像する
      `KernelImportedStatementProjection` を運ぶようになった。producer は unsupported
      imported-statement/formula algorithm、stale statement projection、projected formula
      fingerprint mismatch、empty または noncanonical projection payload、
      missing context/payload data を拒否する。
      Canonical evidence rendering/hash input と dependency-slice `kernel_evidence` payload は
      projection data を含む。trusted kernel validation と pass fixture は対になる
      `mizar-kernel` task 33 で実装済み。

30. **Source-derived VC integration contract/exhaustive task decomposition。** [x]
    - 完了: [source_vc_decomposition.md](./source_vc_decomposition.md) が exact
      structural Task-180 mapping、`MT10-VC-T180`、shared `MT10-VC-PV`、exact
      available canonical/Core dependency と VC 53 を block する bounded missing
      authority 付き exhaustive VC 32-55 graph を固定した。
      entry-`requires`、loop-exit/range-hidden、formula/context、kind、anchor、gate
      boundary を記録し、requirement/source/expectation/trace status/test/VC/coverage
      を追加しない。

31. **Exact source-derived contradiction VC integration。** [x]
    - Core Task 31 の real theorem obligation と `MT10-VC-T180` に対する Task 30
      structural mapping だけを実装する。direct terminal proof-node backlink、empty
      CFG、exact ExistingCore handoff/intake を検証し、honestly incomplete な
      canonical-goal anchor を持つ `TerminalProofGoal`/`Open` VC 1件へ map する。
      distinct proof-verification source/sidecar、full `VcSet::debug_text()` baseline、
      exact trace row、corruption matrix を追加し、既存 type-elaboration Task-180 case
      は変更しない。
    - marker injection、discharge、ATP/kernel/proof-policy execution、theorem
      acceptance、broader obligation/algorithm、placeholder runner、expectation
      rebaseline なし。依存: Task 30 と Core Task 31。
    - Complete: exact borrowed adapter は Core/CFG/handoff/fresh intake を atomic に
      validate し、marker-free open `TerminalProofGoal` を1件返す。`MT10-VC-T180` は
      distinct proof-verification source/sidecar、double-generated full VcIr snapshot、
      exact covered trace row、public runner/CLI report、admission/corruption/failure test
      を追加する。existing type-elaboration Task-180 sidecar と broad deferred row は
      すべて不変。

32. **General theorem/proof VC。** [~] — Specs 04.5/14-16; Core 33-35/37;
    `MT10-VC-PV/VC32`。[限定 source theorem](./generator.md#source-theorem-vc-generation) と [computation request](./generator.md#bounded-computation-request-generation) は active。一般 proof VC は未完。
33. **Functor `equals`/`means` definition-correctness VC。** [ ] — Specs
    10.3-10.6/10.12.2-10.12.6/16.6.1/16.6.4; Core 33-36;
    `MT10-VC-PV/VC33`。result-type/type-correctness、guarded consistency、
    missing-`otherwise` coverage は両 style、existence/uniqueness は `means` だけ。
34. **Predicate/functor algebraic-property VC。** [ ] — Specs 09.5/10.6/16.6;
    Core 33-36; `MT10-VC-PV/VC34`。
35. **Explicit mode-sethood/structure/property-implementation correctness VC。** [ ] —
    Specs 05/07.8.1/16.6/19.2.2; Core 33-36; 必要なら parser 48;
    `MT10-VC-PV/VC35`。
36. **Term-derived choice/Fraenkel/non-template `qua` VC。** [ ] — Specs
    13.4-13.6/13.8.6-13.8.7/14; Core 34-36; `MT10-VC-PV/VC36`。
37. **Registration correctness VC。** [ ] — Specs 07.8/16.6.3/17.2-17.5;
    Core 39; `MT10-VC-PV/VC37`。
38. **Redefinition compatibility/coherence VC。** [ ] — Specs
    06.7/09.6-9.7/10.7-10.8/11.1/16.6/19.5; Core 38;
    `MT10-VC-PV/VC38`。
39. **Reduction `reducibility` equality VC。** [~] — Specs 17.6/17.9.4;
    Core 39; `MT10-VC-PV/VC39`。[限定 source correctness failure](../../task_contracts/ja/STEP5C11-CLUSTER-REGISTRATIONS.md) は active。一般 reducibility は未完。simplification-order rejection は決して VC ではない。
40. **Authenticated registration/cluster/reduction trace-context/fingerprint
    integration。** [blocked] — complete 済み VC 37/39 output、Core 40、Gate
    A1/MC-G004。全 dependency が揃った後、authenticated trace data を real VC-37
    registration/cluster correctness VC、VC-39 reduction equality VC、およびそれらの
    snapshot へ `MT10-VC-PV/VC40` で attach する。trace-derived goal や standalone
    trace-only candidate は作らない。
41. **Direct template use-site VC。** [ ] — Specs
    18.2/18.10.2/18.10.4-18.10.5; Core 34-38; `MT10-VC-PV/VC41`。missing
    scheme/theorem role はこの slice の外で Core 41/Gate S1 の背後に残す。
42. **Algorithm narrowing/field-update type VC。** [ ] — Specs
    05.7-05.8/08.2/13.3/19.3/20.1; Core 42/46/48/52-53;
    `MT10-VC-PV/VC42`。
43. **Algorithm body-contract/return/assertion VC。** [~] — [限定 flat-state contract と assertion failure](../../task_contracts/ja/STEP5C14-ALGORITHM-SEMANTICS.md) は active。Specs
    20.4-20.5/20.13; Core 42-43/46/48/52-53; `MT10-VC-PV/VC43`。
44. **Call-precondition/concrete substitution VC。** [ ] — Specs
    20.4.1/20.8/20.13.1; Core 46/48/52-53; `MT10-VC-PV/VC44`。
45. **Conditional path-context VC integration。** [ ] — Specs 20.2.1/20.13.3;
    Core 43/48/52-53; `MT10-VC-PV/VC45`。
46. **Match context/explicit-exhaustiveness VC。** [ ] — Specs
    20.2.5/20.13.3; Core 45/50/52-53; `MT10-VC-PV/VC46`。
47. **While invariant/jump-context VC。** [~] — Specs
    20.2.2/20.5/20.13.3; Core 43/46/48/52-53; `MT10-VC-PV/VC47`。[限定 while 事後条件](./generator.md#限定-while-事後条件) は active。広範な loop/jump は未完。
48. **Range-loop VC。** [ ] — Specs 20.2.3/20.5/20.13.3; Core
    44/46/49/52-53; `MT10-VC-PV/VC48`。
49. **Collection-loop VC。** [ ] — Specs 20.2.4/20.5/20.13.3; Core
    44/46/49/52-53; `MT10-VC-PV/VC49`。
50. **Pick non-emptiness VC。** [~] — Specs 20.3/20.13.3; Core
    42/46/48/52-53; `MT10-VC-PV/VC50`。[限定 runtime Pick](./generator.md#限定-runtime-pick-事後条件) は active。広範な Pick は未完。
51. **Term-derived loop-measure VC。** [ ] — Specs 20.5/20.7/20.13.3; Core
    46/48-49/52-53; `MT10-VC-PV/VC51`。
52. **Recursive/mutual-recursion decrease VC。** [ ] — Specs
    20.7-20.8/20.13.4; Core 46/52-53; `MT10-VC-PV/VC52`。
53. **Terminating-body normal-return evidence admission。** [~] — Specs
    20.7.2/20.13.1; Core 46/52-53; `MT10-VC-PV/VC53`。[active な限定 direct-return unit](../../task_contracts/ja/ALGDEF-VC53-NORMAL-RETURN.md) が E1/E4 checking と request association を所有する。完全な E1/E2/E4 admission、authentic call/input producer と imported evidence は延期。VC 44 は partial body-call の継続 fact
    を所有するが、その仮定から E4 は証明しない。`PartialTermination` VC は作らない。
54. **Snapshot/claim theorem VC。** [~] — 限定 void-claim VC は active。Specs 20.6/20.13; Core 47/51-53;
    `MT10-VC-PV/VC54`。
55. **Ghost-isolation zero-VC integration。** [ ] — Specs
    20.1.3/20.3/20.13.5; Core 46/52-53; `MT10-VC-PV/VC55`。no-VC accounting と
    Core-53 rejection を検証し、`GhostErasureSafety` VC は作らない。
56. **Algorithm induction-hypothesis context。** [ ] — Specs 20.4.1/20.13.4;
    Core 46/52; `MT10-VC-PV/VC56`。契約:
    [ALGDEF-VC56-INDUCTION-HYPOTHESIS](../../task_contracts/ja/ALGDEF-VC56-INDUCTION-HYPOTHESIS.md)。
57. **Module-local promotion axioms as premises。** [ ] — Specs
    16.5.1/20.7.2/20.13.2; Core 54; VC 52; 限定的な proof status の前例に従う。
    契約: [ALGDEF-VC57-PROMOTION-FACTS](../../task_contracts/ja/ALGDEF-VC57-PROMOTION-FACTS.md)。
58. **Computation uniqueness obligation。** [ ] — Specs 20.2.4/20.3/20.9.2;
    Core 42/44/46; `MT10-VC-PV/VC58`。契約:
    [ALGDEF-VC58-COMPUTATION-UNIQUENESS](../../task_contracts/ja/ALGDEF-VC58-COMPUTATION-UNIQUENESS.md)。
59. **Imported promotion axioms as premises。** [ ] blocked-reserved — Specs
    12/16.5.1/20.13.2/23; VC 57; 持ち運べる受理状態の authority がないため block。契約:
    [ALGDEF-VC59-IMPORTED-PROMOTION-FACTS](../../task_contracts/ja/ALGDEF-VC59-IMPORTED-PROMOTION-FACTS.md)。

Tasks 32-59 は [source_vc_decomposition.md](./source_vc_decomposition.md) の exact
contract、禁止境界、real-source/corruption requirement を使用する。各 task は
1 nonempty logical task / 1 commit であり、shared empty infrastructure task は
認可しない。

61. **[実 Discharge 後の source registration](../../task_contracts/ja/VC-SOURCE-REGISTRATION-DISCHARGE-HANDOFF.md)。** [x] — 既定方針の完全一致 NeedsAtp のみ。ATP 射影・consumer は未完了。

62. **[Local evidence wire transport](../../task_contracts/ja/VC-LOCAL-EVIDENCE-WIRE.md).** [x] — Shared existing local framing; search and acceptance remain downstream.

63. **[Source direct-premise candidates](../../task_contracts/ja/VC-SOURCE-DIRECT-PREMISE-CANDIDATE.md).** [x] — 元 source の関連付けのみ。汎用 task 60 と受理は未完了。

64. **[Local evidence component hashes](../../task_contracts/ja/VC-LOCAL-EVIDENCE-COMPONENT-HASHES.md).** [x] — Raw component identities only; Proof/Artifact association and publication remain open.

65. **[Source registration canonical VC fingerprints](../../task_contracts/ja/VC-SOURCE-REGISTRATION-FINGERPRINTS.md).** [x]

66. **[Source registration canonical goal and context](../../task_contracts/ja/VC-SOURCE-REGISTRATION-GOAL-CONTEXT.md).** [x]

67. **[Source registration source-shape hashes](../../task_contracts/ja/VC-SOURCE-REGISTRATION-SOURCE-SHAPE.md).** [x]

68. **[Source registration candidate anchor hashes](../../task_contracts/ja/SOURCE-REGISTRATION-CANDIDATE-ANCHORS.md).** [x]

69. **[Source theorem local handoff](../../task_contracts/ja/VC-SOURCE-THEOREM-LOCAL-HANDOFF.md).** [x]

70. **[Source theorem canonical components](../../task_contracts/ja/VC-SOURCE-THEOREM-CANONICAL-COMPONENTS.md).** [x]

71. **[Source theorem candidate anchor hash](../../task_contracts/ja/SOURCE-THEOREM-ORIGINAL-IDENTITY.md).** [x]
72. **[Source theorem VC generation](../../task_contracts/ja/PROOF-SOURCE-THEOREM-REFLEXIVITY-CHECK.md).** [x]
73. **[Source algorithm return canonical components](../../task_contracts/ja/VC-SOURCE-ALGORITHM-RETURN-CANONICAL-COMPONENTS.md).** [x]
74. **[Source algorithm return local handoff](../../task_contracts/ja/VC-SOURCE-ALGORITHM-RETURN-LOCAL-HANDOFF.md).** [x]
75. **[Source algorithm return candidate anchor hash](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-RETURN-IDENTITY.md).** [x]
76. **[Source algorithm state local handoff](../../task_contracts/ja/VC-SOURCE-ALGORITHM-STATE-HANDOFF.md).** [x]
77. **[Source algorithm state canonical components](../../task_contracts/ja/VC-SOURCE-ALGORITHM-STATE-CANONICAL-COMPONENTS.md).** [x]
78. **[Original source state identity](../../task_contracts/ja/PROOF-SOURCE-ALGORITHM-STATE-IDENTITY.md).** [x]

79. **[Source theorem configured-discharge handoff](../../task_contracts/ja/VC-SOURCE-THEOREM-DISCHARGE-HANDOFF.md).** [x]

## 推奨検証

各タスクの後で実行する:

```text
cargo test -p mizar-vc
cargo clippy -p mizar-vc --all-targets -- -D warnings
```

core 境界やコーパスに触れるタスクでは追加で実行する:

```text
cargo test -p mizar-core
cargo test -p mizar-test
```

architecture-22 の reuse-identity 契約では、該当 crate が workspace に存在し、
task が実際に integration boundary に触れる場合に限り、anchor と proof metadata
の consumer も追加で実行する:

```text
cargo test -p mizar-cache
cargo test -p mizar-proof
```

どちらかの crate がまだ利用できない場合は、placeholder crate を追加せず、その
task の `external_dependency_gap` / `deferred` verification item として分類する。

テストが通ったらここでタスクにチェックを付ける。

## 備考

- `VcIr` は prover 非依存のまま: TPTP/SMT-LIB テキスト、抽象ヒントを超える
  バックエンドプロセス設定、証明書は持たない。
- phase 12 は VC を discharge したりポリシー状態を割り当てたりできるが、
  ATP 行きの VC を消したりコンテキストを弱めたりしてはならない。
  `mizar-atp` は `NeedsAtp` 状態の正準 `VcIr` のみを受け取る。
- premise 参照は ATP 翻訳がエンコーディングを選ぶまでシンボリックのまま。
- discharge の証拠は untrusted な生産物である: 信頼される受理はポリシーに
  従って `mizar-kernel`/`mizar-proof` で行われる。
- Kernel evidence handoff record は checking 用の formula/substitution evidence を
  package してよいが、`mizar-vc` は SAT solving を実行したり backend-specific
  proof method を encode したりしてはならない。

- [ ] [AST-CONTRACT](../../task_contracts/ja/AST-CONTRACT.md).

- [~] [MVM-READINESS-MAP](../../task_contracts/ja/MVM-READINESS-MAP.md) — [実ソースに基づく調査](./mvm_readiness.md)のレビュー完了。独立レビューと文書 lint は完了。MVM 実行は引き続きブロック中。
- [~] [MVM-R4-EXECUTOR-DESIGN](../../task_contracts/ja/MVM-R4-EXECUTOR-DESIGN.md) — [検証付き最小実行器の設計](./mvm_executor.md)草案済み。独立レビューと lint 待ち、実装はブロック中。
- [~] [MVM-R5-EXTENDED-EXECUTION-DESIGN](../../task_contracts/ja/MVM-R5-EXTENDED-EXECUTION-DESIGN.md) — [R5-A〜F 設計分割](./mvm_extended_execution.md)草案。独立レビューと文書 lint 待ち。R5 実装はブロック中。
- [ ] [ALG-MVM-EVALUATION](../../task_contracts/ja/ALG-MVM-EVALUATION.md).
- [~] [MVM-R6-ADMISSION-DESIGN](../../task_contracts/ja/MVM-R6-ADMISSION-DESIGN.md) — [閉包全体の決定性・受理の設計](./mvm_computation_admission.md)草案。独立レビュー・文書 lint 待ち。実装はブロック中。

## Premise ranking integration

- [ ] [ATPK-PREMISE-RANKING](../../task_contracts/ja/ATPK-PREMISE-RANKING.md): VC selection assembly after authentic fact/formula/budget producers.

## 性能改善の後続作業

- [性能改善ロードマップ](../../performance_optimization_roadmap.md): PERF-C04, PERF-B06 (dependency slices and VC indexes). 既存の producer と受理判定の責務境界を維持する。
- 宣言型推論の後続作業: PERF-D09 (local discharge / lightweight inference); PERF-D08 (consumer). A08 baseline and D08 review precede candidate implementation.
- 永続保存・項検索の後続作業: PERF-B08, PERF-C06 (consumer; VC identity and dependency ownership unchanged).

## Conditional definiens specification follow-up

- [ ] [DEF-OTHERWISE-REQUIRED](../../task_contracts/ja/DEF-OTHERWISE-REQUIRED.md) — 残余Guardと既存整合性・導入義務を消費。新規Coverageキーワード・利用時Coverageは導入しない。
