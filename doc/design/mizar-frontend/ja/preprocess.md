# モジュール: preprocess

> 正本は英語です。英語版: [../en/preprocess.md](../en/preprocess.md)。

状態: フロントエンドパイプライン Step 2 の前処理として実装済み。コメント／ドキュメントコメント前処理と浅いインポート事前走査統合が配線されている。

## 目的

このモジュールはフロントエンドパイプラインの Step 2（前処理）を実装し、字句環境構築と字句解析が利用する `PreprocessedSource` を生成する。

`SourceUnit` に対して `mizar-lexer` のソース前処理ヘルパーを統制する。すなわち、コード領域の ASCII 検証、コメントとドキュメントコメントの分離、字句テキスト内の注釈構文保持、浅いトップレベルインポート事前走査である。統制と、`mizar-session` の `SourceRange` へのスパン橋渡しを所有するが、コメント除去やインポート走査のアルゴリズムは所有しない（それらは `mizar-lexer` にある）。また、トークン化・構文解析・インポート解決も行わない。

[architecture/ja/02.source_and_frontend.md](../../architecture/ja/02.source_and_frontend.md) の「ステップ 2: ソースの前処理」「コメントとドキュメントコメントはソースのメタデータである」「インポート事前走査は浅く行う」「アノテーションは構文解析器が所有する構文である」を参照。

## 公開 API

`preprocess_loaded` は登録済みのテキストとその SourceId に同じ前処理を適用する。構文専用の呼び出し側はディスク由来の SourceUnit を作らずに SpanBridge を利用できる。

```rust
pub struct PreprocessedSource {
    pub source_id: SourceId,
    pub lexical_text: LexicalText,
    pub lexical_hash: Hash,
    pub comments: Vec<Comment>,
    pub doc_comments: Vec<DocComment>,
    pub import_stubs: Vec<ImportStub>,
    pub source_map: LexicalSourceMap,
    pub diagnostics: Vec<PreprocessDiagnostic>,
}

pub struct LexicalText {
    pub text: Arc<str>,
}

pub struct Comment {
    pub kind: CommentKind,
    pub source_range: SourceRange,
}

pub struct DocComment {
    pub source_range: SourceRange,
    pub raw_body: Arc<str>,
}

pub struct LexicalSourceMap { /* lexical-text offsets -> SourceRange */ }

pub struct ImportStub {
    pub path: ImportStubPath,
    pub alias: Option<ImportStubAlias>,
    pub span: SourceRange,
}

pub struct ImportStubPath {
    pub spelling: Arc<str>,
    pub relative: Option<ImportStubRelativePrefix>,
    pub components: Vec<Arc<str>>,
    pub source_segments: Vec<SourceRange>,
    pub span: SourceRange,
}

pub enum ImportStubRelativePrefix {
    Current,
    Parent,
}

pub struct ImportStubAlias {
    pub spelling: Arc<str>,
    pub span: SourceRange,
}

pub struct PreprocessDiagnostic {
    pub kind: PreprocessDiagnosticKind,
    pub message: Arc<str>,
    pub primary: SourceRange,
    pub secondary: Vec<SourceAnchor>,
}

#[non_exhaustive]
pub enum PreprocessDiagnosticKind {
    SourcePrecondition(SourcePreprocessDiagnosticCode),
    ImportPrescan(ImportPrescanDiagnosticCode),
    RawImportScan,
}

pub fn preprocess(
    source: &SourceUnit,
    bridge: &mut SpanBridge,
) -> Result<PreprocessedSource, SpanBridgeError>;
```

`PreprocessedSource` は、アーキテクチャのインターフェースを反映する。`diagnostics` を追加し、Step 2 の字句前提・コメント構造の診断が出力とともに運ばれて、統制層で決定的な順序で後から統合されるようにする。

