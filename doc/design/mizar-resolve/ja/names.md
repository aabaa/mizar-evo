# Module: names

source-variable の境界 path は非境界 wrapper を越えても同じ lexical parent 内で一意とする。未使用の child index を使い、衝突時は検査付きで使用済み最大値に1を加える。lexical prefix 包含を維持し、成分の overflow は InvalidShape で拒否する。

`resolve_registration_parameter` は引数の参照を同じ定義・登録ブロック内の先行宣言へ解決する。
builtin set の引数を対象とし、字句的な所有関係、順序、回復ノードを検査する。
新しい束縛・記号表現は生成しない。

`resolve_proof_occurrences(SourceVariableScopeInput)` は既存の sealed `ResolvedVariableScope` を返し、
Given/Consider の束縛と条件・子ブロック内の参照を所属ブロックの範囲で収集する。
旧入口は変更せず、追加するのは束縛種別のみで、式・文の payload は追加しない。

`SourceVariableScopeResolver::resolve_occurrences` は既存の束縛・参照 ID と生成変数の宣言型を保持し、
生成変数より前の mapper 参照を同じ内包表記のスコープ内だけで解決する。文・thesis は構築せず、従来の `resolve` は不変。
両 occurrence profile は、最も近い内包表記の mapper subtree 内に限り、裸の変数を2個持つ
正常な予約記号 `[x,y]` の application を受け入れる。operand は通常の Term 参照のままとし、
不正形・mapper 外の application と `resolve_proof_bindings` は対象外とする。
参照の取得のみで、tuple の型検査や内包表記の形成判定は行わない。

occurrence 専用の theorem/lemma 範囲にある数学的 Binder head は、末尾追加した `SourceVariableBindingKind::FunctionBinder` と body 内だけの lexical boundary を使う。head token 自体は入力側の source scope を保ち、宣言と body は新しい body scope を使う。実 head token の順序と fresh 宣言 identity を保ち、全 head の型を一意な先行する外側 let/reserve から取得してから同時に導入する。入れ子では fresh head の型を引き継ぎ、body 参照は最も近い head、自由参照は実際の外側 binding を選ぶ。
`ResolvedVariableScope::function_binders()` は source 順の `SourceFunctionBinderCandidate` の root・順序付き head token・入力 scope・最終 body を保持する。`SourceVariableBinding::function_binder_source()` は fresh head が選んだ外側 binding と最終的な物理 TypeExpression を返す。暗黙 Let の Reserve 型と入れ子 head は元の Let/Reserve 型 node を保ち、この対応から carrier や関数形成の根拠は得ない。
`SourceFunctionBinderPosition` は宣言の検索前に Mathematical・Pattern・Unsupported を記録する。Pattern は実 case・pattern root・branch・裸の名前の全出現を保持し、同名の反復と入れ子 Binder group も含む。Binder root と裸の名前の body、括弧だけをこの source 専用 intake の対象とし、名前は未確定の branch label であって captured Var UID ではない。fresh occurrence 解決は引き続き Mathematical 位置だけを認める。
DefinitionBlock 除外と既存 Inline capture profile を保つ。未対応の algorithm capture/reconstruction と reflection 位置を fresh mode へ切り替えない。occurrence receipt の thesis/statements は空のままとし、従来の `resolve` は所有範囲の Binder を body に平坦化せず拒否する。carrier の認証・期待型だけからの推論・関数形成・checker の意味上の credit は別段階とする。

> 正本は英語です。英語版: [../en/names.md](../en/names.md)。

状態: task R-012 は R-013 から R-016 に向けた resolver-owned name-resolution
contract を仕様化する。task R-013 は namespace lookup slice を実装する。対象は
resolved / unresolved import-alias record、reserved namespace root、
package-name binding、current-package fallback、internal namespace unresolved /
ambiguous record である。task R-014 は preliminary `NameSymbolProjection` seam 上で
ordinary symbol-name lookup を実装する。qualified / unqualified visibility、
declaration-point filtering、current-module shadowing、overload-group placeholder、
enabled builtin、deterministic `NameRefTable` outcome が対象である。task R-015 は
root-aware な internal name diagnostic record を実装する。対象は
`NameDiagnosticRootId`、primary / cascade role、unresolved import-alias root、
namespace/name dependent record、stable candidate payload、deterministic record
ordering である。task R-016 は source-shaped dot-chain finalization を実装する。対象は
`LocalTermScope`、`LocalTermBinding`、`DotChainCandidate`、`DotChainFinalizer` であり、
visible local term binding は namespace head を shadow して `DeferredSelector` を生成し、
shadow されない chain は leading path を namespace、final segment を qualified symbol として
解決する。public resolver diagnostic 向けの code range は既知の `spec_gap` のままであるため、
本書は diagnostic class、payload、ordering を仕様化するが、public numeric diagnostic code は
創作しない。

