# モジュール: cache_key

> 正本は英語です。英語版: [../en/cache_key.md](../en/cache_key.md)。

状態: task 19 で実装済み。task 20 の parser lexing plan、source-position-aware
operator metadata、Step 5A.6 dependent-mode parsing、および Step 5A.8
empty-justification parsing に合わせて更新済み。

## 目的

このモジュールは、
[architecture/ja/02.source_and_frontend.md](../../architecture/ja/02.source_and_frontend.md)
「増分処理」で定義された層状の出力に対する、フロントエンド所有の内容キャッシュキーを公開する。

`mizar-frontend` は、ソース同一性、ソースハッシュ、字句ハッシュ、アクティブ字句環境 fingerprint、parser lexing context、parser seam version といった phase 入力を手元に持つため、決定的な内容キーを計算する。cache storage、cache hit 検証、freshness metadata、snapshot membership、およびこれらの内容キーを scheduler 固有の同一性と合成した task key は、引き続き driver / artifact 層が所有する。

## 公開 API

```rust
pub const SOURCE_UNIT_CACHE_KEY_VERSION: &str;
pub const PREPROCESSED_SOURCE_CACHE_KEY_VERSION: &str;
pub const ACTIVE_LEXICAL_ENVIRONMENT_CACHE_KEY_VERSION: &str;
pub const PARSER_LEXING_PLAN_CACHE_KEY_VERSION: &str;
pub const TOKEN_STREAM_CACHE_KEY_VERSION: &str;
pub const SURFACE_AST_CACHE_KEY_VERSION: &str;

pub struct FrontendCacheKeys {
    pub source: SourceUnitCacheKey,
    pub preprocessed: PreprocessedSourceCacheKey,
    pub active_lexical_environment: ActiveLexicalEnvironmentCacheKey,
    pub tokens: TokenStreamCacheKey,
    pub ast: Option<SurfaceAstCacheKey>,
}

pub struct SourceUnitCacheKey {
    pub version: Arc<str>,
    pub package_id: PackageId,
    pub module_path: ModulePath,
    pub normalized_path: NormalizedPath,
    pub source_hash: Hash,
    pub edition: Edition,
}

impl SourceUnitCacheKey {
    pub fn from_source(source: &SourceUnit) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct PreprocessedSourceCacheKey {
    pub version: Arc<str>,
    pub source_hash: Hash,
}

impl PreprocessedSourceCacheKey {
    pub fn from_source(source: &SourceUnit) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct ActiveLexicalEnvironmentCacheKey {
    pub version: Arc<str>,
    pub fingerprint: LexicalEnvironmentFingerprint,
}

impl ActiveLexicalEnvironmentCacheKey {
    pub fn new(fingerprint: LexicalEnvironmentFingerprint) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct ParserLexingPlanCacheKey {
    pub version: Arc<str>,
    pub default_context: ParserLexContext,
    pub contexts: Vec<ParserLexingPlanContextCacheKey>,
}

pub struct ParserLexingPlanContextCacheKey {
    pub range: LexicalByteRange,
    pub context: ParserLexContext,
}

impl ParserLexingPlanCacheKey {
    pub fn current() -> Self;
    pub fn from_plan(plan: &ParserLexingPlan) -> Self;
}

pub struct TokenStreamCacheKey {
    pub version: Arc<str>,
    pub lexical_hash: Hash,
    pub active_lexical_environment: LexicalEnvironmentFingerprint,
    pub parser_context: ParserLexContext,
    pub parser_lexing_plan: ParserLexingPlanCacheKey,
}

impl TokenStreamCacheKey {
    pub fn new(
        preprocessed: &PreprocessedSource,
        active_lexical_environment: LexicalEnvironmentFingerprint,
        parser_context: ParserLexContext,
        parser_lexing_plan: ParserLexingPlanCacheKey,
    ) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub struct SurfaceAstCacheKey {
    pub version: Arc<str>,
    pub token_stream_hash: Hash,
    pub parser_version: ParserCacheKeyVersion,
    pub parser_inputs_hash: Hash,
    pub edition: Edition,
}

impl SurfaceAstCacheKey {
    pub fn new(
        token_stream_hash: Hash,
        parser_version: ParserCacheKeyVersion,
        parser_inputs: &ParserInputs,
    ) -> Self;
    pub fn stable_hash(&self) -> Hash;
}

pub fn parser_inputs_hash(inputs: &ParserInputs) -> Hash;
```

