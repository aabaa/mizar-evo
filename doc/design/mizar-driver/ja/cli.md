# mizar-driver CLI Surface

> 正本は英語です。英語版: [../en/cli.md](../en/cli.md)。

状態: task D-012 で仕様化。source implementation は task D-013 で完了。

## 目的

`cli` module は `mizar-driver` の batch command-line entry point である。
command-line option と package / workspace file を protocol-agnostic な driver
request へ変換し、progress には driver event stream を購読し、diagnostics は
`mizar-diagnostics` 経由で render し、terminal driver outcome を stable process exit code
へ map する。

CLI は user interface である。manifest syntax、dependency resolution、phase semantics、
type checking、proof acceptance、cache compatibility、artifact serialization、artifact
publication token、LSP protocol conversion は所有しない。

## 公開 enum の互換性

この module の public enum はすべて downstream-facing な CLI boundary type であり、
`#[non_exhaustive]` を付ける。D-017 では以下について exhaustive exception を記録しない:

- `CliCommand`;
- `CliBuildProfile`;
- `CliMessageFormat`;
- `CliExitCode`。

Downstream crate はこれらの enum を match するとき wildcard arm を持たなければならない。
将来の command、profile、message format、exit code は、manifest semantics、diagnostics
identity、artifact output authority、LSP protocol conversion を CLI に移さずに追加できる。

引用編集の実装では、computed step と検証済み executable/dependency、input/result、trust/replay provenance を保持する。算法名だけの citation へ置換せず、kernel witness/used_axioms を捏造しない (§23.5.2)。

## Source documentation

Mizar 2026 パッケージを持つ Cargo ルートを対象に `mizar doc [--workspace PATH] [--locked] [--offline]` を実行する。他の Mizar パッケージはルート配下にあり、ロック済みの Cargo 依存グラフでルートから到達できる 2026 のローカルパッケージに限る。同じスナップショットにファイルを取り込み、ルートの描画前にインポート元のソースハッシュを照合する。常にロック済み・オフラインで処理する。両実行ファイルが同じディレクトリにあれば `cargo mizar doc --locked --offline` で現在のルートを選べる。

