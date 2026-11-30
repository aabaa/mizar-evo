# mizar-artifact Store And Canonical Form

> 正本は英語です。英語版: [../en/store.md](../en/store.md)。

## 目的

この文書は、source implementation が着地する前に、公開される
`mizar-artifact` スキーマが共有する store-level の規則を定義する。

これは [architecture 11](../../architecture/ja/11.artifact_and_incremental_build.md)
と [internal 02](../../internal/ja/02.artifact_store_cache_key_and_manifest.md)
の phase 15 artifact storage を精緻化する。公開 artifact は安定した論理射影を canonical binary で
atomic に書き、manifest に index し、canonical JSON byte から semantic hash を計算する。

## 範囲

この store spec が所有するもの:

- package artifact root layout と path policy。
- canonical binary publication と正準 UTF-8 JSON 射影の要件。
- top-level `schema_version` 互換性検査。
- semantic、implementation、diagnostic、local-metadata hash の分離。
- 公開 file に対する atomic write と validating read の要件。

この store spec が所有しないもの:

- manifest publication を安全にする store 要件を超えた manifest transaction
  semantics。
- internal cache record、cache-key lookup、cluster-db storage、proof reuse。
- raw compiler IR dump や scheduler state。
- proof authority、kernel acceptance、proof search、policy decision。

## Store Layout

各 package は 1 つの artifact root を持つ。通常は package の `artifact_dir`
（既定では `build/`）である。portable な公開 path は package-relative または
workspace-relative である。absolute path は、明示的に local diagnostic または
debug payload である場合だけ現れてよく、その field は semantic hash と
publication-equivalence hash から除外される。

標準の package manifest file は次のとおりである。

```text
artifact-manifest.json
```

manifest は唯一の publication index である。reader は artifact root 内の任意の
file を走査して公開 artifact を発見してはならない。

store は internal 02 由来の次の root-level area を認識する。

```text
build/
  artifact-manifest.json
  <module>.mizir.json
  proof-witnesses/
    <module>/
      <witness-file>
  logs/
    <module>.atp-log
  missing_facts.json
  explanations/
    <module>/
      <diagnostic-id>.json
```

schema-specific spec は、module summary、registration summary、witness reference、
verified artifact の file name をさらに精緻化してよい。ただし、すべての公開
artifact path は manifest から到達可能でなければならず、path normalization 後も
package artifact root の下に残らなければならない。portable published path では
`..` traversal、symlink escape、drive-root change を拒否する。

`.mizar-cache/blobs/` のような internal cache directory 配下の content-addressed
blob は `mizar-cache` に属し、`mizar-artifact` には属さない。`mizar-artifact`
が hash-named published file を書いてよいのは、schema-specific artifact または
witness spec がその公開 path 形状を要求する場合だけである。

artifact root 内の参照されない file は公開 artifact ではない。failed write や
interrupted session により残ってよいが、reader はそれらを無視する。

## Canonical Binary Publication

PERF-E03 は owner 決定 G-PERF-E03-SPEC-MIGRATION により本物理形式を採用する。manifest と witness を含む新規公開 file は、`.json` 接尾辞を含む既存の manifest 選択 path へ binary で書く。JSON 例は論理射影であり、明示的 JSON export は決定的に維持する。署名付き Proof descriptor のように正確な canonical JSON transport が明示されたものはその形式を保つ。
v1 envelope は 72 byte header と単一 value payload から成る。8 byte magic `MIZBIN\0\0`、little-endian u32 version=1 と section count=1、単一 directory entry の u32 kind=1、u32 required=1、u64 absolute offset=72、u64 payload length、32 byte BLAKE3 digest の順である。Session `domain_hasher` の domain `mizar-artifact/binary-integrity/v1` で先頭 40 header byte と全 payload を順に hash する。未対応 version/kind/flag、overflow、padding、末尾 byte は拒否する。
payload tag は 0=null、1=false、2=true、3=i64 little-endian、4=UTF-8 string、5=array、6=object。string byte length と collection count は u64 little-endian。object は Unicode scalar 順の一意な key を tag なし string（length と byte）として記録し、それぞれの value を続ける。array は順序を保つ。value は正確に一つとし、allocation/recursion 前に算術・length・count を残存入力で制限し、root depth=0 とし nested value ごとに 1 を加え、depth>128 を拒否する。typed decode 前に integrity を検証する。
物理 version と integrity は、論理 `schema_version`、既存 canonical JSON semantic hash frame/exclusion、manifest/witness/currentness 検証と分離し、後者を変更しない。integrity は部分読込の認証や proof authority を与えない。
format-dispatch reader は同じ選択 path で v1 binary と canonical legacy JSON を受理し、認識済み binary の破損から JSON へ再試行しない。strict JSON parser は JSON 専用のままとする。dual-write、別 publication index、path probing は禁止する。