`FrontendOutput.cache_keys` は `FrontendCacheKeys` の束を 1 つ保持する。設定された parser seam が AST artifact を生成しなかった場合、`ast` は `None` である。

概念的には、この bundle は phase 1-3 reuse のために frontend が所有する `FrontendDependencyFootprint` でもある。

```text
FrontendDependencyFootprint
  source_hash
  lexical_hash
  import_pre_scan_hash
  active_lexical_environment_fingerprint
  dependency lexical-summary fingerprints
  parser_lexing_plan_hash
  parser_input_hash
  source_position_aware_operator_view_hash
  parser/schema version
  lexer/schema version
  language edition
```

この footprint は semantic `DependencySlice` ではなく、使用された theorem、definition、registration、proof fact を記録しない。

## データ構造

キー構造体は可読な構成要素を保持し、driver がコンパクトな content-addressed lookup 値を必要とする場合のために `stable_hash()` を提供する。ハッシュは domain-separated であり、関連する key version 文字列を含む。

`SourceUnitCacheKey` は source-version identity に従い、package id、module path、normalized path、source hash、edition を含む。表示 path、source id、origin、open-buffer version は freshness または診断 metadata であり、除外される。

`PreprocessedSourceCacheKey` は source hash と frontend preprocessing key version で決まる。後続の再利用では、`PreprocessedSource` の `lexical_hash` により、コメントのみの編集で token と AST の内容を無効化せずに済ませられる。

`ActiveLexicalEnvironmentCacheKey` は lexer 所有の `LexicalEnvironmentFingerprint` を包む。この fingerprint は、canonical resolved imports、依存字句サマリ fingerprint、import order、アクティブな字句形状をすでに要約している。

`TokenStreamCacheKey` は lexical hash、アクティブ字句環境 fingerprint、現在の default `ParserLexContext`、parser-assisted lexing plan key を組み合わせる。task 20 の plan key は、plan version、default context、位置別の各 lexical byte range とその `ParserLexContext` を記録する。string-required range や user-symbol kind filter が変わると、version string が同じでも tokenization は無効化される。これは token sequence と diagnostics の content key であり、range-faithful artifact key 全体ではない。source-spanned token を再利用する driver は、正確な source range が重要な場合、source-version または source-map identity と合成する必要がある。

