# Navigation features
正本: [英語版](../en/navigation.md)。英語版と同期した日本語訳。

## Responsibility

navigation は [architecture12 の機能別入力](../../architecture/en/12.diagnostics_and_lsp.md#request-sources) に従い、定義、参照、document symbol、semantic token を提供する。[internal03 の LSP Bridge](../../internal/en/03.diagnostics_model_and_lsp_bridge.md#lsp-bridge) に従い、LSP は editor 向け変換を所有し、名前解決、型検査、証明受理、artifact の変更は行わない。

## Feature sources

定義は [公開 metadata reader](metadata.md#published-inputs) を通じて解決済み symbol metadata と export summary を読む。producer が所有する identity と source range を保つ。任意または欠落した metadata は、不足する symbol の名前解決を許可しない。

参照は選択した [LspSnapshot](../../internal/en/03.diagnostics_model_and_lsp_bridge.md#lsp-snapshot) の、artifact と source snapshot から構築された symbol index を読む。この仕様は読む入力元だけを定め、symbol index の構造や新しい artifact projection を定義しない。

document symbol は現在の buffer の parsed outline を読む。その buffer に対して fresh な場合だけ artifact metadata で outline を補強する。stale artifact は現在の outline の補強には使わない。

semantic token は現在の buffer の lexer/parser 出力を読み、fresh な場合だけ解決済み symbol class を加える。fresh な semantic artifact がなくても syntax-only token を利用できる。現在の buffer の token に stale な semantic class を適用しない。

## Snapshot association and freshness

[source association](snapshot.md#source-association) と [freshness](snapshot.md#freshness-and-replacement) をそのまま適用する。各 request は一つの immutable な source/metadata association を保持し、置換時にも進行中の read 内で新旧入力を混ぜない。native range は対応する元 source を用いて [range 変換](range.md) する。

保持された semantic read は `stale_artifact` になり得る。古いという理由だけで隠さず、明示的に stale とする。元の source association を保ち、range を現在の buffer の range と呼び替えず、target を検証できない current delivery を抑止する。現在の buffer の outline/token の補強には引き続き fresh な metadata が必要である。

semantic 入力が欠ける場合は、利用可能な syntax-only 機能へ段階的に縮退し、semantic な事実、空の成功 snapshot、予定済み作業を捏造しない。`pending` には実際に予定済みまたは実行中の検証が必要である。syntax-only overlay は semantic metadata も coherent な full snapshot も供給せず、等しい build id や保持 handle は currentness を確立しない。既存の [retention](snapshot.md#currentness-and-retention) 規則を保つ。

## Projection boundary

metadata reader の [projection 境界](metadata.md#projection-boundary) に従い、既存の公開 `VerifiedArtifact` 式 metadata と module summary を、snapshot data および上記の現在の buffer の構文入力とともに読む。生の compiler IR は読まず、compiler phase を通じて不足する semantic metadata を再構成しない。

schema、summary の形、format、validating reader は Artifact が引き続き所有する。navigation は metadata field、index 表現、公開 diagnostic code/name/alias、producer/reader/snapshot の挙動を追加しない。

## Implementation boundary

task14 が固定した read の境界に従い、task15 は metadata producer の着地に合わせて navigation を増分で実装する。registry/atomic activation、診断公開、hover はそれぞれ別の owner が引き続き所有する。

task15 の syntax-only token 増分 は、現在の open-buffer の正確な text を既存 lexer の前処理と shell 分類へ渡し、`textDocument/semanticTokens/full` を提供する。legend は `keyword`、`operator`、`number`、`comment`、modifier は空で、役割が不明な identifier は省略する。raw LF、CRLF、単独 CR で区切った各行の UTF-16 token を返す。artifact class による補強は行わず、保持された stale metadata は現在の構文 token に影響しない。resolved token の補強は保留し、task15 は未完了のままとする。

`textDocument/documentSymbol` は現在開いている一つの文書から [Driver のアウトライン](../../mizar-driver/ja/frontend_adapter.md) を同期的に取得する。入力が得られない場合は null、解析済みで対象の名前がない場合は空配列を返す。正規化後に同一となる編集でも、取得した OpenBuffer 原文で両範囲を変換する。未対応の種類は除外する。標準の SymbolKind と detail による構文上の役割を返し、意味情報による補強は行わない。

navigation は公開済み入力と既存の snapshot association を使い、未決の OpenBuffer artifact provenance/storage と Session SourceId encoding を前提としない。ここではそれらを決定しない。

定義移動の増分は、選択した公開結果の compiler-bound theorem `by` occurrence から `textDocument/definition` を提供する。完全な endpoint/module/publication/export identity を ModuleSummary と照合し、他モジュールの対象では PublishedImportView の正確な可視 summary も要求する。artifact の対象には捕捉済み OpenBuffer と元 export range の変換が必要。欠落・曖昧・未対応・stale 入力は null とし、標準 Location では保持した stale provenance を表示できないため現在の位置として返さない。ローカルの producer は公開 theorem の参照を供給する。ロック済み Cargo ソースでは、Driver は import した theorem と lemma の `by` 参照先もソース情報として公開できる。Resolver が一意に解決した参照、認証済みの import と再エクスポートの閉包を通じた可視性、解決済みパッケージのバージョンを含む元の公開宣言の識別情報とバイト範囲を要求する。参照元と開いている各ソースは、同一捕捉内の保存内容と一致する OpenBuffer に結び付ける。全モジュールの保存済み元バイト列とパスを保持し、同一捕捉内で読み込み後のテキストとマップを照合する。[LSP-UNOPENED](../../task_contracts/ja/LSP-UNOPENED.md) に従い、参照と宣言をそれぞれ固有のマップで元の範囲に戻す。応答前にマニフェストと保存済み入力をすべて再確認する。検証済みの宣言範囲を UTF-16 に変換し、ファイル URI をパスに戻すと捕捉したパスに一致することを要求する。参照先を閉じた場合、他の文書が開いている間はそのファイルへのディスク経由の移動を抑止する。転送元を含む文書の変更を受理したら無効化し、根拠が欠落または古い場合は返さない。この公開は証明や artifact の権限を与えない。一般の式の解決は保留する。

ロック済みワークスペースでは `textDocument/references` は選択した [Driver の公開結果](../../mizar-driver/ja/request.md#所有境界) のみを読む。theorem または lemma のラベル・引用の半開区間内で元の宣言を選択し、真偽値の `context.includeDeclaration` を必須とする。元の位置を UTF-16 に変換し、閉じたファイルと URI は定義移動と同じ基準で検証する。欠落、未対応、曖昧、古い入力、参照元の不足には null を返す。未使用と確認できたラベルで宣言を除外した場合のみ空配列を返す。artifact のみの参照検索は保留する。

## Test design

この設計単位では code も test も変更しない。task15 が実装と機能検証の所有権を保ち、module completion と §23.6/SCA-003 の credit は変わらない。