`canonical_binary_bytes` は深さ制限を超えた値を publication／retention 前に error とし、`parse_artifact_bytes` は strict JSON adapter を変えず物理形式を振り分ける。

### Compact binary v2

新規 encode は物理 v2 とし v1/legacy JSON reader を維持する。header は v1 の layout で version=2、flags=1（plain）または3（raw DEFLATE）、integrity domain は `mizar-artifact/binary-integrity/v2`。保存 payload の integrity を展開前に検証する。圧縮 payload は little-endian u64 plain 長と単一の完全な raw DEFLATE stream とし、展開長一致と入力全消費を要求する。公開 path の先頭 component が `proof-witnesses` の場合だけ store 所有の miniz_oxide 依存による level 6 の圧縮候補とし、長さ prefix 込みで小さくなる場合だけ採用する。manifest、interface、保持 blob、Cache header は plain。既存 cold file が独立 block であり sidecar や公開 index は増やさない。
plain payload は little-endian u64 の展開 v1 payload byte 数、unsigned LEB128 text 数と text record、unsigned LEB128 node 数と postorder node record。LEB128 は最小表現、最大10 byte、u64 overflow 禁止。text tag 0 は LEB128 UTF-8 byte 長と正確な byte、tag 1 は小文字16進64文字へ復元する raw 32 byte。key と string value は file-local 表を共有する。text ID は深さ優先の初出順、node ID は postorder の初出順で、完全一致する text/node tuple を共有する。最終 node が root。
node tag は0=null、1=false、2=true、3=zigzag i64 LEB128、4=text ID、5=array、6=object。collection は LEB128 count を持ち、array は順序付き child ID、object は復号 key が整列・一意となる key-text ID と child ID の組を持つ。ID は0始まりで child は parent より前に限る。共有は物理 tuple のみであり、元の全 occurrence と source/dependency/型 identity/証拠 field を復元する。意味正規化や file 間 ordinal 再利用は行わない。
tree allocation 前に descriptor、UTF-8、参照、key、入力全消費と展開 byte/count/height の checked 計算を検証する。各 node の展開 v1 byte cost は元の tag/length/data cost と child の展開 cost の和、occurrence 数は1と child 数の和、leaf height は0。root cost と prefix の一致、深さ128以下、各物理表 entry 数と展開 occurrence 百万以下（descriptor allocation 前に count を確認）、plain/展開 v1 payload 各64 MiB以下を要求する。inflate は申告済上限付き plain 長を超えない。node ごとの復号 tree を保持せず検証後の root だけを具体化する。v2 size/count 制限を超える妥当入力は v1 encode に戻し、共通の深さ上限だけは error。file-local 表は Core semantic bank の永続化ではなく semantic hash、logical schema、独立検証を変更しない。

## 正準 UTF-8 JSON

canonical JSON は論理射影、semantic hash 入力、および明示的 export 形式である。

正準 JSON byte は次の規則に従う。

- byte stream は byte order mark を持たない UTF-8 である。
- 各 JSON export は 1 つの JSON value と末尾の 1 つの `\n` からなる。
- object member name は一意で、Unicode scalar value 順に並ぶ。
- schema field は canonical field order で出力される。この順序は、schema が
  より厳密な stable order を定義しない限り、object-member sort と同じである。
- map と set は schema-defined canonical key で sort された array として
  serialize される。
- source order、proof order、diagnostic order、その他の意味を持つ順序付き列を
  表す array は、その順序を保持する。
- optional field は、schema が明示的に `null` を要求しない限り、存在しない場合は
  省略される。
- string は必要な JSON escaping を除き、source text をそのまま保持する。
- string escaping は quotation mark に `\"`、reverse solidus に `\\`、該当する
  control character に `\b`、`\t`、`\n`、`\f`、`\r` を使い、残りの U+0000 から
  U+001F までの control character には lowercase の `\u00xx` escape を使う。
  non-control Unicode scalar value は `\u` escape ではなく UTF-8 のまま残す。
- path は serialization 前に normalize され、portable field では `/` separator を
  使う。
- schema が hash string を reader に公開する場合、その hash string は algorithm
  または domain prefix を含む。
