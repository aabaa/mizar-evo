# Source sequent checking

英語正本: [source_sequent](../en/source_sequent.md)。

`check_source_sequent` は実パーサー witness と現行 disk を照合した source context を
必須とする。構造だけの lowering はこの context を持たない。完全な定義・定理構造と
source symbol environment を再検査し、不変な `SourceSequentCheck` を返す。
primitive は processor 所有の object、set、membership identity のみであり、
競合する root や未対応構文は結果を生成する前に拒否する。綴りだけで意味を与えない。

結果は source/module、解決済み述語・定理 symbol、source range、scope ごとの
binding 型、formula/term occurrence table を公開する。id は結果内で局所的であり、
formula は既存 `FormulaKind` を使う。量化には明示的な型 guard、述語展開には
guarded iff を保持する。引用した定義だけを前提に含める。
consumer はこの不変な結果から lowering し、候補データとの一致を再検査する。

証明を受理する経路ではない。一般 root 選択、Kernel の候補証拠検査は
各所有 phase に残す。テストは実際の Base client、包含削除、前提権限と上限、
競合、型、provenance、束縛変数名の変更、決定性を検査する。

`check_predicate_contract` は公開定義単独のソース全体を検査する。
`check_imported_source_sequent` はその検査とローカル定理の検査を共用する。
一つの import、定理と明示的な引用を要求し、すべての述語出現と引用が同じ元宣言を
参照することを確認する。定義元ソースと引用側の範囲を保持し、定義の同値式だけを
証明の文脈に含める。

`check_module_references` は別途 `ModuleResolver` から entry module の元の参照箇所を
取得する。import 先の package/module identity と symbol anchor から元の宣言を選ぶ。
引数なしの Functor 項には綴りが一致する単一トークンのパターンと展開後に object/set
となる結果型を要求する。結果ガードの証明は定義側の責務とする。二項述語の仮引数は
pattern 順、Algorithm は parameter 順であり、定義の外側の束縛から object/set 型を
得る。仮引数の重複、template、複合型、複合実引数はこの限定 profile の対象外とする。
単純な実引数には外側の束縛が必要で、set から object への widening のみを認める。
個数違反は `checker.arity`、束縛・型違反は `checker.operand-type`、未対応の適用構造は
`checker.unsupported-application` とする。membership は解決済み core identity を使う。
引用は証明本体を調べずに対象宣言を照合する。同じ occurrence table を返すこの検査は、
証明・contract・本体の妥当性検査・実行の受理権限を与えない。

## ヘッダーの透過的な型

object/set の適用ではロック済みソースの別名の束縛を再検査する。可視な元宣言を選択し、
近い値束縛と未実体化のテンプレート仮引数による遮蔽を尊重して型引数を再帰的に展開する。
実引数は呼出し側で解決する。消去される値引数も代入後の定義域と照合する。
直接記述と同じ版付き `BuiltinId` で比較し、その後で既存の widening 規則を用いる。
宣言・使用の違反は `checker.alias.*` の理由を保持する。import した証明の構文・受理要件は変えない。

## ローカル定義