`PreprocessDiagnosticKind` は下流 crate 向けに `#[non_exhaustive]` とし、将来の回復可能な前処理 surface を外部 match を壊さずに追加できるようにする。`mizar-frontend` 内部の match は引き続き exhaustive に保つ。

ユーザー入力に由来する回復可能な問題に対して、`preprocess` は `Ok(PreprocessedSource)` を返す。コメント構造と ASCII 領域のエラーは、中断せず、回復済みの字句テキストとともに診断として記録するので、字句解析器が引き続き実行され、さらなる問題を報告できる。インポート事前走査の診断も同じチャネルを使う。`Err(SpanBridgeError)` は、写像不能なスパン、衝突するマップ登録、未対応の字句解析器所有 metadata 変種のような、内部の座標橋渡しまたはフロントエンド／字句解析器統合の不変条件の失敗に限る。

## 依存関係

- 内部: `source`（`SourceUnit` を提供）、`span_bridge`（ソースの preprocess map を登録し、字句解析器の前処理マップオフセットを `mizar-session` の `SourceRange` へ変換）、`lexical_env` と `lexing`（`PreprocessedSource` を利用）。
- 外部: `mizar-lexer`（`preprocess_source_for_lexing`、`PreprocessedLexicalSource`、`SourcePreprocessMap`、`CommentTrivia`、`SourcePreprocessDiagnostic`、`scan_import_prelude`、`ImportPrelude`、`mizar_lexer::ImportStub`、`RawModuleRelativePrefix`、`ImportPrescanDiagnostic`、`SourcePreprocessDiagnosticCode`、`ImportPrescanDiagnosticCode`、`scan_raw_recoverable`、`RawScanDiagnostic`）、`mizar-session`（`SourceId`、`SourceRange`、`SourceAnchor`）。

## データ構造

### 字句テキストとソースマップ

`LexicalText` は、字句解析器がスキャンする、コメント除去済み・注釈保持のテキストである。`LexicalSourceMap` は、source id、字句テキスト長、保持した字句解析器 `SourcePreprocessMap` を運ぶ。実際の座標変換に使う session の `LineMap`、任意の `LoadingMap`、変換済みの `PreprocessMap` は、可変な `SpanBridge` が登録済み状態として所有する。これらを合わせて、任意の字句テキストのバイトオフセットを第一の `SourceRange`（および除去されたコメントをまたぐ場合は隣接アンカーの合成）へ変換できるようにする。コメントが除去された位置に挿入された合成空白は、厳密なユーザー記述範囲を持たない。session の `MappedSourceRange` が primary を必要とする場合、その primary はアンカーへのフォールバックで縮退したものであり、厳密なソーステキストとして扱ってはならない。`lexical_hash` は、字句テキストとフロントエンドの前処理バージョン領域から計算され、コメントのみの編集で字句テキストが変わらない場合に、下流のトークン／AST 再利用キーになる。

### コメントとドキュメントコメント