`resolve_proof_bindings` は native binding metadata 用の opt-in 経路である。
名前付き Witness の導入・定義 RHS 内の自己参照除外・形式間の同一 scope 重複検査を追加する。
既存 entry point の出力は維持し、native proof-scope 検証はこの経路の正確な結果も認証する。
証明結果を推論しない。
名前付き Reconsider の RHS では自身の binding を除外する。名前なし Reconsider は
元の Identifier を既存 binding への Term 参照として保持し、新しい名前を導入しない。
この opt-in 経路の inline capture は、定義名の scope を包含する lexical scope の
参照先だけを保持し、仮引数と本体内 binder を除外する。既存経路の capture 出力は維持する。


## 参照

この設計は、resolver-owned name contract を次から導出する:

- architecture 03 Step 4 と "Namespaces Resolve Before Symbols"。
- local variable / binder の scope と shadowing に関する spec chapter 4。
- scope、visibility、import、conflict rule に関する spec chapter 11。
- module namespace、import/export placement、visibility に関する spec chapter 12。
- selector-access syntax と selector-name restriction に関する spec chapter 13。
- overload candidate construction と checker-owned winner selection に関する
  spec chapter 19。
- diagnostic payload requirement と現行 resolver-code `spec_gap` に関する
  spec chapter 22。
- parser/syntax と resolver の dot-role handoff に関する appendix A。
- resolver-local `resolved_ast.md`、`env.md`、`imports.md`、`declarations.md`。

## 目的

names phase は import と declaration shell が存在した後、type checking、proof
checking、overload winner selection、selector type checking の前に、source name-use
site を解決する。source-shaped syntax と resolver-owned index を消費し、
`ResolvedAst` に明示的な name outcome を記録する。

入力:

- 現在の module の `SurfaceAst`。
- `imports.md` 由来の resolved import graph、resolved alias binding、
  unresolved import-alias dependency record。
- `declarations.md` 由来の declaration shell。
- current-module declaration の preliminary shell-derived symbol identity。
- source-backed fixture または summary が利用可能な場合の dependency symbol / namespace
  projection。これは後で `symbols.md` により精緻化される。
- qualified citation の namespace prefix に限る label scope。label resolution
  そのものは `labels.md` が仕様化する。

出力:

- qualified name resolution が使う namespace lookup result。
- resolver が試みた ordinary name-use site の `NameRefTable` entry。
- 明示的な unresolved / ambiguous symbol-name record。
- final symbol lookup 前に使う internal namespace unresolved / ambiguous record。
- selector 判断が checker/type information に属する dotted syntax の
  `DeferredSelector` record。
- deterministic ordering を持つ internal resolver diagnostic record。

## 境界

names phase は次を行ってよい:

- module namespace、import alias、namespace prefix、constructor name、
  user-symbol spelling、builtin prelude name の解決。
- 後続の overload / checker phase に渡す deterministic candidate set の構築。
- name-level visibility、shadowing、unresolved reference、name-level ambiguity の判定。

次は行ってはならない:

- type-directed overload winner の選択。
- inferred argument type による candidate ranking。
- cluster firing、coercion insertion、`qua` validity の判定。
- selector や structure field の type checking。
- namespace prefix を超える proof label validation。
- public user-facing diagnostic code の創作。

## Symbol Identity Handoff

R-011 の declaration shell は意図的に final `SymbolId` を割り当てない。それでも
name task は `NameRefTable` を raw string で埋めてはならない。R-014 が ordinary
reference の resolved result を記録する前に、resolver は declaration shell と
imported summary entry から preliminary symbol-identity projection を導出しなければならない:

- declaring `ModuleId`。
- declaration kind family。
- shell 由来の deterministic declaration ordinal または structural path。
- type checking なしに利用可能な source spelling または notation slot。
- 同じ spelling の declaration が複数共存し得るが `symbols.md` が final slot をまだ
  割り当てていない場合の overload/relation placeholder slot。

この projection は `resolved_ast.md` が要求する `SymbolId` shape と同じものを生成する
必要があるが、complete `SymbolEnv` entry ではなく、name reference のための resolver
identity である。R-014 はこの seam を `NameSymbolProjection` として公開する。
R-019〜R-021 は同じ identity を kind-specific signature、overload family、
relation link、exported summary data で精緻化する。declaration を semantic declaration
として表現できない場合、resolver は `SymbolId` を創作せず unresolved または ambiguous
result を記録する。

## Name-Use Site

resolver は、spelling が namespace、declaration、builtin、または selector 境界を
表し得る syntax node に対して name lookup を試みる。

| Surface node / role | name phase の挙動 |
|---|---|
| `NamespacePath` | 各 segment を module namespace、import alias、namespace child として解決する。 |
| `QualifiedSymbol` | leading segment を namespace path として解決し、target namespace 内で final symbol / constructor spelling を解決する。 |
| signature や statement 内の declaration reference | 参照 spelling と namespace のみを解決し、type meaning は defer する。 |
| selector に見える dotted chain | namespace と local-term の境界のみを決定し、selector type checking は defer する。 |
| builtin prelude spelling | edition で有効で、より早い semantic scope に shadow されていなければ `ResolvedBuiltin` として解決する。 |