`check_public_statement` はロック済みの入口モジュールで元の記号から公開定理を選ぶ。
可視な文脈はインポート、再公開、透過的な型別名と定理に限る。各量化変数に
[ヘッダーの型展開](#ヘッダーの透過的な型)を適用し、展開後の領域でオペランドの型を検査する。
API 比較用に組込み演算の閉じた論理式と、未使用変数を含む束縛順の領域を返す。
証明部分を除外する。宣言列、仮定、引用、受理済みの主張は生成しない。

空の列挙集合は `DefinitionExpr::EmptySet` とする。非空の場合は現在のスコープで各要素を
記述順に解決し、構造上の重複を除いた項を正規順で `DefinitionExpr::Enumeration` に格納する。
object 型の要素を許し、結果の静的型は set とする。列挙内でも定義中の記号への自己参照は
`checker.definition.circular` として拒否する。

`check_definition_interfaces` は比較用に局所定義ブロックを再検査する。
各述語、関手、属性、モードの候補に、仮引数と量化変数の束縛順の領域、
パターンの種類、先頭記号、定義ラベルを対応付ける。ガード、仮定、各分岐、
性質を含める。適用先を引くため非公開項目も宣言順に保持する。インポート、
他の宣言との混在、オーバーロードは拒否する。証明責務の充足や証明根拠の提供は行わない。

`check_source_definitions` は同じ edition と symbol の照合後、順序付き `DefinitionItem` 候補を封じた `DefinitionSequence` を返す。適用の添字は同じ source 内の先行 symbol を指す。仮引数は記述順、量化変数は別の識別子を持つ。Attribute の末尾は主語であり、Mode は完全な右辺ガード上で主語を抽象化する。set と Structure は object に拡大できる。Structure から set への拡大は認めない。

ローカル定義ブロックでは、既定値がなく名前の異なる set 型の格納フィールドからなる
Structure を一つ宣言できる。先行する組込み set 型の `let` 束縛には異なる名前を付け、
角括弧内に宣言順に一度ずつ記す。`DefinitionSequence::structure` は宣言ごとに
[検査済みのメンバー](source_structure_semantics.md)と未使用の添字を含む仮引数のスコープを保持する。
宣言順を保ち、引用や Mode は提供しない。使用時は公開された添字をすべて角括弧内に指定し、
呼び出し側のスコープで set 型の項として解決する。順序と重複を保持する。
パラメータのない Structure には添字を指定できない。

コンストラクタでは各格納フィールドに名前を付け、set 型の項を一つずつ指定する。
記述順に引数を検査し、`DefinitionExpr::Constructor` は先行する Structure の宣言位置、
順序付きの添字列、宣言順の全フィールド値を保持する。後続の射影で使わない値も保持する。

述語の仮引数と全称・存在量化の束縛変数には、先行する Structure を使える。
宣言を添字列とその後に続く束縛変数に適用した式をガードとする。
述語の仮引数の型では先行する set 型の仮引数を添字に使える。
呼び出しの実引数を代入してから、Structure の宣言位置と添字列を照合する。
束縛変数またはコンストラクタ項の直接のフィールドについて、`DefinitionExpr::Select` は
宣言位置、添字列、メンバーの位置、対象の項を保持する。フィールドの静的型は set とする。
存在量化では各束縛変数のガードと本体をこの順に連言で結ぶ。
セレクタ呼び出しと連鎖アクセスは未対応である。

二項中置述語と `P(A)` や `P(A,B)` のような前置述語の新規宣言を扱う。
前置述語の適用では引数列の括弧の有無にかかわらず、実引数の記述順と重複を保つ。
再定義は二項に限る。名前付き functor、属性付き set、Mode 適用、先行する存在証明の引用、閉じた定理も扱う。再定義は元の root を保ち、ラベル指定がない場合は radix が厳密に狭まる一意な対象を要求する。局所束縛 `core` は適用と再定義対象の同名の修飾子を隠す。保留中の自己参照は宣言追加前に拒否する。各枝のガードを保持し、全明示条件の論理和の否定を残余とする。import、別名、再帰、実行による正当化は扱わない。[Kernel](../../mizar-kernel/ja/checker.md) が証明を検査する。

### 符号付き属性と登録によるビュー

条件付き登録と関数項の登録では解決済みの主語を保持し、ガード付き定理を証明義務とする。
先行宣言の明示的な引用と属性なしの set パラメータを扱う。条件付き登録の主語には
パラメータの後に独立のスロットを割り当てる。独立の存在証明には存在登録のみを用いる。

選択済みの関数適用木、宣言された Mode、符号付き属性の接頭引数からパラメータを照合する。
後二者では変数の順序を保つ。同じスロットには解決済みの同一の項を要求し、静的な型が
set でない変数は除く。完全な代入をすべて保持し、未束縛のスロットがあれば発火させない。
束縛済みの実引数も含め、`for` のガード全体が前提となる。

[局所的な証明検査](../../mizar-proof/ja/status.md)後、`DefinitionSequence::check_registration_views`
は同じ値の set への各 `qua` を先行する有効な規則で検査する。変数の宣言ガードまたは
選択済み関数項の実引数を代入した結果ガードを初期事実とする。元の型を保持し、出現、主語、
属性、順序付き実引数ごとに正負の事実を区別する。論理上の仮定を初期事実には使わない。
結論を分割して両極性を保持し、[閉包と再生](cluster_trace.md)の完了後にのみ利用する。
再生済みのキーから新しい代入を見つけ、常に元の初期事実から閉包を求める。結合ごとの代入数は
生成事実数の上限まで、候補の比較総数はその上限と深さの上限の積までとする。上限を超えれば
ビュー全体の検査が失敗する。数学的な項は変えない。

[ロック済みの登録ヘッダー](../../mizar-resolve/ja/imports.md)には証明状態がなく、
インポートだけでは局所規則を有効にできない。

### インポートした登録によるビュー

`check_imported_definitions` は利用側から各宣言元の[ロック済みの import](../../mizar-resolve/ja/imports.md#locked-source-interfaces)
をたどり、可視な元宣言に依存順で重複しない項目番号を一度だけ割り当てる。
各モジュールでは自身の別名、取り込んだ公開宣言とラベル、局所の先行宣言を参照できる。
非公開の依存先も Kernel の列に残す。非公開の存在登録を含む宣言元の取り込みは未対応とする。
`DefinitionSequence::imports_registration` は利用モジュールと元の symbol ごとの可視性を表す。
これだけでは登録を受理しない。
[検査後](../../mizar-proof/ja/status.md#インポートした登録の証拠)、`check_module_views` は元の symbol と
resolver ID を保持し、データベースをまたいで一時的なトレース ID を割り当てる。
ラベルやフィンガープリントの一致だけでは対応を認めない。

各モジュールの初期環境には可視で検査済みの条件付き登録と関数項の登録を入れる。局所規則はソース順に
検査が完了した時点で加える。存在証拠は対応する型の居住性にのみ使える。利用ごとに固定した出現、
主語、ビュー、選択済み関数適用に対して元のパターンを再生する。順序を保った完全な代入、
全ガード、符号付き前提とその非循環な根拠を検査済みの命題と照合してから正確な結論を加える。
宣言元をまたいで同じ[上限付き閉包](#符号付き属性と登録によるビュー)を計算し、最初の根拠を
インポート順に依存せず決定する。必要な証拠の欠落、閉包の未完了、再生の不一致があればビューを認めない。
宣言元の事実を利用側にコピーせず、後の項目で先の利用を正当化しない。

## Public Enum Policy

| Public enum | Compatibility policy |
| --- | --- |
| `DefinitionRole` | `#[non_exhaustive]` 未対応の役割を拒否する。 |
| `DefinitionExpr` | `#[non_exhaustive]` 未対応式を拒否する。 |

この module が所有する exhaustive public enum exception はない。
