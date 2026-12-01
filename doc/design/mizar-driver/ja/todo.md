# mizar-driver TODO

> 正本は英語です。英語版: [../en/todo.md](../en/todo.md)。

## 状態の凡例

- [ ] 未着手
- [~] 進行中
- [x] 完了

## モジュール実装

モジュール仕様は段階的に追加する。各仕様は、それを引用する実装タスクより前に、
専用の仕様タスクが（英語と日本語を同じ変更で）執筆する。この crate は
[internal 07](../../internal/ja/07.crate_module_layout.md) の所有権マップに
従い、[internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
を精緻化する。

| モジュール | 仕様 | ソース | 状態 |
|---|---|---|---|
| request | `request.md`（task 2） | `src/request.rs` | [x] |
| registry | `registry.md`（task 4） | `src/registry.rs`; private helper は `src/registry/catalog.rs` | [x] |
| driver | `driver.md`（task 7） | `src/driver.rs`; private helper は `src/driver/{event_log,scheduler,watch}.rs`; unit test は `src/driver/tests.rs` | [x] |
| events | `events.md`（task 9） | `src/events.rs` | [x] |
| cli | `cli.md`（task 12） | `src/cli.rs`; private rendering helper は `src/cli/output.rs` | [x] |

private `src/frontend_adapter.rs` は実 `SourceLoad` publication を実装する。
[frontend_adapter.md](frontend_adapter.md) はその境界と、残る `Frontend`
external dependency gap を定義する。

`mizar-driver` はすべてのビルドモードの正面玄関である: CLI/watch/LSP の
リクエストを `BuildRequestDraft` へ map し、`mizar-build` の planner を
通じて phase 0 をブートストラップし、ソースと依存の snapshot を持つ
`BuildSession` を作成し、`PhaseService` trait の背後に phase サービス実装を
登録し、初期タスクグラフをスケジューラへ投入し、ビルドイベントを進捗
レポーターと LSP ブリッジへ公開する。phase の意味論、キャッシュ互換性の
決定、artifact のシリアライゼーション、エディタプロトコル変換は一切
所有しない — 部品を結線する薄い層に留まる。

依存順序: `request` → `registry` → `driver` → `events` → `cli` / watch
モード。

以下の各タスクは意図的に小さくしてある — 1 つのモジュール仕様、または
1 モジュールの 1 挙動スライス — 。これにより、crate の残りを抱え込まずに
1 タスクを単独で実装・テスト・コミットまで自律的に完遂できる。

## crate の前提条件

この crate は `mizar-session`、`mizar-build`（planner、タスクグラフ、
スケジューラ）、`mizar-ir`（出力ストレージと snapshot ハンドル）、
`mizar-diagnostics`（sink と集約）に依存し、バイナリレベルで登録される
phase サービスアダプターを通じて、着地し次第パイプライン crate
（最初は `mizar-frontend`）に依存する。最後に組み立てるサブシステムで
あり、`mizar-build` 第 B 波とともに開始する。internal:
[01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)。
仕様: [23.package_management_and_build_system.md](../../../spec/ja/23.package_management_and_build_system.md)。

`salsa` は最終的な driver / phase-service orchestration 層の必須 query engine
である。syntax と parser の crate は `salsa` に依存しない。この crate が、
phase service を包み、build scheduler と cache seam へ純粋な入力 / 出力を
公開する database / query 境界を所有する。

## 解決済みおよび保留中の決定

- **driver/build の分離: internal 00/01 により解決済み。** 計画と
  スケジューリングは `mizar-build` にあり、この crate はリクエストの
  ライフサイクル、サービスレジストリ、エントリポイントを所有する。
- **CLI の表面: task 12 で解決済み。** バイナリ名は `mizar`、実装済み batch
  entry point は `mizar build` である。将来の subcommand は実装前に `cli.md` に
  文書化する。
- **`cache_key` の純粋性: internal 01 により解決済み。**
  `PhaseService::cache_key` は入力識別、設定、schema version、依存
  ハッシュからの純粋な射影である。レジストリがこの契約を強制し、
  テストする。
- **salsa query 境界: task 4 で仕様化済み。初期 registry seam は task 5 で実装済み。**
  `salsa` は最終的な query / cache 層に必須である。`registry.md` は `PhaseService` の
  入力、出力、cancellation / versioning、cache-key intent を driver-owned salsa database
  へどう対応付けるかを定義し、phase crate には driver / query-engine への直接依存を
  持ち込まない。real cache lookup と real phase adapter は後続の owner seam work に残る。

## 順序付きタスク一覧

各タスクの後で `cargo test -p mizar-driver` を成功状態に保つこと
（[推奨検証](#推奨検証)を参照）。

### リクエストとサービス

1. **crate の足場と lint 方針のガード。** [x]
   - `mizar-session`、`mizar-build`、`mizar-ir`、`mizar-diagnostics` に
     依存する workspace メンバー `mizar-driver` を追加し、
     `mizar-frontend` のガードに倣った `tests/lint_policy.rs` を追加する。
   - テスト: lint 方針ガードが通る。workspace がビルドできる。
   - 依存: `mizar-build` task 10、`mizar-ir` task 8、
     `mizar-diagnostics` task 9。仕様: internal 01。
   - task D-001 で完了: workspace member、最小 crate manifest/library scaffold、
     driver lint-policy guard、driver scaffold のための diagnostics
     reverse-dependency guard 例外を追加した。request/session/registry/event/CLI/watch
     behavior や placeholder seam は導入していない。

2. **仕様: `request.md`。** [x]
   - リクエストの仕様を執筆する（英語と日本語、コードなし）:
     batch/watch/LSP の `BuildRequest` の形、`BuildSession` とその
     ソース/依存 snapshot、セッションのライフサイクル状態、置き換えられた
     watch/LSP セッションからの obsolete publication を拒否する、driver
     lane-current-session と request-generation snapshot guard の combined 境界。
   - 依存: 1。仕様: [internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
     「Build Session」。
   - task D-002 で完了: [request.md](request.md) は request origin、
     driver-owned currentness lane、session lifecycle state、`mizar-session` を通じた
     snapshot capture、superseded watch/LSP session の obsolete-publication
     suppression を combined publication guard で定義する。source implementation は
     追加していない。

3. **`BuildRequest` と `BuildSession`。** [x]
   - `mizar-session`/`mizar-ir` の識別を通じた snapshot 捕捉を備えた
     リクエストとセッションを実装する。置き換えられた watch/LSP
     セッションからの obsolete publication を拒否する lane-current-session と
     request-generation snapshot guard の combined 境界を含める。
   - テスト: セッションのラウンドトリップ。同一の workspace 状態が同一の
     snapshot id を生む。fresh request id が watch/LSP generation 間で driver lane
     を共有する。superseded session は lane-current session と同じ snapshot id を持つ
     場合も拒否される。
   - 依存: 2。仕様: `request.md`。
   - task D-003 で完了: `src/request.rs` は request draft、allocated pending
     request、captured session、lifecycle transition、driver lane-current-session
     tracking、publication decision を実装する。request tests は `mizar-session` を
     通じた snapshot capture、同一 canonical snapshot id と異なる allocator-issued
     id、same-snapshot supersession rejection、stale request-generation snapshot、
     stale lane update rejection、snapshot-creation failure context、suppressed
     publication decision、idempotent cancellation を cover する。LSP
     protocol conversion、scheduler semantics、artifact publication、cache/proof
     authority、phase semantics は追加していない。

4. **仕様: `registry.md`。** [x]
   - レジストリの仕様を執筆する（英語と日本語、コードなし）:
     `PhaseService` trait（`phase`、`cache_key`、`execute`）、
     `PhaseContext`/`PhaseResult`、phase 0-16 のサービス表、cache_key の
     純粋性契約。
   - 必須の `salsa` 統合境界を定義する: database の lifetime、input query、
     派生 phase-output query、cancellation / snapshot-version との相互作用、
     phase crate は `salsa` に直接依存せず純粋な service を公開するという規則。
   - 依存: 2。仕様: [internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
     「Phase Services」「Phase Service API」。
   - task D-004 で完了: [registry.md](registry.md) は deterministic phase-service
     registry、phase 0-16 service table、driver-owned salsa query boundary、
     cache-key purity contract、scheduler/cache seam handoff、diagnostics/artifact/LSP
     non-ownership rule を定義する。未準備の real phase adapter、artifact publication
     token、producer output、LSP bridge は fake adapter や provisional API ではなく
     classified gap として残す。

5. **phase サービスレジストリ。** [x]
   - 重複 phase の拒否と `cache_key` の純粋性テストハーネスを備えた
     phase サービスの登録と参照を実装する。
   - `registry.md` の salsa-backed な初期レジストリ seam を追加する。service は
     決定的 query adapter 経由で実行し、registry が database handle を所有し、
     すべての入力 / 出力は後続の実 phase service でも使う同じ query-compatible
     境界を通過しなければならない。
   - テスト: 登録のフィクスチャ。重複の拒否。test-only fixture service による
     `cache_key` 決定性ハーネス。real owner seam の欠落が synthetic output なしで
     classified gap として報告されること。driver-owned salsa/query boundary の
     positive guard。syntax/parser/phase owner crate が driver または salsa dependency を
     得ていないことを示す dependency scan。cache compatibility、proof acceptance、
     artifact publication-token、LSP payload、scheduler-readiness ownership を拒否する
     boundary guard。
   - 依存: 4。仕様: `registry.md`。
   - task D-005 で完了: `src/registry.rs` は deterministic phase-service
     registration、duplicate coverage rejection、phase 0-16 requirement table、
     missing-service gap reporting、`PhaseService` cache/execute adapter、
     driver-local salsa database/query observation boundary、focused registry/lint test を
     実装する。使う service は test-local fixture だけである。real semantic adapter、
     cache compatibility decision、proof acceptance、artifact publication token、LSP
     payload、scheduler readiness logic は導入していない。

6. **`SourceFrontend` サービスアダプター。** [x]
   - `mizar-frontend` の phase 1-3 を最初の実 `PhaseService` として包む
     （入力: 計画のスライス。出力: `mizar-ir` を通じて seal された
     frontend 出力）。
   - テスト: フィクスチャモジュール上のアダプターのラウンドトリップ。
     診断が sink へ流れる。
   - 依存: 5、`mizar-ir` task 8。仕様: `registry.md`、
     [mizar-frontend todo](../../mizar-frontend/ja/todo.md)。
   - task D-006 で source implementation ではなく分類済み
     `external_dependency_gap` として完了:
     [frontend_adapter.md](frontend_adapter.md) は、`mizar-frontend` には real
     in-memory `FrontendOutput` がある一方、必要な canonical `mizar-ir`
     producer payload、diagnostics-draft bridge、driver build-plan-to-source-request
     mapping がまだ real seam ではないことを記録する。fake adapter、synthetic IR
     payload、message-text keyed diagnostic bridge は追加していない。registry の
     `SourceFrontend` requirement は `external_dependency_gap` のままである。

### オーケストレーション

7. **仕様: `driver.md`。** [x]
   - driver の仕様を執筆する（英語と日本語、コードなし）:
     `CompilerDriver` API（`submit`、`cancel`、`events`）、phase 0 の
     ブートストラップ、タスクグラフの投入、artifact コミット境界への
     受け渡し。
   - 依存: 4。仕様: [internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
     「Driver API」「Control Flow」。
   - task D-007 で完了: [driver.md](driver.md) は `CompilerDriver` の
     submit / cancel / events 境界、`mizar-build` 経由の phase-0 bootstrap、
     task-graph と scheduler submission の ownership、対応済み supersession を
     `mizar-build::CancellationPolicy` 経由で扱う terminal cancellation behavior、
     diagnostics と artifact handoff 境界、missing phase service を synthetic scheduler output
     ではなく classified gap として残す規則を定義する。

8. **driver のコア。** [x]
   - `submit` を実装する: `mizar-build` planner による phase 0 ブート
      ストラップ、セッション作成、タスクグラフの展開と投入、現在の
      modeled scheduler seam の消費を行い、scheduler semantics は複製しない。
      real scheduler-driven service execution は D-007 の
      `external_dependency_gap` dispatch seam を待つ。
   - テスト: batch-oriented fixture workspace で session capture、
     `mizar-build` 経由の plan / index / graph 構築、real phase service 欠落の
     synthetic output なしの classified gap 報告、phase-0 scheduler submission の
     `mizar-build` authority との照合、descriptor が存在する non-phase-0 work が
     synthetic phase output を公開せず DRIVER-G-011 で block されることを検証する。
     real frontend-service fixture は D-006 の owner seam が存在した後にだけ要求される。
   - 依存: 3、5、6、7、`mizar-build` task 8。仕様: `driver.md`。
   - task D-008 で完了: `src/driver.rs` は `CompilerDriver` の session submission、
     `mizar-build` planner / module-index / task-graph API 経由の phase-0 bootstrap、
     modeled scheduler submission / result consumption、synthetic output なしの
     missing-phase-service blocking、scheduler submission 前の same-lane stale request
     suppression、最小の protocol-agnostic event stream handle、idempotent terminal
     cancellation state を実装する。public scheduler submission result は output-free な
     task-state / event / diagnostic summary だけを
     公開する。test-local な descriptor-only phase fixture は descriptor が存在しても
     non-phase-0 work が DRIVER-G-011 dispatch gap で block されることを証明し、cache key
     や execution が要求された場合は panic する。real scheduler-driven phase-service
     dispatch は DRIVER-G-011 `external_dependency_gap` のままである。task D-011 は
     snapshot-wide explicit / shutdown cancellation policy propagation を、`mizar-build` が
     その reason 用の driver-owned mutator を公開していないため `external_dependency_gap`
     として記録する。

9. **仕様: `events.md`。** [x]
   - イベントの仕様を執筆する（英語と日本語、コードなし）:
     `BuildEventStream`（進捗、phase 完了、診断準備完了、コミット）、
     決定的なイベント順序、CLI と LSP の消費規則。
   - 依存: 7。仕様: [internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
     「Build Events」。
   - task D-009 で完了: [events.md](events.md) は protocol-agnostic event boundary、
     freshness suppression、deterministic ordering key、diagnostics / artifact readiness
     limits、CLI / LSP consumer rules、D-010 の test requirement を定義する。意図的に
     `src/events.rs` implementation は追加せず、artifact / LSP / diagnostics authority は
     owner crate に残す。

10. **ビルドイベントストリーム。** [x]
    - ワーカーの完了順に依存しない決定的順序でのイベント公開を実装する。
    - テスト: 完了順をシャッフルしても同一のイベント列。イベントが有効な
      session / snapshot を参照する。stale session は current publication を suppress
      する。dispatch、phase-service、diagnostics、artifact の gap / non-authority guard を
      強制する。
    - 依存: 8、9。仕様: `events.md`。
   - task D-010 で完了: `src/events.rs` は protocol-agnostic な `BuildEventStream`、
     event identity / order key、deterministic sorting / replay、`DispatchGap`、
     `OwnerReadinessGap`、phase-service gap、owner readiness reference、stale-publication
     event carrier を定義する。event test は shuffled ordering、session / snapshot validity、
     stale suppression、gap / non-authority guard、cancelled phase readiness、diagnostics /
     LSP authority を持たない owner ref、replay、source authority guard を cover する。この
     module は CLI rendering、LSP conversion、diagnostic aggregation、artifact token、real
     phase dispatch を実装しない。

11. **キャンセルのフロー。** [x]
    - `cancel` を実装する: 対応済みの supersession を `mizar-build` cancellation
      policy へ伝播し、終端のセッション状態を報告する。置き換えられた watch セッションは
      クリーンにキャンセルされる。
    - テスト: ビルド途中のキャンセルが部分公開なしに終端状態へ達する。
      二重キャンセルの冪等性。
    - 依存: 8、`mizar-build` task 14。仕様: `driver.md`、
      [internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
      「Cancellation」。
   - task D-011 で完了: `CompilerDriver::cancel` は active session を terminal な
     `Cancelled` または `Superseded` outcome へ移し、terminal replay event を追加する。
     double-cancel は idempotent のまま。`mizar-build` へは real supersession policy だけを
     伝播し、snapshot-wide explicit / shutdown policy propagation は
     `external_dependency_gap` として記録する。

### エントリポイント

12. **仕様: `cli.md` と CLI 表面の決定。** [x]
    - 仕様第 23 章のビルドライフサイクルに対して CLI 表面の決定を解決
      する。CLI の仕様（バイナリ、サブコマンド、終了コード、
      `BuildEventStream` からの progress rendering、`mizar-diagnostics`
      経由の diagnostics rendering）を執筆する。
    - 依存: 7。仕様:
      [23.package_management_and_build_system.md](../../../spec/ja/23.package_management_and_build_system.md)。
    - task D-012 で完了: [cli.md](cli.md) は `mizar build`、batch request
      mapping、`BuildEventStream` からの progress rendering、`mizar-diagnostics` 経由の
      diagnostics rendering、stable exit code、unavailable owner seam の gap handling を
      定義する。source implementation は追加していない。

13. **CLI の batch エントリポイント。** [x]
    - batch サブコマンドを実装する: 引数を `BuildRequestDraft` へ構文解析し、
      driver を実行し、診断と進捗をレンダリングし、結果を終了コードへ
      写像する。
    - テスト: フィクスチャ workspace 上のエンドツーエンド CLI 実行。
      安定した終了コード。golden ファイル出力または inline golden output assertion。
    - 依存: 10、12。仕様: `cli.md`。
    - task D-013 で完了: `src/cli.rs` は `mizar build` の library-level batch
      entry point、argument parsing、owner-provided snapshot input 上の request-draft
      creation、`CompilerDriver::submit` execution、`BuildEventStream` からの
      protocol-agnostic な human / JSON progress rendering、stable exit-code mapping を
      実装した。planning / lockfile diagnostics は real `mizar-diagnostics` record が
      利用可能になるまで diagnostics owner bridge gap として明示的に報告する。missing
      phase service と dispatch gap は `UnavailableOwner` で exit する。artifact
      publication token、committed output path、LSP payload、cache compatibility
      decision、proof acceptance、fake producer output は導入していない。
      D-013 の library entry point は unresolved manifest-path selection、
      non-matching package / module target、source-layout / snapshot mismatch を
      driver submission 前に `external_dependency_gap` として拒否し、captured request
      snapshot の外側の work について current build を claim しない。

14. **watch モード。** [x]
    - owner-provided changed path と snapshot input の上に watch-facing
      orchestration helper を実装する: `CompilerDriver::submit` 経由の incremental
      resubmission、superseded-session cancellation、stale replay suppression、
      owner seam が供給された場合の real `mizar-ir::PhaseOutputPublisher` snapshot
      replacement。
    - OS file watching、debounce / coalescing、source loading、file-to-module
      discovery、LSP protocol conversion、fake watcher API、provisional producer /
      artifact token は実装しない。missing file-watcher / LSP / publisher seam は
      分類済み gap とする。
    - テスト: owner-provided snapshot input 上の change → rebuild fixture。
      already-terminal session を含む stale session は supersession 後に current
      publication を replay しない。real publisher replacement が呼ばれる。
      same-snapshot replacement は no-op。missing publisher は classified gap。
      non-watch request を reject する。source guard は watcher / LSP / artifact /
      proof / cache authority が driver に入ることを防ぐ。
    - 依存: 11、13、`mizar-ir` task 13。仕様:
      [internal 01](../../internal/ja/01.compiler_driver_and_pipeline_scheduler.md)
      「Watch and LSP Build」、`driver.md`、
      [mizar-ir crate exit report](../../mizar-ir/ja/crate_exit_report.md) の snapshot
      replacement。
    - task D-014 で完了: `CompilerDriver::submit_watch_change` は
      owner-provided changed path と snapshot input 上の watch-origin draft を受け取り、
      lane-current previous watch session を導出 / 検証し、
      `CompilerDriver::submit` 経由で再投入し、stale previous replay を suppressed
      `Superseded` へ mutate し、供給された場合だけ real
      `mizar-ir::PhaseOutputPublisher` replacement seam を消費する。missing
      file-watcher / LSP / publisher owner seam は分類済み gap のまま。fake watcher、
      source loader、LSP payload、artifact token、cache / proof decision、producer
      output は導入していない。

15. **意味論 phase のサービスアダプター。** [x] — パイプライン crate が
    律速。
    - `ModuleResolver`、`SemanticChecker`、`Elaborator`、`VcService`、
      `AtpService`、`KernelService`、`ArtifactService`、
      `DocExtractionService` のアダプターを、各 crate のサービス向け表面が
      着地し次第、1 変更につき 1 アダプターで登録する。この task stream では、
      現時点で利用可能な owner-provided adapter がすべて登録・テスト済み、または
      利用不可として分類済みになった時点でチェックを付ける。将来の real adapter
      着地は adapter ごとに 1 task を要求する。
    - アダプターごとのテスト: driver を通したフィクスチャ実行。診断と
      出力がエンドツーエンドで流れる。
    - 依存: 8。各 crate の統合タスクと対になる。仕様: `registry.md`。
    - task D-015 は source adapter implementation ではなく readiness / classification
      task として完了した: [registry.md](registry.md) は、real adapter に必要な
      driver-callable service input、canonical `mizar-ir` producer output、
      `mizar-diagnostics` bridge、proof / cache / artifact / LSP authority 境界を
      すべて公開している semantic / proof / artifact / doc owner が現時点で存在しないことを
      記録する。`ModuleResolver`、`SemanticChecker`、`Elaborator`、
      `VcService`、`AtpService`、`KernelService`、`ArtifactService` は
      `external_dependency_gap` のまま。`DocExtractionService` は `deferred` のまま。
      欠落している `mizar-artifact` closeout report は report-only
      `repo_metadata_conflict` のまま。既存の registry tests が missing-service gap
      reporting と boundary guard を cover する。fake adapter、placeholder producer
      output、provisional publication token、proof / cache authority movement、LSP bridge は
      導入していない。

### 強化と横断フォローアップ

16. **エンドツーエンド決定性スイート。** [x]
    - 同一の workspace が、ワーカー数と実行をまたいで同一のイベント
      ストリーム、診断、終了コードを生むことのプロパティ的検証。cache /
      scheduler seam が接続された後は、driver-owned query boundary を通る
      clean versus incremental と cache hit/miss timing の architecture-22
      equivalence case も含める。stale または obsolete snapshot の出力は、
      current diagnostics や artifact として公開される前に拒否する。
    - 依存: 13、14、`mizar-build` task 24。仕様:
      [20.test_strategy.md](../../architecture/ja/20.test_strategy.md),
      [22.incremental_verification_contract.md](../../architecture/ja/22.incremental_verification_contract.md)。
    - task D-016 で完了: `tests/determinism.rs` は、同一の phase-zero
      workspace について、繰り返し実行、worker count、scheduler completion order をまたいで
      driver-owned public projection が一致することを比較する。成功 build、
      manifest diagnostics owner gap、利用不可な phase-service owner gap について、
      CLI の human / JSON output と exit code が byte-stable であることも確認する。
      multi-task source / module work については、real phase dispatch が owner gap だった
      pre-task-27 の historical deterministic blocking behavior を記録する。superseded
      watch replay は、`diagnostics_ready` や `artifact_boundary` event を出さず、
      suppressed publication として決定的に replay されることを検証する。この suite は
      semantic / proof adapter、cache compatibility decision、artifact publication token、
      LSP protocol bridge を発明しない。real cache hit、producer output、artifact commit、
      proof reuse、multi-task driver phase dispatch を含む full clean / incremental /
      parallel equivalence は、それらの owner seam が存在するまで deferred のまま。

17. **公開 enum の前方互換性ポリシー。** [x]
    - 各公開 enum に `mizar-frontend` task 25 の手続きを適用する。
    - 依存: 13。仕様: 全モジュール仕様。
    - task D-017 で完了: `request`、`registry`、`driver`、`events`、`cli` の
      現在の public enum はすべて、owning module spec で downstream-facing な
      `#[non_exhaustive]` boundary type として分類し、exhaustive exception はないと
      記録した。既存の enum declaration はすでにその policy を満たしていたため、
      変更ではなく監査した。変更した source は、完了済み policy を表す lint-policy
      guard の文言だけである。frontend task-25 procedure の source/spec correspondence
      table 部分は、driver-wide source/spec correspondence audit である task 18 に残す。
      runtime behavior は変更していない。

18. **ソース/仕様対応監査。** [x]
    - モジュール仕様の全公開 API と約束された挙動を実装とテストへ
      トレースし、ギャップをフォローアップタスクとして記録する。
    - 依存: 17。仕様: 全モジュール仕様と本 TODO。
    - task D-018 で完了: [source_spec_correspondence.md](source_spec_correspondence.md) は
      実装済みの `request`、`registry`、`driver`、`events`、`cli` の public API と
      promised behavior を source / tests へ trace する。新しい未解決の blocking、high、
      medium source/spec drift は見つからなかった。既存の `external_dependency_gap`、
      `deferred`、report-only `repo_metadata_conflict` は、この監査で source change にせず、
      分類済み follow-up のまま残す。

19. **二言語ドキュメント同期監査。** [x]
    - `doc/design/mizar-driver/en/` の各英語正本と日本語版を比較し、
      内容を同期する。
    - 依存: 18。仕様: リポジトリのドキュメント方針。
    - task D-019 で完了: [bilingual_documentation_sync.md](bilingual_documentation_sync.md) は
      driver design corpus が crate plan、TODO、module spec、adapter readiness、
      source/spec correspondence、新規 sync audit 自体を含め、`en/` と `ja/` で
      1 対 1 に paired であることを記録する。未解決の blocking/high EN/JA
      documentation drift は見つからなかった。既存の `external_dependency_gap`、
      `deferred`、report-only `repo_metadata_conflict` record は変更せず同期済みのまま。

20. **architecture-22 フォローアップ監査。** [x]
    - task 16 の driver query-boundary、stale-output rejection、diagnostics、
      artifact-publication 契約について、ソース/仕様対応監査と二言語
      ドキュメント同期監査を再実行する。残る architecture-22 gap を
      フォローアップタスクとして記録する。
    - 依存: 16、19。仕様: 全モジュール仕様、本 TODO、リポジトリの
      ドキュメント方針。
    - task D-020 で完了: [architecture_22_follow_up_audit.md](architecture_22_follow_up_audit.md)
      は、実装済み driver seam に未解決の blocking/high architecture-22 drift がないことを
      記録する。query boundary、stale-output suppression、diagnostics owner-gap handling、
      artifact-boundary non-ownership、worker-count determinism は既存 test と doc で
      cover される。full real clean / incremental / parallel equivalence、
      scheduler-selected phase dispatch、LSP bridge、semantic/proof/artifact adapter は
      `deferred` または `external_dependency_gap` のままである。

21. **module 境界リファクタリング gate。** [x]
    - crate を下流 consumer 向けに完了扱いにする前に、source layout を監査し、
      oversized file、混在した責務、module table と module spec 境界に沿って
      分割すべき private helper を洗い出す。review bottleneck になった実装
      ファイルは、公開 API、診断、決定的 rendering、artifact-facing schema、
      consumer-visible behavior を変えずに private module へ分割する。
    - 分割後は必要に応じて本 module table / source path を更新し、移動した
      API について source/spec 対応監査と二言語ドキュメント同期監査の範囲を
      再実行する。挙動 cleanup や API 公開を移動と混ぜない。それらは独立した
      spec task を要求する。
    - 依存: 20。仕様: 本 TODO、
      [internal 07](../../internal/ja/07.crate_module_layout.md)、全モジュール仕様。
    - task D-021 で完了: [module_boundary_refactor_gate.md](module_boundary_refactor_gate.md) は
      source-layout audit と private helper split を記録する。`cli` output rendering は
      `src/cli/output.rs`、driver event construction、scheduler helper、watch helper、
      unit test は private な `src/driver/` child、registry phase catalog / hash helper は
      `src/registry/catalog.rs` へ移動した。public module、public API、deterministic
      rendering、diagnostics/artifact-facing schema、owner boundary は変更していない。

22. **crate exit report と quality review。** [x]
    - hard-gate evidence、task commit hash、quality score、分類済み residual gap、
      final verification、next-phase handoff で autonomous task stream を close する。
    - 依存: 21。仕様: autonomous crate protocol と本 TODO。
    - task D-022 で完了: [crate_exit_report.md](crate_exit_report.md) は task commit
      list、milestone scope、included/excluded item、最終 driver ownership shape、
      hard-gate status、score cap、score breakdown、verification、94/100 quality score、
      human review surface、test expectation summary、残る分類済み gap、next-phase handoff を
      記録する。この report はすべての non-owner boundary を保ち、real adapter、
      artifact publication、LSP bridge、cache/proof authority を claim しない。
23. **`mizar lsp` stdio entry point。** [ ]
    - stdio で mizar-lsp サーバーを起動する。契約: [EDITOR-LSP-ENTRY](../../task_contracts/ja/EDITOR-LSP-ENTRY.md)。
24. **Toolchain manager。** [ ]
    - `mizar` と ATP のインストールとバージョン固定。契約: [DIST-TOOLCHAIN-MANAGER](../../task_contracts/ja/DIST-TOOLCHAIN-MANAGER.md)。
25. **Installers for other editors。** [ ]
    - 契約: [DIST-INSTALLERS](../../task_contracts/ja/DIST-INSTALLERS.md)。
26. **Playground のサーバーセッション (mizar-lsp と共同)。** [ ]
    - 契約: [WEB-PLAYGROUND](../../task_contracts/ja/WEB-PLAYGROUND.md)。

27. **Native 捕捉入力の publication routing。** [x]
    - [DRIVER-NATIVE-SOURCE-DISPATCH](../../task_contracts/ja/DRIVER-NATIVE-SOURCE-DISPATCH.md) が実 Native 取得・束縛・条件付き publication routing を担当。前提 IR21 は実装済み。

28. **実行ファイル stdio lifecycle CLI の前提 (LSP31 と共同)。** [x]
    - [EDITOR-LSP-STDIO-LIFECYCLE](../../task_contracts/ja/EDITOR-LSP-STDIO-LIFECYCLE.md)。完全な task23 は current-build 診断待ち。

### 監査レビュー注記(2026-07-06)

2026 年 7 月の意味論・kernel 健全性・テンプレートエンコーディング監査
([mizar-checker semantic_spec_audit.md](../../mizar-checker/en/semantic_spec_audit.md)、
[mizar-kernel soundness_argument.md](../../mizar-kernel/en/soundness_argument.md)、
[mizar-core template_encoding_audit.md](../../mizar-core/en/template_encoding_audit.md))
を本 crate のスコープに対してレビューした。crate 所有のタスクは生じない:
本 crate は意味論・証明の authority を持たず、全監査所見は各 TODO と
トップレベル roadmap に記録された checker/kernel/vc/core/atp/proof/cache/
artifact/test のフォローアップタスクが所有する。本 crate の統合順序は不変
であり、対となるタスクが到着したら owning producer を通じて訂正済み契約を
消費すること。

29. **[実取得済み source storage の照合](../../task_contracts/ja/SOURCE-CURRENT-STORAGE-BINDING.md).** [x]

30. **[Native Disk SourceLoad cache request の準備](../../task_contracts/ja/DRIVER-NATIVE-DISK-CACHE-REQUEST.md).** [x]

31. **[束縛 native Disk SourceLoad record encoding](../../task_contracts/ja/DRIVER-NATIVE-DISK-CACHE-ENCODE.md).** [x]

32. **[Current native Disk lookup と typed 再構成](../../task_contracts/ja/DRIVER-NATIVE-DISK-CACHE-REHYDRATE.md).** [x]

33. **[明示的 native lock content 対応](../../task_contracts/ja/DRIVER-NATIVE-LOCK-CONTENT-BINDING.md).** [x] — Caller-only content comparison; full context/runtime remain open.

34. **[Explicit native configuration content association](../../task_contracts/ja/DRIVER-NATIVE-CONFIG-CONTENT-BINDING.md).** [x] — Package-content comparison only; full context/runtime remain open.

35. **[Current native Disk 診断 index](../../task_contracts/ja/DRIVER-CURRENT-DISK-DIAGNOSTIC-INDEX.md).** [x]

36. **[Current native Disk/OpenBuffer diagnostic index](../../task_contracts/ja/DRIVER-CURRENT-NATIVE-DIAGNOSTIC-INDEX.md).** [x]

37. **[Read-only original native capture consumer handoff](../../task_contracts/ja/LSP-NATIVE-FRONTEND-DIAGNOSTIC-NOTIFICATIONS.md).** [x]

38. **[Explicit native Disk cached SourceLoad scheduling](../../task_contracts/ja/DRIVER-NATIVE-DISK-CACHE-SCHEDULE.md).** [x]

39. **[native leaf Frontend record 符号化](../../task_contracts/ja/DRIVER-NATIVE-LEAF-FRONTEND-CACHE-ENCODE.md).** [x]

40. **[package 設定に従う native cache scheduling](../../task_contracts/ja/DRIVER-NATIVE-PACKAGE-CACHE-SCHEDULE.md).** [x]

41. **[明示的な native SourceLoad 保存](../../task_contracts/ja/DRIVER-NATIVE-SOURCE-CACHE-PERSISTENCE.md).** [x]

42. **[同一 capture の retained native Frontend lookup](../../task_contracts/ja/DRIVER-RETAINED-NATIVE-FRONTEND-CACHE-LOOKUP.md).** [x]

43. **[Opt-in native leaf Frontend persistence](../../task_contracts/ja/DRIVER-NATIVE-FRONTEND-CACHE-PERSISTENCE.md).** [x]

44. **[Captured original public theorem formula text](../../task_contracts/ja/DRIVER-NATIVE-PUBLIC-THEOREM-TEXT.md).** [x]

45. **[Captured native theorem module candidates](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-MODULE-CANDIDATES.md).** [x]

46. **[Native Frontend resolver binding](../../task_contracts/ja/DRIVER-NATIVE-FRONTEND-RESOLVER-BINDING.md).** [x]

47. **[保持済みnative Frontend cacheの明示スケジュール連携](../../task_contracts/ja/DRIVER-RETAINED-NATIVE-FRONTEND-CACHE-SCHEDULE.md).** [x]

48. **[Import-discovered native diagnostic index](../../task_contracts/ja/DRIVER-IMPORT-DISCOVERED-NATIVE-DIAGNOSTIC-INDEX.md).** [x]

49. **[Native theorem module publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-MODULE-PUBLICATION.md).** [x]
50. **[Native theorem summary candidate](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-MODULE-SUMMARY-CANDIDATE.md).** [x]

51. **[Native theorem metadata caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-METADATA-CALLER.md).** [x]
52. **[Native theorem Core caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CORE-CALLER.md).** [x]
53. **[Native theorem Core storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CORE-STORAGE-REPLAY.md).** [x]
54. **[Native theorem Core semantic payload](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CORE-SEMANTIC-PAYLOAD.md).** [x]
55. **[Native theorem Core publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CORE-PUBLICATION.md).** [x]
56. **[Native theorem VC caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-VC-CALLER.md).** [x]
57. **[Native theorem VC storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-VC-STORAGE-REPLAY.md).** [x]
58. **[Native theorem VC publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-VC-PUBLICATION.md).** [x]

59. **[Native algorithm Core caller](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-CORE-CALLER.md).** [x]
60. **[Native algorithm Core storage replay](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-CORE-STORAGE-REPLAY.md).** [x]
61. **[Native algorithm Core publication](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-CORE-PUBLICATION.md).** [x]
62. **[Native algorithm VC caller](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-VC-CALLER.md).** [x]
63. **[Native algorithm VC storage replay](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-VC-STORAGE-REPLAY.md).** [x]
64. **[Native algorithm VC publication](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-VC-PUBLICATION.md).** [x]
65. **[Scheduled source theorem module resolver](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-MODULE-RESOLVE.md).** [x]
66. **[Native theorem summary publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-SUMMARY-PUBLICATION.md).** [x]
67. **[Scheduled source theorem signature collection](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-SIGNATURE-COLLECTION.md).** [x]

68. **[Native theorem TypedAst storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-TYPED-AST-STORAGE-REPLAY.md).** [x]

69. **[Native theorem TypedAst signature caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-TYPED-AST-SIGNATURE-CALLER.md).** [x]

70. **[Native theorem TypedAst publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-TYPED-AST-PUBLICATION.md).** [x]

71. **[Scheduled source theorem type checking](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-TYPE-CHECKING.md).** [x]

72. **[Native theorem registration closure storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-REGISTRATION-CLOSURE-STORAGE-REPLAY.md).** [x]

73. **[Native theorem registration closure Type caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-REGISTRATION-CLOSURE-TYPE-CALLER.md).** [x]

74. **[Native theorem registration closure publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-REGISTRATION-CLOSURE-PUBLICATION.md).** [x]

75. **[Scheduled theorem registration resolution](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-REGISTRATION-RESOLUTION.md).** [x]

76. **[Native theorem metadata storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-METADATA-STORAGE-REPLAY.md).** [x]

77. **[Native theorem metadata Type Registration caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-METADATA-TYPE-REGISTRATION-CALLER.md).** [x]

78. **[Native theorem metadata publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-METADATA-PUBLICATION.md).** [x]

79. **[Scheduled theorem overload resolution](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-OVERLOAD-RESOLUTION.md).** [x]

80. **[Native theorem Core metadata caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CORE-METADATA-CALLER.md).** [x]

81. **[Native theorem Core metadata publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CORE-METADATA-PUBLICATION.md).** [x]

82. **[Scheduled theorem elaboration](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-ELABORATION.md).** [x]

83. **[Native theorem preparation Core caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-PREPARATION-CORE-CALLER.md).** [x]

84. **[Native theorem preparation storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-PREPARATION-STORAGE-REPLAY.md).** [x]

85. **[Native theorem preparation publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-PREPARATION-PUBLICATION.md).** [x]

86. **[Scheduled theorem algorithm preparation](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-ALGORITHM-PREPARATION.md).** [x]

87. **[Native theorem VC Core Preparation caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-VC-CORE-PREPARATION-CALLER.md).** [x]

88. **[Native theorem VC Core Preparation publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-VC-CORE-PREPARATION-PUBLICATION.md).** [x]

89. **[Scheduled theorem VC generation](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-VC-GENERATION.md).** [x]

90. **[Native theorem Kernel handoff Core VC caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-KERNEL-HANDOFF-CORE-VC-CALLER.md).** [x]

91. **[Native theorem reflexivity Core VC caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-REFLEXIVITY-CORE-VC-CALLER.md).** [x]

92. **[Native theorem discharge Core VC caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-DISCHARGE-CORE-VC-CALLER.md).** [x]

93. **[Native theorem discharge storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-DISCHARGE-STORAGE.md).** [x]

94. **[Native theorem discharge publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-DISCHARGE-PUBLICATION.md).** [x]

95. **[Scheduled theorem VC discharge](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-VC-DISCHARGE.md).** [x]

96. **[Native theorem candidate Core VC Discharge caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-CORE-VC-DISCHARGE-CALLER.md).** [x]

97. **[Native theorem candidate storage replay](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-STORAGE.md).** [x]

98. **[Native theorem candidate publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-PUBLICATION.md).** [x]

99. **[Scheduled theorem ATP solve and same-gate extension](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-ATP-SOLVE.md).** [x]

100. **[Native theorem candidate check four-parent caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-CHECK.md).** [x]

101. **[Context-bound theorem candidate check storage](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-CHECK-STORAGE.md).** [x]

102. **[Native theorem candidate check data publication](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-CHECK-PUBLICATION.md).** [x]

103. **[Scheduled backend-free theorem candidate check and same-gate extension](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-CANDIDATE-CHECK.md).** [x]

104. **[Native theorem candidate selection four-parent caller](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-CANDIDATE-SELECTION.md).** [x]

105. **[Registered theorem candidate witness file data](../../task_contracts/ja/DRIVER-THEOREM-CANDIDATE-WITNESS-DATA.md).** [x]

106. **[Source-owned unpublished theorem module draft](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-DRAFT.md).** [x]

107. **[Unpublished source theorem main-file transport](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-MAIN.md).** [x]

108. **[Source artifact written-type rows](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-WRITTEN-TYPES.md).** [x]

109. **[Statement-bearing normal Artifact and real source consumer](../../task_contracts/ja/ARTIFACT-SOURCE-THEOREM-STATEMENTS.md).** [x]

110. **[Source artifact outer universal expression](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-QUANTIFIED-EXPRESSION.md).** [x]

111. **[Source terminal-point thesis metadata](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-TERMINAL-THESIS.md).** [x]

112. **[Private theorem artifact metadata](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-PRIVATE.md).** [x]

113. **[Source module manifest transaction](../../task_contracts/ja/DRIVER-NATIVE-THEOREM-ARTIFACT-MANIFEST.md).** [x]

114. **[Native algorithm summary candidate](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-MODULE-SUMMARY-CANDIDATE.md).** [x]

115. **[Native algorithm summary Frontend caller](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-SUMMARY-FRONTEND-CALLER.md).** [x]

116. **[Native algorithm summary publication](../../task_contracts/ja/DRIVER-NATIVE-ALGORITHM-SUMMARY-PUBLICATION.md).** [x]

117. **[コミット済みsource theorem witnessの引き継ぎ](../../task_contracts/ja/DRIVER-SOURCE-THEOREM-WITNESS-CARRY.md).** [x]

118. **[コミット済みtheorem Artifact IR data](../../task_contracts/ja/DRIVER-COMMITTED-THEOREM-ARTIFACT-IR.md).** [x]

119. **[登録済みsource theorem ArtifactCommit](../../task_contracts/ja/DRIVER-SCHEDULED-THEOREM-ARTIFACT-COMMIT.md).** [x]

120. **[実ArtifactBoundaryコミット連携](../../task_contracts/ja/DRIVER-ARTIFACT-BOUNDARY-COMMIT-HANDOFF.md).** [x]

## 推奨検証

各タスクの後で実行する:

```text
cargo test -p mizar-driver
cargo clippy -p mizar-driver --all-targets -- -D warnings
```

オーケストレーションのタスクでは追加で実行する:

```text
cargo test -p mizar-build
cargo test -p mizar-ir
cargo test -p mizar-frontend
```

テストが通ったらここでタスクにチェックを付ける。

## 備考

- driver が所有するのは結線であって意味論ではない: 型検査、オーバー
  ロード解決、VC 生成、証明の受理、キャッシュ互換性の決定、artifact の
  シリアライゼーション、LSP 範囲変換は行わない。
- `PhaseService::cache_key` は純粋な射影に留まらなければならない。
  レジストリの純粋性ハーネスが強制点である。
- `salsa` は driver / registry 層で導入し、syntax、parser、semantic phase
  crate には入れない。phase adapter が純粋で query-compatible な境界を提供する。
- 古い snapshot 由来の診断を現在のものとして公開しない。artifact の
  コミットは決して完了順では行われない。
- LSP のエントリポイントは `mizar-lsp` を通じて同じ driver API を再利用
  する。この crate はプロトコル非依存に留まる。

## 性能改善の後続作業

- [性能改善ロードマップ](../../performance_optimization_roadmap.md): PERF-B01, PERF-C03. 契約レビューと依存条件成立後に着手。
- 宣言型推論の後続作業: PERF-D08/D10/D12 (consumer; routing integration and C03 reuse). A08 baseline and D08 review precede candidate implementation.
- 永続保存・項検索の後続作業: PERF-B07, PERF-E03, PERF-C06 (consumer; B01/C03 retain integration).

- [STEP6-COMPAT](../../task_contracts/ja/STEP6-COMPAT.md): current source/snapshot/configuration input producer for PERF-C03.

- [PERF-C03](../../task_contracts/ja/PERF-C03.md): current module and VC reuse.