`TOKEN_STREAM_CACHE_KEY_VERSION` は
`mizar-frontend/token-stream-cache-key/v9` です。v9 は同じ source と字句環境における X-BASE の `c=` predicate declaration の字句解析を区別します。v8 は単一のコロンを含む記号、コメント境界、予約語 `in` の別名収集の変更を区別します。v7 は Algorithm 契約の量化子スコープと診断を v6 から区別します。v6は読みやすいMode/Attribute/Structureの
宣言名の字句解析をv5から区別し、従来の理由も維持します。local notation
aliasはalias item完了後にalternative spellingを登録でき、隣接するWord token `do not`は
conservativeな`Do` blockを開かず同一inputのscope-skeleton diagnosticsを変えます。さらに
algorithm `var` / `const` comma recognitionは、同じsource/environmentのscope bindingと
duplicate-name diagnosticsを変え、lexically disambiguated tokenも変え得ます。
probeは厳密なdeclaration-tail discriminatorで停止し、initializer/type本文を走査しません。
key shape/storageは不変で、parser seam versionは引き続きAST cache keyが所有します。
現在の parser seam version と無効化理由は [parsing 所有文書](parsing.md#bare-algorithm-failure-cache-namespace) に記録します。

`SurfaceAstCacheKey` は token-stream content hash、parser seam cache version、parser-input hash、edition を組み合わせる。Parser seam は `ParserSeam::cache_key_version` により version を公開する。`parser_inputs_hash` は、token stream が不変でも AST shape を変え得るため、edition、string-required context、operator fixity entries を含む。各 fixity entry hash は spelling、fixity kind、precedence、その metadata が有効になる source byte offset、fixity kind が infix の場合の associativity を含む。parser-facing operator metadata は選択済み overload root ではなく spelling 単位の notation に付くため、symbol id は hash しない。

`TokenStream` reuse には lexical hash、active lexical environment fingerprint、imported lexical-summary fingerprint、parser lexing plan / filter hash、関連する lexer/schema version の一致が必要である。bundle/source-level reuse では、token と AST entry を検討する前に互換な language edition が必要である。`SurfaceAst` reuse には token stream hash、parser version、parser input hash、range-aware operator view hash、edition の一致が必要である。

lexer 所有の non-exhaustive context enum の安定 encoding は、既知 variant の明示 key と、将来 variant 用の debug fallback text を含む。これにより、将来の lexer 変更は、このモジュールが意図的な新 key version を追加するまで cache key に反映される。

## アルゴリズム / ロジック

`Frontend::run` は、各 phase が必要な入力を生成した後で cache key を計算し、束を `FrontendOutput` に保存する。この crate は cache record を永続化しない。source-spanned artifact を cache する driver は、frontend key が scheduler-local id を意図的に除外しているため、record を公開する前にこれらの内容 key を自前の source-version または snapshot task identity と合成する必要がある。lexical text を保つコメントのみの編集では、表示 source range がずれても token と AST の content key は安定し得る。そのため、正確な range reuse が必要な cache では source-version composition が必須である。

## テスト

主要シナリオ:

- source cache key が open-buffer version と表示 path の freshness metadata を無視するが、各 content identity component では変化する。
- 同一の lexical text を持つコメントのみの編集は preprocessing key を変えるが、environment、parser context、parser inputs、parser version、edition が不変であれば token key と AST key は安定する。
- import edit と依存字句環境 fingerprint の変更は token key を無効化する。
- parser context / parser-assisted lexing plan の変更は token key を無効化する。
- parser version、parser inputs、token stream hash、edition、operator-fixity activation offset の変更は AST key を無効化する。
- crate-level determinism tests が、comment-equivalent な frontend 実行、および end-to-end import/dependency invalidation について `FrontendOutput.cache_keys` を検証する。

## `PARSER-RECOVERY-B1B1P-P1-FE` cache assessment

`MIZAR_PARSER_CACHE_KEY_VERSION`は`mizar-parser/surface-ast-v2`のままである。
bounded parser fixは、従来ASTまたは`FrontendOutput`生成前にpanicした9 inputだけに
outputを作るため、v2で再利用され得るold AST artifactはない。以前からreturnしたinputは
frozen contract外で明示的に不変である。new recovered AST keyはexact token stream、
imported fixityを含むparser inputs、edition、parser versionで引き続き分離される。real
frontend regressionは9 caseすべてのreplay keyを比較する。cache-key source、version
constant、storage policy、public APIは変更しない。

implementation result: recovered 9 caseのreplay keyは一致し、unchanged valid
sourceはAST shapeとv2 keyを保持し、excluded 5 caseは`cache_keys.ast = None`を
保持する。cache source変更なしでno-bump assessmentをcloseする。

## `PARSER-TEMPLATE-TYPEHEAD-277P1` Cache Assessment

本 task は v2 no-bump recovery correction と異なる。frozen Fraenkel input は既に
recoverable v2 AST を持ち、parser は現在その tree/range/diagnostic を変える。従って
real-parser key は v3 へ入る。focused replay test は pass し、source の v3 と unchanged
control の exact stable AST behavior を証明する。token-stream、parser-input、edition、
storage、public cache-key shape は不変である。

## Step 5A.2 Local Notation Cache Assessment

central [JA contract](../../task_contracts/ja/STEP5A2-G1-LOCAL-NOTATION.md) は、
already-valid fixity input に対する prefix template AST semantics が変わるため、
v3 から v4 への invalidation を要求する。local default metadata も既存の parser-input
hash に入るが、cache-key structure と storage policy は変更しない。

## Step 5A.3 Declaration-Site Symbolic User Symbols

[central contract](../../task_contracts/ja/STEP5A3-G2-SYMBOLIC-USER-SYMBOLS.md) は、ローカルな句読点形 Functor/Predicate の宣言開始位置で token stream が変わり得るため、token-stream namespace を v1 から v2 へ進めることを要求した。その tokenization-only change では parser seam は v4 のままであり、AST cache-key の shape と storage policy は変更しなかった。

## Step 5A.4 Then-Linking Cache Assessment

[central contract](../../task_contracts/ja/STEP5A4-G3-THEN-LINKING.md) は、同じ token と parser input に対する omitted-justification compact statement の AST/diagnostic result が変わるため、v4 から v5 への invalidation を要求する。token-stream namespace は v2 のままであり、cache-key shape と storage policy は変更しない。

## Step 5A.5 Local Notation Alias Cache Invalidation

[central contract](../../task_contracts/ja/STEP5A5-G4-NOTATION-ALIASES.md) は、token-stream
invalidation を v2 から v3 へ進めることを要求する。同じ source と imported environment
でも、active local original から alternative spelling を登録し、alias semicolon 後に
可視化できるため、異なる token が生成され得る。これは namespace invalidation だけであり、
cache-key shape、storage policy、frontend public API は変更しない。parser は既存の raw
`NotationAlias` tree を consume し続けるため、`MIZAR_PARSER_CACHE_KEY_VERSION` は
`mizar-parser/surface-ast-v5` のままである。

## Step 5A.6 Dependent-Mode Cache Assessment

[central contract](../../task_contracts/ja/STEP5A6-G6-DEPENDENT-MODE-USE.md) に従い、同じ
token と parser input に対して unbracketed type argument が外側の follow token を保持し、
recovery を回避するため、v5 から v6 への invalidation を行う。v3 token namespace、key
shape、storage policy、frontend public API は不変。focused test は historical v5 reuse を
reject する。

## Step 5A.8 Empty-Justification Cache Assessment

[central contract](../../task_contracts/en/STEP5A8-G7-EMPTY-JUSTIFICATIONS.md) に従い、同じ
token と parser input でも合法的な omitted justification によって AST と diagnostic の
結果が変わり得るため、v6 から v7 へ invalidation を行う。token namespace、cache-key の
shape、storage policy、frontend public API は不変。real frontend seam regression は合法的な
omitted-justification source で v7 parser namespace を確認し、deterministic replay を比較
する。

## Z3 Parser P1 Cache Assessment

実パーサーのキーを `mizar-parser/surface-ast-v36` から
`mizar-parser/surface-ast-v37` に更新する。v36 で再実行すると、角括弧付きの
定理・補題 6 件（D1–D4、T2–T3）すべてで回復木にキーが付いた。同じトークンと
パーサー入力でも、P1 では項の直下に `TemplateLoci` が入り、範囲と診断が変わる。
v36 を再利用すると古い回復木が返り得る。リストのない T1 は v37 でも構文木が
完全に一致した。トークンの名前空間、キー形式、保存方針、公開 API は変わらない。

修正第 2 回でパーサーを `mizar-parser/surface-ast-v44` に更新した。v37 では
`open let A be terminating algorithm() -> T; end;` が診断なしのプレースホルダーに
なり、再利用可能なネイティブ Frontend レコードが保存された。仮引数を認識すると、
同じトークン列で `end` の対応先がなくなり、AST は生成されない。通常の不具合例では
診断が出ていたが、このレコードを無効化する必要がある。

修正第 3 回では古い構文木を無効化するため、パーサーを
`mizar-parser/surface-ast-v46` に更新する。同じソースを使って修正第 2 回と
比較すると、3,154 件中 604 件でパーサーの出力が変わった。対象は、通常の
`is`・`is not` 表明で単独で現れる型仮引数と別名、登録済みの綴りを使う
Algorithm の開始部、シグネチャ内の再帰的な型式、名前付き入力の字句フレーム、
禁止された `do` と `end` の組や不正な接頭辞からの回復である。従来診断のなかった
2,069 件の出力はすべてバイト単位で一致した。別途記録した字句フレームは
1,930 件で変わった。

修正第 4 回ではパーサーを `mizar-parser/surface-ast-v49` に更新する。
`reserve x for expr;` と `type X=expr;` を保持済みのトークンとパーサー入力で
再実行すると、それぞれ v46 のキーが再現されたが、修正第 4 回では AST の
バイト列が変わり、各入力に診断が 1 件加わった。字句解析計画の版を更新すると
新たに生成するトークンキーを区別できる。パーサーの版も更新することで、
トークンハッシュを固定した場合にも古い構文木を無効化する。

割り当ては v36 base、v37 #238、v38 #221、v39 #242、v40 #208、
v41 #242-fix1、v42 #221-fix6、v43 #208-fix5、v44 #238-fix2、
v45 #208-fix6、v46 #238-fix3、v47 #208、v48 #208-fix8 用に予約、
v49 #238-fix4。

## 保持済みキャッシュキーの保存

`FrontendCacheKeys::canonical_bytes() -> Option<Vec<u8>>` と
`from_canonical_bytes(bytes: &[u8], normalized_path: &NormalizedPath) -> Option<Self>` は
保持済みキー全体を保存・復元する。キー再計算やキャッシュ採用は行わない。
正規化パスは呼び出し側から受け取り、保存文字列との完全一致を検査して複製する。
ファイルシステムにはアクセスしない。バージョン、識別子、edition、fingerprint は
不透明な値として保持し、現在の生成処理やキー相互の関係とは照合しない。

正規 UTF-8 JSON は上限を含む 16 MiB までとし、再符号化が入力バイトと完全一致する。
配列の厳密なフィールド順は [英語版](../en/cache_key.md#retained-cache-key-storage) に定義する。
ハッシュは整数バイト32個、fingerprint は u64、範囲端点は usize で start <= end とする。
コンテキストは [TokenStream 保存形式](./lexing.md#tokenstream-storage) と同じタグを用い、
lexing の crate 内ヘルパーを共有する。範囲の順序・重複・重なりをそのまま保持する。
AST キーの欠落は null。不正な形・型・幅・タグ・スキーマ、逆転範囲、非正規形、
上限超過、パス不一致は None。計画の整合性、生成元、キャッシュ再利用可否は検証しない。
既存の stable hash とバージョン定数は変更しない。新しい公開型や生成処理は追加しない。
テストは固定形式、全コンテキストタグ、キーとハッシュの保持、AST キー欠落、
非一様な計画、不透明なバージョン、拒否条件とサイズ境界を検査する。

## parse-free 再起動（継承した性質として承認済み）

この設計では、新しいプロセスからの再起動は parse-free ではない。保持済み
レコードをヒットとして採用する前に、実際の AST の存在、診断のないこと、
想定される保存内容の完全一致を、独立に用意した想定出力と照合して検査し、
ヒットした場合でも公開前に第 2 の解析で検証する。この 2 つの検証呼び出しは
いずれも v37 から継承したものである。キャッシュキー自体はトークンの同一性、
パーサーの版、入力、edition から予測できるが、SourceLoad や保存経路は
独立した出力の確定情報を提供せず、保持済み ReadOnly 再利用には生きた
oracle が必要である。これは現在の replay 設計の継承した性質として承認し、
ここに記録する（オーナー決定 2026-12-21、レジストリ
`G-MIZAR-238-PARSEFREE-20261220`）。parse-free な再起動には別途承認された
永続検証設計が必要であり、この記録によるコード、キーの版、ゴールデン、
保存形式の変更はない。