- insertion order、map iteration order、filesystem directory order、wall clock
  order、worker completion order が正準 byte に影響してはならない。

実装は、disk から読んだ公開 artifact 内の重複 JSON object key を拒否しなければならない。
parse 可能だが非正準な artifact を reader が黙って書き換えてはならない。それは拒否
されるか、consuming command により非 authoritative と扱われる。

## Schema Versions

すべての公開 top-level 論理 schema は必須の `schema_version` string を持つ。
schema version は正準 byte の一部であり、その schema change により意味が変わる
すべての hash domain の一部である。

reader は artifact を信頼する前に互換性検査を行う。

- `schema_version` の欠落は incompatible。
- unknown schema name または schema family は incompatible。
- より新しい major version は incompatible。
- より古い major version は、schema-specific migration が明示的に実装されない限り
  incompatible。
- より新しい minor version は、reader が無視してよい追加 field すべてについて
  schema が forward compatibility を宣言している場合に限り read できる。
- malformed version string は incompatible。

互換性エラーは schema family、実際の version、supported version range、artifact path を
報告する。それらは、unsupported artifact を proof authority に変えるような cache fallback
を起動しない。

task 3 の共有 compatibility helper は、すべての error に schema family と supported range を
保持する。path を持つ artifact reader は path-aware check を使い、報告される diagnostic に
artifact path を含める。

## Hash Separation

store は 4 種類の hash class を区別する。

| Hash class | 対象 | 除外 | Consumer |
|---|---|---|---|
| `interface_hash` | dependency-facing exported signature、accepted exported proof status、importer の解釈に影響する schema version | implementation body、local diagnostic、local metadata | downstream semantic phase |
| `implementation_hash` | module の full stable published projection | hash-excluded local metadata | local rebuild、LSP、docs |
| `diagnostic_hash` | projected diagnostic と structured local explanation handle | semantic field と proof authority | diagnostics、LSP refresh |
| `artifact_hash` | 宣言済み hash exclusion を適用した後の公開 file の正準 byte | temporary name、session id、wall-clock local field | manifest validation と publication integrity |

各 hash class は domain-separated である。ある hash class に有効な byte string を、別の class
として直接再利用してはならない。具体的な hash algorithm と domain tag は、task 3 の共有
canonical hashing implementation で導入する implementation constant である。ただし、公開
される hash string は、reader が mismatch を拒否できるだけの algorithm/domain 情報を記録する。

task 3 は `mizar-artifact/artifact-framed-hash-text/v1` という construction label を使う。
artifact hash class、schema family、schema version、filter 済み正準 JSON byte を UTF-8 text として
framing し、それを `mizar_session::hash_text` に渡す。この方式により `mizar-session` のみという
dependency boundary を保つ。これは artifact-owned な raw BLAKE3 API ではない。後続 schema task が
hash string を serialize する場合、この construction label を識別できるようにしなければならない。

diagnostic artifact と development artifact は独自の hash を持ってよいが、それらの hash は
semantic dependency compatibility を決定しない。internal cache key と cache record は
`mizar-cache` に属し、この crate には属さない。

## Hash-Excluded Local Fields

local build session により変動する field は、schema が hash-excluded と mark した場合だけ許可される。
初期の hash-excluded local field は次のとおりである。

- `verified_at`。
- temporary file name。
- build session id と task id。
- local diagnostic または debug payload にだけ現れる absolute path。
- schema が semantic input ではなく local provenance と分類する wall-clock timing と backend process metadata。

hash-excluded field は、存在する場合でも parse と validation の対象である。それらは、後続 schema が
field を stable provenance hash domain へ明示的に移さない限り、`interface_hash`、
`implementation_hash`、`artifact_hash`、publication equivalence から除外される。reader は
proof result の受理、dependency compatibility の検証、package publication eligibility の判定に
hash-excluded field を使ってはならない。

hash-exclusion path は object-key path である。存在しない path は何も変えない。parent field への
path は subtree 全体を除外するため、その parent 以下の child exclusion は冗長である。path は array
element を指さない。array 内に local metadata が必要な schema は、その metadata を、値全体を除外
できる object field へ隔離しなければならない。

## Atomic Writes

公開 file は、target directory または同一 filesystem 上の store-owned temporary directory で
temp-and-rename protocol により書かれる。

1. 公開 path ではない temporary file へ正準 byte を serialize する。
2. file contents を flush する。
3. writer mode が要求する場合、temporary file を再読込または hash する。
4. temporary file を final artifact path へ atomic rename する。
5. platform が対応する場合、containing directory を flush する。
6. final path と hash を manifest transaction へ返す。