通常の `Comment` は字句解析器には渡されない。`DocComment` は loaded 座標の範囲とマーカーだけを除いた `raw_body` を保持する。これは Doc の Q3 本文導出ではない。検証済み項目への文書付与と構造化タグは、[Q1 の受け渡し](../../mizar-artifact/en/comment_projection.md#ownership-and-handoffs)に従い Doc が所有する。

実パーサー専用の `Frontend::run_loaded_with_comment_metadata(source, captured_text)` は、通常の出力と読み取り専用の `CommentMetadata` を返す。ソースは再読込せず、呼出側が保持する元の Disk/OpenBuffer UTF8 テキストを渡し、snapshot への結合を検証する。capture・本文・hash・map・origin の不整合や generated 入力では metadata を拒否する。欠落は available-empty を意味せず、成功した空のコレクションは完全なソースメタデータである。

metadata は順序付きの生コメント・空白 trivia・構文候補・annotation 境界と、original/loaded/lexical テキスト、portable な loading/preprocess segment を保持する。範囲は各 frame の半開バイト区間であり、実行時 SourceId・診断パス・AST handle は含めない。既存 map の exact/composite/synthetic の区別、ソース順序、物理的空行を保持し、ソース再読込を不要にする。生成は genuine な pipeline 内で行い、呼出側が構築した AST を受ける公開 constructor は設けない。
検証済み target・lineage/currentness 証明・Artifact encoding・Doc 付与は追加しない。既存 preprocessing storage のバイト形式と lexical reuse key は変わらない。

`CommentMetadata::matches_output` は非公開の canonical payload evidence を実 Frontend output と照合する [IR handoff](../../mizar-ir/ja/projection.md#commented-draft-handoff) 用 API である。snapshot 現在性や publication 権限は供給しない。未対応の canonical payload は source 再読なしに binding を拒否する。

### インポートスタブ

`ImportStub` は、`mizar-lexer` のインポート事前走査スタブを、フロントエンドが写像した対応物である。字句解析器の `RawModulePath` / `RawModuleAlias` の形を写すが、すべてのスパンはすでに session の `SourceRange` へ変換されている。生のドット区切りモジュールパス、相対 prefix（current の `.` と parent の `..` の区別）、分岐インポートの分割ソース被覆は、`path.spelling`、`path.relative`、`path.components`、`path.source_segments` に含まれる。これらは解決済みインポートではなく、アクティブ字句環境を要求し、語彙読み込みが失敗したときに良い診断を出すのに十分なだけの情報を持つ。パッケージ／モジュールの存在、可視性、エクスポート検査、再エクスポート意味論は、モジュール解決へ先送りする。`preprocess` は、回復可能な生トークンストリーム上の浅い生インポート事前走査から `import_stubs` を満たし、raw-scan recovery boundary をまたいでモジュールパステキストを連結せずに読める import を保持する。

`PreprocessDiagnostic` は、`SourcePreprocessDiagnostic`、`ImportPrescanDiagnostic`、およびフロントエンドローカルな生インポート事前走査の失敗を、フロントエンド側で写像した診断形式である。生の字句解析器診断構造体は入力として消費し、即座に変換する。公開診断は写像済みの session 範囲を持ち、preprocess マッピングが複合または縮退の場合は副次の `SourceAnchor` も保持する。
`SourcePrecondition`、`ImportPrescan`、`RawImportScan` 診断は、それぞれ対応する回復可能な入力問題が見つかったとき、このモジュールから送出される。

## アルゴリズム / ロジック

### SourceUnit の前処理

1. `SourceUnit.source_text` に対して `mizar_lexer::preprocess_source_for_lexing` を呼び、コード領域の ASCII 検証を行う。ただしコメント内と、認識された単一行 parser-assisted string argument span 内の Unicode は許可する。通常コメントの除去、ドキュメントコメントの保持、字句テキスト内の注釈構文保持を行い、`SourcePreprocessMap` を生成する。
2. 字句解析器の `SourcePreprocessMap` を session の `PreprocessMap` へ変換し、`SourceId` に対して可変な `SpanBridge` へ登録する。
3. 保持された各コメント・ドキュメントコメント・前処理診断のスパンを、字句／ソースオフセットから `span_bridge` を通じて `mizar-session` の `SourceRange` へ変換する。
4. インポート事前走査のために、認識された単一行 string argument span を保護しつつ字句テキストを回復可能に生スキャンする。`mizar_lexer::scan_raw_recoverable` は精密な生スキャン診断を報告し、残りのテキストから利用可能な部分的生トークンと、回復境界の `RawTokenKind::Error` sentinel を返す。
5. 部分的な生トークンストリームに対して `scan_import_prelude` を実行し、`ImportStub` とインポート事前走査診断を抽出して、それらのスパンを `SourceRange` へ変換する。生スキャン診断は、ファイル全体のフォールバック範囲ではなく、問題箇所のスパンを持つフロントエンドローカルな `RawImportScan` 診断になる。error sentinel は、不正スパンをまたいでモジュールパステキストが連結されることを防ぐ。
6. コメント構造・ASCII 前提の診断の後に、インポート事前走査の診断を `diagnostics` に集約し、各フェーズ内のソース順を保つ。
7. 最終的な字句テキストとフロントエンドの前処理バージョンから `lexical_hash` を計算する。
8. 保持した字句解析器 preprocess map と登録済みの bridge 状態から `LexicalSourceMap` を組み立て、`PreprocessedSource` を返す。

インポート事前走査は、生の字句解析器出力を消費する。生スキャン自体はインポートを解釈しない。前処理が回復済み字句テキストを返していても、生スキャンエラーは残りうる。このエラーは浅いインポート抽出全体を無効化しない。回復可能スキャナーが問題箇所の精密なスパンを報告し、インポート事前走査は次の raw 境界から継続する。

## エラー処理

Step 2 の診断は、致命的エラーとして送出せず、`PreprocessedSource.diagnostics` に運ぶ。このモジュールは次を記録する。

- コード領域の非 ASCII 文字や、その他の字句前提（`SourcePreprocessDiagnostic`）。ただし、認識された単一行 parser-assisted string argument span 内の文字は除く。
- 未終端ブロックコメントや、その他のコメント構造の問題。
- アクティブ字句環境の構築を妨げるインポート事前走査の失敗（`ImportPrescanDiagnostic`）。
- インポート事前走査中の生スキャン失敗。前処理が回復済み字句テキストと、利用可能な部分的生ストリームから見つかった import stub を返し続けられるよう、問題箇所の精密なスパンを持つフロントエンドローカルな `PreprocessDiagnostic` として表す。

語彙読み込みを妨げるほど深刻な事前走査の失敗は記録され、統制層が、該当インポートの字句環境拡張をスキップしつつ、ファイルの残りをトークン化するかどうかを判断できるようにする。前処理は意味的事実を主張しない。

## テスト

主要シナリオ:

- 通常コメントは `lexical_text` から除去されるが、正しい `SourceRange` を持つ `Comment` として保持される。
- ドキュメントコメントは生本文とソース範囲とともに保持され、字句テキストには渡されない。
- 注釈構文（`@latex(...)`、`@[...]`）は `lexical_text` に残る。
- 認識された単一行 annotation/string argument 内の Unicode と comment marker text は `lexical_text` に残り、code-region non-ASCII 前提診断としては報告されない。
- 除去されたコメントをまたぐ字句範囲は、合成マッピングを生む。
- 合成空白は、厳密なユーザー記述範囲ではなく、アンカーに支えられた縮退マッピングとしてのみ表面化する。
- コメントのみの編集で `lexical_text` が変わらない場合、`lexical_hash` は安定する。
- 認識された単一行 string argument span の外側にあるコード領域の非 ASCII 文字は字句前提診断として報告され、前処理は回復済み字句テキストを返す。
- 未終端ブロックコメントは報告され、回復される。
- トップレベルの `import` 形式は、生パス・任意の alias・`path.relative`・`path.source_segments`・スパンを持つ `ImportStub` を生み、`.` と `..` の相対 prefix を current／parent インポートとして区別して保持する。不正なインポートは、中断せず `ImportPrescanDiagnostic` を生む。
- インポート事前走査中の回復可能な生スキャン失敗は、精密な診断を生み、利用可能な部分的 import stub を保持する。
- 複数の前処理診断は、フェーズ順、メッセージ、第一範囲、副次アンカーを保持する。

## 制約と前提

- このモジュールは、トークン化・構文解析・インポート解決を行わない。
- コメント除去・ASCII 検証・インポート事前走査のアルゴリズムは `mizar-lexer` に属する。このモジュールはそれらを統制し、スパン橋渡しを所有する。
- 注釈構文はパーサー所有のため、字句テキストに残る。前処理は注釈を別個のメタデータチャネルに集約しない。task 20 により、ASCII 前提診断より前に、認識された単一行 string argument span を保持できるため、その span 内の Unicode と comment marker は受理される。コメントおよび string argument の外側にある非 ASCII は、引き続き字句前提診断である。
- 合成空白は、厳密で第一のユーザー向けソース範囲にはならない。アンカーへのフォールバックで縮退したものは、session の `MappedSourceRange` の形を満たすためだけに許可される。
- `PreprocessedSource` の生成は、`source_hash` とフロントエンドバージョンでキー付けされる。下流のトークン化と構文再利用は `lexical_hash` を使うので、字句テキストが変わらないコメントのみの編集では、後続成果物を保持できる。

## PreprocessedSource storage

`PreprocessedSource::canonical_bytes()` と `from_canonical_bytes(bytes, source_id)` は
`FrontendOutput` の前処理結果を保持する compiler-internal 保存形式である。
完全な phase publication や cache reuse を提供しない。
schema は `mizar-frontend/preprocessed-source/v1`、上限 16 MiB の canonical UTF-8 JSON 配列とする。
外側は schema、lexical text、comments、doc comments、import stubs、map segments、diagnostics の順とする。
list 順序と全 metadata を保持し、range は `[start, end]`、offset は非負 `usize` 整数とする。文字列内容を保持し、空 list は `[]`、次の二つの optional 形式だけが `null` を使う。

| 値 | Wire form |
|---|---|
| Comment kind | `"single_line"` / `"multi_line"` / `"documentation"` |
| Comment / documentation | `[kind, range]` / `[range, raw_body]` |
| Relative prefix / alias | `null` または `"current"`/`"parent"`; `null` または `[spelling, range]` |
| Import path / stub | `[spelling, relative, components, source_segments, range]` / `[path, alias, range]` |
| Original / removed-comment map | `["original", lexical_range, source_range]` / `["removed_comment", source_range, kind]` |
| Synthetic-whitespace map | `["synthetic_whitespace", lexical_range, anchor_range]` |
| Range / point anchor | `["range", range]` / `["point", offset]` |
| Generated anchor | `["generated", range_or_point_anchor, reason]`（generated の入れ子なし） |
| Diagnostic | `[kind, message, primary_range, secondary_anchors]` |

診断 kind は `source.carriage_return`、`source.non_ascii_code`、`source.unterminated_multi_line_comment`、`import.missing_module_path`、`import.empty_module_path_component`、`import.missing_alias`、`import.missing_semicolon`、`import.unexpected_token`、`raw_import_scan` とする。
未知の tag/field、不正な UTF-8、非 canonical bytes、上限超過、不正な record は部分結果なしの `None` とする。
全 `SourceId` を保存対象から除外する。encode は source-map/range/anchor の ID が所有 source と一致することを要求し、
decode は generated diagnostic anchor を含め全箇所に呼出し側の現在 ID を設定する。
generated anchor の reason は元の bytes と既存の非 blank 条件（`trim().is_empty()` は拒否）を保つ。range は start <= end、
lexical map 座標は lexical text 内の UTF-8 境界を要求する。
encode は `PreprocessedSource.lexical_hash` と `LexicalSourceMap.lexical_text_len` の一致も検査する。省略する冗長 field はこの二つだけで、Hash は保存せず既存 hash 関数と byte length から復元する。
再 encode は入力 bytes と一致しなければならない。decode で source loading・前処理・parse を再実行しない。
source 内容の認証、loaded-text 境界、comment text、import の合法性、map の完全な被覆は検証しない。
利用側は対応 source と preprocess map を `SpanBridge` に登録する。source production・診断・回復の所有者は維持する。
直接依存 `serde_json` を使う。TokenStream と aggregate の保存は、完全な frontend 状態を引き渡すための後続課題とする。