Driver はディスクのスナップショットを取得し、要求ごとのレジストリで[ソース索引](../../mizar-doc/ja/render.md#source-declaration-index)を生成する。一時出力後に Cargo の構成、全ソースの元のバイト列、[出力先](../../mizar-build/ja/planner.md#cargo-パッケージの識別)、解決済みインターフェースを再確認する。一時ディレクトリの名前を変更してサイトを設置する。ビルド専用のバッチ API は Doc を提供しない。

成功したら、表示されたパスの `index.html` を開く。出力先が既に存在すると表示された場合（終了コード 1）は、表示されたパスの内容を確認し、自分で退避してから再実行する。コマンドは既存の出力先を変更しない。その他の生成エラー（終了コード 1）では、古いサイトが残っていても、表示されたエラーの原因を修正する。引数エラーは 2 で終了する。

## Cargo による段階的ビルドの試作

Cargo ワークスペースのルートで `cargo mizar check`（`verify`）、`diagnostics`、
`build` を実行する。全 Mizar メンバーを Build のキー順に選ぶ（`--workspace` も同じ）。
`--package NAME` は名前が完全一致する 1 件を選ぶ。`--locked` と `--offline` は
各 1 回指定でき、省略しても両方を適用する。パッケージとロックの根拠は Cargo
のみ。2026 年版を対象とし、既存の dev 最低要件を適用する。単一ファイルは
直下のモジュールに限る。候補を一括取得し、実際の import に従って外部の依存元を選び、
各入力のハッシュを照合する。実行対象と定理には一つの閉包を要求し、独立した定義群は個別に検査する。
全グラフを保持して鮮度を確認し、循環を拒否する。diagnostics も同じ検査を行う。最初の失敗を、判明した
パッケージ、ソース、担当処理の理由とともに標準エラーへ出す。`--message-format json`
では標準出力にコマンドの状態として出し、診断コードや範囲は生成しない。
使い方の誤りと再入は終了値 2、失敗は 1、現在の入力での成功は 0 とする。

`--workspace` 指定時もワークスペースのルートで実行する。Cargo の
`default-members` は Mizar の選択範囲を制限しない。成功時の人間向け表示では
選択方法と対象パッケージの名前・バージョンを標準エラーに出す。`watch` の
入力が安定した時点の結果、`fmt --check`、`clean` も同様。証明の判定は
シーケントの要約で別に示す。

人間向けの `cargo mizar build` では、ワークスペースの入力、選択したパッケージ、
ソースと import、検証中の命題のどこを確認すべきかを `note:` で補足できる。
失敗した処理に応じて案内を選び、結果が古くなれば案内も破棄する。
ステージング時の定義検査では、モジュール名やパッケージ名を付ける前の戻り値が
厳密に `kernel.theorem.unproved` の場合に限り、命題について案内する。
エラー文から原因を推測したり、ロックや証明ポリシーの変更を勧めたりしない。
ワークスペースの読み込みに失敗した場合は、エラーと該当する補足の後に、
ルートでの実行を一度だけ案内する。読み込み後はこの案内を出さない。

`cargo mizar --help` でコマンド一覧を表示する。分析・編集ツールはそれぞれ
単独の `--help` と [§§23.9–12](../../../spec/en/23.package_management_and_build_system.md#239-citation-refinement)
のオプションを受け付ける。保留中の `--rdeps`、重複指定、選択範囲や編集モードの
競合、不正な値を拒否する。制限時間と試行回数には正の整数を指定する。
編集コマンドは引き続きワークスペースを読む前に終了値 3 を返す。分析用の
3 コマンドもロックがなければ同様に拒否する。ロック済みパッケージのルートで
実行し、必須入力が不完全なら終了値 1 とする。結果は標準出力に出し、`--json`
ではスキーマ版付きの 1 レコードとする。クライアントのビルドや証明探索は行わない。

`deps` と `deps-check` は選択したソースとその解決済み依存閉包を使う。
正規の import と再公開の辺、パス順で選んだ最短の違反経路、閉包内で各モジュールに
到達する異なるモジュール数を示す。グラフ識別子はスナップショット、ソース、辺に
結び付ける。可視宣言数と正規の要約 JSON のバイト数は同じ出所を一度だけ数える。
暗黙の `core` 辺、認証済み TG レコードのバイト数、述語を一度だけ数え、明示した別名を保持する。
証明での使用など取得不能な指標は null とする。違反で失敗する分析は `deps-check`
のみ。ネイティブビルドでも選択メンバーごとに有効な規則を検査し、入力を保持する。

`semver-check` はローカル Git 参照または版タグから通常の Cargo、Rust、Mizar
ファイルを読み、ロックに従う。SemVer のみを指定した場合はその版名と v 付きの
タグを探し、注釈付きタグも含めて参照先が単一のコミットに定まり、ロック済みの
パッケージ版と一致することを要求する。特定のタグやブランチは完全な参照名で指定できる。
`1.2.3` と `v1.2.3` が別のコミットを指す場合は、`--baseline refs/tags/1.2.3` と
`--baseline refs/tags/v1.2.3` で個別に比較する。基準版 → 候補版と必要な版の
引き上げ幅の上に、指定値と解決先のコミットが表示される。注釈付きタグでも
参照先のコミットを確認できる。パッケージ名が異なる場合は比較できない。
公開履歴から基準版または共通祖先の利用可否を
確定できるまでは基準を明示する。自パッケージの版間で公開名を対応
付け、再公開先のパッケージ、版、作業コピー内の相対パスまたは Cargo の取得元を保持する。
展開済みの型別名、組込み演算による局所定理の検査済み論理式、
[局所定義とインポートした定義のインターフェース](../../mizar-checker/ja/source_sequent.md#ローカル定義)を比較する。
束縛変数は位置で正規化する。各定義の指紋では、定義の適用を定義元のモジュールと
パッケージ、検査済みの指紋、順序付き引数に置き換えてから列挙集合の要素を整列する。
通常の import は API 行を追加しない。非公開の依存先も保持し、
公開行だけを対応付ける。未対応の宣言や根拠の不足は拒否する。
明示的な再公開が仮想 `core` に達する場合、再公開元のモジュールごとに
仮想モジュールと述語 `in` を一度ずつ対応付ける。Resolve がプレリュードの要約の
ソースハッシュに格納した TG ダイジェストで宣言を認証し、宣言の版、ダイジェスト、
モジュール、セレクタから指紋を作る。別名はアクセス経路に限る。
同名の実モジュール `core` はロック済みの由来を保持する。
構造の変化、edition の引き上げ、版の増分不足を §22.6.6 に従い報告する。
増分不足で失敗するのは `--check` のみ。CLI プロセステストで両出力形式、
版の変更、グラフの未解決、規則違反を確認する。

`cargo mizar watch` は起動時と変更時に check を実行する。ロック済みの
ワークスペース構成と、選択したパッケージおよび依存先のソースと Cargo 入力を
ポーリングする。ポーリング間の編集をまとめ、対象を逐次再検証する。
完了時に入力が異なれば結果を破棄する。ロック欠落などのエラー後も監視を続ける。
変更が安定するごとに標準エラーへ状態を一度出し、JSON モードではコマンドの
レコードを 1 行ずつ出す。人間向け表示では、前回報告時と今回の安定した観測から
理由が判明した場合だけ、状態の前に理由を添える。選択対象のソースは Cargo の
パッケージ識別子とパッケージ相対パスで照合する。追加、削除、内容変更、読み取りの
復旧を示す際はパッケージ名、バージョン、相対パスだけを使う。マニフェストと
ロックの変更はまとめて示す。ワークスペースの取得が復旧したら、取得できなかった
期間の編集を推測せずに復旧を示す。
割り込みで停止するか、watch 専用の `--count N`（正の整数）
で N 回の報告後に最後の状態で終了する。増分再利用も利用側のビルドも行わない。

`fmt --check` は選択した UTF-8 の Mizar ファイルについて Session の正規化と、
空でない場合の末尾改行を調べる。書き換えは行わない。`clean --package NAME` は
Cargo の実効ターゲットディレクトリの `mizar/<hash>/` 配下にある検証済みの
[Cache Store](../../mizar-cache/ja/cache_store.md) の blob だけを消す。hash は
Cargo パッケージ ID に対する Session テキストハッシュの小文字 16 進表記。
削除前に全件を確認し、シンボリックリンク、通常ファイル以外、内容の不一致を
拒否する。ディレクトリ、レコード、ネイティブ出力は残す。どちらのコマンドも
証明検査、利用側のビルド、キャッシュ再利用の許可を行わない。

Mizar パッケージへの依存がない場合、単一ファイルではローカルな部分集合の定義と
それを引用する定理を 1 件ずつ M1a で検証する。複数ファイルでは階層化した
モジュールパスを含め、対応する範囲で参照を検査する。リンク実行には
[公開 set の受け渡し](#public-set-transfers) の条件を課す。
対象の定理にワークスペースとパッケージの基本設定と dev 設定を適用する。
BatSat を信頼する開発用の検証結果を要求し、独立証拠の要求や仮定の許可設定は
拒否する。build でも数学メンバーは公開もコンパイルも行わない。

入力の鮮度を確認して成功した場合に限り、評価した各シーケントの要約を標準エラーに出す。
JSON では `command_finished` に `sequents` を追加し、メンバー順に `package`、
`target`、`profile`、`disposition`、`method` を記録する。開発用の判定は
`solver_trusted_batsat` とする。`kernel_checked_lrat` は ordered RUP 方式が
明記された独立検査の判定に限る。Cargo にはまだこの import 経路はない。
Boolean クライアントなどシーケントの判定がないメンバーは含めず、空ならフィールドを省く。

直接依存の Base の Boolean を import する単一ファイルの Algorithm ではローカルな Boolean 計算定理を要求する。
複数ファイルでは直下の各モジュールにある公開単項 Boolean Algorithm 1 件を
同じ Base の型で検証し、呼出しを元のシンボルで検査済みの本体に結び付ける。
仮定を拒否し、実効ポリシーの下で各モジュールを生成する。計算定理はすべて
隔離した実行環境を通して検査する。本体だけでは証明の根拠を与えない。
生成結果をメンバーごとにまとめ、一度のネイティブビルドに渡す。
サイドカーと検査済みの主張は専用の一時領域に置き、通常のコンパイル前に
破棄する。check は利用側の Rust をビルドしない。build は全対象の証明成功後に
各 Boolean ライブラリを実行ホスト向けに Cargo で frozen ビルドする。
完了まで選択した全メンバーの入力を再確認し、古い結果を抑止する。通常の cargo build と同様、利用者は
ネイティブプロジェクトと Cargo 設定を信頼する。build.rs は
`cargo::rerun-if-env-changed=MIZAR_GENERATED_RS` を指定し、環境変数内の
Rust コードをライブラリが取り込めるよう OUT_DIR に書く。ビルドスクリプト内
および受け渡し中の再入を拒否する。ホスト出力に証明の権限はない。
実際の Cargo サブコマンドのテストで、取り込んだモジュールのコンパイル時
検査とスクリプトの実行記録から各段階を区別する。

### Public set transfers

全参照を検査し、未使用の import も含めて各数学モジュールを[再検証](../../mizar-proof/ja/status.md)する。
Boolean の基礎は従来どおり照合する。定義のみではコードもシーケント判定も出さない。
混在する場合は先頭の数学部分と、それに続く公開 Algorithm の各ブロックを順に検査する。
再公開だけの場合も現行性と可視性を照合する。仮定を許さず、既定の開発用設定を要求する。
先頭に数学部分がなくても全 [assert](../../mizar-checker/ja/source_sequent.md) の検証後に実行文を取り出す。
assert を含む本体から直接 Rust は生成できない。

全[本体](../../mizar-core/ja/elaborator.md#static-source-algorithm-lowering)と CFG を検査してからビルドする。
単項では `&Set` から Arc を一度複製し、const と先行呼出しの値を順に移動する。
構造体は全 set フィールドを宣言順に格納し、射影なら選んだ一つ、恒等写像なら全ハンドルを複製する。転送時は元の型を使う。
複数の set 引数から一つを返すか、検査済みの複数引数の手続きに渡す。順序に従って結果の由来を追い、
結果とその引数の等式だけを事後条件として認める。変数の複製と連続する while では[生成した各等式](../../mizar-vc/ja/generator.md#staged-set-copies)を確認した上で結果の引数位置を使う。
構造的な値を比較し、共有参照を記述順に複製して戻り値のハンドルを複製する。単項のループ呼出しでも所有値の転送経路を使い、注釈のコードは生成しない。
他のループ、事前条件、未証明の節、暗黙の実装は拒否する。

組込み set の限定した Rust 境界は処理系が所有する。有限の `Set(Arc<BTreeSet<Set>>)` を各要素の解釈からなる集合と解釈する。
空集合からの帰納法で構造上の順序と外延的等価性が整合する。一般の集合表現、拡大、演算対応、証明、仮定、成果物の再利用は扱わない。
直接・入れ子・変数経由の呼出し、再現性と入力変更を検査し、不可視・欠落・不正な呼出しや型・束縛の誤り、依存の欠落、未対応文、単項の const 列での値の再使用をビルド前に拒否する。複数引数では同じ仮引数を繰り返し借用できる。比較用出力で補わない。

## Command Surface

binary name は `mizar`。task D-013 が実装するのは batch build command のみである:

```text
mizar build [OPTIONS]
```

`mizar explain`、`mizar refine`、`mizar minimize`、`mizar semver-check` などの future
command は spec 23 に仕様があるが、後続 task が CLI module を明示的に拡張するまで D-013
の所有範囲ではない。

`mizar build` は次を受け付ける:

| Option | Meaning |
|---|---|
| `--workspace <path>` | workspace root。既定は current working directory。 |
| `--manifest-path <path>` | single-package build の package manifest path。異なる root を選ぶ `--workspace` とは同時指定不可。 |
| `--package <name>` | workspace build で build 対象 package を制限する。複数回指定可。 |
| `--profile <check|release>` | driver build profile。`release` は owner-provided verifier policy を要求し、trusted / kernel requirement を CLI が弱めてはならない。 |
| `--target <package-or-module>` | build target を制限する。CLI は target identity を記録し、解決は driver / build owner に任せる。 |
| `--jobs <n>` | scheduler input へ渡す worker count hint。1 未満は usage error。 |
| `--locked` | 既存 lock file を要求し、dependency resolution output を更新しない。 |
| `--no-incremental` | この invocation だけ incremental / cache reuse を無効化する。semantic behavior は変えない。 |
| `--message-format <human|json>` | human text または JSON Lines command output。既定は `human`。 |
| `--quiet` | progress event を抑制する。ただし diagnostics と final outcome は抑制しない。 |

source implementation 前にこの文書へ追加された場合に限り、小さな alias を追加してよい。
未文書化 flag は usage error である。

### Stdio lifecycle host

`mizar` 実行ファイルは `mizar-lsp` に置き Driver に依存する。後続 LSP build bridge から Driver を循環依存なく使用できる。CLI 解析・終了方針は Driver、protocol/framing は LSP が所有する。
引数が `lsp` 一つだけなら、所有する buffered stdin と locked stdout で `Server::serve` を実行し、既存 nonterminal LSP bridge を構成する。[native host](../../mizar-lsp/en/server.md#native-executable-host) は明示 initialize workspace を承認済み frontend-only profile へ結合する。CLI flag や effective settings は合成しない。
実 lifecycle の終了コードは 0/1。framing・EOF・I/O の致命的エラーは stderr に出し 1 で終了する。stdout は framed protocol response のみ。
その他は既存 Driver batch parser を使用し、不正または非 Unicode 引数は 2、正しい build 引数は filesystem bootstrap が未実装のため unavailable-owner 3 で終了する。起動失敗は build/message-format 実行前に stderr へ出し stdout は空とする。
実行ファイルの root と再利用する process suite は公開 library API や第二の build pipeline を追加しない。

## Request Mapping

`mizar build` は次を構築する:

- `BuildRequestOrigin::Batch` を持つ `BuildRequestDraft`。one-shot build では lane `0`、
  generation `0` を使う。ただし後続の multi-invocation batch mode が別途仕様化された場合を除く。
- plan request、package manifest、lock file、source layout、dependency artifact index、
  dependency overlay、VC descriptor、scheduler control、resource budget、cancellation policy
  について、`mizar-build` の owner API から得た `DriverSubmitInput`。
- request / session layer を通じた source / dependency / verifier snapshot input。CLI が
  ad hoc hash を作ってはならない。

CLI は session 作成に `CompilerDriver::submit` を呼ばなければならない。`BuildSession` を手で
構築したり、phase registry を迂回したり、scheduler submission を成功に見せるため phase service
を先に走らせたり、scheduler synthetic output を phase artifact に変換してはならない。

Manifest parsing と lockfile parsing は `mizar-build` へ委譲する。diagnostic record creation、
ordering、rendering、explanation は `mizar-diagnostics` へ委譲する。artifact writing は、存在する
場合に artifact owner seam へ委譲する。

## Progress And Diagnostics

Progress は `BuildEventStream` から render する:

- `SessionAccepted`、`SnapshotCaptured`、`PlanningReady`、`TaskProgress`、
  `PhaseServiceGap`、`DispatchGap`、`OwnerReadinessGap`、`PublicationSuppressed`、
  `SessionFinished` は progress / status line として表示してよい;
- event order は replay された event stream に従い、worker completion order から再計算してはならない;
- event text は presentation に限り、diagnostic identity になってはならない。

Diagnostics は `mizar-diagnostics` record、index、owner-provided batch からだけ render する。
driver / planning / scheduler record から diagnostics owner record への bridge が存在するまでは、
CLI は diagnostic id、code、severity、message identity を発明せず、classified
`external_dependency_gap` または structured owner-readiness gap を報告しなければならない。

Human output は progress と diagnostics を stderr に書く。machine output は stdout の JSON Lines とし、
`schema_version`、stable `kind`、owner-provided identity を持つ。JSON output でも CLI record と
LSP JSON-RPC payload は分離しなければならない。

## Exit Codes

CLI は terminal outcome を決定的に map する:

| Code | Name | Meaning |
|---|---|---|
| `0` | `Success` | driver session が `Succeeded` で finish し、error-severity diagnostic が残っていない。 |
| `1` | `BuildFailed` | language / build diagnostic が package を reject する、または session が `Failed` で finish した。 |
| `2` | `Usage` | flag 不正、workspace / manifest selection の衝突、numeric value 不正、driver request 受理前の unreadable command input。 |
| `3` | `UnavailableOwner` | missing phase service や scheduler-to-registry dispatch gap を含む `external_dependency_gap`、`deferred`、unavailable owner seam により request が block された。 |
| `4` | `Cancelled` | session が `Cancelled` で finish した、または publication 前に superseded された。 |
| `101` | `InternalError` | driver invariant failure または structured diagnostics に変換されなかった unexpected internal error。 |

Exit-code mapping は rendered message text ではなく、structured driver / session state と
owner diagnostic severity を見る。

## Gap Classification

| Gap | Classification | CLI disposition |
|---|---|---|
| planning / scheduler error 用 driver-to-diagnostics owner record bridge が未完成。 | `external_dependency_gap` | owner-readiness / gap status を報告する。diagnostic id を allocate したり fake diagnostic を render したりしない。 |
| filesystem-backed な `--manifest-path` selection と workspace / member discovery は D-013 library entry point では未完成。 | `external_dependency_gap` | `UnavailableOwner` で exit する。owner-provided batch input なしに manifest path が選択済みであるかのように扱わない。 |
| current single-package input を超える package / module target filtering は未完成。 | `external_dependency_gap` | supplied package と完全一致する package selection だけを受け入れる。それ以外は real target resolver が存在するまで `UnavailableOwner` で exit する。 |
| source layout と request snapshot input が一致しない。 | `external_dependency_gap` | driver submission 前に拒否し、captured snapshot の外側の work について current event を publish しない。 |
| real semantic / proof / artifact phase adapter が unavailable。 | `external_dependency_gap` / `deferred` | `UnavailableOwner` で exit する。build success を報告したり artifact を fabricate したりしない。 |
| real artifact publication token / manifest commit seam が unavailable。 | `external_dependency_gap` | artifact output path が committed されたと claim しない。 |
| LSP protocol conversion は CLI の外。 | out of scope | JSON-RPC、document URI、code action、progress token、LSP severity を emit しない。 |

## Testing Requirements

Task D-013 tests は次を cover しなければならない:

- argument parsing から batch request / profile / target / scheduler control への変換;
- success、failed diagnostics、unavailable owner gap、cancellation、usage error、internal error の
  stable exit-code mapping;
- replayed event order からの human / JSON progress rendering;
- `mizar-diagnostics` owner record 経由の diagnostics rendering、または bridge missing 時の明示的 gap;
- `src/cli.rs` に LSP protocol term、artifact publication token、artifact serialization、
  manifest commit call、committed output-path claim、artifact owner API、phase semantics、
  proof acceptance、cache compatibility decision、fake output ref が入らないこと。