parser recovery node や malformed path segment は捨てず、unresolved record として保持する。

## Scope Model

semantic lookup は次の tier を順に考慮する。

1. local proof / block / statement binding。
2. 現在の definition / theorem / template parameter。
3. use site で可視な current-module declaration。
4. 明示的に import された public symbol と namespace。
5. imported facade module を通じて可視になる re-exported public symbol。
6. active edition で有効な builtin prelude symbol。

通常の completed-item visibility を source 境界として維持する。[限定 algorithm body-call 候補 producer](symbols.md#planned-algorithm-call-dependencies) は、許可した body profile 内だけに definition-block 自己・相互再帰 scope (§20.8) を追加し、通常 lookup や typed/proof acceptance は変更しない。

通常の current-module declaration は、その declaration item が完了した後にのみ可視になる。
仕様上、指定された algorithm recursion scope の外では、後続 declaration への forward reference は許されない。imported summary は
base lexical environment を seed するが、semantic lookup は参照を確定する前に
import と visibility を検証する。

local binding は namespace component を shadow する。leading segment が local variable
または parameter として in scope の場合、後続の dot は namespace separator ではなく
selector syntax として扱う。resolver が term base を識別できるが selector field /
property の判定に type information が必要な場合、`DeferredSelector` を記録する。

overload 可能な declaration spelling は deterministic candidate set として収集する。
names phase は、type checking なしに利用できる事実に限り、namespace、declaration
point、visibility、symbol family、syntactic arity で filter してよい。overload winner は
選択せず、checker-owned overload ambiguity も報告しない。正当な same-spelling overload
set は ordered candidate、または 1 つの resolver-visible overload group として downstream
へ渡す。namespace/import/visibility conflict、または 1 つの overload-capable group として
表現できない candidate set だけが resolver-owned `Ambiguous` result として残る。

## Namespace-Before-Symbol Resolution

qualified reference は 2 層で解決する。

1. leading segment を namespace path として解決する。
2. target namespace の exported symbol table、または current module の場合は
   current-module visible table 内で final spelling を解決する。

namespace layer は、segment が失敗した後に symbol lookup へ fallback しない。失敗した
segment はその segment range を anchor とする unresolved namespace result を 1 つ生成し、
dependent symbol lookup は target を創作せず、失敗した namespace root を記録する。

alias spelling は local provenance にすぎない。解決済み identity は import alias ではなく
canonical `ModuleId` と `SymbolId` を使う。

## Namespace Lookup Precedence

task R-013 は leading namespace candidate が収集された後から開始する。local term
binding による shadowing は引き続き R-016 の dot-chain layer の責務である。後続の
dot-chain pass が first segment を local term と証明した場合、その segment に対して
namespace lookup は試みない。

namespace candidate は次の順で解決する。

1. resolved import alias を最初に考慮する。import resolution は reserved root と
   衝突する alias を拒否するため、resolver-visible な resolved alias はすでに
   alias-shaped provenance である。
2. unresolved import alias は reserved root と package binding より前に考慮する。
   そのような alias に依存する namespace candidate は internal
   `UnresolvedImportAlias` dependency、または duplicate import record が複数の
   canonical target を保持する場合は `AmbiguousImportAlias` を記録する。root /
   package / current-package lookup へ fall through しない。
3. reserved namespace root（`mml`、`pub`、`pkg`、`dev`、`ext`）は longest root
   binding で照合する。binding が存在しない場合、root の後の first segment、suffix
   が空の場合は root 自体を failing segment とする。
4. package-name namespace binding は longest-prefix matching を使い、
   current-package fallback より優先する。
5. current-package fallback は、import alias、unresolved import alias、reserved
   root、package-name binding のいずれも first segment に一致しない場合だけ試みる。
6. package が選択された後、残りの segment は indexed module を指さなければならない。
   missing module lookup は、選択された package にその prefix を持つ module が存在しない
   最初の segment を報告する。stale namespace/package provider state は user-facing な
   module miss ではなく crate-local `ProviderError` とする。

## Visibility And Shadowing

visibility は use site で解釈する。

- current-module code は declaration point の後に current-module の public / private
  declaration の両方を見られる。
- importer が見られるのは public declaration と正当な public re-export だけである。
- private dependency symbol は、provisional lexical environment に spelling が存在しても
  access 不可である。
- private symbol は current-module lookup には参加できるが、dependency-facing exported
  symbol table へ serialize してはならない。

shadowing は source と tier に依存する。

- local variable と parameter は同じ spelling の namespace prefix と ordinary symbol を
  shadow する。
- 同じ visible spelling の current-module declaration は imported declaration より先に
  考慮する。ただし overload candidate construction は、後続 overload rule が参加を許す
  imported candidate を保持してよい。
- qualification も overload-family relationship もない互換しない imported candidate が
  複数ある場合、任意に選ばず deterministic ambiguity にする。
- module path または alias による qualification は lookup をその qualified namespace に
  制限し、関係のない unqualified candidate を抑止する。

## Unresolved And Ambiguous References

失敗または曖昧な ordinary symbol lookup はすべて `NameRefTable` に明示する。
final symbol spelling へ到達する前に起きた namespace failure は、dependent name
reference または diagnostic から link される explicit internal namespace record とする。
task R-015 は `NameRefTable` を name outcome の source of truth として保ち、
crate-local diagnostic report を追加する。この report は unresolved / ambiguous name
reference、unresolved namespace path、unresolved import-alias dependency、ambiguous
namespace / import-alias root に deterministic `NameDiagnosticRootId` を割り当てる。
これは ambiguous candidate payload が deterministic な `SymbolId` candidate list である
現行 `NameRefTable` shape と一致する。

必須 unresolved symbol-name class:

- resolved namespace 内の missing symbol。
- inaccessible private symbol。
- recovered / malformed final spelling。
- higher semantic lookup tier が失敗した後に、edition で無効な builtin。

より早い semantic scope に shadow された builtin は、その早い binding に解決する。
unresolved builtin ではない。

必須 internal namespace unresolved class:

- unknown namespace segment。
- unresolved import または alias dependency。
- stale module-index provider state。
- recovered / malformed namespace segment。

必須 ambiguous class:

- 1 つの overload-capable group として表現できない複数 visible symbol。
- qualification を必要とする互換しない imported candidate。
- semantics を創作しなければ ranking できない recovered syntax の surviving candidate。

必須 internal namespace ambiguity class:

- 同じ alias または segment に対する複数 namespace binding。
- unique namespace target を妨げる import alias collision。
- semantics を創作しなければ ranking できない recovered namespace syntax の surviving
  namespace candidate。

checker-owned overload ambiguity は names-phase ambiguity ではない。すべての candidate が
1 つの overload-capable set の正当な member である場合、resolver は deterministic
candidate set または preliminary group identity を記録し、viability、specificity、
best-root selection は後続の type/overload phase に残す。

`NameRefTable` の ambiguous symbol candidate list は `resolved_ast.md` に従い、
canonical fully qualified name、module id、source range、local symbol id の順に sort する。
internal namespace candidate list は canonical module id、namespace path、source range、
stable variant name を使う。ordering は hash-map iteration や filesystem order に依存してはならない。

1 つの unresolved root は 1 つの primary resolver diagnostic を生成するべきである。
dependent node は root unresolved key へ link し、別個の原因を追加しない限り cascaded
primary diagnostic を出さない。namespace failure が unresolved import alias に起因する
場合、import dependency root が primary record になり、dependent namespace record と
failed-namespace `NameRefTable` entry は cascade record としてその root に link する。
recovered namespace record と recovered reference origin は resolver table に保持するが、
internal name diagnostic root / cascade からは除外する。

## Dot-Chain Finalization

parser と syntax crate は dot role を source-shaped のまま保持する。task R-016 は、
namespace qualification と selector access のどちらにもなり得る chain について、
resolver-owned semantic boundary を最終決定する。

実装 contract:

- local term binding は stable lexical `LocalTermScope`、declaration range、
  visible-after ordinal を持つ。use-site scope が binding scope と等しい、またはその
  配下にあり、binding が chain ordinal より前に visible である場合、その binding は
  in scope である。同じ spelling の binding が複数 in scope の場合、innermost scope、
  latest visible-after ordinal、declaration range の順で決定的に選ぶ。
- first segment が in-scope local term binding に解決する場合、その chain は selector
  syntax であり、その segment に対する namespace lookup は試みない。resolver は
  binding declaration node ではなく `DotChainCandidate` の use-site base term node を使って
  `DeferredSelector` を記録する。
- first segment が import alias、namespace root、package binding、または current-module
  namespace に解決し、local binding が shadow していない場合、resolver は final symbol
  segment まで leading chain を namespace-qualified として扱う。
- resolver が term base を識別できるが selector validation に type information が必要な
  場合、`DeferredSelector` を記録する。
- namespace と selector のどちらの解釈も不可能な場合、最初に決定的に失敗した segment で
  unresolved とする。
- malformed、recovered、single-segment の dotted-chain candidate は parser や checker の
  semantics を創作せず unresolved internal record として保持する。

この finalizer は handoff を記録する。selector field lookup、selector-call type checking、
type-directed overload winner selection、parser recovery decision は行わない。

## Diagnostics

external diagnostic specification が resolver code range を割り当てるまでは、name
diagnostic は crate-local/internal record のままである。次を含まなければならない。

- failing use site または segment の primary source range。
- 関連 import、declaration、candidate の secondary range。
- failure class または ambiguity class。
- attempted spelling と normalized namespace prefix。
- ambiguous lookup の deterministic candidate key。
- cascade suppression のための root unresolved key。
- 各 internal record の primary / cascade role。

diagnostic ordering は root primary range、primary-before-cascade role、failure /
ambiguity class name、attempted spelling、stable candidate key、record-local
range/name-reference tie-breaker を使う。public numeric code は
`doc/spec/en/22.error_handling_and_diagnostics.md` が resolver code ownership を割り当てる、
または委譲した後にだけ追加する。

## 公開 enum の前方互換性

task R-026 は frontend task 25 の public-enum decision procedure をこの module に適用する。
`names` が所有する公開 resolver enum はすべて forward-compatible API surface であり、
`#[non_exhaustive]` を維持しなければならない:

- `NamespaceResolutionOrigin`
- `NamespaceFailureClass`
- `NamespacePartialOrigin`
- `NameProjectionSource`
- `NameReferenceScope`
- `NameDiagnosticRole`
- `NameDiagnosticKind`

この module は exhaustive な公開 enum 例外を所有しない。下流 consumer は wildcard
または fallback arm を持たなければならない。resolver 内部の match は、仕様化済みの
挙動を実装する範囲で、現在表現されている variant に対して exhaustive でよい。

## Implementation Task 向け Planned Tests

R-012 は documentation-only change なので test は追加しない。後続 task は次を cover する。

- namespace segment lookup と missing-segment range（R-013）。
- qualified / unqualified visibility、shadowing、private access（R-014）。
- unresolved / ambiguous candidate ordering と cascade suppression（R-015）。
- selector-vs-namespace dot-chain finalization（R-016）。

## Resolver Task 277R1 template type-parameter identity

canonical [Task 277R1 contract](../../task_contracts/ja/RESOLVE-TEMPLATE-TYPEPARAM-277R1.md)
は、この既存 `names` owner に narrowly scoped parser-origin identity transport だけを実装する。
追加public name は `TemplateTypeParameterBindingId`、binding/link row/table、
`TemplateTypeParameterSourceCollection`、`TemplateTypeParameterSourceCollector` のみ。
`TemplateTypeParameterBinding` は `definition_block`、`parameter`、`binder`、`spelling`、
`source_range`、`source_ordinal`、link は `definition_block`、`type_head`、`identifier`、
`binding`、`source_range`、`source_ordinal` を持つ。binding-table `iter` は `(id, row)`、
link-table `iter` は row を返し、link ID は追加しない。

collector は `SurfaceAst`、`ModuleId`、`SurfaceResolvedArena` を受け、`new` と `collect`
の両方で既存 arena を revalidate し、既存 `SurfaceResolvedArenaError` だけを返す。direct
unrecovered/unbounded/single-binder `TemplateParameter` と same-owner Fraenkel generator
`TypeHead` 以外は default-deny。exact identifier token/text equality は
non-inferential structural admission check で、same-owner duplicate spelling は binding を
残すが ambiguous link は作らない。generic template lookup、alias/shadow resolution、
`SymbolId` / `NameRef` producer、diagnostic、type/sethood/checker meaning は追加しない。

全generator linkは全owner収集後にsource range/node identityでglobal sortし、dense ordinalを
再採番する。candidate `SetComprehension` subtree内の任意recoveryはlinkをrejectするが、
independently validなbindingは保持する。exact module/test metricとverification recordは
central contractがownする。

### テンプレート型パラメータのナビゲーション

`TemplateTypeParameterSourceCollector::navigation_at` はソースに結び付いた arena を必要とする。
宣言またはリンク済みの生成子の型名の識別子内にカーソルがあると、対応する binding ID と、
宣言の識別子および出現順に並べた使用箇所の元テキスト上のバイト範囲を返す。
正確な範囲を復元できない場合や所有者が一意でない場合は結果を返さない。
テンプレートの引数位置など、他の役割の識別子は対象外とする。

## Resolver Task 277R2 Fraenkel generator-variable identity

canonical [Task 277R2 contract](../../task_contracts/ja/RESOLVE-FRAENKEL-GENERATOR-VAR-277R2.md)
は既存`names` ownerのimplemented independent structural collection 1件をrecordする。exact public nameは
`FraenkelGeneratorVariableBindingId`、`FraenkelGeneratorVariableBinding`、non-exhaustive
`FraenkelGeneratorVariableUseRole::{Mapper, Condition}`、
`FraenkelGeneratorVariableUseLink`、対応するbinding/use-link table、
`FraenkelGeneratorVariableSourceCollection`、`FraenkelGeneratorVariableSourceCollector`。

public-enum policy registrationは次の通り:

- `FraenkelGeneratorVariableUseRole`

これは`#[non_exhaustive]`であり、exceptionは登録しない。

binding rowはresolved `definition_block`、`functor_definition`、`comprehension`、`segment`、
`binder`、exact `spelling`、segment/binder `SourceRange`、dense source ordinalを返す。use rowは
resolved `definition_block`、`functor_definition`、`comprehension`、`role_owner`、
`term_reference`、`identifier`、binding ID、copied `Mapper`/`Condition` role、dense global/
role-local ordinal、identifier rangeを返す。binding-table `iter`は`(id,row)`、use-link `iter`は
rowでseparate IDなし。両tableは`get`/`iter`/`len`/`is_empty`、collectionはsource/module/
bindings/usesとcontract-owned exact diagnostics-free `debug_text` grammarを公開する。

`new`/`collect`は両方complete `SurfaceResolvedArena`をvalidateし、既存
`SurfaceResolvedArenaError`だけを返す。identityは`resolved_node_for`だけから得る。exact normal
single-generator/single-binder Fraenkel shapeだけを認め、sole bounded exact-spelling matchが
binderより前のmapper useと後段ordered condition usesをscopeする。table/global-role ordinalは
dense/deterministic。

recovery、nonexact edge/wrapper、multi generator/binder、nested comprehension/binder、shadow、
ambiguity、unsupported shapeはwhole candidateをzero rowsでrejectする。template/R1/277B-L ID、
`SymbolId`、`NameRef`、type/sethood/evidence/diagnostic/verdictは追加しない。

## Resolver Task 257C4C2 Exact Nested Fraenkel Identity

canonical [C4C2 contract](../../task_contracts/ja/RESOLVE-FRAENKEL-NESTED-CAPTURE-257C4C2.md)は
public item/enum variantを追加せず既存R2 collectionを拡張する。R2のnested-comprehension exclusionを
exact normal C4C0 topologyだけでsupersedeする。collectionはinner `y`、outer `x`をbinding ID `0/1`で
publishし、inner mapper `x@94..95`をexisting `Mapper` use 1件としてpublishする。owning
comprehensionはinner、bindingはouter ID `1`。

extensionはsource-structural/resolver-ownedのまま、complete arena revalidation、resolved-node-only
public identity、global source ordering、dense ordinal、existing debug grammar、F5 behaviorを維持する。
malformed/recovered/ambiguous/shadowed/extra/unsupported nestingはdefault-deny。両generator type subtreeは
exact normal `Element of NAT` shapeでなければならず、alternate normal typeはこのsliceでadmitしない。
checker capture、Task-252
occurrence、type/sethood、request、verdict、diagnostic、installation、production routeは作らない。

## Resolver Task 257C4C8R Exact Nested Multi-Capture Identity

Canonical [C4C8R contract](../../task_contracts/ja/RESOLVE-FRAENKEL-NESTED-MULTI-CAPTURE-257C4C8R.md)は
same existing R2/C4C2 collectionをpublic API変更なしで拡張する。Exact C4C7 sourceで
inner `z`、outer `x`、outer `y`をexisting global source orderのbinding ID `0/1/2`、
inner bracket mapperの`x`/`y`をID `1`/`2`へのexisting `Mapper` link、global/role
ordinal `0/0`、`1/1`としてpublishする。

Private candidateは2 condition-free nested comprehensions、3 exact `Element of NAT`
generator segments、exact `[x, y]` mapperだけをdefault-denyでadmitする。Complete arena
revalidation、resolved-node-only identity、dense order、debug grammar、F5、one-capture C4C2は
不変。Capture table、checker graph、Task252 occurrence、type/sethood、diagnostic、active route、
Core identity、generated parameter/originは作らない。

## Resolver Task 33R Exact Surface Fingerprint

Canonical [Task 33R contract](../../task_contracts/ja/RESOLVE-FRAENKEL-CONTAINING-OWNER-33R.md)は
`FraenkelGeneratorVariableSourceCollection`へprivate exact surface fingerprint 1件を追加する。
Fingerprintはvalidated collectorがconsumeしたcomplete deterministic
`SurfaceAst::snapshot_text()`であり、existing count-only debug summaryやlossy hashではない。
Immutable `surface_fingerprint()` getterがexact valueを公開し、collection equalityはこれを含む。
Existing `debug_text()` grammar、binding/use row、id、orderは不変。

このfreshness coordinateにより、same `SourceId`/module/count profileをreuseする別structural
ASTをlater owner receiptがrejectできる。Lookup、display-name association、symbol/definition
identity、checker capture、diagnostic、active route、semantic result、coverage creditは追加しない。

## Step 5C.1 variable scope resolution

名前のみの source type には単一 QualifiedSymbol を持つ正の引数なし属性だけを投影し、他の属性 payload は InvalidShape で拒否する。symbol/arity 検証と完全な属性 instance の意味論は未対応。

`names.rs` は authenticated `SurfaceAst` から binding/reference/capture/
source-order identity を導出し、duplicate/forward/unreserved を fail closed にする。
checker `BindingEnv` だけが内部 identity へ写像し、type/thesis は resolver 外に残る。
parser root の flat token overlay は lexical parent ではなく metadata とし、真の
non-root sharing は fail closed のまま。`DefinitionBlockItem` 内の variable
declaration/reference/statement はこの proof-scope receipt の所有外とする。この
receipt は optional thesis を1件だけ公開するため、受理する `TheoremItem` は最大1件とし、
複数 theorem transaction は異なる thesis の下へ statement を混在させず
`InvalidShape` で拒否する。

R-026 public-enum registrations は次の通り:

- `SourceVariableBindingKind`
- `SourceVariableReferenceKind`
- `SourceVariableTypeRadix`
- `SourceVariableTerm`
- `SourceVariableFormula`
- `SourceVariableStatement`
- `SourceVariableScopeError`
- `SourceFunctionBinderPosition`

すべて `#[non_exhaustive]` とし、exception は登録しない。

## Unbounded template formal resolution

`resolve_template_formal(&SurfaceResolvedArena, ResolvedNodeId) -> Result<ResolvedNodeId, String>` は対応範囲の仮引数参照を実際の宣言トークンへ解決する。ソース・モジュール・範囲・字句上の親を認証し、先行する型・述語・値パラメータ、定理の量化束縛、証明内 let を実際のスコープ内で解決する。同名でも異なる所有者の宣言を統合せず、重複・前方・回復済み・別由来の参照を拒否する。述語仮引数は theorem/algorithm 項だけで可視とする。型代入や証明検査は行わず、従来の template-generator 収集と registration-parameter 解決の契約を維持する。
二項 prefix functor pattern は head と予約記号を認証して異なる各 locus を解決し、head 自体を仮引数参照として扱いません。
テストは定理・証明の同名束縛、別由来の同名仮引数、不正なスコープと由来を区別し、一貫した改名を維持する。
通常の callable 参照も、同じ宣言同一性・スコープ・順序検査の下で直接の `DefinitionParameter` qualified segment、通常定義・定理量化・proof let の重複のない comma 区切り2束縛、unary な非 template 関手パターン引数、plain binary functor/predicate/notation pattern の両端 loci を受理する。基底型の解釈と field selector の型検査は checker が所有し、従来 template・registration profile は変更しない。
型仮引数は厳密な `type extends <TypeExpression>` 宣言末尾も持てる。型位置と selector 基底の参照は実際の宣言トークンへ解決し、上界の解決と object・element の区別は checker が所有する。

## Source Theorem Builtin Type Reference Candidates
`source_theorem_builtin_type_reference_candidates(&SurfaceAst, &SurfaceResolvedArena, &SymbolEnv) -> Result<Option<NameReferenceResolution>, String>` は継承 theorem source profile 内の保存済み intrinsic type 参照 batch 全体だけを取得する未公開前提であり、完全な通常名 NameRefTable/ResolvedAst producer ではない。
最初に source_theorem_label_reference_candidates の全入力 error と全 call の None をそのまま継承する。次に既存 private validate_variable_surface_with_mode(ast, true) を再利用し、flat root token overlay を含む元 source/range/parent/recovery/reachability 全体を検証し、既存 enum error の Debug 表現を新 API の内部 String に写し、Display 実装や公開診断を追加しない。admission を重複せず、型 site 取得だけのために変数 lookup・thesis/statement projection・証明検査を行わない。
保存済み各 TypeExpression は直下 TypeHead 一件、その head は正確な set/object の ReservedWord token 一件だけを持つこと。expression/head/token は同じ非空の元範囲とする。attribute・named/qualified head・argument・余剰/不足/不正 child・対象 expression 外の保存済み TypeHead は batch 全体を拒否する。検証済み元構造を使って全 head を網羅し、未対応 head の filtering で部分 table にしない。
この operation が intrinsic resolver BuiltinId 二件の production assignment を所有する。set は builtin:type:set、object は builtin:type:object とする。spec3.3/3.4 の二 radix-type の固定 identity であり、source SymbolId・ATP predicate 名や既存 catalogue があったとの主張ではない。予約語による型構文は edition-enabled implicit-prelude spelling fallback と別であり、既存の任意 BuiltinId 構築・generic name lookup は変更しない。
各 NameReferenceCandidate は実 TypeHead の arena-mapped node、元範囲/綴り、変更しない structural arena origin から作る。元 range start は site の決定的順序だけに使い、意味宣言 ordinal を捏造しない。固定 BuiltinNameProjection 二件と空の通常宣言 projection で既存 SymbolNameResolver を使い、intrinsic 予約型 keyword の実 batch 全体を解決する。元 table id/site/origin/BuiltinRef を保持し、新 table/codec・node id 推測は不要。対応不足は None、型なし source は実 resolver の空 batch とする。
既存 labels/tests.rs に source_theorem_builtin_type_reference_candidates_* 二 family だけを追記し、実 Frontend helper は変更せず再利用する。元 private/public theorem・lemma・open/assumed と実 object/mixed-type/type-free variant を使い、literal 型位置/綴り・canonical builtin id・実 TypeHead 所属/mapped site・元 arena origin を独立に期待する。完全結果・再実行/入力保持・private owner 内の型・local-variable/citation/declaration 行の除外を確認し、下位 lookup/scope matrix は重複しない。
source 由来負例は実 AST/arena/env/collector を再構築し、継承 label-reference admission の Some を確認してから、新しい型 shape/token/range/coverage 拒否または既存 structural error を確認する。対応 head と未対応 head の混在、代表的な継承 profile 拒否と admission 前対応 error を含める。型なし source は実空 table を確認し、正の owner・架空 catalogue・意味状態・受理を手組みしない。
intrinsic 型 use metadata だけを供給する。他の通常名/attribute/constructor/operator/import・独立 local-variable binding receipt・完全 semantic attachment/ResolvedAst/SymbolEnv/summary producer・parser/capture/current-runtime 認証・公開診断・service/phase15/publication・証明受理/witness/footprint/reuse/cache/Doc と Steps6–8 は別 owner の作業に保つ。型適合・prelude activation・数学的動作は変更しない。

## Algorithm ordinary variable occurrences

有界 range/collection profile は記述された bound/domain/step を loop 外、暗黙 binder・等式 invariant・assert 本体を独立 loop scope で解決する。element/Nat 宣言型を付けず元 binder 同一性を保持し、loop 外参照は認めない。最上位 loop 一つと後続 return のみを扱い、processed・入れ子 loop・本体宣言は拒否する。型と collection 分類は別の権限である。
`SourceVariableScopeResolver::resolve_algorithm_occurrences(&SurfaceResolvedArena, &SymbolEnv) -> Result<ResolvedVariableScope, SourceVariableScopeError>` は既存symbol-source validatorで元sourceと未拡張環境の全体を認証し、構造・recovery・親子関係を検証する。rootのflat tokenだけはmetadataであり、他の共有は拒否する。既存proof occurrence APIとdefinition除外は変えない。
引数が一つで引数型と結果型が object または set の Algorithm では通常の宣言と参照を解決する。型・契約・制御フロー・snapshot captureはChecker所有。optional terminating/ensures、flat初期化var/const/ghost、代入・assert・return・break、flat snapshot、既存bounded while・入れ子ifの参照、リテラル付き fail、runtime bare-set choiceを扱う。object if分岐はreturn・リテラル付き fail・ifに限り、分岐内の宣言・snapshotは拒否する。後段CFG/ghost/termination判断や構文拡張は行わない。
既存sealed scope/binding/reference型を使用する。binding kindは`DefinitionParameter`/`AlgorithmLocal`、reference kindはheader lookupの`AlgorithmParameter`と書込みlookupの`AlgorithmAssignmentTarget`を追加し、通常読出しは`Term`を使う。いずれもarityなし。bindingは元binder token/range、宣言順dense id/ordinalを持ち、capture/arityなし、記述された引数型 object または set、local型なし。thesisはNone、statementsは空。
definition scopeは実definition-node indexのpath、body scopeは実body-node indexを追加する。引数はDefinitionParameter末尾後、localはVariableBinding末尾後に可視となる。同body重複を拒否し、内側shadowingと`var a := a`の外側初期化参照を保持する。dense ordinalは位置やChecker idではない。
全header identifier、initializer/代入RHS/equality/while/invariant/returnのTermReference、代入Lvalueを元identity/range/spelling/scope/targetとソース順で網羅する。ensuresの通常参照はdefinition scopeのみ。除外は実ensures特殊result、algorithm/snapshot名、組込み型head、bare-set choiceのみ。通常bodyやensuresなし引数のresultは通常解決する。偽result binderやsnapshot capture receiptを作らない。
不正module/source/recovery/environment/shape/未対応/未解決入力は既存scope errorで全体拒否する。重複／未対応はInvalidShape、未知／前方参照はUnresolvedReferenceとし、新診断は追加しない。Checkerは既存unsupported-source方針へ変換する。テストは実Frontend/AST/arena/collector、独立した宣言／参照表、構造・環境・可視性negativeと既存consumer出力を使う。

Algorithm occurrence の限定 profile は正確な明示 base.boolean import と Boolean type head も受け取り、通常の object profile を維持する。reserved true/false NumeralTerm は変数参照ではない。綴りだけでは mode/foundation authority は得られず、Checker/VC が選択した source 宣言を認証する。 terminating Boolean ヘッダーの省略可能なラベルは変数出現に数えない。

後続の定理は Algorithm 変数のスコープ外に置き、元の宣言と範囲を Checker に保持する。

Boolean occurrence transport を複数 requires/ensures、unsafe marker、否定等式、リテラル付き fail、分岐内代入へ拡張する。requires は definition scope にある。ensures と付属検査器の引数ではパラメータと候補結果だけが見え、本体の局所変数は使えない。任意の先行 structure 宣言は algorithm binding を作らない。constructor の scalar 引数、Kuratowski 成分の全参照、field selector の root、tuple の両 Lvalue は実 source site と local binding 同一性を保持する。constructor/field の所有、固定 Boolean 型、分解、mutable destination の認証は Checker が担い、Resolver は証明や storage の権限を与えない。

明示 Base import の位置によらず import は変数スコープから除く。実行呼出しでは引数内の変数をたどり、呼出し先と修飾子は固定モジュールの解決器が扱う。