reader は以前の完全な file か、新しい完全な file のどちらかを見る。部分的に書かれた file は
build error であり、公開 artifact として受理してはならない。manifest commit 前に write が失敗した
場合、以前の manifest が authoritative のまま残る。新しく書かれた参照されない file は reader に
無視され、後で clean up してよい。

platform が directory flush を unsupported と報告する場合は、directory-flush guarantee なしで続行してよい。
対応済み directory flush の失敗は path-aware artifact I/O error である。rename 後かつ manifest commit 前に
それが起きた場合、final file は unreferenced のままであり、writer は durable publication を報告してはならない。

manifest transaction protocol は [manifest.md](./manifest.md) が仕様化する。この store spec は、
manifest entry が参照する file が manifest により公開される前に、すでに write、flush、
hash validation 済みであることを要求する。

## Validating Reads

公開 artifact reader は次を行う。

- artifact root の走査ではなく manifest を通じて path を解決する。
- normalization 後に package artifact root の外へ出る path を拒否する。
- published file を読む前に final-path symlink を拒否する。
- canonical binary または legacy canonical JSON を decode し、failure には artifact path と、
  利用可能なら有用な byte、line、column location を報告する。
- schema-specific field を解釈する前に `schema_version` を検査する。
- 重複 object key を拒否する。
- manifest entry または consuming command が要求する hash を検証する。
- publication policy が要求する場合、欠落した proof witness file を拒否する。

共有 store read primitive は canonical JSON、path context、optional な computed artifact hash を返す。
schema-specific reader はその canonical value から path-aware schema-version check と semantic validation を
行う。

read failure は artifact diagnostic である。internal cache record へ黙って fallback してはならず、
proof authority も確立しない。

## 公開 enum の前方互換性

task 19 は frontend task 25 の public-enum 手続きを、store が所有する artifact API
に適用する。この module が所有するすべての public enum は forward-compatible API
surface であり、`#[non_exhaustive]` のままにしなければならない。downstream
consumer は match 時に wildcard fallback arm を持たなければならない。

これは API 互換性の判断であり、reader の寛容化ルールではない。artifact schema
reader は、将来の schema revision と version policy が受け入れ方法を明示しない限り、
unknown serialized enum value を引き続き拒否する。

| Enum | 前方互換性の判断 |
|---|---|
| `CanonicalJson` | 将来の canonical value carrier を downstream の exhaustive match を壊さずに追加できるよう non-exhaustive。 |
| `CanonicalJsonError` | canonical construction failure を追加で報告できるよう non-exhaustive。 |
| `SchemaVersionParseError` | version spelling diagnostic を拡張できるよう non-exhaustive。 |
| `MinorVersionPolicy` | schema-version compatibility mode を拡張できるよう non-exhaustive。 |
| `SchemaVersionError` | schema-version validation failure を拡張できるよう non-exhaustive。 |
| `HashClass` | 文書化済み schema policy の下で将来の artifact hash class を追加できるよう non-exhaustive。 |
| `FieldPathError` | hash-exclusion path validation failure を拡張できるよう non-exhaustive。 |
| `PublishedPathError` | portable path safety check を拡張できるよう non-exhaustive。 |
| `StoreIoOperation` | atomic publication の新しい filesystem stage を命名できるよう non-exhaustive。 |
| `StoreIoError` | store I/O、corruption、integrity diagnostic を拡張できるよう non-exhaustive。 |

この module は exhaustive な public enum 例外を所有しない。

## Implementation Staging

task 2 はこの仕様を導入した。source implementation は後続 task に分けて進める。

- task 3 は共有の canonical serialization、hash domain、hash exclusion、version check を実装する。
- task 13 は store write、atomicity、root-safe published-path validation、corruption-detecting read を実装する。
- task 14 は manifest transaction を実装する。
- schema-specific reader/writer behavior は各 schema task で実装する。

## In-memory canonical JSON parsing
`parse_canonical_json_bytes(bytes: &[u8], artifact_path: &str) -> Result<CanonicalJson, StoreIoError>` は既存 UTF-8 検査と未変更の private canonical parser を使う。artifact_path は診断 context だけに複写し、filesystem path として検査しない。既存 InvalidUtf8/CorruptCanonicalJson/NonCanonicalJson の分類・位置・path と canonical value grammar を維持する。
結果は未信頼 data のみで、I/O、hash/schema 検証、source currentness、受理・公開を認めない。read_published_artifact は先行する hash-domain option guard と root/path/read guard の順序を維持し、file read 後に委譲してから従来の hash 計算・expected-hash 比較を行う。parser/serializer/schema と旧 error 順序は維持する。
既存 store/tests.rs へ nested/Unicode canonical value、malformed UTF-8/JSON/duplicate/noncanonical bytes、実 filesystem read との正確な分類・位置・path 一致、診断 context 専用 path を検証する test を追加する。旧 read fixture/matrix は維持し、将来の ModuleSummary/SignatureCollection 統合は別責務とする。

