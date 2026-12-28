# モジュール: imports

> 正本は英語です。英語版: [../en/imports.md](../en/imports.md)。

状態: task R-009 は、すでに解決済みの canonical candidate 上で canonical import graph
construction と cycle rejection を実装する。task R-010 は、alias binding、
relative-prefix interpretation、namespace/package binding、明示的な unresolved-import
recovery を graph layer へ供給する resolver-owned source-shaped path candidate seam を
実装する。構文木からの import 収集は以下の限定 producer が所有する。
回復 directive 全体の収集は後続 resolver 作業に残し、限定 module forwarding は下記で扱う。

## 目的

このモジュールは、resolver が所有する semantic import / export resolution を
仕様化する。parse 済みの import/export directive 形状と phase 0 の module index
から、決定的な import graph、`ResolvedImport` entry、`ResolvedExport` entry、
および回復可能な unresolved-import record を作る。

通常の名前解決では source text の pre-scan、tokenize、parse、package discovery、
source file loading、build-side module index construction を行わない。frontend
preprocessing は、tokenization が暫定 lexical summary を読み込めるように、
candidate import stub を浅く pre-scan できるが、それらの stub は正本ではない。
semantic import resolution は resolver output を公開する前に、`SurfaceAst` から
すべての import を再検証する。独立した[原本モジュールの比較](#原本モジュールの比較)
だけが、呼出側のテキストに対して lexer と frontend parser を直接呼び出す。

## 暫定 frontend 候補

`ImportPathCandidate::from_frontend_imports(&LexicalEnvironmentRequest)` は、
信頼された未変更の事前走査 stub から `Option<Vec<Self>>` を返す。
要求順を ordinal とし、構成要素、相対接頭辞、別名と範囲、stub 範囲を保持する。
source segment が一つなら直接パス、二つなら分岐の基底・メンバー範囲を保持する。
それ以外の個数、要求と異なる source id、逆転範囲では全件を拒否し、空入力は成功する。
ソース本文の認証や import の適法性判定は行わない。
要求には事前走査診断や AST 回復マーカーがないため、部分 stub は暫定のままであり、
回復なしの構文とは主張しない。既存候補の回復既定値は変えない。
正式な resolver 公開は `SurfaceAst` から import を再収集・検証する必要がある。
このメソッドは意味グラフ、字句 summary、artifact アクセスを提供しない。

## 構文木からの import 候補

`ImportPathResolver::resolve_frontend(&FrontendOutput<SurfaceAst>, &SourceUnit)` は信頼された未変更の frontend 出力と期待する source から `Option<ImportPathResolution>` を返す。source の一致、source identity、AST/key、全体で recovery がないこと、alias/branch の由来と本文の token framing を含む parsed/prescan import 全件の順序付き対応を要求する。source の package/module identity を用いて既存 path resolver で解決し、未解決 path は型付き結果、対応不正は None、空 prelude は空の解決結果とする。AST-key の存在は封印済み由来を証明しない。currentness、親の認証、E0022-only 継続を含む診断 admission は driver/IR に残る。完全な graph、summary readiness、canonical storage や phase 完了の根拠にはしない。

`ImportPathCandidate::from_surface_ast(&SurfaceAst)` は信頼された未変更の
parser 出力から `Option<Vec<Self>>` を返す。表現された `Root` →
`CompilationUnit` → `ItemList` をたどり、直下の import prelude をソース順に
収集する。入れ子の directive をモジュール import に昇格しない。
正常な import なしの単位は空ベクターを返す。根の連鎖の欠落・未対応形状、
非 import 項目より後の import、回復中の最上位項目、不正または回復中の import
部分木は全件拒否する。最上位の ErrorRecovery ノードも含む。この AST だけでは
スキップされた遅い import と別のスキップ構文を区別できないためである。
他の表現された非 import 項目の内部にある回復は射影の対象外とする。
たどる import ノードと由来には、
AST と同じ SourceId、順序が正しく親の範囲内にある範囲、実在する子参照を要求する。
これは構造上の由来の確認であり、本文・UTF-8 位置・任意 AST の認証ではない。
ソース読込、parser 回復、封印済み出力への束縛は既存の所有者に残す。

既存 parser 形状から直接・相対パス、別名宣言、分岐メンバーを読む。
回復フラグに加え、import キーワードと終端セミコロン、カンマによる完全な区切り、
`as` 別名の完結、分岐の記号と閉じ波括弧を確認する。parser 診断が回復ノードを
残さない場合もあるため、残った構造上の子だけを見て欠落構文を正常な候補にしない。
候補範囲、生のパス要素、相対接頭辞、別名と範囲、展開した分岐の基底・
メンバー範囲を保持し、prelude 全体で連続する ordinal を付ける。
未対応形状から候補を創作せず拒否する。収集後は既存の意味的パス resolver を使い、
このメソッドでは存在確認、namespace 束縛、別名の適法性、公開範囲、循環を判定しない。
稼働中の declaration-symbol runner は独自の AST 走査を持たず、この producer を使う。
これは正常な import の部分集合であり、Pass A 全体の回復 directive 表現、
公開診断、resolver 出力公開は実装しない。既存の分岐・別名・回復ソース fixture の
意図は保ち、空・混合 prelude、相対形、最上位境界、不正構造、source/range 不一致を
言語仕様に新しい主張を加えず producer テストで確認する。

## 原本モジュールの比較

`compare_original_predicate_owner` は呼出側が固定した原本と
`ComparisonModule` の情報を照合する（§§12.3–6）。呼出側が Git ツリーと
各原本の SHA-256 を確定する。ツリー、リポジトリ内の完全パス、セッションの
テキストハッシュ、ソース ID の一意性を確認する。相対 import と明示的な別名を
出現順に構文木の UTF-8 範囲と照合する。取込元のディレクトリから対象を導出し、
パスの欠落、修飾名の衝突、循環は宣言を調べる前に拒否する。

依存順に、ラベル付き前置述語と前置数学関手、名前が重複しない `set` 型の
格納フィールドだけを持つ単純な構造体、通常の定理宣言を収集する
（§§5.2, 9.1, 10.1, 16.2）。名前、宣言、パターンまたは命題の原本範囲を保持する。
引数と戻り値の単純な型名は `set` または先行する自モジュールの構造体か直接
import した構造体の一意な識別子に解決する。非公開宣言は自モジュール内に限定し、
公開シグネチャ中の非公開構造体型を拒否する。照合済みの公開字句情報だけを
メモリ上で直接の利用側に渡す。未対応の宣言と入れ子のフィールド型は
原本のバイト範囲を示して拒否する。

同一モジュール内または直接 import した一意な公開前置述語を選び、定理の命題
または述語の定義式中の無修飾の適用箇所だけを照合する。証明と再公開は対象外とする。
[被演算子の照合](../../mizar-checker/ja/source_sequent.md) は checker が担当する。
パッケージ、ロック済み resolver、公開要約、
証明、引用を生成せず、引数の型や
ガードも検査しない。

#298 の `compare_original_predicate_arguments` は同じ原本群で識別子の一致を
別途照合する（§§5.1–2, 5.7, 9.1, 12.5, 16.2）。`open theorem` の命題も位置の
特定だけに使う。各格納フィールドの型は宣言位置で `set` または自モジュールの
先行宣言か直接 import した一意な構造体に解決する。この順序で循環を排除し、
公開フィールドの非公開型、前方参照、未対応または曖昧な型を原本上で拒否する。
各適用の記述順を宣言の束縛順に対応させ、実引数に最も近い明示的な引数または
量化子の束縛を特定する。各選択の使用位置、元の所有者、メンバー、宣言と結果型を
順に記録する。変数単独でも最終型の一致を要求し、未知のフィールド、set からの
選択、構造体から set への変換を拒否する。証明、事実、引用、成果物、キャッシュ、
実行の根拠を与えず、ロック済みグラフの検査も変更しない。

#299 の `compare_original_formulas` は原本パス、ラベル、宣言範囲で公開の
`open theorem` の命題と述語の定義式を選ぶ（§§9.9, 14.3–5, 14.7, 16.7.1）。
括弧、全称量化の条件、存在量化のスコープ、型付き束縛位置、原始所属、
フィールド選択と各適用の記述順から仮引数への対応を含む式全体を保持する。
原本の台帳では前置の `not` と、左辺が set の束縛変数、右辺が set を返す
関手適用である `=` をそれぞれの演算子位置とともに保持する。失敗キーと
行の量化子は区別する。他の等式形は未対応のままとし、いずれの節も
台帳の証明義務を解消しない。
先行する自モジュールの宣言と直接 import した公開宣言から適用先を解決し、
非公開の適用先、型の欠落、未対応の部分式、所属の右辺が set でない場合を
拒否する。他の定義本体や証明部は根拠を与えない。

DG の明示呼出し専用の `compare_original_obligation` は、同じ原本群から
上記の三つの式を取得する（§§4.5, 9.9, 14.4, 14.7）。条件付き全称量化が
二重に続く命題について、外側の条件の呼出しを述語定義と照合する。
定義本体は存在量化で、その最初の連言肢がすべての証人を引数に含む
指定の補助述語の呼出しであることを要求する。呼出しごとに条件内も含めて
[型付き代入](../../mizar-checker/ja/source_sequent.md#比較専用の型付き具体化案)
を一度適用する。同名の束縛は原本の束縛位置で区別する。置換前の出現位置と
実引数の範囲を両方参照できるように、具体化した二つの式全体と原式を保持する。

コールバックに外側・証人・目標の束縛、二つの局所条件、仮の具体化結果と
未解決の目標を渡す。条件の欠落、余分な呼出し、名前付き符号化を含む
すべての関手を拒否する。`dg_` の合成テストで引数順の入替え、入れ子の射影と
これらの拒否を検査する。証人、定義の同値性、含意の検証は行わない。

Formal `fd43b57` の `TrDefinitionDeclarationBoundary` の条件は
`TrDefinitionIntroductionDef` のスロット 0,2,3,1,4 から 14 の順に対応する
（`goals` は `M`）。存在量化内の `TrSupportDef` の `O,D,K` には
`O,static_keys,stat` が対応する。第一の目標には末尾の同値式の右から左への
含意で各静的キーが `stat` に属することを示し、導入条件から
`L.declaration_event` への所属を導く必要がある。第二の目標は導入定義自身の
`K` と `L.extension_event` に関する末尾の条件に対応する。いずれも未解決である。
checker のロック済み定義のリプレイは通常の定理ヘッダーを要求し、
`tr_declaration_stamp` のような構造体引数を持つ関手を受け付けない。
さらに同関手の本体は set 引数の `fol_pair` に構造体を渡す
（staged_origins.miz 85–86）。照合結果をリプレイ、受理、引用、成果物、
キャッシュ、資格判定には使わない。

## 入力

- `SurfaceAst` の import / export directive node。source range、source order、
  recovered syntax marker を含む。
- 現在の module の canonical `ModuleId`。
- task R-007 の `ModuleIndexInput`。これは build-side `ModuleIndexProvider`
  contract によって backed される。
- current-workspace module の source-backed summary と dependency summary projection。
  artifact-backed dependency projection は R-024 の canonical な `mizar-artifact`
  `ModuleSummary` consumption が供給する。imports は artifact schema を定義しない。

parser が `SurfaceAst` node として表現できる場合、malformed / recovered syntax は
この phase に見える。parser が directive node を生成できない場合、resolver は
semantic directive を創作しない。

task R-009 の graph builder は path resolution の後から始まるため、canonical source /
target module identity だけを受け取る。その node universe は、builder に明示的に渡された
source module 集合と、その canonical import target である。graph ordering に参加すべき
zero-import module は、空の candidate set として明示的に渡す。unknown source / target
module は invalid builder input であり、最終的な semantic unresolved-import recovery は
task R-010 が所有する。

## 出力

import phase は次を生成する:

- semantic import resolution に参加する各 module の import-graph node。
- 現在の module から、成功裏に解決された dependency module への import edge。
- 解決済み acyclic graph node に対する決定的な topological order。
- syntactic import candidate ごとの `ResolvedImport` record。source range、
  source-order ordinal、利用可能な場合の canonical target module、任意の local
  alias、resolution status を含む。
- syntactic export candidate ごとの `ResolvedExport` record。source range、
  source-order ordinal、利用可能な場合の canonical target、resolution status を含む。
- failed path spelling、source range、failure class、後続診断に有用な partial
  namespace/package candidate を保持する unresolved-import record。

unresolved import は module を abort しない。resolver は failure を記録し、
利用不能な graph edge と imported export surface を省略し、独立した import、
export、local declaration の処理を継続する。

現在の `ResolvedAst` data shape は、spelling、range、failure class を持つ最小の
unresolved-import record を含む。以下で述べるより豊かな unresolved field は
task R-009 と R-010 の設計目標であり、実装は semantic contract を変えずに段階的に
着地してよい。

## 2 pass contract

### Pass A: candidate collection

candidate collection は、parse 済みの module-level import / export directive node を
source order で歩く。parser が `SurfaceAst` に表現した syntax だけを記録する。

各 import declaration について、Pass A は次を記録する:

- source range と source-order ordinal。
- 生の module path component。
- relative prefix（`.`、`..`、または none）。
- 任意の alias spelling と alias range。
- directive が malformed だが表現されている場合の recovery state。

branch import は branch member ごとに 1 candidate へ展開する。展開後の各
candidate は、precise member span と共有 base path provenance の両方を保持する。
これにより、source context を失わずに正確な member を診断できる。

Pass A は module existence、package identity、alias legality、visibility、
export validity、cycle を決定しない。

### Pass B: semantic validation

semantic validation は、収集した candidate を `ModuleIndexInput` に照らして解決する。
これは次を行う:

- absolute import を build-side module index の namespace root と namespace binding
  によって map する。
- relative import を current module identity から map する。
- alias を local namespace spelling として bind する。
- 現在利用可能な symbol/export summary の範囲で export target と private-item
  restriction を検証する。
- 解決済み module import の import graph edge を構築する。
- import cycle を拒否する。
- resolved / unresolved record を決定的順序で出力する。

frontend import stub と暫定 lexical summary は、parse 中の token classification の
理由を説明できるが、semantic import legality を検証しない。frontend と resolver が
食い違う場合、後続の semantic phase に対しては resolver output が正本である。

semantic validation が、frontend processing 中に暫定 lexicon entry を提供した import
を拒否した場合、resolver output は downstream consumer が依存する token
classification を tainted と印付けできるだけの provenance を保持しなければならない。
batch verification は tainted lexicon provenance に依存する semantic commitment を
抑制する。LSP recovery は navigation と後続 diagnostics のためにその tokenization を
使い続けてよい。

## module path resolution

import path resolution は次の順序に従う:

1. `.` または `..` を持つ path は current module と package に対する relative path である。
2. first component が build-side module index の namespace root または package-name
   binding と一致する path は cross-package であり、その binding を通じて解決する。
3. namespace binding と一致しない unprefixed path は package-local であり、current
   package に対して解決する。

cross-package import は `ModuleIndexInput` に対応 package を問い合わせ、残りの path
component を canonical module identity へ解決する。local import alias と source spelling
は canonical `ModuleId` の一部ではない。

package-local import と relative import は current module の package と path だけを使う:

- `.` は current module が属する module directory から解決する。
- `..` は current module が属する module directory の parent から解決する。
- unprefixed package-local path は current package root から解決する。
- package root からの escape は invalid である。

resolver path candidate は、現在の `ModulePath` 文字列表現の `.` separator によって
module-path component を encode する。この component encoding は task R-010 の
resolver-side seam であり、parser syntax の所有権は `mizar-parser` /
`mizar-syntax` に残る。

branch import member は base path の absolute / relative context を継承する。現在の
grammar が提供するのは `.` と `..` だけである。より深い relative prefix の resolver
挙動は、parser syntax が変わるまで範囲外である。

unprefixed first component が package-local module component と namespace/package
binding の両方に解釈できる場合、cross-package import のために namespace binding が勝つ。
同じ first component を持つ package-local module は明示的な relative import で到達できる。

package-local fallback は、reserved namespace root と package-name binding のどちらにも
一致しない場合にだけ適用される。reserved namespace root が一致したが binding がない場合、
import は unknown namespace/package として unresolved になる。package-name または
namespace binding が一致したが残りの module path が未知の場合、import は unknown module
として unresolved になり、resolver は package-local path へ fallback しない。

## alias binding

alias は imported module の local namespace spelling である。canonical module
identity、exported module identity、graph order、artifact identity を変えない。

alias binding rules:

- `as` のない import は canonical final module path component を通じて見える。
- `as Alias` のある import は importing module 内で `Alias` を通じて見える。
- 同じ canonical module へ解決される duplicate import declaration は source record
  として保持する。一方 downstream import closure は canonical graph edge を 1 つだけ使う。
- 異なる canonical module を指す duplicate alias は決定的に拒否する。task R-010 は
  conflict している alias group のすべての member を unresolved とし、その alias group
  について graph edge を出力しない。
- reserved namespace root と衝突する alias は、task R-010 が決定的に拒否する。
- 既に bind 済みの imported namespace spelling と衝突する alias は、後続の import/name
  integration がそれらの namespace binding をこの phase に提供してから決定的に拒否する。

resolver は alias conflict について crate-local failure class を保持してよいが、
resolver diagnostic-code gap が閉じるまで public diagnostic code を創作してはならない。

task R-010 の source-shaped candidate は、caller が提供した場合、明示的な alias range、
branch base/member provenance、parser-recovery flag を保持する。これにより、resolver が
parser syntax traversal を所有せずに diagnostic provenance を保てる。

## export resolution

`ResolvedExport` は semantic validation 後の export directive を表す。

resolver は次を検証する:

- exported module path が既知 module に解決されること。
- exported import alias が成功裏に bind された import を指すこと。
- re-exported module と symbol が、利用可能な summary に従って public であること。
- private item が export surface に copy されないこと。

詳細な symbol / label export validation は、後続の name、label、symbol task とともに
成長する。それらの table が存在するまでは、この phase は checker-owned fact を
捏造せず、unresolved または pending export target を記録する。
export failure record は、public resolver diagnostic code が仕様化されるまで、
unresolved export target と illegal private re-export を crate-local failure class として含む。

## cycle policy

import graph cycle は forbidden である。module import edge を解決した後、resolver は
strongly connected component を検出する。複数 module を持つ component、または
self-edge は cyclic として拒否する。

cycle record は決定的である:

- cycle 内の module は canonical `ModuleId` で並べる。
- edge は source-range offset、stable source-file proxy としての source module、
  次に canonical target module で並べる。
- cycle record は、最初に保持された cycle edge の source-range offset、
  stable source-file proxy としての source module、target module、source-order ordinal で並べる。
  R-009 ではすべての cycle record が同じ crate-local cycle failure class を持つため、
  source position が等しい場合はその edge candidate key を直接使う。

cyclic import は、影響を受ける graph edge を後続の import / name resolution から
利用不能にする。拒否された cycle の外側にある acyclic module は引き続き利用可能である。

topological order は解決済み acyclic module だけを含む。R-009 は accepted
`ImportGraph` の node list と edge list もその acyclic portion に限定する。cyclic
module は caller が後続 phase の degraded 処理を決めるまで `ImportCycle` record に
保持する。unresolved module import と拒否された cyclic component はその order から省き、
source provenance を持つ unresolved/cycle record として保持する。同時に ready になった
module は canonical `ModuleId` で並べる。

task R-010 は、task R-009 の canonical graph builder を呼ぶ前に unresolved path
candidate を filter する。未知の canonical module は引き続き direct graph builder input
として invalid である。

## unresolved import

unresolved import は first-class な resolver output であり、欠落 entry ではない。
各 record は次を保持する:

- 元の source range と path spelling。
- parse 可能な場合の normalized path component と relative prefix。
- source-order ordinal。
- failure class。
- failure までに見つかった partial package、namespace、module candidate。
- 該当する場合、parser から継承した recovery state。

仕様 §22.3.5 は import の意味 6 件に E0220～E0225 を割り当てるが、driver 所有の E0022-only 診断専用継続による E0220～E0224 射影以外では record を crate-local に保つ。E0225 の registry 採用は後続とする。
必須 class には unknown namespace/package、unknown module、package root から escape する
relative import、malformed recovered directive、duplicate alias、alias/root conflict、
unavailable dependency summary、illegal import candidate state、import cycle が含まれる。

task R-010 の interim `ImportPathResolution` は、この recovery information のうち
path-candidate subset を resolver-owned source-shaped record として保持し、成功裏に
解決された record だけを `ModuleImportCandidates` へ射影できる。dependency-summary
failure と cycle failure は、別個の後続または graph-layer record に残る。既存の
`ResolvedAst` import table は task R-004 由来の最小 unresolved import shape をまだ含む。
完全な `ResolvedImports` integration は、ここで創作せず、後続の source-walk と
import/name task と pair する。

## 公開診断射影の前提

[仕様 §22.3.5](../../../spec/ja/22.error_handling_and_diagnostics.md#2235-モジュール-import-解決) が draft 件数、source 範囲、識別、batch 全体の変換規則を所有する。producer は実際の現行 parser 出力を読込み済み本文、snapshot、module 識別子に結合する。`from_surface_ast` は構造を調べるが本文を認証しない。循環射影は参加する全 source と保持済み graph edge も必要とする。builder の既存の offset 優先 cycle 順序は変えない。

下位テストでは実ソースを `MizarParserSeam` で解析し、AST import 収集、型付き module index による解決、graph 構築を検査できるが、driver 公開の証明にはならない。

| 意味 | ソース seed と必要な index 設定 |
|---|---|
| E0220 | `import mml.no_such;`、`mml` root 束縛なし |
| E0221 | `import dep.missing;`、`dep` を package に束縛し `missing` module を登録しない |
| E0222 | root module `app.main` から `import ..common;` |
| E0223 | `import dep.logic as shared, .util as shared;`、`dep` 束縛と `dep.logic`・local `app.util` を登録 |
| E0224 | `import dep.logic as mml;`、`dep` 束縛と `dep.logic` を登録 |
| E0225 | `app.main` が `.util`、`app.util` が `.main` を import。別途 `app.main` が `.main` を import。local module 2 件を登録 |

同じ directive 範囲を共有する不在の `dep` 分岐 member 2 件、別名 peer の重複、source をまたぐ循環の結合、自己循環、入力順の入替えも検査する。comment と複数 byte 文字の後の正確な source slice を確認し、他の SourceId、逆転・範囲外・UTF-8 境界外の range、source 欠落、snapshot 混在、未知・未割当 class、draft 構築失敗では batch の部分発行を拒否する。`mml` seed は仕様 §12.2.1 に従う。既存 source corpus が示すのは E0221/E0223 の意味だけで、公開 code はない。A28 Frontend が封印するのは正常出力だけであり、字句の事前解決が失敗 import AST の封印前に E0022 を発行し得る。driver の E0022-only 経路は、失敗出力を封印せず真正な実ソースから E0220～E0224 を射影する。一般の resolver と E0225 のテストには、完全な意味入力/graph 経路、workspace 字句 summary producer、残る registry/bridge 採用が引き続き必要である。

## determinism

resolution は、同等の source、module-index input、利用可能な summary に対して決定的である。

- source-order candidate は conflict check と user-facing provenance に使う。
- canonical graph edge は source-order conflict check 後に deduplicate し、source
  `ModuleId`、target `ModuleId`、保持した source provenance で sort する。cycle-record
  edge は source-range offset、source module、次に canonical target module で sort する。
  cycle record は最初に保持された cycle edge で sort する。
- `ResolvedImport` と `ResolvedExport` record は source-order ordinal を保持し、
  決定的 iteration を公開する。
- unresolved record は source-order ordinal、source range、failure class、stable
  candidate key で sort する。cycle record は source range、failure class、stable
  candidate key で sort する。

## 公開 enum の前方互換性

task R-026 は frontend task 25 の public-enum decision procedure をこの module に適用する。
`imports` が所有する公開 resolver enum はすべて forward-compatible API surface であり、
`#[non_exhaustive]` を維持しなければならない:

- `ImportPathPrefix`
- `ImportPathFailureClass`
- `ImportGraphBuildError`

この module は exhaustive な公開 enum 例外を所有しない。下流 consumer は wildcard
または fallback arm を持たなければならない。resolver 内部の match は、仕様化済みの
挙動を実装する範囲で、現在表現されている variant に対して exhaustive でよい。

## boundary notes

- parser と syntax crate は directive syntax と recovery shape を所有する。
- frontend と lexer crate は shallow pre-scan、tokenization、暫定 lexical summary を所有する。
- `mizar-build` は package planning、module discovery、namespace binding、build-side
  module-index provider を所有する。
- resolver は semantic import/export validation、graph edge、alias binding、
  cycle rejection、unresolved-import representation を所有する。
- checker、type、proof、artifact crate は後続の type fact、proof fact、永続 artifact
  schema を所有する。

## Published import view

`ImportPathResolver::publish_frontend(output, source, summary_reader)` は同一 source の完全な import/export inventory を検証し、不変の `PublishedImportView` を返す。Reader は canonical module と optional な必要 interface hash を受け、呼出側が捕捉済み依存の取得を所有する。厳密な reuse は index/content/module/schema/interface と public typed lexical envelope を検証する。Alias は canonical identity を変えず、重複 source と競合/unresolved outcome を保持する。失敗 outcome の `visible_surfaces()` は unavailable とし、完全な空 view と区別する。

Resolved import は source binding と、非循環 module forwarding closure 上の canonical public summary を公開する。欠落/private/item-level/cyclic forwarding や依存不一致は対象 product を公開しない。消費した全 summary interface と source export の範囲/canonical target を保持し、foreign row を facade に移さない。`visible_symbols()`/`visible_labels()` は canonical row と resolver が計算した qualified component（import alias と row-relative namespace/name）を返し、forwarding でも facade 用 namespace は追加しない。表現不能な名前、namespace 不一致、label owner 欠落では view 全体を unavailable とする。

`compose_summary(source_base)` は source module/hash の一致、完全な visible product、未設定の forwarding/dependency を要求する。Source-owned row を保持し、明示 forwarding と消費 interface を加え、検証して interface hash を更新する。Source base の真正性は呼出側が所有し、checker/native acceptance や publication currentness は付与しない。

## Locked source interfaces

Resolver の `LockedWorkspace` は CLI の実行ごとに Build がロック・オフライン条件で取得した選択内容を読み取り専用で公開する。Driver は依存がなくソースが一つのローカルメンバーに限り、取得時のマニフェストとロックのハッシュ、期待するソースを照合して読み込む。依存のある場合は従来通り再取得する。鮮度の再検査は省略しない。ワークスペース試験で照会回数を確認し、各再検査で兄弟パッケージが一時的に変わるとシークエントを出さずに拒否する。

`ModuleResolver` は固定した Cargo metadata から
各 import 元 package の自分自身の root と依存名を読み、使用箇所の解析前に到達可能な
Session disk graph を構築する。`load_with_frontends` では読込み中に各モジュールの認証済み Frontend 出力とディスクの証人を参照できる。
失敗時は観測結果を破棄する。Frontend は依存順に直接 import と明示的な再公開の
public 記法を取得する。同じ綴りでも使用箇所で選択するため元の key を保持する。
仮想 core は edition に結び付いた primitive identity だけを提供する。明示 import または
再公開した core の summary は再生成した prelude と完全に一致する必要がある。
対象外の inline 述語適用は解決時に `name.unsupported-application` で拒否する。

Resolver は公開 header と label を published view と合成する。与えた canonical summary は
元の module、source hash、依存 hash を含む合成済み interface 全体に一致する必要がある。
Checker 用に元の宣言・束縛 node を保持する。`ModuleResolver::import_views` は各モジュール固有の
公開済みビューを依存順に返す。末尾は entry の `imports()` と同じビューである。
`references_and_selectors` はロック済みグラフ内で元のモジュールを選択する。
参照表ではそのモジュールの字句上の親、有効な局所宣言、可視 alias、
呼出しと述語記法の signature ごとの shadowing を使う。
前置述語の適用は先頭の述語名を一つの参照として扱う。述語、関手、モード、属性の
定義ラベルは定理・補題ラベルと引用の名前空間を共有する。
公開シグネチャに補題の役割と状態修飾子を残し、証明本体や証明済みの情報は与えない。
`references_in(Some(id))` はモジュールの import と字句スコープを保ち、参照箇所を一つの Algorithm に限定する。無修飾の引用では現モジュールの
完了済みの宣言を優先する。複数の別名や再公開を経ても可視な同一の宣言元は一度だけ数える。
修飾の有無にかかわらず、
引数なしの Functor と名前付き前置適用を区別する。元のパターンを照合し、局所宣言と
import した Functor の引数の型を結果型とは独立に比較する。Algorithm とも区別する。
`ModuleResolver::binding` は字句スコープ上の型または型推論する局所変数の束縛ノードを返す。
ensures 節の `result` はその Algorithm の戻り値型に結び付く。公開名がなくても非公開宣言の使用は拒否する。
隠れた修飾名で import に再試行しない。
解決は証明の受理権限を与えない。
[関手の性質の節](symbols.md)は元の定義に属し、公開記号や受理済みの法則を追加しない。

`ModuleResolver::source_collection_binder` は対応する反復本体の単純参照について、
可視範囲で最も近い集合反復変数の宣言トークンを `Ok(Some(id))` で返す。
局所変数や範囲反復変数が同名の変数を隠す場合など、該当する束縛がなければ `Ok(None)` を返す。
未対応のスコープでは `name.unsupported-scope` を返す。
このソース照会は型、証明受理、実行資格の根拠を与えない。

`ModuleResolver::public_inventory` は型別名、定理、述語、関手、属性、モードの公開行を返す。
型別名のテンプレート仮引数を扱い、明示的な可視性指定に従う。定義の仮定と
後続の節は別の行にしない。
未対応の項目や別名展開の失敗があれば一覧を返さない。論理式や定義の意味の
確認は引き続き Checker が行う。

`ModuleResolver::alias_binding_type` はまず使用箇所が属するモジュールで通常の値束縛を調べる。
検証済みの親関係をたどり、その箇所を囲む定義だけを調べる。
より内側に値束縛がなければ、先行する未具体化のテンプレート仮引数が同名の外側の宣言を隠す。
Checker は別名、修飾子、値の実引数にこの探索を使う。

Mode、属性、関数、構造体の先頭記号には公開された字句上の綴りを使う。
パラメータ、既定値、プロパティのない公開構造体は、すべての格納フィールドを
宣言順に含む一つのシグネチャを公開する。セレクタは元の構造体に属する。
シグネチャを読み込んだだけでは構築やフィールド参照は認められない。
`ModuleResolver::plain_structure` は無修飾の型を宣言位置で解決する。
先行するローカル宣言を優先し、そのモジュールで可視な公開宣言を元の記号ごとにまとめる。
同名宣言の優先順位は構造体の記号列を含めて比較する。トークンだけを返す `signature` はこの引数型を拒否する。
束縛済みの構造体変数は同名のモジュール修飾子を隠す。
`it` はその関手の分岐のない `means` の式内に限って束縛する。

Algorithm の構造体結果にも元の宣言記号を使う。証明ブロック内の命題ラベルは文の終了後から
同じブロックとその子ブロックで無修飾の引用に使える。競合を拒否し、局所事実はモジュールの記号表に載せない。
`let`、`consider`、`given` の変数は条件とブロック内の後続部分で有効になる。
`references_and_selectors` は修飾子を隠す型推論対象の局所変数のフィールドを Checker に渡す。戻り値だけに現れる場合も検査する。
`is_reexport_only` は import と export だけからなり export を含む場合に限る。

登録ヘッダには先行するパラメータを含め、証明状態を含めない。停止性付き定義の公開ラベルは元の Algorithm を指す。引用にはラベル、実行には通常の名前を解決する。インターフェースの現行性検査には再公開モジュールを含む読込済みソースを使う。

付随 checker root と入れ子 data call は本体 call と同じ固定した元の Algorithm 参照を使う。recipe 引数は生成 result を利用できる header scope で解決し、本体の局所名は利用できない。後続の通常の局所 theorem application と先行 theorem citation は既存の同一性を保つ。