## 永続知識と検索の候補設計

以下は B07 の歴史的提案であり、物理形式の採用判断は [Canonical Binary Publication](#canonical-binary-publication) により更新される。

本節は内部設計案であり、新たな受入形式ではない。[パッケージ仕様 §23.5・§23.7](../../../spec/ja/23.package_management_and_build_system.md)、既存の公開規則、独立した Kernel 証拠検証を維持する。公開 artifact と仕様で定める cluster-db ファイルは JSON のままとし、binary 採用には別途 owner 契約のレビューと EN/JA 仕様移行の承認を要する。言語の正規化、source replay の削除、証明方針、coverage は変更しない。

### 実経路と識別子

| owner とソース | 既存 producer・reader・索引、および維持する境界 |
|---|---|
| [Core](../../../../crates/mizar-core/src/core_ir.rs)、[Checker](../../../../crates/mizar-checker/src/type_checker.rs) | CoreIr の表と source map は局所 occurrence ID を保持する。NormalizedTypeTable/StructuralTypeKey の構造的型識別と、文脈依存 TypeFactTable の事実は別物であり、ポインタ一致や構文の類似で occurrence を統合しない。 |
| [IR](../../../../crates/mizar-ir/src/storage.rs)、[identity registry](../../../../crates/mizar-ir/src/identity.rs) | IrStorageService は resident/blob 値を seal し typed handle を検証する。slot/generation/schema/hash と snapshot/output lineage は意味ノード ID ではない。 |
| [Resolve](../../../../crates/mizar-resolve/src/module_summary_reuse.rs)、[Cache](../../../../crates/mizar-cache/src/cluster_db.rs) | read_and_project は検証済 export を読む。ClusterDbIndex が graph/subsumption、attr/type/reduction 索引、module 更新、import-scoped view を既に所有する。既存の可視性・文脈キーと map を再利用する。 |
| [Driver](../../../../crates/mizar-driver/src/frontend_adapter/publication.rs)、[Build](../../../../crates/mizar-build/src/artifact_commit.rs) | publish_native_output/retained_native_decoder が実出力と framing を保持し、commit_manifest_updates が決定的な公開 transaction を所有する。検索は出力の公開・認証を行わない。 |
| [VC](../../../../crates/mizar-vc/src/dependency_slice.rs)、[Proof](../../../../crates/mizar-proof/src/witness_store.rs)、[Kernel](../../../../crates/mizar-kernel/src/checker.rs) | 依存 slice/reuse key、witness の完全な対応、imported fact/certificate/evidence の検証は検索から独立する。保存 status や索引への所属は受入根拠にならない。 |
| [ATP](../../../../crates/mizar-atp/src/translator.rs) | translate_problem は検証済 formula projection を使う。構造候補検索や premise ranking は Step 6/7 producer と MVM gate を置き換えない。 |
| [LSP](../../../../crates/mizar-lsp/src/metadata.rs)、[Doc](../../../../crates/mizar-doc/src/doc_build.rs) | artifact_hover/artifact_definition、read_published_export_index は実 consumer である。source/range、公開との対応、OpenBuffer の currentness は引き続き owner が確認する。 |
| [Driver fixture](../../../../crates/mizar-driver/tests/source_load/native_theorem_artifact.rs)、[Cache fixture](../../../../crates/mizar-cache/src/cluster_db/tests.rs)、[LSP fixture](../../../../crates/mizar-lsp/src/metadata_tests.rs) | 実公開・readback・拒否、origin 更新と索引削除、可視性/schema/toolchain、異なる source の対照を後続テストの基盤とする。Test は harness を所有し、意味識別子を定義しない。 |

### 意味 bank と任意の共有

module-local な不変 typed Type/Term/Formula DAG 表を候補 bank とし、occurrence-to-node、source/provenance、証拠の対応は別に保持する。Core と Checker が canonical tuple と厳密な等価性を定義し、binder、型、自由変数/environment、解決済 symbol、template、依存の区別を維持する。束縛変数には owner が認める binder identity/depth と sort、自由変数には綴りでなく宣言/scope identity を含める。永続化によって alpha/beta/eta 正規化、定義的等価性、occurrence 統合を導入しない。

安定 module/declaration origin、意味ノードキー、物理表 ordinal、occurrence ID、snapshot/evidence identity を区別する。候補意味キーは kind・canonicalization version を domain 分離し、子キーと関連 environment を含む完全な canonical tuple を符号化する。digest は検索を速めるだけで、等価性と衝突時の順序は正確な tuple で判定する。子を親より先に置く決定的走査と canonical tuple 順で局所 ordinal を付け、意味上順序を持つ列は別途維持する。hash-map 挿入、アドレス、worker 完了順を bytes に含めない。保証は同一入力の決定性であり、編集後の ordinal 不変性ではない。外部参照は origin・受入済公開 identity・owner node key を使い、他 module の行番号を使わない。

module-local な正しさの後で、検証済不変ノードの session interning を比較する。package/global 共有は任意とする。import 文脈、lineage、可視性、証拠を共有ポインタの属性にしない。origin/occurrence 所属を分離し、residency を制限して保持 owner のコストも計上する。B02 の exact-slot decode と B06 の不変表共有は、この意味 DAG なしでも進められる。本案は新 crate や並列 arena の根拠にならない。

### 物理 section と integrity の候補

通常 binary と、不変 section envelope を比較する。hot な interface/symbol/type/node 表、origin/occurrence/dependency 表、派生 query 索引を分け、cold な witness、trace、diagnostic は個別に参照可能とする。候補 directory は format/schema/producer version、section kind、長さ、offset、codec、content digest を結び付ける。固定長/可変長整数、alignment、byte order、checksum/Merkle 構成、codec は E03 後続契約の未決事項であり、field 定義ではない。E05 は非圧縮 layout の測定後に cold section 単位の圧縮を比較する。mmap は任意の loader 最適化であり、Rust heap dump や未検証 cast は使わない。

使用前に manifest/root/path/symlink 規則と schema/context を確認する。decode 前に directory 算術、section 重複/range、展開サイズ、allocation を制限し、未知の必須 section、不正 tag、dangling reference、cycle、不正な type/binder/symbol 対応を拒否する。typed 値を渡す前に directory と使用 section、その推移的な意味依存を認証する。mapped bytes には不変で安定した lifetime または検証済 owned copy を要し、並行ファイル変更に過去の検証結果を流用しない。authoritative error は既存の拒否・診断挙動を保持する。

部分 integrity は公開全体の検証ではない。現在の manifest の artifact hash を使う間は、選択的な解釈の前に必要ファイル全体を所定の canonicalization と hash 除外規則に従って処理する。将来の認証済 section root は要求 section を証明し得るが、明示的に承認された移行なしに既存 whole-artifact/witness/publication 義務を満たしたことにはできない。必須データの欠損・破損は fail closed とし、任意の派生索引だけを認証済 owner データから再構築できる。既存 atomic write と manifest transaction の commit 点を維持し、manifest にない代替ファイルを公開入力にしない。

### 検索関係と局所 overlay

| owner が要求する関係 | 保存項 t と query q に対して検証する候補関係 |
|---|---|
| Exact | 既存 owner の canonical equality t = q。新たな論理的同値ではない。 |
| Variant | owner 指定変数の全単射な名前変更。binder、sort、rigid symbol を保持する。 |
| Generalization | 保存側の適格変数への代入で tσ = q となる。 |
| Instance | query 側の適格変数への代入で qσ = t となる。 |
| Unification | 互いに分離した変数 namespace に owner 許可の代入を行い、occurs/type/binder check を満たして一致する。無制限の高階完全性は主張しない。 |
| Subterm | owner 許可の位置と binder environment を列挙し、各 occurrence に明示された検索関係を適用する。 |

B08 は索引選択前に Core/Checker owner と対応関係・向き・query domain を定める。exact map、symbol/type 転置 posting、discrimination、fingerprint、substitution/code-tree filter を exhaustive owner matching と比較する。完全性を約束する対応関係では、候補に exhaustive match のすべてを含める。owner の再確認は false positive を除けても false negative を修復できない。未対応または完全性を確認できない場合は不完全な negative を返さず exhaustive 経路を使う。ranking/text/vector 検索は助言に限定し、既存 ranking・選択方針を変えない。

Cache は正確な受入済 origin 上の、version 付き派生永続索引を所有し、公開 identity、canonicalization/index version、必要な toolchain/schema・import/policy/profile 文脈と結び付ける。不変 library segment と session-local generation-scoped overlay を組み合わせる。更新 origin は旧 posting を置換し、tombstone は削除 origin を隠し、結果を渡す前に owner の可視性/shadow 規則を適用する。occurrence 所属を失わず候補を重複排除し、posting 挿入順でなく安定 origin/node/occurrence key 順にする。stale、不完全、不正な索引は再構築するか検証済入力を exhaustive に検索する。hit で owner guard や独立 Kernel 検証を省略しない。

### 上流方式の比較

以下はソース・文献の基準であり、比較性能結果ではない。moving branch のリンクは探索時 snapshot であり実装 pin ではない。再利用前に後続契約で revision を固定し license を確認する。上流コードは複製しない。調査資料から独立した index bytes や可搬な永続 index format は確定できず、A07 は名称から省メモリを推測せず候補を測定する。

| 基準と code license | 適用可能な観察と限界 |
|---|---|
| [LEO-II、2015 §5](https://doi.org/10.1007/s10817-015-9348-y)、著者記載 BSD-style | 完全共有 DAG、structural/road-sign occurrence 検索、β-normal η-short de Bruijn 項。動的 proof-search graph であり公開 disk-index 契約ではない。 |
| [Leo-III 1.1、2017 §5.1](https://easychair.org/publications/paper/sl/open)、[BSD-3-Clause](https://raw.githubusercontent.com/leoprover/Leo-III/master/LICENSE) | 共有 polymorphic spine/explicit substitution、head/subterm・subsumption filter。項/型の de Bruijn binder、β-normal η-long。LEO-II と正規化が異なり Mizar の等価性へ移植できない。 |
| [E technology](https://wwwlehre.dhbw-stuttgart.de/~sschulz/E/Technology.html)、[2012 fingerprint](https://wwwlehre.dhbw-stuttgart.de/~sschulz/PAPERS/schulz_fp-index.pdf)、[GPL/LGPL 選択肢](https://raw.githubusercontent.com/eprover/eprover/master/COPYING) | term bank、書換 discrimination tree、subsumption feature vector、generalization/instance/unification 用の不完全 fingerprint。動的 occurrence posting と collection。線形 index scaling は測定済 byte 予算ではない。 |
| [Vampire、2021 ch.6](https://research.manchester.ac.uk/files/194688767/FULL_TEXT.PDF)、[TermSubstitutionTree.hpp](https://raw.githubusercontent.com/vprover/vampire/master/Indexing/TermSubstitutionTree.hpp)、[modified BSD-3-Clause](https://raw.githubusercontent.com/vprover/vampire/master/LICENCE) | 共有項/型、挿入/削除、instance/unification 検索。現 API は tree 内で型検査し HOL 検索を分ける。古い論文だけから現在の型挙動を推測しない。 |
| [Lean 4 DiscrTree/Main.lean](https://raw.githubusercontent.com/leanprover/lean4/master/src/Lean/Meta/DiscrTree/Main.lean)、[CompactedRegion.lean](https://github.com/leanprover/lean4/blob/master/src/Lean/CompactedRegion.lean)、[Environment.lean](https://raw.githubusercontent.com/leanprover/lean4/master/src/Lean/Environment.lean)、[Apache-2.0](https://raw.githubusercontent.com/leanprover/lean4/master/LICENSE) | 不完全 discrimination 候補、name/arity/local-variable key、文脈依存 reduction。compacted region は module data と export extension entry を region 単位の lifetime で永続化する。import が extension state を再構築し、関数的 tree の永続性はすべての runtime index の disk 保存を意味しない。 |
| [Isabelle net、2008 §3.4.2](https://isabelle.in.tum.de/website-Isabelle2008/dist/Isabelle/doc/ref.pdf)、[2025 context](https://www.cl.cam.ac.uk/research/hvg/Isabelle/dist/Isabelle2025/doc/implementation.pdf)、[BSD-style core](https://raw.githubusercontent.com/isabelle-prover/mirror-isabelle/master/COPYRIGHT) | 許容的な matching/unification net と挿入/削除。pure theory/proof context の所有や session heap は可搬 section schema と異なる。完全 interning はこれらの資料から確認できない。 |
| [Agda 2.9.0 interface](https://agda.readthedocs.io/en/v2.9.0/tools/interface-files.html)、[DiscrimTree source](https://agda.github.io/agda/src/Agda.TypeChecking.DiscrimTree.html)、[MIT](https://raw.githubusercontent.com/agda/agda/master/LICENSE) | 共有 interface serialization と不完全な動的 discrimination tree は別機構。scope 依存 rigidity、blocked argument、η-record は保守的候補を要する。普遍的 runtime hash-consing は推測しない。 |
| [Zipperposition、2020 §5–6](https://matryoshka-project.github.io/pubs/hounif_paper.pdf)、[1.0 API](https://sneeuwballen.github.io/zipperposition/1.0/libzipperposition.docdir/index.html)、[BSD-2-Clause](https://raw.githubusercontent.com/sneeuwballen/zipperposition/master/LICENSE) | 高階 fingerprint は matching/unification 前に filter する。β-reduced η-long 項の型を考慮した de Bruijn 符号化。複数の index/hash-consing 機構があっても単一 bank や永続 format の証拠ではない。 |

### 検証と benchmark 計画

候補再検証、部分 integrity の否定対照、missing-key query は必須とする。ここでは実行テストも受入主張も追加しない。共通 setup を拡大する前に上記の実 fixture を使う。

未着地 PERF-A07 branch の測定群と連携する。既存 Driver source_pipeline benchmark、tests/perf_scaling.py、tests/perf_storage.py が実 manifest/main/witness readback と Doc export-index import を使う。代替 encoding と exact-key oracle は benchmark-local microbenchmark であり、本番の代替形式 import や構造検索の根拠ではない。first-process read は OS-cache-cold ではなく replacement/rebuild は compiler incremental update ではない。process resource peak は setup を含む。実 owner 経路ができるまで未対応セルを明示する。

同一の受入済意味データ・query workload・proof outcome で通常 codec、DAG 共有、派生索引、圧縮の効果を分離し、各比較に非索引/exhaustive 対照と選択した相互作用の組を含める。表/index/overlay の総 bytes、encode/build/update 時間、cold/warm import、query latency 分布/throughput、wall/CPU、peak RSS/PSS を provenance と生 log とともに doc 外へ記録する。実 module/import/edit workload に加え、反復 subterm/binder-rich、negative/skewed query を synthetic と明示して比較する。§23.7.9 の resident interface/index と lazy な cold proof/trace の memory model を維持し、working set、競合、保持量を測定して勝者を断定しない。

### 後続境界と未決事項

| 後続 owner scope | 前提と独立レビュー可能な終了条件 |
|---|---|
| B04/B06 → B08、Core/Checker 意味 bank と検索 primitive | 凍結済の構造型等価性と occurrence ID を維持する。意味 DAG の永続化前に canonical tuple、context key、対応検索 domain を別途凍結する。決定的で衝突安全な identity と exhaustive owner equivalence が終了条件。 |
| B01/B02、Driver/IR adapter と任意 residency | 既存 retained-output/slot 契約は独立に維持し、後続 owner 契約でのみレビュー済 bank/loader 境界を利用する。同じ実出力、検証、失敗優先順位、lifetime 分離を保持する。ここでは source replay を削除しない。 |
| E03 後続、Artifact format/loader/migration（凍結済 borrowed-JSON serializer scope とは別契約） | 公開 JSON または §23.7.7 JSON 変更前に仕様移行承認を要する。正確な section envelope、version 方針、integrity、JSON 互換性を凍結し、決定的 round-trip、破損拒否、manifest/witness/Kernel check の保持を確認する。 |
| C06 と Cache/Resolve/Checker/VC/Proof owner、永続 index/overlay | B08 の identity/関係と受入済公開への結合の後で、cluster-db と既存 dependency/reuse owner を再利用する。exhaustive 同値、clean/edit currentness、安全な派生再構築を確認し、証明 reuse 権限を新設しない。 |
| E05 と A07、LSP/Doc consumer、圧縮/選択読込評価 | E03 後続 integrity と実 owner reader の後で A07 を拡張し、別 harness は作らない。index bytes を含む独立した size/memory/query/update evidence と source/publication 対応・proof outcome の保持を確認する。 |

未決事項は codec/width/alignment/endian と section 粒度、認証 root と移行互換期間、関係別 index と永続化/再構築、意味 bank canonicalization、session/package 共有と residency 制限、圧縮閾値である。将来の移行では明示的 format adapter で JSON の read/export を維持し、物理 digest を既存の意味 hash class と分離する。JSON hash を binary hash と読み替えず、authoritative error 後に黙って fallback しない。任意の dual-write は後続契約の下で atomic かつ projection 検証付きとする。
