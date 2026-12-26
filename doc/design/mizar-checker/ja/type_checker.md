# mizar-checker: Type Checker

> M-ROOT の [#32 目標](../../spec_32_tg_membership.md)。Task 9 とそのテストは過去の記録として残す。原始述語の右項の set 制約はその候補にだけ適用する。台集合による定義だけが適用できる場合も含め、通常の `in` の根を個別に検査する。

`check_source_unary_child_call(source, symbols, typed)` は別々の definition block にある同一 module の公開 unary object algorithm 二つを認証する。先行 callee は仮引数を返し、caller は自身の引数への選択済み直接適用を一度返す。不透明な借用 seal は実宣言・source・BindingEnv の scope・正規化型の対応を保持し、callee 選択は既存の型検査済み経路に委ねる。未対応構文、再帰、選択不足、foreign/recovery、neutral typed／環境の不整合は全体を拒否する。caller の任意の一節 `ensures result = <caller parameter>` は既存 binding/inference table で暗黙の結果と scope 内の引数を区別して認証する。callee contract、他の節、節がある場合の `result` という引数名は拒否する。terminating は宣言意図だけであり、置換・正常復帰証拠・VC 受理・昇格・実行を与えず、既存 static seal は変えない。

`check_source_functor_definition_cycles` は明示的な definiens／元の対象の map を Resolver で認証し、正規 func ID 間の循環を `logic.circular_definition` で拒否する。不変入力と `Result<(), String>` はグラフ完全性・受理 credit を付与しない。自動選択、混合／algorithm 循環、公開診断への採用は保留する。

`check_source_dependent_mode_types` は既存 binding・declaration・inference table を使い、[限定 dependent-mode owner](./source_mode_definition.md#step-5c4-mode-semantics) の検査を実装する。

`SourceVariableSemanticsChecker::check_theorem_skeletons` は既存の typed arena、
occurrence scope、symbol、label と任意の `&SourceAlgorithmCheck` を検証し、不透明な借用 `SourceTheoremCheck` を返す。
theorem/lemma と status、組込み全称・等式、順序付き汎化、残存 thesis、引用 provenance を検査する。
seal は `Vec<(SourceTheoremOwnerInput, &'static str)>` の共有 slice と typed/scope/label 参照だけを公開する。
visibility は checker が `"public"`/`"private"` に射影し、未対応値は拒否する。SymbolEnv や resolver Visibility は渡さない。
algorithm seal なしでは既存の最上位 theorem/lemma profile のみを認める。射影の照合は node ID・子辺・anchor・recovery を保持し、既存 receipt が所有する変数参照・実等式だけは意味 kind tag を認め、resolved link があれば neutral node と一致させる。seal がある場合は同一ソース射影・実 target・wrapper・proof を完全に認証し、先行する void algorithm の後続 claim 内にある修飾なし set 等式 theorem 一つを認める。骨格エラーと不正入力を区別し、証明・実行事実の信頼を追加しない。

最上位 theorem profile は実際の `0 = 0 by computation(steps: n)` と明示的な自然数桁列 option 一つも認める。
`check_theorem_skeletons` は呼出元の不変 `&SurfaceResolvedArena` も借用し、neutral/typed の全対応と resolver 環境を認証して既存形式の seal を返す。二つの数値出現は Known builtin `object` と推論し、option の桁列は metadata のままとする。この限定されたゼロの項だけに receipt 所有の `source.term.numeral` tag を認める。
数値 `0` だけを認め、他の数値・option、recovery・余分な構文・異なる receipt は拒否し、証明受理を追加しない。

`SourceVariableSemanticsChecker::check_proof_organization` は `check_formula_statements` と同じ入力を取り、
組込み型、存在例化、ブロック・分岐の目標と実際の引用 ID を検査して `Result<bool, String>` を返す。
bool は場合分けの網羅性義務を反射等式・相補的条件で満たせたかを示し、未対応義務はエラーになる。
定理受理ではない。既存ノード・辺、primary/atomic/set handoff、束縛スコープを再利用する。
guard 付き `assume` は例化済み前件と一致させる。root block の `then`/`hence` は実際に直前で検査した式との同一性一致を要求し、
`hence` は残存 thesis とも一致して閉じる。途中の非命題文・block 境界で直前式を消去し、目標や過去の引用事実で代用しない。
逐次文の justification・入れ子・per-cases と、`suppose` に代わる `case` 表記は保留する。

`SourceVariableSemanticsChecker::check_formula_statements` は既存の typed arena、primary/atomic handoff と resolver の変数・ラベルを使う限定的な論理式／文検査を担う。
組み込み型、結合子・量化子、一般化、順序付き witness 代入を検査し、新しい論理式 IR や定理・証明受理は生成しない。
入力は `&TypedAst`、`&ResolvedVariableScope`、`&SymbolEnv`、`&ProofLabelSourceCollection`、`&LabelResolutionResult`、出力は `Result<(), String>`。
arena は元の node ID・子辺・構造ノードの `SurfaceAst` kind 名を保持し、primary/atomic ノードは既存 checker の kind tag と不変 handoff を保持する。

`occurrence_binding_env` の module context は受け渡し単位であり、lexical visibility の根拠ではない。
`step5c7_type_detail_keys` は choice 根拠の判定前に実際の項・式を推論し、ソースに対応する CoercionInput の対を消費する。
裸の set -> 局所構造体は正規化した型の対と厳密な SourceQua 拒否からだけ invalid narrowing とし、両ソース箇所を検査する。証明の受理は与えない。

> 正本は英語です。英語版:
> [../en/type_checker.md](../en/type_checker.md)。

## Intrinsic Type-Assertion Admissibility

`TermFormulaChecker` は正規化後の同一型を維持し、引数・属性が空の Known な normalized BuiltinSet から BuiltinObject への断言も認める。
subject の実型と元の asserted type の identity は区別し、認証済み正規化による builtin normal form に新たな nominal reachability 計算を加えない。
他の組は既存動作を維持する。新規挿入する呼出元 fact は Checked/Known と Partial/Degraded の既存方針に従い、fact identity・interning を変えない。native formula request は fact を、組込み admissibility は証明・refinement・guard 解消を与えない。

## 目的

`type_checker` は resolver の名前解決と binding environment 構築の後に走る
phase-6 type checking / inference を仕様化する。これは次を精緻化する。

- [architecture 04](../../architecture/ja/04.type_and_registration_resolution.md)
  Step 2 "Normalize Type Expressions";
- [architecture 04](../../architecture/ja/04.type_and_registration_resolution.md)
  Step 3 "Check Declarations and Local Bindings";
- [architecture 04](../../architecture/ja/04.type_and_registration_resolution.md)
  Step 4 "Infer Terms and Formulas";
- [spec chapter 03](../../../spec/ja/03.type_system.md) の soft type、radix type、
  attribute、widening;
- [spec chapter 08](../../../spec/ja/08.type_inference.md) の conversion、`qua`、
  `reconsider`;
- [spec chapter 13](../../../spec/ja/13.term_expression.md) の term expression、
  set enumeration、set comprehension、choice term;
- [`typed_ast.md`](./typed_ast.md) の type / fact / coercion / obligation /
  diagnostic table;
- [`binding_env.md`](./binding_env.md) の local binding と context construction。

task 6 は specification-only task である。Rust source、active checker runner、
language behavior change、registration closure、final overload root selection、
VC generation、proof acceptance は追加しない。task 7-11 が以下の named section を
実装する。

## 境界

`type_checker` が所有するもの:

- source type expression から deterministic normalized type key への正規化;
- `BindingEnv` 上の declaration、local binding、binding type check;
- final overload root selection 前の term / formula type inference;
- expected-type constraint と未確定 typed candidate group;
- widening、source-written `qua`、narrowing coercion candidate;
- sethood、non-emptiness、narrowing claim の checker-local
  `InitialObligation`;
- type fact、local assumption、deterministic fact query;
- recoverable semantic error の partial typing と diagnostic recovery。

`type_checker` が所有しないもの:

- resolver name lookup、label lookup、import/export validation、symbol allocation;
- `binding_env` が所有済みの binding-context construction と binder identity rule;
- cluster saturation、registration activation、下記 Step 5C.1 の authenticated
  identity-based slice を超える一般的な reduction normalization、canonical
  `ResolutionTrace` schema;
- final ordinary overload root selection、active refinement joining、inserted
  overload-disambiguating `qua` view;
- 下記 Step 5C.1 の限定された local-definition slice と `binding_env` が提供する
  definition-time closure metadata の保存を超える `set`、`deffunc`、`defpred`
  body の expansion replay;
- `VcId`、`ObligationAnchor`、proof witness、prover result、accepted verifier
  status、kernel replay;
- checker diagnostic code-space が外部 planning gate である間の public
  diagnostic-code allocation。

## 入力と出力

type checker は次を消費する。

- resolver `ResolvedAst` 1 つ;
- 対応する resolver `SymbolEnv`;
- validated `BindingEnv`;
- recovery と feature gate を制御する checker-local configuration;
- 後続 task が task-scoped seam として公開した場合の dependency summary と
  activated registration summary。

type checker は checker-local `TypedAst` snapshot を生成する。

```rust
struct TypeCheckOutput {
    typed_ast: TypedAst,
    diagnostics: TypeDiagnosticTable,
}
```

論理実装は checking 中に mutable `TypeCheckState` を使ってよいが、accepted output は
`TypedAst` table で表現する。

- `LocalTypeContextTable`;
- `TypeTable`;
- `TypeFactTable`;
- `CoercionTable`;
- `InitialObligationTable`;
- `TypeDiagnosticTable`。

phase-6 output は stable artifact schema ではない。後続 artifact task は、独自仕様を
通じてのみ `TypedAst` から stable summary を投影できる。

## 正規化 type model

type checking は Mizar type を untyped object 上の soft predicate として扱う。
normalized type は radix/type-head key と canonical attribute set から成る。

```rust
struct NormalizedType {
    id: NormalizedTypeId,
    head: TypeHeadRef,
    args: Vec<NormalizedTypeArgument>,
    attributes: AttributeSet,
    source: TypeSource,
    status: NormalizedTypeStatus,
}

enum TypeHeadRef {
    BuiltinObject,
    BuiltinSet,
    Mode(SymbolId),
    Structure(SymbolId),
    Error(TypeHeadErrorKind),
}

enum TypeHeadErrorKind {
    Unknown,
    WrongKind,
    Ambiguous,
    Unsupported,
    Recovery,
}

struct AttributeSet {
    positive: Vec<AttributeInstance>,
    negative: Vec<AttributeInstance>,
}

struct AttributeInstance {
    symbol: SymbolId,
    args: Vec<NormalizedTypeId>,
    source_range: SourceRangeKey,
    spelling: String,
}
```

canonical type key は head kind、canonical `SymbolId`、normalized argument key、
attribute key の順で並ぶ。source range は diagnostic のために保持する。source spelling
と range は debug rendering 用に normalized record 上にも保持するが、どちらも
semantic equality を定義しない。

必須 invariant:

- built-in `object` と `set` head は canonical singleton head である;
- mode head は resolver が十分な signature payload を公開する場合、declared radix と
  attribute chain へ unfold する;
- structure head は radix head のままであり、黙って `set` と扱わない;
- 同じ polarity と argument を持つ duplicate attribute は 1 つに collapse する;
- 同じ attribute key の positive / negative occurrence は silently remove せず、
  diagnostic と degraded normalized type を作る;
- type argument は parent type key へ入る前に正規化する;
- signature、mode definition、structure、attribute payload の欠落は
  `external_dependency_gap` であり、raw parser syntax を inspect する理由にならない。

## Task 7: type-expression normalization

task 7 がこの section を実装する。

入力:

- typed site、source range、type-head symbol、type argument、attribute occurrence を
  識別する checker-owned resolved type-expression payload;
- `SymbolEnv` で validation する type-head、attribute、mode、structure identity;
- 後続 resolver / artifact task が payload を公開した場合の radix / attribute payload 用
  explicit mode-expansion provider。

出力:

- deterministic key order の `NormalizedTypeTable` entry を所有する task-local
  `TypeNormalizationOutput`;
- type-expression site の `TypeEntry`;
- unknown head、wrong arity、wrong symbol kind、contradictory attribute、
  unsupported checker-owned payload、missing explicit mode-expansion provider
  payload の diagnostic。

現在の resolver は type expression 用 typed site table を公開しないので、task 7 は
`ResolvedAst` を直接 walk しない。integration seam は上記の checker-owned payload である。
後続 resolver/source-walk task はその payload を `ResolvedAst` から埋めてもよいが、task 7 は
raw surface node kind から推測してはならない。

規則:

1. type head は resolver/symbol payload だけで resolve する。checker は name lookup を
   やり直したり raw syntax node kind を inspect してはならない。
2. type argument を左から右へ正規化し、その canonical type key を parent type で使う。
3. `non A` を negative set、`A` を positive set に保存して attribute polarity を正規化する。
4. attribute を canonical symbol id、normalized arguments、polarity、source range の順で
   sort する。この順序は storage/rendering 用だけである。
5. explicit mode-expansion provider が defining radix と attribute payload を供給する場合だけ
   mode definition を unfold する。payload がない場合は `external_dependency_gap` を記録し、
   mode symbol headed の degraded type を保持する。
6. すべての diagnostic について source range を保持する。normalized type と attribute
   record には debug rendering 用の source spelling と range を保持し、semantic に同等な
   type key には deterministic representative source を使う。
7. task 7 では cluster closure を使って normalized type を「修復」しない。cluster closure は
   phase 7 であり、後続 registration task が所有する。

## Task 8: declaration and local-binding checking

task 8 がこの section を実装する。

declaration checking は binding に normalized type を付け、対応する
`LocalTypeContext` snapshot へ local fact を導入する。

task 8 は checker-owned declaration payload を使う。この payload は検査する
`BindingEnv` の binding / context id、typed declaration site、optional explicit
type-expression payload、source range を識別する。現在の resolver は AST 全体の
declaration/type-site table、reserve default payload、right-hand-side term payload、
definition body payload を公開しないため、task 8 は raw syntax を walk してそれらを
再構成してはならない。

現在の source-derived producer seam: `type_checker` module は、upstream runner が
抽出した syntax-free な reserve-only payload を受け取り、builtin `set` /
`object` reserve declaration 用の checker-owned `BindingEnv` と
`DeclarationCheckingOutput` を構築してよい。successful pass slice では payload は
bare builtin `set` / `object` である。task 50 はさらに、attribute symbol がすでに
resolver `SymbolEnv` に存在する場合に限り、これら builtin head 上の
source-derived attribute payload を許可する。attributed reserve declaration は
`MissingEvidenceQuery` を付けられ、real existential / evidence-query seam が
存在するまで active fail case のままにする。task 51 はさらに、type argument を持たず
attribute も付かない、unique な same-module `LocalSource` `SymbolKind::Mode` entry に
解決された reserve type head を許可する。これら local-mode reserve declaration は
type normalization に到達し、real mode-expansion provider / extraction seam が存在する
まで `checker.type.external.mode_expansion_payload` で fail closed する。task 54 はその
local-mode slice に same-module source-derived attribute を持たせることを
許可する。supported real mode-expansion payload が存在しない場合や、同じ local mode が
bare reserve use と mixed の場合は `checker.type.external.mode_expansion_payload` で
fail closed し、fully expanded attributed type の existential evidence は主張しない。
task 55 は
bare local-mode reserve use だけに 1 つの real mode-expansion producer slice を許可する:
runner は、reserve type use より前に現れる unique / unrecovered / same-module /
no-argument `ModeDefinition` で、definition-local parameter / assumption context を持たず、
RHS が attribute や argument のない bare builtin `set` / `object` である場合に限り、
`ModeExpansion` を供給してよい。runner は同じ local mode head に attribute を付ける
reserve binding が source 内に 1 つでもある場合、その expansion を渡さないため、
task 54 の attributed local-mode fail-closed behavior は task 59 まで維持される。task 59 は、
同じ local mode が同じ bridge input 内で bare reserve head としても使われていない場合に限り、
attributed local-mode reserve head に対して同じ real direct bare-builtin RHS expansion を許可する。
expanded attributed declaration は、real attributed-type existential evidence がまだ無いため
`checker.declaration.deferred.evidence_query` に到達する。mixed bare/attributed use は
missing-expansion path に残る。task 56 はこの
producer を 1 つの source-derived chain edge だけ拡張する: bare local-mode reserve
head は、unique / preceding / same-module / no-argument mode definition の RHS が別の
bare same-module no-argument local mode であり、その dependency mode が task 55 の
bare builtin `set` / `object` expansion として受理済みで、dependency definition が chain
definition より前に現れ、両方の definition node が AST 上で一意に対応し、chain 内の
どちらの symbol にも attribute 付き reserve binding が無い場合だけ expand してよい。
forward、ambiguous、partial、imported、argument-bearing、parameterized、
contextual、cyclic、task-62 bare one-edge chain slice 外の attributed-structure RHS、
task-58/task-61 direct slice と task-63 bare one-edge chain slice 外の
attributed-RHS chain、task 64 外の attributed-root bare-builtin chain、task 65 外の
attributed-root structure-RHS chain、または attributed-builtin RHS mode definition は missing-expansion /
extraction-gap path に残り、checker-owned seam は expansion や existential evidence を
捏造してはならない。task 72 は bare builtin terminal の pass slice だけをもう 1 つの
source-derived dependency edge に拡張する: bare local-mode reserve head は、3 個すべての
mode definition が unique / unrecovered / same-module / no-argument /
definition-local-context-free / source-preceding である場合に限り、
`Outer -> Middle -> Base -> set` / `object` として expand してよい。active pass
fixture は既存の `TypedAst`、`ResolvedTypedAst`、summary-readiness、binder-only
`CoreContext` preparation path を通るが、新しい CoreIr / ControlFlowIr / VC / proof
payload は昇格しない。別の supported reserve binding によって middle dependency が
cache 済みである場合も含め、three-edge local-mode dependency chain は task 72 時点で
missing mode-expansion diagnostic に残していた。task 73 は同じ source-derived seam を
さらに 1 dependency edge 昇格し、4 個すべての mode definition が同じ
unique / same-module / no-argument / definition-local-context-free /
source-preceding 制約を満たす場合に `Outer -> Middle -> Inner -> Base -> set` /
`object` を pass させる。task 74 は temporary depth cap を structural な bare
builtin-terminal rule に置き換え、すべての mode definition が unique /
unrecovered / same-module / no-argument / definition-local-context-free /
source-preceding / argument-free / attribute-free で、terminal RHS が exactly
builtin `set` / `object` である場合、AST-bounded acyclic chain を pass させる。
producer は source mode definition 数と等しい AST-derived traversal budget を持つ。
この budget は resource guard であり semantic chain-length limit ではない。
structural guard を満たさない chain は missing-expansion / extraction-gap path に
残る。

task 74 は AST-bounded chain depth、builtin `set` / `object` terminal、既存の
equality / pre-desugaring inequality / right-expected membership /
normalized-reflexive assertion / same-symbol asserted-head consumer、および
shared / distinct written range を持つ 1 / 2 reserve binding にまたがる structural
task-creation rule の唯一の live owner である。完了済み point matrix は回帰専用 guard
であり、別の structural task の owner や先例ではない。semantic / provenance owner
は Tasks 152/153、164-169、186/187 と relation-specific descendants に残る。この
product の別 point だけでは task を作らず、semantic dimension または guard の変更には
別 authority を要する。[Step 5B.1 contract](../../task_contracts/ja/STEP5B1-STRUCTURAL-RULE-CONSOLIDATION.md) を参照する。

task 75 はこの family の forward-reference boundary を固定する。
reserve head が、その mode declaration item が active になる前に local mode を
名前参照する場合、lower-stage frontend/resolver processing は checker handoff の前に
`type_elaboration.lower_stage.frontend:malformed_type_expression` で type
expression を拒否する。source-derived runner は future declaration から後続の
`ModeExpansion` payload を捏造してはならない。task 76 は同じ active-range
boundary を same-module local structure にも適用する。reserve head が、その
structure declaration item が active になる前に local structure を名前参照する場合、
lower-stage frontend/resolver processing は checker handoff 前に
`type_elaboration.lower_stage.frontend:malformed_type_expression` で type
expression を拒否する。runner は future declaration から structure type-head
payload、successful reserve declaration、base-shape / constructor-witness
evidence query、CoreIr/ControlFlowIr/VC/proof payload を捏造してはならない。
task 77 は同じ boundary を same-module local attribute に適用する。
`marked set` のような reserve type expression が、その attribute declaration
item が active になる前に attribute を使う場合、lower-stage frontend/resolver
processing は checker handoff 前に
`type_elaboration.lower_stage.frontend:malformed_type_expression` で type
expression を拒否する。runner は future attribute declaration から
`AttributeInput`、attributed-type evidence query、successful reserve
declaration、CoreIr/ControlFlowIr/VC/proof payload を捏造してはならない。
task 78 は imported-structure 類似 case を checker payload ではなく external
extraction-gap boundary として historical に記録した。task 83 は documented
`parser.type_fixtures` `R` reserve head だけについて real imported
`SymbolKind::Structure` を checker type head として渡すことで、その boundary を
上書きする。task 97 は同じ narrow bridge を documented `TypeCaseStruct` fixture
に適用する。task-83 / task-97 fixture 外の broader imported structure は deferred
のままとする。bridge はこの import summary を real imported module AST extraction
と扱ってはならず、base-shape / constructor-witness evidence、positive structure
elaboration、CoreIr/ControlFlowIr/VC/proof payload を捏造してはならない。task 83
と task 97 は imported structure provenance bridge を記録する。documented
`parser.type_fixtures` import summary 由来の `R` と `TypeCaseStruct` は imported
structure type head として declaration checking に到達し、base-shape /
constructor-witness evidence がまだ存在しないため
`type_elaboration.checker.checker.declaration.deferred.evidence_query` で fail
closed する。これは positive imported structure elaboration や imported module AST
extraction を credit しない。
task 79 は元々 imported-mode 類似 case を同じ external extraction-gap boundary
として記録した。task 82 は documented `parser.type_fixtures` `TypeCaseMode`
reserve head だけについて real imported `SymbolKind::Mode` を checker type head
として渡すことで、その boundary を上書きする。task-82 bridge 外の imported
mode は引き続き `type_elaboration.external_dependency.ast_payload_extraction` に残る。
bridge はこの import summary を real imported module AST extraction と扱っては
ならず、`ModeExpansion` payload、positive mode elaboration、
CoreIr/ControlFlowIr/VC/proof payload を捏造してはならない。
task 80 は imported-attribute 類似 case を historical に同じ external
extraction-gap boundary として記録した。task 84 は documented
`parser.type_fixtures` `TypeCaseAttr` reserve attribute だけについて real
imported `SymbolKind::Attribute` を checker `AttributeInput` として渡すことで、
その boundary を上書きする。task 85 は既存 negative `empty`/builtin-`set`
fixture だけについて real imported `empty` attribute を negative checker
`AttributeInput` として渡すことで同じ boundary を上書きする。task 116 は既存
positive `empty`/builtin-`set` fixture だけについて同じ imported attribute を
positive checker `AttributeInput` として渡すことで同じ boundary を上書きする。
task 171 は既存 negative `empty`/builtin-`object` fixture だけについて real
imported attribute を negative checker `AttributeInput` として渡すことで同じ
boundary を上書きする。task-84 / task-85 / task-116 / task-171 bridge 外の
broader imported attribute は、
source-derived fixture と payload producer が存在するまで deferred のままとする。
bridge はこの import summary を real
imported module AST extraction と扱ってはならず、attributed-type evidence、positive
attributed type elaboration、builtin `object` 上の positive `empty`、symbol head
上の imported `empty`、
CoreIr/ControlFlowIr/VC/proof payload を捏造してはならない。
task 84 は imported-attribute provenance bridge を記録する。documented
`parser.type_fixtures` import summary 由来の `TypeCaseAttr` は builtin `set` 上の
imported attribute payload として declaration checking に到達し、attributed-type
existential/evidence payload がまだ存在しないため
`type_elaboration.checker.checker.declaration.deferred.evidence_query` で fail
closed する。これは positive imported attributed type elaboration、imported
module AST extraction、`empty` のような generic imported attribute、
structure-qualified attribute owner provenance、attribute argument を credit しない。
task 85 は次の imported-attribute provenance slice を記録する。既存の
`non empty set` fixture は、documented `parser.type_fixtures` imported attribute
`empty` を builtin `set` 上の negative checker `AttributeInput` として渡してよく、
同じ evidence-query diagnostic で fail closed する。これは broader task-80
payload gap を、その negative `empty` / builtin-`set` source shape についてだけ
上書きする。task 116 は matching positive imported-attribute provenance slice を
記録する。既存 `empty set` fixture は documented imported `empty` attribute を
builtin `set` 上の positive checker `AttributeInput` として渡してよく、同じ
evidence-query diagnostic で fail closed する。これは broader task-80 payload gap を、
その positive `empty` / builtin-`set` source shape についてだけ上書きする。
task 171 は matching negative builtin-object provenance slice を規定する。既存
`non empty object` fixture は documented imported `empty` attribute を builtin
`object` 上の negative checker `AttributeInput` として渡し、`ImportedSource`
provenance と written polarity を保持した後、同じ evidence-query diagnostic で
fail closed しなければならない。これは task-80 payload gap を exact source shape
だけについて上書きする。positive `empty object` と symbol head 上の imported
attribute は extraction gap のままである。tasks 85、116、171 は attribute
admissibility、attributed-type evidence / acceptance、imported module AST extraction、
structure-qualified owner provenance、attribute argument、downstream payload を
credit しない。
task 81 は same-module argument-bearing local attribute surface について同じ
extraction-gap boundary を記録する。`attr RankedDef: x is 2-ranked` のように
Chapter 6 の `param_prefix` 構文で書かれた declaration-site attribute と、
`ranked(2) set` のような Chapter 3/6 の use-site application は、real
lexer/parser/frontend producer seam によって active type-elaboration runner まで
運ばれ、resolver declaration-symbol projection は suffix を primary spelling として
記録し lexer-visible lexical summary として export しつつ、prefixed surface を
notation として保持する。runner は
`type_elaboration.external_dependency.ast_payload_extraction` を報告する。checker
payload extraction はまだ real term-argument provenance や
checker-owned `AttributeInput` argument payload を保持しないためである。bridge は
attribute argument、attributed-type evidence、positive parameterized attribute
elaboration、CoreIr/ControlFlowIr/VC/proof payload を捏造してはならない。
task 86 は theorem/formula extraction-gap boundary を記録する:
`theorem FormulaPayloadBoundary: thesis;` のような theorem formula だけを含む
source は active type-elaboration runner まで到達できる。task 115 はこの exact
source だけを supersede し、source-derived `thesis` formula constant site/range
を checker recovery `FormulaInput` として渡す。task 117 はその recovery marker
を real `FormulaKind::Thesis` checker payload に進め、missing formula payload
で fail closed する。この boundary は引き続き formula constant semantics、
child-formula graph payload、theorem acceptance、formula fact、proof skeleton、
local proof context、`formula_statement`、CoreIr、ControlFlowIr、VC、proof
payload を credit しない。
task 106 は task 87 の generic boundary のうち、builtin equality theorem formula
`theorem TermFormulaPayloadBoundary: 1 = 1;` の narrow slice を supersede する。
active runner は Chapter 13 の 2 つの numeral operand から real checker
`TermInput` を、Chapter 14 の equality formula から real checker `FormulaInput` を
module binding context の下で抽出し、その後
`type_elaboration.checker.checker.term.external.numeric_type_payload` と
`type_elaboration.checker.checker.formula.term.partial` で fail closed する。
numeric type payload、equality checking、recorded fact、theorem acceptance、
dedicated `formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload は
まだ deferred のままである。
task 98 は同じ boundary の imported predicate/functor variant を historical に記録した:
`theorem ImportedPredicateFunctorPayloadBoundary: 1 divides (1 ++ 2);` は documented
`parser.type_fixtures` surface を通じて parser / resolver 実行まで到達する。task
110 はこの exact source を supersede し、source-derived numeral `TermInput`、
imported `++` symbol reference を持つ functor-application `TermInput`、および
predicate-application `FormulaInput` を抽出する。runner は `divides` / `++` の
imported provenance を検証してから、missing numeric type payload、missing functor
signature payload、missing predicate signature payload、partial formula checking で
fail closed する。これは imported module AST extraction、semantic
predicate/functor signature payload、term inference、formula checking、recorded
fact、theorem acceptance、dedicated `formula_statement` runner、CoreIr、
ControlFlowIr、VC、proof payload を credit しない。
task 108 は task 100 の builtin membership generic boundary のうち exact formula
`theorem BuiltinMembershipPayloadBoundary: 1 in 1;` を supersede する。active
runner は Chapter 13 の 2 つの numeral operand から real source-derived checker
`TermInput` payload を、Chapter 14 の membership formula から real checker
`FormulaInput` payload を module binding context の下で抽出し、
`type_elaboration.checker.checker.term.external.numeric_type_payload` と
`type_elaboration.checker.checker.formula.term.partial` で fail closed する。
numeric type payload、membership operand expected-type construction/checking、
recorded fact、theorem acceptance、dedicated `formula_statement` runner、CoreIr、
ControlFlowIr、VC、proof payload はまだ存在しない。
task 107 は task 101 generic boundary の exact builtin inequality theorem formula
`theorem BuiltinInequalityPayloadBoundary: 1 <> 2;` を supersede する。active
runner は Chapter 13 の 2 つの numeral operand から real source-derived checker
`TermInput` payload を、Chapter 14 の inequality formula から real checker
`FormulaInput` payload を module binding context の下で抽出し、
`type_elaboration.checker.checker.term.external.numeric_type_payload` と
`type_elaboration.checker.checker.formula.term.partial` で fail closed する。
numeric type payload、inequality desugaring または equality semantic checking、
recorded fact、theorem acceptance、dedicated `formula_statement` runner、CoreIr、
ControlFlowIr、VC、proof payload はまだ存在しない。
task 118 は task 106/107/108 が共有する builtin-binary theorem producer を
厳密化し、direct theorem token が exact `theorem <label> : ;` である場合だけ
equality、membership、inequality config を選ぶ。status-prefixed または extra-token
を持つ theorem shape は
`type_elaboration.external_dependency.ast_payload_extraction` に残る。この
guard-only repair は新しい `.miz` sidecar coverage や spec coverage credit を追加しない。
task 119 は exact source
`reserve x for set; theorem ReservedVariableEqualityPayloadBoundary: x = x;`
について、diagnostic を出さない最初の source-derived identifier-term / equality
slice を追加する。runner は real reserve `BindingEnv` を再利用し、2 つの
identifier-term site を独立した `BindingEnv::lookup` call で解決する。lookup
ordinal は source binding range と 2 つの use range を 1 つの binding/use event
stream として source 順に sort して割り当てるため、exact fixture では ordinal 0
の reserve binding に続く ordinal 1 と 2 を導出し、shared synthetic use ordinal
を供給しない。記述された reserve type の
range、spelling、builtin `set` head を、左右 term result type と左右 equality
expected-type constraint の 4 つの distinct checker role site に投影する。
`TermFormulaChecker` は 2 つの variable term を `Inferred`、equality formula を
`Checked` として diagnostic/fact なしで記録する。active producer は pass を
報告する前に declaration/binding identity、両 lookup result、term/formula site と
status、expected-type range、4 つすべての role owner、normalized source
spelling/range/head、empty candidate/fact/deferred/diagnostic table を検証する。
不一致は stable
`type_elaboration.checker.reserved_variable_equality.invalid_payload` detail key を
報告する。ここで `Checked` は
source-derived term/type/formula payload の well-formedness だけを意味し、task
119 は implicit universal-closure node を materialize せず、theorem を証明・受理
せず、equality fact を記録せず、`formula_statement` を activate せず、proof、
CoreIr、ControlFlowIr、VC payload を生成しない。non-exact label、operand、reserve
binding/type、attributed type、operator、status/extra token、追加 reserve/theorem
item、source-order reversal、recovery、numeral-term shape は
`type_elaboration.external_dependency.ast_payload_extraction` に残る。
task 123 は exact distinct-binding sibling
`reserve x, y for set; theorem DistinctReservedVariableEqualityPayloadBoundary: x = y;`
を追加する。real multi-reserve handoff は、両 source binding が同じ記述上の
builtin `set` type range を指していても、checker binding 2 個を所有する。
source binding/use ordering は binding ordinal 0 と 1 の後に lookup ordinal 2 と
3 を導出し、independent `BindingEnv::lookup` call は operand を collapse せず
`BindingId(0)` と `BindingId(1)` に解決する。operand ごとの result/expected
role は対応する source binding provenance を保持し、checker は 2 `Inferred`
variable term と 1 fact-free `Checked` equality を記録する。production invariant
は distinct identity、shared type range、exact source shape、role ownership、empty
candidate/fact/deferred/diagnostic output を検証する。drift は
`type_elaboration.checker.distinct_reserved_variable_equality.invalid_payload` を
報告し、near-miss matrix と real frontend/resolver sidecar は separate reserve
item、reversed/same operand、wrong label/operator/type、extra binding/item、
status/recovery、numeral operand を extraction gap に残す。これは
type/well-formedness だけであり、implicit universal closure と quantifier order、
equality truth/fact、theorem acceptance、`formula_statement`、proof、CoreIr、
ControlFlowIr、VC は deferred のままである。
task 124 は exact multiple-declaration sibling
`reserve x for set; reserve y for set; theorem MultipleReserveDeclarationEqualityPayloadBoundary: x = y;`
を追加する。reserve producer は 2 binding identity と 2 distinct written type
range を保持する。operand ごとの 4 pre-normalization result/expected input は、
checker が同一の builtin `set` semantics を deterministic な最初の source
representative を持つ 1 normalized type に intern する前に、それぞれの range を
保持する。validation は original input を独立に検証するため、normalized interning
は duplicate type を捏造せず、written provenance も消去しない。exact shape guard、
task-specific invalid-payload key、near miss、real frontend/resolver sidecar が seam
を cover する。implicit closure/order、truth/fact、theorem acceptance、
`formula_statement`、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 125 は exact heterogeneous membership sibling
`reserve x for object; reserve y for set; theorem HeterogeneousReserveMembershipPayloadBoundary: x in y;`
を追加する。generalized binary bridge は全 reserved operand を `set` と仮定せず、
binding-specific builtin shape を保持する。左 result input は source-derived
`object`、右 result と唯一の expected input は source-derived `set` である。
production validation は 2 normalized identity を要求し、右 result/expected role は
`set` identity を共有し、左 `object` identity は distinct のままにする。各 identity
は written declaration 由来の deterministic canonical source を保持する。exact
guard、task-specific invalid-payload key、near miss、real frontend/resolver sidecar
が seam を cover する。これは type/well-formedness だけであり、membership
truth/fact、object/set coercion evidence、implicit closure/order、theorem acceptance、
`formula_statement`、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 126 は exact direct-local-mode equality sibling を追加する。4 raw
result/expected input は reserve の `LocalModeFormula` symbol/range を保持し、
`TermFormulaChecker` は exact AST-derived direct bare-`set` `ModeExpansion` を受け、
全 role を 1 builtin-set identity に normalize する。normalized canonical source は
expansion RHS であり、original mode provenance は raw input で review できる。exact
guard、invalid key、withheld-family near miss、real sidecar が bridge を guard する。
mode declaration checking/acceptance、inhabitation evidence、broader mode、
closure/order、truth/fact、theorem acceptance、proof、CoreIr、ControlFlowIr、VC は
deferred のままである。
task 127 は exact one-edge bare local-mode-chain equality sibling を追加する。active
source は `BaseModeFormula -> set` と
`ChainModeFormula -> BaseModeFormula` の separate definition block 2 個、outer-mode
reserve 1 個、`ChainedLocalModeReservedVariableEqualityPayloadBoundary: x = x;` を
持つ。runner は 4 raw outer-mode input を保持し、既存 recursive `TypeNormalizer`
は task-56 real expansion 2 個を消費し、terminal `set` RHS を 1 normalized
identity の canonical source として保持する。exact label/block structure/chain
link、invalid-link corruption、withheld-family near miss が route を guard する。mode
declaration acceptance/inhabitation、object terminal、longer-chain formula、
closure/order、truth/fact、theorem acceptance、proof、CoreIr、ControlFlowIr、VC は
deferred のままである。
task 128 は exact direct local-object-mode equality sibling に限定する。source
は task-55 `LocalObjectMode -> object` definition を再利用し、reserve 1 個と
`LocalObjectModeReservedVariableEqualityPayloadBoundary: x = x;` を追加し、4 raw
object-mode input を保持して既存 `TypeNormalizer` に real expansion RHS 由来の 1
builtin-object identity を要求する。exact block/label guard、invalid key、
withheld-family near miss、real sidecar が route を guard する。mode
declaration acceptance/inhabitation、closure/order、truth/fact、theorem acceptance、
proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 129 は exact one-edge local-object-mode-chain equality sibling に限定する。
source は task 56 の `ChainObjectMode -> BaseObjectMode -> object` producer を
再利用し、exact outer-mode reserve と
`ChainedLocalObjectModeReservedVariableEqualityPayloadBoundary: z = z;` を追加し、
4 raw outer-mode input を保持して recursive `TypeNormalizer` に両 real expansion
と terminal object-RHS provenance の消費を要求する。exact label/block
order/chain link、invalid-link corruption、withheld-family near miss、real sidecar
で route を保護する。mode declaration acceptance/inhabitation、
longer-chain formula、closure/order、truth/fact、theorem acceptance、proof、CoreIr、
ControlFlowIr、VC は deferred のままである。
task 130 は exact direct bare-set local-mode inequality に限定する。4 raw
`LocalModeInequality` input を保持し、real expansion を消費して RHS 起点の
builtin-set identity 1 個と fact-free pre-desugaring `Checked` inequality を
記録する。non-exact shape は fail closed とし、declaration acceptance、
desugaring、truth/fact、theorem/proof/Core/VC は deferred のままである。
task 131 はその exact inequality consumer を direct bare-object
`LocalObjectModeInequality -> object` producer に適用する。4 raw object-mode
input は記述された provenance を保持し、real expansion 1 本がそれらを RHS
起点の builtin-object identity 1 個へ normalize してから、2 `Inferred`
variable term と 1 fact-free pre-desugaring `Checked` inequality を記録する。
non-exact shape は fail closed とし、mode declaration acceptance/inhabitation、
desugaring、closure/order、truth/fact、theorem acceptance、proof、CoreIr、
ControlFlowIr、VC は deferred のままである。
task 132 は同じ pre-desugaring inequality consumer を exact one-edge bare-set
chain `ChainModeInequality -> BaseModeInequality -> set` に適用する。4 raw
outer-mode input は記述された provenance を保持し、real AST-derived expansion
2 本がそれらを terminal-RHS builtin-set identity 1 個へ normalize してから、2
`Inferred` variable term と 1 fact-free `Checked` inequality を記録する。missing
または non-exact link、object-terminal、direct、longer shape は fail closed とし、
mode declaration acceptance/inhabitation、desugaring、closure/order、truth/fact、
theorem acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 133 はその consumer を exact one-edge bare-object chain
`ChainObjectModeInequality -> BaseObjectModeInequality -> object` に適用する。
4 raw outer-mode input は記述された provenance を保持し、real AST-derived
expansion 2 本が terminal-RHS builtin-object identity 1 個へ normalize してから、
2 `Inferred` variable term と 1 fact-free `Checked` inequality を記録する。
missing/non-exact link、set-terminal、direct、longer shape は fail closed とし、
declaration acceptance/inhabitation、desugaring、closure/order、truth/fact、theorem
acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 134 は equality consumer を exact two-edge bare-set chain
`OuterTwoEdgeModeEquality -> MiddleTwoEdgeModeEquality -> BaseTwoEdgeModeEquality -> set`
に適用する。4 raw outer-mode input は記述された provenance を保持し、real
AST-derived expansion 3 本が terminal-RHS builtin-set identity 1 個へ normalize
してから、2 `Inferred` variable term と 1 fact-free `Checked` equality を記録する。
missing/non-exact link、object-terminal、direct、one-edge、longer shape は fail
closed とし、declaration acceptance/inhabitation、implicit closure/order、
truth/fact、theorem acceptance、proof、CoreIr、ControlFlowIr、VC は deferred の
ままである。
task 135 は同じ equality consumer を exact two-edge bare-object chain
`OuterTwoEdgeObjectModeEquality -> MiddleTwoEdgeObjectModeEquality -> BaseTwoEdgeObjectModeEquality -> object`
に適用する。4 raw outer-mode input は記述された provenance を保持し、real
AST-derived expansion 3 本が terminal-RHS builtin-object identity 1 個へ normalize
してから、2 `Inferred` variable term と 1 fact-free `Checked` equality を記録する。
missing/non-exact link、set-terminal、direct、one-edge、longer shape は fail
closed とし、declaration acceptance/inhabitation、implicit closure/order、
truth/fact、theorem acceptance、proof、CoreIr、ControlFlowIr、VC は deferred の
ままである。
task 136 は pre-desugaring inequality consumer を exact two-edge bare-set chain
`OuterTwoEdgeModeInequality -> MiddleTwoEdgeModeInequality -> BaseTwoEdgeModeInequality -> set`
に適用する。4 raw outer-mode input は記述された provenance を保持し、real
AST-derived expansion 3 本が terminal-RHS builtin-set identity 1 個へ normalize
してから、2 `Inferred` variable term と 1 fact-free pre-desugaring `Checked`
inequality を記録する。missing/non-exact link、object-terminal、direct、one-edge、
longer shape は fail closed とし、mode declaration acceptance/inhabitation、
inequality desugaring、implicit closure/order、truth/fact、theorem acceptance、
proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 137 は builtin-object pre-desugaring inequality consumer を exact two-edge
bare-object chain
`OuterTwoEdgeObjectModeInequality -> MiddleTwoEdgeObjectModeInequality -> BaseTwoEdgeObjectModeInequality -> object`
に適用する。4 raw outer-mode input は記述された provenance を保持し、real
AST-derived expansion 3 本が terminal-RHS builtin-object identity 1 個へ normalize
してから、2 `Inferred` variable term と 1 fact-free pre-desugaring `Checked`
inequality を記録する。missing/non-exact link、set-terminal、direct、one-edge、
longer shape は fail closed とし、declaration acceptance/inhabitation、inequality
desugaring、implicit closure/order、truth/fact、theorem acceptance、proof、CoreIr、
ControlFlowIr、VC は deferred のままである。
task 138 は normalized-reflexive type-assertion consumer を exact direct bare-set
mode source
`LocalModeTypeAssertion -> set; reserve x for LocalModeTypeAssertion; theorem ...: x is set;`
に適用する。raw subject result は記述された local-mode symbol/range、asserted
builtin `set` は独立した formula source node を保持し、real AST-derived expansion
1 本を `TermFormulaChecker` に渡す。両 input は definition RHS を canonical source
とする builtin-set identity 1 個へ normalize してから、1 `Inferred` variable term
と 1 fact-free `Checked` type assertion を記録する。missing/non-exact expansion と
formula-side local-mode asserted head は fail closed とし、mode declaration
acceptance/inhabitation、general reachability/widening/`qua`、truth/fact、theorem
acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 139 exact direct-local-mode left reserved-variable membership checker
bridge は right-only expected-`set` membership consumer を
`LocalModeMembership -> set; reserve x for LocalModeMembership; reserve y for set; theorem ...: x in y;`
に適用する。raw left result は written local-mode symbol/range、right result と
sole expected-`set` input は独立した explicit reserve range を保持する。real
AST-derived expansion 1 本は left result を normalize し、right builtin-set role
2 個は直接 normalize され、3 role は earlier definition RHS を canonical source
とする builtin-set identity 1 個へ intern される。production validation は
`BindingId(0/1)`、2 `Inferred` variable、1 fact-free `Checked` membership、right
所有の expected constraint 1 個だけ、left expected input なしを要求する。
independent expansion と right expected-`set` corruption test は task-specific
invalid-payload key を報告する。missing/non-exact mode/reserve/formula は fail
closed とし、mode declaration acceptance/inhabitation、membership truth/fact、
implicit closure/order、theorem acceptance、proof、CoreIr、ControlFlowIr、VC は
deferred のままである。
task 140 exact direct local-object-mode left reserved-variable membership
checker bridge は task 125 の right-only expected-`set`、two-binding membership
consumer を
`LocalObjectModeMembership -> object; reserve x for LocalObjectModeMembership; reserve y for set; theorem ...: x in y;`
に適用する。raw left result は written local object-mode symbol/range、right
result と sole expected-`set` input は独立した explicit reserve range を保持する。
real AST-derived expansion 1 本は left result を definition RHS を canonical
source とする builtin-object identity 1 個へ normalize し、right role 2 個は
explicit reserve 起点の distinct builtin-set identity 1 個へ直接 normalize される。
production validation は `BindingId(0/1)`、2 `Inferred` variable、1 fact-free
`Checked` membership、right 所有の expected constraint 1 個だけ、left expected
input なし、object/set coercion なしを要求する。independent expansion と right
expected-`set` corruption test は task-specific invalid-payload key を報告する。
missing/non-exact mode/reserve/formula は fail closed とし、mode declaration
acceptance/inhabitation、membership truth/fact、implicit closure/order、theorem
acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 141 exact one-edge local-mode-chain left reserved-variable membership
checker bridge は task 139 の right-only expected-`set`、two-binding membership
consumer を
`ChainModeMembership -> BaseModeMembership -> set; reserve x for ChainModeMembership; reserve y for set; theorem ...: x in y;`
に適用する。raw left result は written outer-mode symbol/range、right result と
sole expected-`set` input は独立した explicit reserve range を保持する。real
AST-derived expansion 2 本は left result を terminal `set` RHS を canonical
source とする builtin-set identity 1 個へ recursive に normalize し、right role
2 個は直接 normalize されて同じ identity へ intern する。production validation
は `BindingId(0/1)`、2 `Inferred` variable、1 fact-free `Checked` membership、
right 所有の expected constraint 1 個だけ、left expected input なしを要求する。
chain link 2 本と right expected-`set` projection の独立した corruption は
task-specific invalid-payload key を報告する。missing/non-exact
mode/reserve/formula は fail closed とし、mode declaration
acceptance/inhabitation、membership truth/fact、implicit closure/order、theorem
acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 142 exact one-edge local-object-mode-chain left reserved-variable
membership checker bridge は同じ right-only expected-`set`、two-binding
membership consumer を
`ChainObjectModeMembership -> BaseObjectModeMembership -> object; reserve x for ChainObjectModeMembership; reserve y for set; theorem ...: x in y;`
に適用する。raw left result は written outer-mode symbol/range、right result と
sole expected-`set` input は独立した explicit reserve range を保持する。real
AST-derived expansion 2 本は left result を terminal `object` RHS を canonical
source とする builtin-object identity 1 個へ recursive に normalize し、right
role 2 個は直接 distinct explicit-reserve-anchored builtin-set identity 1 個へ
normalize される。production validation は `BindingId(0/1)`、2 `Inferred`
variable、1 fact-free `Checked` membership、right 所有の expected constraint 1
個だけ、left expected input なし、object/set coercion なしを要求する。chain
link 2 本と right expected-`set` projection の独立した corruption は
task-specific invalid-payload key を報告しなければならない。missing/non-exact
mode/reserve/formula は fail closed とし、mode declaration
acceptance/inhabitation、membership truth/fact、implicit closure/order、theorem
acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 143 は exact two-edge set-terminal local-mode-chain left reserved-variable
membership bridge を規定する。source は unique、unrecovered、source-preceding、
no-argument/attribute definition 3 個
`OuterTwoEdgeModeMembership -> MiddleTwoEdgeModeMembership -> BaseTwoEdgeModeMembership -> set`、
outer mode の `x` と explicit `set` の `y` から成る ordered reserve、
`TwoEdgeLocalModeReservedVariableMembershipPayloadBoundary: x in y;` を持つ。
raw left result は outer symbol/range、right result と sole expected-set input は
独立した explicit reserve range を保持する。real Task 72 expansion 3 本が left
role を再帰的に normalize し、right builtin-set role は直接 normalize され、3
role すべてが terminal-RHS-anchored builtin-set identity 1 個へ intern する。
exact contract は `BindingId(0/1)`、2 `Inferred` term、1 fact-free `Checked`
membership、right-owned expected constraint 1 個だけ、left expected type なしを
要求する。各 definition label、両 chain radix、expansion entry 3 本、right
expected-set projection を独立に guard する。missing/non-exact definition、
reserve、formula は fail closed する。mode declaration acceptance/inhabitation、
membership truth/fact、implicit closure/order、theorem acceptance、proof、
CoreIr、ControlFlowIr、VC は deferred のままである。
task 144 は exact two-edge object-terminal local-mode-chain left
reserved-variable membership bridge を規定する。source は unique、unrecovered、
source-preceding、no-argument/attribute definition 3 個
`OuterTwoEdgeObjectModeMembership -> MiddleTwoEdgeObjectModeMembership -> BaseTwoEdgeObjectModeMembership -> object`、
outer mode の `x` と explicit `set` の `y` から成る ordered reserve、
`TwoEdgeLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;` を
持つ。raw left result は outer symbol/range、right result と sole expected-set
input は独立した explicit reserve range を保持する。real Task 72 expansion 3
本が left role を terminal-RHS-anchored builtin-object identity 1 個へ再帰的に
normalize し、right builtin-set role は直接 distinct explicit-reserve-anchored
identity 1 個へ normalize される。exact contract は `BindingId(0/1)`、2
`Inferred` term、1 fact-free `Checked` membership、right-owned expected
constraint 1 個だけ、left expected type なし、object/set coercion なしを要求する。
各 definition label、両 chain radix、expansion entry 3 本、right expected-set
projection を独立に guard する。missing/non-exact definition、reserve、formula
は fail closed する。mode declaration acceptance/inhabitation、membership
truth/fact、implicit closure/order、theorem acceptance、proof、CoreIr、
ControlFlowIr、VC は deferred のままである。
task 145 は exact direct bare-object local-mode reserved-variable
normalized-reflexive type assertion bridge
`LocalObjectModeTypeAssertion -> object; reserve x for LocalObjectModeTypeAssertion; theorem ...: x is object;`
を規定する。raw subject result は written local-mode symbol/range、asserted
builtin `object` は独立した formula source node を保持する。real Task 55
expansion 1 本を `TermFormulaChecker` に渡し、両 input を definition RHS を
canonical source とする builtin-object identity 1 個へ normalize してから、1
`Inferred` variable term と 1 fact-free `Checked` type assertion を記録する。
exact contract は `BindingId(0)` と source-order use ordinal 1 を要求する。
definition label と expansion entry を独立に guard し、missing/non-exact
definition、reserve、formula は fail closed する。mode declaration
acceptance/inhabitation、formula-side local-mode asserted-head extraction、
general reachability/widening/`qua`、object/set coercion、truth/fact、theorem
acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 146 は exact one-edge bare-set local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseModeTypeAssertion -> set; ChainModeTypeAssertion -> BaseModeTypeAssertion; reserve x for ChainModeTypeAssertion; theorem ...: x is set;`
を規定する。raw subject result は written outer-mode symbol/range、asserted
builtin `set` は独立した formula source node を保持する。real Task 56
expansion 2 本を `TermFormulaChecker` に渡し、両 input を terminal definition
RHS を canonical source とする builtin-set identity 1 個へ再帰的に normalize
してから 1 `Inferred` variable term と 1 fact-free `Checked` type assertion を
記録する。exact contract は `BindingId(0)` と source-order use ordinal 1 を
要求する。両 definition label、chain radix、expansion entry 2 本を独立に guard
し、missing/non-exact definition、reserve、formula は fail closed する。mode
declaration acceptance/inhabitation、formula-side local-mode asserted-head
extraction、general reachability/widening/`qua`、truth/fact、theorem acceptance、
proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 147 は exact one-edge bare-object local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseObjectModeTypeAssertion -> object; ChainObjectModeTypeAssertion -> BaseObjectModeTypeAssertion; reserve x for ChainObjectModeTypeAssertion; theorem ...: x is object;`
を規定する。raw subject result は written outer-mode symbol/range、asserted
builtin `object` は独立した formula source node を保持する。real Task 56
expansion 2 本を `TermFormulaChecker` に渡し、両 input を terminal definition
RHS を canonical source とする builtin-object identity 1 個へ再帰的に
normalize してから 1 `Inferred` variable term と 1 fact-free `Checked` type
assertion を記録する。exact contract は `BindingId(0)` と source-order use
ordinal 1 を要求する。両 definition label、chain radix、expansion entry 2 本を
独立に guard し、missing/non-exact definition、reserve、formula は fail closed
する。mode declaration acceptance/inhabitation、formula-side local-mode
asserted-head extraction、general reachability/widening/`qua`、object/set
coercion、truth/fact、theorem acceptance、proof、CoreIr、ControlFlowIr、VC は
deferred のままである。
task 148 は exact two-edge bare-set local-mode-
chain reserved-variable normalized-reflexive type assertion bridge
`BaseTwoEdgeModeTypeAssertion -> set; MiddleTwoEdgeModeTypeAssertion -> BaseTwoEdgeModeTypeAssertion; OuterTwoEdgeModeTypeAssertion -> MiddleTwoEdgeModeTypeAssertion; reserve x for OuterTwoEdgeModeTypeAssertion; theorem ...: x is set;`
だけを規定する。raw subject result は written outer-mode symbol/range、
asserted builtin `set` は独立した formula source node を保持する。real task
72 expansion 3 本を `TermFormulaChecker` に渡し、両 input を terminal
definition RHS を canonical source とする builtin-set identity 1 個へ再帰的に
normalize してから 1 `Inferred` variable term と 1 fact-free `Checked` type
assertion を記録する。exact contract は `BindingId(0)` と source-order use
ordinal 1 を要求する。definition label 3 個、chain radix 2 個、expansion entry
3 本を独立に guard し、missing/non-exact definition、reserve、formula は fail
closed する。mode declaration acceptance/inhabitation、formula-side local-mode
asserted-head extraction、general reachability/widening/`qua`、truth/fact、
theorem acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 149 は exact two-edge bare-object local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseTwoEdgeObjectModeTypeAssertion -> object; MiddleTwoEdgeObjectModeTypeAssertion -> BaseTwoEdgeObjectModeTypeAssertion; OuterTwoEdgeObjectModeTypeAssertion -> MiddleTwoEdgeObjectModeTypeAssertion; reserve x for OuterTwoEdgeObjectModeTypeAssertion; theorem ...: x is object;`
だけを規定する。raw subject result は written outer-mode symbol/range、asserted
builtin `object` は独立した formula source node を保持する。real task 72
expansion 3 本を `TermFormulaChecker` に渡し、両 input を terminal definition
RHS を canonical source とする builtin-object identity 1 個へ再帰的に normalize
してから 1 `Inferred` variable term と 1 fact-free `Checked` type assertion を
記録する。exact contract は `BindingId(0)` と source-order use ordinal 1 を
要求する。definition label 3 個、chain radix 2 個、expansion entry 3 本を独立に
guard し、missing/non-exact definition、reserve、formula は fail closed する。
mode declaration acceptance/inhabitation、formula-side local-mode asserted-head
extraction、general reachability/widening/`qua`、object/set coercion、truth/fact、
theorem acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
exact source guard、独立した definition/three-link corruption、real frontend/
resolver sidecar が production route を保護する。
task 150 は exact three-edge bare-set local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseThreeEdgeModeTypeAssertion -> set; InnerThreeEdgeModeTypeAssertion -> BaseThreeEdgeModeTypeAssertion; MiddleThreeEdgeModeTypeAssertion -> InnerThreeEdgeModeTypeAssertion; OuterThreeEdgeModeTypeAssertion -> MiddleThreeEdgeModeTypeAssertion; reserve x for OuterThreeEdgeModeTypeAssertion; theorem ...: x is set;`
だけを規定する。raw subject result は written outer-mode symbol/range、asserted
builtin `set` は独立した formula source node を保持する。real task 73
expansion 4 本を `TermFormulaChecker` に渡し、両 input を terminal definition
RHS を canonical source とする builtin-set identity 1 個へ再帰的に normalize
してから 1 `Inferred` variable term と 1 fact-free `Checked` type assertion を
記録する。exact contract は `BindingId(0)` と source-order use ordinal 1 を
要求する。definition label 4 個、chain radix 3 個、expansion entry 4 本を独立に
guard し、missing/non-exact definition、reserve、formula は fail closed する。
mode declaration acceptance/inhabitation、formula-side local-mode asserted-head
extraction、general reachability/widening/`qua`、truth/fact、theorem acceptance、
proof、CoreIr、ControlFlowIr、VC は deferred のままである。exact source guard、
独立した definition/four-link corruption、real frontend/resolver sidecar で
active production route を保護する。
task 151 は exact three-edge bare-object local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseThreeEdgeObjectModeTypeAssertion -> object; InnerThreeEdgeObjectModeTypeAssertion -> BaseThreeEdgeObjectModeTypeAssertion; MiddleThreeEdgeObjectModeTypeAssertion -> InnerThreeEdgeObjectModeTypeAssertion; OuterThreeEdgeObjectModeTypeAssertion -> MiddleThreeEdgeObjectModeTypeAssertion; reserve x for OuterThreeEdgeObjectModeTypeAssertion; theorem ...: x is object;`
だけを規定する。raw subject result は written outer-mode symbol/range、asserted
builtin `object` は独立した formula source node を保持する。real task 73
expansion 4 本を `TermFormulaChecker` に渡し、両 input を terminal definition
RHS を canonical source とする builtin-object identity 1 個へ再帰的に normalize
してから 1 `Inferred` variable term と 1 fact-free `Checked` type assertion を
記録する。exact contract は `BindingId(0)` と source-order use ordinal 1 を
要求する。definition label 4 個、chain radix 3 個、expansion entry 4 本を独立に
guard し、missing/non-exact definition、reserve、formula は fail closed する。
mode declaration acceptance/inhabitation、formula-side local-mode asserted-head
extraction、general reachability/widening/`qua`、object/set coercion、truth/fact、
theorem acceptance、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
exact source guard、独立した definition/four-link corruption、real frontend/
resolver sidecar で active production route を保護する。
task 152 は exact four-edge bare-set local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseFourEdgeModeTypeAssertion -> set; InnerFourEdgeModeTypeAssertion -> BaseFourEdgeModeTypeAssertion; MiddleFourEdgeModeTypeAssertion -> InnerFourEdgeModeTypeAssertion; OuterFourEdgeModeTypeAssertion -> MiddleFourEdgeModeTypeAssertion; TooDeepFourEdgeModeTypeAssertion -> OuterFourEdgeModeTypeAssertion; reserve x for TooDeepFourEdgeModeTypeAssertion; theorem ...: x is set;`
だけを規定する。raw subject result は written outermost-mode symbol/range、
asserted builtin `set` は独立した formula source node を保持する。real task 74
expansion 5 本を `TermFormulaChecker` に渡し、両 input を terminal definition
RHS を canonical source とする builtin-set identity 1 個へ再帰的に normalize
してから 1 `Inferred` variable term と 1 fact-free `Checked` type assertion を
記録する。exact contract は `BindingId(0)` と source-order use ordinal 1 を
要求する。definition label 5 個、chain radix 4 個、expansion entry 5 本を独立に
guard し、missing/non-exact definition、reserve、formula は fail closed する。
mode declaration acceptance/inhabitation、formula-side local-mode asserted-head
extraction、general reachability/widening/`qua`、truth/fact、theorem acceptance、
proof、CoreIr、ControlFlowIr、VC は deferred のままである。exact source guard、
独立した definition/five-link corruption、real frontend/resolver sidecar で
active production route を保護する。
task 153 は exact four-edge bare-object local-mode-chain reserved-variable
normalized-reflexive type assertion bridge
`BaseFourEdgeObjectModeTypeAssertion -> object; InnerFourEdgeObjectModeTypeAssertion -> BaseFourEdgeObjectModeTypeAssertion; MiddleFourEdgeObjectModeTypeAssertion -> InnerFourEdgeObjectModeTypeAssertion; OuterFourEdgeObjectModeTypeAssertion -> MiddleFourEdgeObjectModeTypeAssertion; TooDeepFourEdgeObjectModeTypeAssertion -> OuterFourEdgeObjectModeTypeAssertion; reserve x for TooDeepFourEdgeObjectModeTypeAssertion; theorem ...: x is object;`
だけを規定する。raw subject result は written outermost-mode symbol/range を、
asserted builtin `object` は独立した formula source node を保持する。task 74 の
real expansion 5 本を `TermFormulaChecker` へ渡し、両 input を terminal
definition RHS に canonical anchor された builtin-object identity 1 個へ再帰的に
normalize してから、1 `Inferred` term と 1 fact-free `Checked` type assertion
を記録する。`BindingId(0)` と source-order use ordinal 1 を要求する。definition
label 5 個、chain radix 4 個、expansion entry 5 本を独立 guard し、non-exact
definition/reserve/formula は fail closed とする。declaration acceptance/
inhabitation、formula-side local asserted-head、general reachability/widening/
`qua`、object/set coercion、truth/fact、theorem acceptance、proof/Core/
ControlFlow/VC は deferred のままである。exact source guard、independent
definition/five-link corruption、real frontend/resolver sidecar で active route
を保護する。
task 154 は exact three-edge bare-set local-mode-chain reserved-variable
equality bridge
`BaseThreeEdgeModeEquality -> set; InnerThreeEdgeModeEquality -> BaseThreeEdgeModeEquality; MiddleThreeEdgeModeEquality -> InnerThreeEdgeModeEquality; OuterThreeEdgeModeEquality -> MiddleThreeEdgeModeEquality; reserve z for OuterThreeEdgeModeEquality; theorem ...: z = z;`
だけを規定する。raw result/expected input 4 個は written outer-mode source を
保持し、両 identifier use は source-order ordinal 1、2 で独立に
`BindingId(0)` へ解決する。task 73 の real expansion 4 本は全 role を terminal
RHS に canonical anchor された builtin-set identity 1 個へ再帰的に normalize
してから、2 `Inferred` variable term と 1 fact/deferred-free `Checked` equality
を記録する。全 definition label、chain radix、expansion entry を独立に guard
し、non-exact definition/reserve/formula と withheld chain/terminal shape は
fail closed とする。これは equality type/well-formedness だけであり、mode
declaration acceptance/inhabitation、equality truth/fact、closure/order、theorem
acceptance、proof/Core/ControlFlow/VC は deferred のままである。exact source
guard、独立した definition/radix/expansion corruption matrix、production route、
real frontend/resolver sidecar が active bridge を保護する。
task 155 は exact three-edge bare-object local-mode-chain reserved-variable
equality bridge
`BaseThreeEdgeObjectModeEquality -> object; InnerThreeEdgeObjectModeEquality -> BaseThreeEdgeObjectModeEquality; MiddleThreeEdgeObjectModeEquality -> InnerThreeEdgeObjectModeEquality; OuterThreeEdgeObjectModeEquality -> MiddleThreeEdgeObjectModeEquality; reserve z for OuterThreeEdgeObjectModeEquality; theorem ...: z = z;`
だけを規定する。raw result/expected input 4 個は written outer-mode source を
保持し、両 identifier use は source-order ordinal 1、2 で独立に
`BindingId(0)` へ解決する。task 73 の real expansion 4 本は全 role を terminal
RHS に canonical anchor された builtin-object identity 1 個へ再帰的に normalize
してから、2 `Inferred` variable term と 1 fact/deferred-free `Checked` equality
を記録する。全 definition label、chain radix、expansion entry を独立に guard
し、non-exact definition/reserve/formula と withheld chain/terminal shape は
fail closed とする。これは equality type/well-formedness だけであり、mode
declaration acceptance/inhabitation、object/set coercion、equality truth/fact、
closure/order、theorem acceptance、proof/Core/ControlFlow/VC は deferred の
ままである。exact source guard、独立した definition/radix/expansion corruption
matrix、production route、real frontend/resolver sidecar が active bridge を
保護する。
task 156 は exact three-edge bare-set local-mode-chain reserved-variable
inequality bridge
`BaseThreeEdgeModeInequality -> set; InnerThreeEdgeModeInequality -> BaseThreeEdgeModeInequality; MiddleThreeEdgeModeInequality -> InnerThreeEdgeModeInequality; OuterThreeEdgeModeInequality -> MiddleThreeEdgeModeInequality; reserve z for OuterThreeEdgeModeInequality; theorem ...: z <> z;`
だけを規定する。raw result/expected input 4 個は written outer-mode source を
保持し、両 identifier use は source-order ordinal 1、2 で独立に
`BindingId(0)` へ解決する。task 73 の real expansion 4 本は全 role を terminal
RHS に canonical anchor された builtin-set identity 1 個へ再帰的に normalize
してから、2 `Inferred` variable term と 1 fact/deferred-free pre-desugaring
`Checked` inequality を記録する。全 definition label、chain radix、expansion
entry を独立に guard し、non-exact definition/reserve/formula と withheld
chain/terminal shape は fail closed とする。これは inequality type/well-
formedness だけであり、mode declaration acceptance/inhabitation、inequality
desugaring、truth/fact、closure/order、theorem acceptance、proof/Core/
ControlFlow/VC は deferred のままである。test-first source、trace contract、
exact source guard、独立した definition/radix/expansion corruption matrix、
production route、real frontend/resolver sidecar が active bridge を保護する。
task 157 は exact three-edge bare-object local-mode-chain reserved-variable
inequality bridge
`BaseThreeEdgeObjectModeInequality -> object; InnerThreeEdgeObjectModeInequality -> BaseThreeEdgeObjectModeInequality; MiddleThreeEdgeObjectModeInequality -> InnerThreeEdgeObjectModeInequality; OuterThreeEdgeObjectModeInequality -> MiddleThreeEdgeObjectModeInequality; reserve z for OuterThreeEdgeObjectModeInequality; theorem ...: z <> z;`
だけを規定する。raw result/expected input 4 個は written outer-mode source を
保持し、両 identifier use は source-order ordinal 1、2 で独立に
`BindingId(0)` へ解決する。task 73 の real expansion 4 本は全 role を terminal
RHS に canonical anchor された builtin-object identity 1 個へ再帰的に
normalize してから、2 `Inferred` variable term と 1 fact/deferred-free pre-
desugaring `Checked` inequality を記録する。全 definition label、chain radix、
expansion entry を独立に guard し、non-exact definition/reserve/formula と
withheld chain/terminal shape は fail closed とする。これは inequality type/
well-formedness だけであり、mode declaration acceptance/inhabitation、object/
set coercion、inequality desugaring、truth/fact、closure/order、theorem
acceptance、proof/Core/ControlFlow/VC は deferred のままである。source と
trace contract、production route、独立した corruption matrix、real frontend/
resolver sidecar が active bridge を保護する。
task 158 は exact three-edge bare-set local-mode-chain left reserved-variable
membership bridge
`BaseThreeEdgeModeMembership -> set; InnerThreeEdgeModeMembership -> BaseThreeEdgeModeMembership; MiddleThreeEdgeModeMembership -> InnerThreeEdgeModeMembership; OuterThreeEdgeModeMembership -> MiddleThreeEdgeModeMembership; reserve x for OuterThreeEdgeModeMembership; reserve y for set; theorem ...: x in y;`
だけを規定する。raw left result は written outer-mode source、right result と
sole expected input は独立した explicit-set reserve source を保持し、left
expected input は持たない。checker は `x/y` を source-order ordinal 2/3 で
独立に `BindingId(0/1)` へ解決する。task 73 の real expansion 4 本は 3 role
を terminal RHS に canonical anchor された builtin-set identity 1 個へ normalize
してから、2 `Inferred` variable term と exactly one right-owned expected-type
constraint を持つ 1 fact/deferred-free `Checked` membership を記録する。全
definition label/radix/expansion entry を独立に guard し、non-exact chain、
terminal、reserve、formula、withheld shape は fail closed とする。mode
declaration acceptance/inhabitation、membership truth/fact、implicit closure/
order、theorem acceptance、proof/Core/ControlFlow/VC、object-terminal behavior、
broader chain depth は deferred のままである。source/trace contract、
production route、独立した corruption matrix、real frontend/resolver sidecar
が active bridge を保護する。
task 159 は `reserve x, y for set; theorem
DistinctReservedVariableMembershipPayloadBoundary: x in y;` だけを規定する。
reserve item 1 個は shared written set range 1 個を持つ distinct
`BindingId(0/1)` を作り、independent lookup は ordinal 2/3 を使う。left/right
result と sole right expected role はその range を保持し、left expected role は
なく、checker は normalized builtin-set identity 1 個、2 `Inferred` variable、
right-owned constraint 1 個を持つ 1 fact/deferred-free `Checked` membership を
記録する。exact source と matched-output corruption guard を必須とする。
membership truth/fact、closure/order、theorem acceptance、proof/Core/VC、
separate declaration、broader shape は deferred のままである。source/trace
contract、production route、独立した corruption matrix、real frontend/resolver
sidecar が active bridge を保護する。
task 161 は source `reserve x for set; reserve y for set; theorem
MultipleReserveDeclarationInequalityPayloadBoundary: x <> y;` だけを規定する。
reserve item 2 個は distinct written set range を持つ distinct `BindingId(0/1)` と
ordinal 2/3 の独立 lookup を生成しなければならない。各 operand result/expected
role は binding 固有の range を保持しながら全 4 role を earlier `x` range に
canonical anchor された builtin-set identity 1 個へ normalize し、2 `Inferred`
variable と 2 ordered constraint を持つ 1 fact/deferred-free pre-desugaring
`Checked` inequality を生成する。exact source、route order、matched output、
corruption guard を必須とする。desugaring/truth/fact、closure/order、theorem
acceptance、proof/Core/VC、shared range、broader shape は deferred のままである。
source/trace contract、production route、corruption coverage、real sidecar が
active bridge を保護する。
task 162 は active source `reserve x for set; reserve y for set; theorem
MultipleReserveDeclarationMembershipPayloadBoundary: x in y;` だけを規定する。
reserve item 2 個は distinct written set range を持つ distinct `BindingId(0/1)` と
ordinal 2/3 の独立 lookup を生成しなければならない。left result は first range、
right result と sole right expected role は second range を保持し、left expected
role は持たない。3 role は earlier `x` range に canonical anchor された builtin-
set identity 1 個へ normalize されてから、2 `Inferred` variable と exactly one
right-owned constraint を持つ 1 fact/deferred-free `Checked` membership を生成する。
exact source、route order、matched output、corruption guard を必須とする。
membership truth/fact、closure/order、theorem acceptance、proof/Core/VC、shared
range、broader shape は deferred のままである。production route、独立した
corruption/near-miss coverage、real frontend/resolver sidecar が contract を実装し
guard するため active count は 113 件である。
task 163 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 4 個が
`OuterThreeEdgeObjectModeMembership -> MiddleThreeEdgeObjectModeMembership ->
InnerThreeEdgeObjectModeMembership -> BaseThreeEdgeObjectModeMembership ->
object` を形成し、outer mode の `reserve x`、`reserve y for set`、
`ThreeEdgeLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;`
が続く active source だけを規定する。実装は ordinal 2/3 の
`BindingId(0/1)`、raw outer-mode left result、独立した explicit-set right result /
sole expected input、no left expected input を保持し、real AST-derived expansion
4 本をすべて消費して distinct terminal-object-RHS / explicit-set identity へ
normalize しなければならない。その後 2 `Inferred` variable と exactly one
right-owned constraint を持つ 1 fact/deferred-free `Checked` membership を要求する。
exact route-order、near-miss、matched-output、expansion corruption、real
frontend/resolver sidecar guard が active route を保護する。membership truth/fact、object/set
coercion、closure/order、theorem acceptance、proof/Core/VC、他の chain depth、
broader shape は deferred のままであり、active runner は 114 件である。
task 164 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 5 個が `TooDeepFourEdgeModeMembership ->
OuterFourEdgeModeMembership -> MiddleFourEdgeModeMembership ->
InnerFourEdgeModeMembership -> BaseFourEdgeModeMembership -> set` を形成し、
outermost mode の `reserve x`、`reserve y for set`、
`FourEdgeLocalModeReservedVariableMembershipPayloadBoundary: x in y;` が続く
active source だけを規定する。実装は ordinal 2/3 の
`BindingId(0/1)`、raw outermost-mode left provenance、独立した explicit-set
right result/sole expected provenance、no left expected input を保持し、real
AST-derived expansion 5 本をすべて消費して 3 type role を terminal-set-RHS
identity 1 個へ normalize しなければならない。その後 2 `Inferred`
variable と exactly one right-owned constraint を持つ 1 fact/deferred-free
`Checked` membership を要求する。exact route-order、near-miss、matched-
output、expansion corruption、real frontend/resolver sidecar guard は必須で
ある。truth/fact、closure/order、theorem acceptance、proof/Core/VC、object-
terminal behavior、他 chain depth、broader shape は deferred のままである。
production route、full corruption/near-miss coverage、real sidecar が active
runner 115 を保護する。
task 165 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 5 個が
`TooDeepFourEdgeObjectModeMembership -> OuterFourEdgeObjectModeMembership ->
MiddleFourEdgeObjectModeMembership -> InnerFourEdgeObjectModeMembership ->
BaseFourEdgeObjectModeMembership -> object` を成し、outermost mode の
`reserve x`、`reserve y for set`、
`FourEdgeLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;`
を続ける active source だけを規定する。実装は ordinal 2/3 で `x/y` を
`BindingId(0/1)` へ解決し、raw outermost-mode left provenance と独立した
explicit-set right result / sole expected provenance を保持し、left expected
input を持たず、real AST-derived expansion 5 本を消費して distinct terminal-
object-RHS / explicit-set identity へ normalize しなければならない。2
`Inferred` variable、exactly one right-owned constraint を持つ 1 fact/deferred-
free `Checked` membership を要求する。membership truth/fact、object/set
coercion、closure/order、theorem acceptance、proof/Core/VC、他 chain depth、
broader shape は deferred のままとする。fixture、expectation、trace backlink
6 件、exact route-order、near-miss、matched-output、expansion-corruption、real
frontend/resolver sidecar guard が active runner 116 を保護する。
task 166 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 5 個が `TooDeepFourEdgeModeEquality ->
OuterFourEdgeModeEquality -> MiddleFourEdgeModeEquality ->
InnerFourEdgeModeEquality -> BaseFourEdgeModeEquality -> set` を成し、
outermost mode の `reserve z` と
`FourEdgeLocalModeReservedVariableEqualityPayloadBoundary: z = z;` を続ける
active source だけを規定する。実装は両 use を ordinal 1/2 の
`BindingId(0)` へ解決し、raw result/expected input 4 個を保持し、real
expansion 5 本を消費して全 role を terminal-set-RHS identity 1 個へ normalize
しなければならない。その後 2 `Inferred` variable、1 fact/deferred-free
`Checked` equality、ordered operand-owned expected constraint 2 個を要求する。
exact route-order、definition/link/depth ごとの
near miss、matched-output/expansion corruption、real frontend/resolver sidecar
を必須とする。declaration acceptance/inhabitation、equality truth/fact、
closure/order、theorem acceptance、proof/Core/VC、object-terminal behavior、
他 depth、broader shape は deferred のままである。fixture/expectation、trace
backlink 6 件、exact routing、full near-miss/corruption matrix、real frontend/
resolver sidecar が active runner 117 を保護する。
task 167 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 5 個が
`TooDeepFourEdgeObjectModeEquality -> OuterFourEdgeObjectModeEquality ->
MiddleFourEdgeObjectModeEquality -> InnerFourEdgeObjectModeEquality ->
BaseFourEdgeObjectModeEquality -> object` を成し、outermost mode の
`reserve z` と
`FourEdgeLocalObjectModeReservedVariableEqualityPayloadBoundary: z = z;` を
続ける active source だけを規定する。実装は両 use を ordinal 1/2 の
`BindingId(0)` へ解決し、raw result/expected input 4 個を保持し、real
expansion 5 本を消費して全 role を terminal-object-RHS identity 1 個へ
normalize しなければならない。その後 2 `Inferred` variable、1 fact/
deferred-free `Checked` equality、ordered operand-owned expected constraint 2
個を object/set coercion なしで要求する。exact route-order、definition/link/
depth ごとの near miss、matched-output/expansion corruption、real frontend/
resolver sidecar を必須とする。declaration acceptance/inhabitation、equality
truth/fact、closure/order、theorem acceptance、proof/Core/VC、set-terminal
behavior、他 depth、broader shape は deferred のままである。fixture/
expectation、trace backlink 6 件、exact routing、full near-miss/corruption
matrix、real frontend/resolver sidecar が active runner 118 を保護する。
task 168 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 5 個が
`TooDeepFourEdgeModeInequality -> OuterFourEdgeModeInequality ->
MiddleFourEdgeModeInequality -> InnerFourEdgeModeInequality ->
BaseFourEdgeModeInequality -> set` を成し、outermost mode の `reserve z` と
`FourEdgeLocalModeReservedVariableInequalityPayloadBoundary: z <> z;` を続ける
test-first source だけを規定する。実装は両 use を ordinal 1/2 の
`BindingId(0)` へ解決し、raw result/expected input 4 個を保持し、real
expansion 5 本を消費して全 role を terminal-set-RHS identity 1 個へ normalize
しなければならない。その後 2 `Inferred` variable、1 fact/deferred-free
pre-desugaring `Checked` inequality、ordered operand-owned expected constraint 2
個を要求する。exact route-order、near-miss、matched-output、expansion-
corruption、real sidecar guard を必須とする。declaration acceptance/
inhabitation、inequality desugaring/truth/fact、closure/order、theorem
acceptance、proof/Core/VC、object-terminal behavior、他 depth、broader shape は
deferred のままである。fixture/expectation、trace backlink 6 件、exact routing、
full near-miss/corruption coverage、real frontend/resolver sidecar が active
runner 119 を保護する。
task 169 は unique / unrecovered / same-module / argument-free / source-
preceding な mode definition 5 個が
`TooDeepFourEdgeObjectModeInequality -> OuterFourEdgeObjectModeInequality ->
MiddleFourEdgeObjectModeInequality -> InnerFourEdgeObjectModeInequality ->
BaseFourEdgeObjectModeInequality -> object` を成し、outermost mode の
`reserve z` と
`FourEdgeLocalObjectModeReservedVariableInequalityPayloadBoundary: z <> z;` を
続ける test-first source だけを規定する。実装は両 use を ordinal 1/2 の
`BindingId(0)` へ解決し、raw result/expected input 4 個を保持し、real
expansion 5 本を消費して全 role を terminal-object-RHS identity 1 個へ
normalize しなければならない。その後 2 `Inferred` variable、1 fact/
deferred-free pre-desugaring `Checked` inequality、ordered operand-owned
expected constraint 2 個を object/set coercion なしで要求する。exact route-
order、near-miss、matched-output、expansion-corruption、real sidecar guard を
必須とする。declaration acceptance/inhabitation、inequality desugaring/truth/
fact、closure/order、theorem acceptance、proof/Core/VC、set-terminal behavior、
他 depth、broader shape は deferred のままである。fixture/expectation、trace
backlink 6 件、exact routing、full near-miss/corruption coverage、real frontend/
resolver sidecar が active runner 120 を保護する。
task 172 が規定するのは、unique / unrecovered / same-module / argument-free /
source-preceding な mode definition 7 本が `ChainMode6 -> ChainMode5 ->
ChainMode4 -> ChainMode3 -> ChainMode2 -> ChainMode1 -> BaseMode -> set` を
形成し、その後に `reserve z for ChainMode6;` と
`LongLocalModeReservedVariableEqualityPayloadBoundary: z = z;` が続く exact
test-first source だけである。implementation は real AST-derived expansion
7 本すべてを消費し、両方の use を ordinal 1/2 の `BindingId(0)` に解決し、
raw `ChainMode6` result/expected input 4 個を保持して、全 role を terminal
`BaseMode` builtin-set RHS に anchor された identity 1 個へ normalize する。
2 `Inferred` variable、1 fact/deferred-free `Checked` equality、ordered
operand-owned expected constraint 2 個を要求する。exact route order、definition/
link/order/depth/recovery/context/parameterization ごとの near miss、matched-
output / expansion corruption、real frontend/resolver sidecar を必須とする。
declaration acceptance/inhabitation、equality truth/fact、closure/order、theorem
acceptance、formula-statement/proof/Core/ControlFlow/VC payload、imported/
attributed/argument-bearing または別 chain shape、general unbounded semantics
は deferred のままである。fixture、expectation、trace backlink 6 件、
production route、full near-miss/corruption matrix、real frontend/resolver
sidecar が active runner 121 を保護する。
task 173 は同じ definition 7 本と `reserve z for ChainMode6;` の後に
`LongLocalModeReservedVariableInequalityPayloadBoundary: z <> z;` だけが続く
exact sibling source を規定する。real expansion 7 本すべてと同じ raw
provenance、ordinal 1/2 の `BindingId(0)`、terminal `BaseMode` RHS identity、
2 `Inferred` variable、ordered operand-owned expected constraint 2 個を保持
してから、1 fact/deferred-free pre-desugaring `Checked` inequality を生成する。
task 172 と同じ exact/near-miss/corruption/real-sidecar guard breadth を必須と
する。inequality desugaring/truth/fact、acceptance、closure/order、theorem/
proof/Core/ControlFlow/VC、別 chain shape、general unbounded semantics は
deferred のままである。
fixture、expectation、backlink 6 件、exact routing、shared full guard matrix、
task 173 corruption test、real sidecar が active runner 122 を保護する。
task 174 は同じ definition 7 本、ordered `reserve x for ChainMode6;` と
`reserve y for set;`、その後に
`LongLocalModeReservedVariableMembershipPayloadBoundary: x in y;` だけが続く
exact membership sibling を規定する。production route は real expansion 7 本
すべてを消費し、raw `ChainMode6` left result と独立した explicit-set right
result/sole right expected input を保持する。ordinal 2/3 の `BindingId(0/1)`、
terminal `BaseMode` RHS builtin-set identity 1 個へ 3 role すべてを normalize
し、left expected input は存在させず、2 `Inferred` variable、right-owned
constraint 1 個、1 fact/deferred-free `Checked` membership を記録する。task 172
の full structural guard matrix と task 174 membership-specific matched-output
corruption/real-sidecar test を必須とする。membership truth/fact、acceptance、
closure/order、theorem/proof/Core/ControlFlow/VC、別 chain shape、general
unbounded semantics は deferred のままである。fixture、expectation、backlink
6 件、exact routing、shared full structural guard、membership-specific corruption
test、real sidecar が active runner 123 を保護する。
task 175 は同じ definition 7 本、`reserve x for ChainMode6;`、その後に
`LongLocalModeReservedVariableTypeAssertionPayloadBoundary: x is set;` だけが
続く exact normalized-reflexive type-assertion sibling を規定する。production
route は real expansion 7 本すべてを消費し、raw `ChainMode6` subject result と
独立した formula-side builtin-set asserted input を保持する。ordinal 1 の
`BindingId(0)`、terminal `BaseMode` RHS builtin-set identity 1 個へ両 role を
normalize し、general reachability を用いず 1 `Inferred` variable と 1 fact/
deferred-free `Checked` type assertion を記録する。task 172 の full structural
guard matrix と task 175 type-assertion-specific matched-output corruption/real-
sidecar test を必須とする。widening/`qua`、assertion truth/fact、acceptance、
closure/order、theorem/proof/Core/ControlFlow/VC、別 chain shape、general
unbounded semantics は deferred のままである。test-first fixture、expectation、
backlink 7 件、production routing、type-assertion-specific corruption coverage、
real sidecar が active runner 124 を保護する。
task 176 は
`LongLocalObjectModeReservedVariableEqualityPayloadBoundary: z = z;` で終わる
exact builtin-object-terminal definition chain 7 本の sibling だけを規定する。
production route は task 74 の AST-bounded source producer と task 167
の equality consumer を合成し、real expansion 7 本を消費して raw
`ChainObjectMode6` result/expected input 4 個、ordinal 1/2 の `BindingId(0)` を
保持し、全 role を terminal `BaseObjectMode` RHS builtin-object identity 1 個へ
normalize する。object/set coercion なしで 2 `Inferred` term、ordered operand-
owned constraint 2 個、1 fact/deferred-free `Checked` equality を記録する。
task 172 の shared seven-definition structural guard pattern、task 176 の object-
terminal/matched-output corruption、real-sidecar test を必須とする。truth/fact、
acceptance、closure/order、theorem/proof/Core/ControlFlow/VC、別 chain shape、
general semantics は deferred のままである。test-first fixture、expectation、
backlink 6 件、production routing、object-specific corruption coverage、real
sidecar が active runner 125 を保護する。
task 177 は
`LongLocalObjectModeReservedVariableInequalityPayloadBoundary: z <> z;` で終わる
matching exact builtin-object-terminal definition chain 7 本の sibling だけを規定
する。production route は task 74 の AST-bounded source producer と task 169 の
pre-desugaring inequality consumer を合成し、real expansion 7 本、raw
`ChainObjectMode6` result/expected input 4 個、ordinal 1/2 の `BindingId(0)` を
保持し、全 role を terminal `BaseObjectMode` RHS builtin-object identity 1 個へ
normalize する。object/set coercion なしで 2 `Inferred` term、
ordered operand-owned constraint 2 個、1 fact/deferred-free pre-desugaring
`Checked` inequality を記録する。task 172 の shared seven-definition structural
guard pattern、task 177 の object-terminal/matched-output corruption、real-sidecar
test を必須とする。inequality desugaring、truth/fact、acceptance、closure/order、
theorem/proof/Core/ControlFlow/VC、別 chain shape、general semantics は deferred
のままである。test-first fixture、expectation、backlink 6 件、production
routing、object-specific corruption coverage、real sidecar が active runner 126
を保護する。
task 178 は
`LongLocalObjectModeReservedVariableMembershipPayloadBoundary: x in y;` で終わる
matching exact builtin-object-terminal definition chain 7 本の left-membership
sibling だけを規定する。production route は task 74 の AST-bounded chain producer
と task 165 の object-left/set-right membership consumer を合成し、real expansion
7 本、raw `ChainObjectMode6` left result、独立した explicit-set right result/sole
right expected input、ordinal 2/3 の `BindingId(0/1)` を保持し、distinct terminal
`BaseObjectMode` RHS builtin-object identity と explicit-set identity へ normalize
しなければならない。left expected input なし、2 `Inferred` term、right-owned
constraint 1 個、object/set coercion を用いない 1 fact/deferred-free `Checked`
membership を記録する。task 172 の shared seven-definition structural guard
pattern、task 178 の membership/object-specific matched-output corruption、real-
sidecar test が route を保護する。truth/fact、acceptance、closure/order、theorem/proof/
Core/ControlFlow/VC、別 chain shape、general semantics は deferred のままである。
fixture、expectation、backlink 6 件、production routing、full guard、real sidecar が
active runner 127 を保護する。
task 179 は
`LongLocalObjectModeReservedVariableTypeAssertionPayloadBoundary: x is object;`
で終わる matching normalized-reflexive type-assertion sibling だけを規定する。
production route は task 74 の AST-bounded chain producer と task 153 の object-
normalizing type-assertion consumer を合成し、real expansion 7 本、raw
`ChainObjectMode6` subject result、独立した formula-side builtin-object asserted
input、ordinal 1 の `BindingId(0)` を保持し、両 role を terminal
`BaseObjectMode` RHS builtin-object identity 1 個へ normalize する。
general reachability と object/set coercion を用いず、1 `Inferred` term と 1
fact/deferred-free `Checked` type assertion を記録する。task 172 shared seven-
definition structural guard pattern と task 153 の real object consumer/source
near miss を再利用する。task 175 の matched-output guard は builtin-set asserted
head と raw `ChainObjectMode6` subject provenance corruption を reject するよう
適応し、real-sidecar test が route を保護する。widening/
`qua`、truth/fact、acceptance、closure/order、theorem/proof/Core/ControlFlow/VC、
別 chain shape、general semantics は deferred のままである。fixture、expectation、
trace reference 7 件、production routing、full guard、real sidecar が active
runner 128 を保護する。
task 180 は exact formula-leaf sibling
`theorem SourceDerivedContradictionConstantBoundary: contradiction;` を仕様化する。
source route は task 117 の contradiction-kind mapping と task 115 の standalone
theorem-shape validation pattern を再利用して standalone exact leaf extractor を
追加し、この leaf を synthetic missing-payload reason なしで既存
`FormulaKind::Contradiction` consumer へ渡す。結果は exact source
site/range と module-root context、term、asserted type、expected constraint、
candidate、fact、deferred reason、diagnostic を持たない 1 `Checked` formula を
保持しなければならない。この status は formula type/well-formedness checking
だけを意味する。falsehood/fact publication、theorem acceptance、proof-goal
closure、implicit closure/child graph extraction、`formula_statement` activation、
proof/CoreIr/ControlFlowIr/VC payload を主張しない。exact-source、near-miss/
corruption、real parser/resolver-sidecar guard が route を保護しなければならない。
task 181 は semantic promotion ではなく exactness repair である。reserve
source bridge が real imported `parser.type_fixtures` attribute を観測する場合、
既に credit された source 5 件、すなわち single-binding の positive
`TypeCaseAttr set`、positive または negative `empty set`、negative
`empty object` と、ordered mixed source `reserve x for set; reserve y for non
empty set;` だけを受理しなければならない。exact-source gate は各 attributed
binding の argument-free attribute 1 個と unrelated top-level item なしを要求
する。duplicate/mixed attribute、wrong polarity/head、exact mixed source 外の
multiple binding/item、extra definition は source extraction gap に残る。既存
fail-closed fixture 5 件の evidence-query expectation は保持する。この repair は
`.miz` case を追加せず、attributed type を accept せず、evidence を提供せず、
positive `empty object` を昇格しない。
task 182 は最初の formula-side local-mode asserted head を追加する。exact source
は `mode LocalModeAssertedHeadDef: LocalModeAssertedHead is set;` を含む
`definition` block、`reserve x for LocalModeAssertedHead;` 1 個、
`LocalModeAssertedHeadPayloadBoundary: x is
LocalModeAssertedHead;` だけを含む。producer は独立した raw type-expression
input 2 個を保持する。reserve-owned subject result と formula-owned
asserted type は distinct site/range を持ちながら同じ real local-mode symbol に
resolve する。real AST-derived mode expansion 1 個は known type entry 3 個すべてを
definition RHS に canonical anchor された builtin-set identity 1 個へ normalize
する。prepared type-assertion consumer は ordinal 1 を `BindingId(0)` に解決し、
1 `Inferred` variable と 1 fact/deferred-free normalized-reflexive `Checked`
formula を記録し、general reachability payload を使わない。exact-source、near-
miss、corruption、production-route、real parser/resolver-sidecar guard が builtin/
other-mode asserted head、attributed/argument-bearing head、object terminal、chain、
recovery、extra item、collapsed provenance を reject する。これは type/well-
formedness のみであり、mode declaration acceptance/inhabitation、widening/`qua`、
truth/fact、theorem acceptance、proof/CoreIr/ControlFlowIr/VC、他 asserted-head
family、general semantics は deferred のままである。
task 183 は direct object-terminal sibling を追加する。exact source は `mode
LocalObjectModeAssertedHeadDef: LocalObjectModeAssertedHead is object;` を含む
definition block 1 個、matching reserve 1 個、`LocalObjectModeAssertedHeadPayloadBoundary:
x is LocalObjectModeAssertedHead;` だけを含む。producer は distinct site/range と
同じ resolved mode symbol を持つ独立した raw reserve-subject/formula-side
asserted type-expression input を保持する。real AST-derived
expansion 1 個は known type entry 3 個すべてを definition RHS に canonical anchor
された builtin-object identity 1 個へ normalize する。prepared consumer は ordinal
1 を `BindingId(0)` に解決し、1 `Inferred` variable と 1 fact/deferred-free
normalized-reflexive `Checked` formula を記録し、general reachability と object/set
coercion を用いない。exact/near-miss/corruption/route-order/real frontend-resolver
sidecar guard は set terminal、builtin/other asserted head、chain、attribute、
argument、recovery、extra item、collapsed provenance を reject する。
declaration acceptance/inhabitation、truth/fact、theorem/proof/CoreIr/
ControlFlowIr/VC、他 asserted-head family、general semantics は deferred のままである。
task 184 は one-edge set-terminal
same-outer-mode asserted-head sibling だけを追加する。exact source は `mode
BaseModeAssertedHeadDef: BaseModeAssertedHead is set;` と `mode
ChainModeAssertedHeadDef: ChainModeAssertedHead is BaseModeAssertedHead;` を
含む ordered definition block 2 個、outer-mode reserve 1 個、
`ChainedLocalModeAssertedHeadPayloadBoundary: x is ChainModeAssertedHead;`
だけを含む。producer は distinct site/range と同じ resolved outer-mode symbol を
持つ独立した raw reserve-subject/formula-side asserted type-expression input を
保持する。real AST-derived expansion 2 個は known type entry 3 個
すべてを base definition RHS に canonical anchor された builtin-set identity 1 個へ
normalize する。prepared consumer は ordinal 1 を
`BindingId(0)` に解決し、1 `Inferred` variable と 1 fact/deferred-free
normalized-reflexive `Checked` formula を記録し、general reachability、widening、
`qua` を起動しない。exact/near-miss/corruption/route-order/real
frontend-resolver sidecar guard は wrong link/terminal/order/depth、builtin/base/
other asserted head、attribute、argument、recovery、extra item、collapsed
provenance を reject する。declaration acceptance/inhabitation、
truth/fact、closure/order、theorem/proof/CoreIr/ControlFlowIr/VC、object-terminal/
deeper asserted-head chain、general chain semantics は credit しない。
task 185 は one-edge object-terminal same-outer-mode asserted-head sibling だけを
追加する。exact source は `mode BaseObjectModeAssertedHeadDef:
BaseObjectModeAssertedHead is object;` と `mode ChainObjectModeAssertedHeadDef:
ChainObjectModeAssertedHead is BaseObjectModeAssertedHead;` を含む ordered
definition block 2 個、outer-mode reserve 1 個、
`ChainedLocalObjectModeAssertedHeadPayloadBoundary: x is
ChainObjectModeAssertedHead;` だけを含む。producer は distinct site/range と同じ
resolved outer-mode symbol を持つ独立した raw reserve-subject/formula-side
asserted type-expression input を保持する。real AST-derived
expansion 2 個は known type entry 3 個すべてを base definition RHS に canonical
anchor された builtin-object identity 1 個へ normalize する。
consumer は ordinal 1 を `BindingId(0)` に解決し、1 `Inferred`
variable と 1 fact/deferred-free normalized-reflexive `Checked` formula を記録し、
general reachability、widening、`qua`、object/set coercion を起動してはならない。
exact/near-miss/corruption/route-order/real frontend-resolver sidecar guard は wrong
link/terminal/order/depth、builtin/base/other asserted head、attribute、argument、
imported provenance、recovery、extra item、collapsed provenance、builtin-set output
corruption を reject する。shared trace backlink 5 個と dedicated row 1 個が
active runner 133 を保護する。declaration/attribute
acceptance、broader term/formula、child graph、truth/fact、closure/order、theorem/
proof/CoreIr/ControlFlowIr/VC、deeper/他 asserted-head chain、general chain
semantics は credit しない。module layout 更新は不要である。
task 186 は two-edge set-terminal same-outer-mode asserted-head slice だけを追加する。
exact source は `mode BaseTwoEdgeModeAssertedHeadDef:
BaseTwoEdgeModeAssertedHead is set;`、`mode MiddleTwoEdgeModeAssertedHeadDef:
MiddleTwoEdgeModeAssertedHead is BaseTwoEdgeModeAssertedHead;`、`mode
OuterTwoEdgeModeAssertedHeadDef: OuterTwoEdgeModeAssertedHead is
MiddleTwoEdgeModeAssertedHead;` を含む ordered definition block 3 個、outer-mode
reserve 1 個、`TwoEdgeLocalModeAssertedHeadPayloadBoundary: x is
OuterTwoEdgeModeAssertedHead;` だけを含む。producer は separate site/range と同じ
resolved outer-mode symbol を持つ distinct raw reserve-subject/formula-side
asserted type-expression input を保持する。real AST-derived expansion 3 個は known
type entry 3 個すべてを `BaseTwoEdgeModeAssertedHead` definition RHS に canonical
anchor された builtin-set identity 1 個へ normalize しなければならない。
consumer は ordinal 1 を `BindingId(0)` に解決し、1 `Inferred` variable と 1
fact/deferred-free normalized-reflexive `Checked` formula を記録し、reachability、
widening、`qua` を起動してはならない。exact/near-miss/corruption/route-order/
real frontend-resolver sidecar guard は各 missing expansion、wrong link/terminal/
order/depth、duplicate、forward/recovered/contextual/parameterized/argument-
bearing/attributed definition、direct/one-edge/deeper/object-terminal shape、non-
exact reserve/formula、wrong subject、builtin/base/middle/other/attributed/
argument-bearing asserted head、imported/ambiguous provenance、recovery、extra
item、collapsed provenance、builtin-object output corruption を reject する。
shared trace backlink 5 個と dedicated row 1 個が active runner 134 を保護する。
object-terminal/deeper/imported asserted head、declaration/attribute acceptance、
broader term/formula/child graph、truth/fact、closure/order、theorem/proof/CoreIr/
ControlFlowIr/VC、general chain semantics は credit しない。module layout 更新は
不要である。
task 187 は two-edge object-terminal same-outer-mode asserted-head slice だけを
追加する。exact source は ordered definition `mode
BaseTwoEdgeObjectModeAssertedHeadDef: BaseTwoEdgeObjectModeAssertedHead is
object;`、`mode MiddleTwoEdgeObjectModeAssertedHeadDef:
MiddleTwoEdgeObjectModeAssertedHead is BaseTwoEdgeObjectModeAssertedHead;`、
`mode OuterTwoEdgeObjectModeAssertedHeadDef: OuterTwoEdgeObjectModeAssertedHead
is MiddleTwoEdgeObjectModeAssertedHead;`、
outer-mode reserve 1 個、`TwoEdgeLocalObjectModeAssertedHeadPayloadBoundary: x is
OuterTwoEdgeObjectModeAssertedHead;` だけを含む。producer は同じ local outer
symbol 向けの distinct raw subject/asserted type-expression site/range を保持する。
real AST-derived expansion 3 個は known entry 3 個すべてを base definition RHS
に canonical anchor された builtin-object identity 1 個へ normalize する。
consumer は ordinal 1 を `BindingId(0)` に解決し、expected constraint、
reachability、widening、`qua`、object/set coercion を持たない 1 `Inferred`
variable と 1 fact/deferred-free normalized-reflexive `Checked` assertion を
記録する。exact/near-miss/corruption/route-order/real frontend-resolver sidecar
guard は missing/wrong/duplicate/reordered/forward/recovered/contextual/
parameterized/argument-bearing/attributed link または wrong label、set-terminal/
direct/one-edge/deeper shape、builtin/base/middle/other asserted head および
attributed/argument-bearing formula-side asserted head、imported Base/Middle/Outer、
imported/ambiguous asserted provenance、extra/collapsed provenance、`BuiltinSet`
output corruption を reject する。shared backlink 5 個と dedicated trace row 1 個
が active runner 135 を保護する。positive imported semantics、declaration/
attribute acceptance、broader term/formula/child graph、truth/fact、implicit
closure/order、theorem acceptance、proof/CoreIr/ControlFlowIr/VC、deeper asserted
head、general chain semantics は credit
しない。Step 5 は active、Steps 6/7 は deferred のまま。module layout 更新は
不要である。
task 160 は source
`reserve x, y for set; theorem DistinctReservedVariableInequalityPayloadBoundary: x <> y;`
だけを規定する。reserve item 1 個は shared written set range 1 個を持つ distinct
`BindingId(0/1)` と ordinal 2/3 の独立 lookup を生成しなければならない。両
operand result と operand-owned expected role 2 個はその range を保持して shared-
source builtin-set identity 1 個へ normalize し、2 `Inferred` variable と 2 ordered
constraint を持つ 1 fact/deferred-free pre-desugaring `Checked` inequality を生成する。
exact source、route order、matched output、corruption guard を必須とする。
inequality desugaring/truth/fact、closure/order、theorem acceptance、proof/Core/VC、
separate declaration、broader shape は deferred のままである。source/trace
contract、production route、独立した corruption coverage、real frontend/resolver
sidecar が active bridge を保護する。

task 188 は exact builtin-object reserved-variable
equality source `reserve x for object; theorem
ReservedObjectVariableEqualityPayloadBoundary: x = x;` だけを追加する。
production route は real source reserve handoff と既存 reserved-variable binary-
formula checker builder を再利用し、source-order use 2 個を ordinal 1/2 で
`BindingId(0)` に解決し、single written `object` range をすべて保持する distinct
result/expected role site 4 個を残さなければならない。checker output は written
reserve type に anchor された canonical known builtin-object identity 1 個、
`Inferred` variable term 2 個、operand-owned ordered expected constraint 2 個、
fact/deferred-free `Checked` equality 1 個を含まなければならない。exact/near-
miss test は別 label/operand/operator、status/recovery/extra item、multiple binding
または reserve item、`set`、mode、structure、attributed、argument-bearing reserve
head を reject する。task-local negative probe は binding/ordinal drift、
`BuiltinSet` head corruption、collapsed role site、wrong source projection、missing
expected input を reject し、positive count/status/constraint/canonical-source
assertion と shared formula-output validator が immutable checker output を固定する。
real frontend/resolver sidecar が active fixture を guard する。これは
type/well-formedness checking だけであり、object/set coercion、non-reflexive または
general object equality、truth/fact、implicit closure/order、theorem acceptance、
proof execution、CoreIr/ControlFlowIr/VC/proof payload は deferred のままである。

task 189 は exact builtin-object reserved-variable type assertion
`reserve x for object; theorem
ReservedObjectVariableTypeAssertionPayloadBoundary: x is object;` だけを追加する。
production route は real source reserve handoff と既存 reserved-variable type-
assertion builder を再利用し、subject を source-order ordinal 1 で
`BindingId(0)` に解決し、reserve-derived subject result と formula-side asserted
builtin `object` を distinct site/source range として保持しなければならない。
raw input 2 個はいずれも argument/attribute-free `BuiltinObject` であり、written
reserve type を canonical anchor とする known builtin-object identity 1 個へ
normalize しなければならない。immutable checker result は `Inferred` variable
1 個、known type entry 3 個、known normalized type 1 個、expected constraint/
candidate/fact/diagnostic/deferred reason 0 個、`Checked` `TypeAssertion` 1 個を
含まなければならない。exact/near-miss test は wrong label/subject、negation、
status/recovery/extra item、multiple binding/reserve、`set`、mode、structure、
attributed、argument-bearing、imported、ambiguous reserve/asserted head を reject
する。task-local corruption probe は binding/ordinal drift、raw input いずれかの
`BuiltinSet` 置換、collapsed/wrong source/site provenance を reject し、positive
count/status/constraint/canonical-source assertion と shared type-assertion output
validator が immutable checker table を固定する。real frontend/resolver sidecar
は active fixture を guard する。これは normalized-reflexive type/well-formedness checking
だけである。general reachability/widening/`qua`、object/set coercion、truth/fact、
implicit closure/order、theorem acceptance、proof execution、CoreIr/ControlFlowIr/
VC/proof payload は deferred のままとする。checker source と module layout の
変更は不要である。

task 190 は exact builtin-object reserved-variable inequality `reserve x for
object; theorem ReservedObjectVariableInequalityPayloadBoundary: x <> x;`
だけを追加する。production route は real source reserve handoff と既存の
reserved-variable binary-formula builder を再利用し、source-order ordinal 1/2
の両 use を `BindingId(0)` へ解決し、raw type input が written `object` range
1 個を保持する distinct result/expected role site 4 個を維持しなければ
ならない。すべての raw input は argument/attribute-free `BuiltinObject` で、
written reserve type を canonical anchor とする known builtin-object identity
1 個へ normalize しなければならない。immutable checker result は
`Inferred` variable 2 個、known type entry 6 個、known normalized type 1 個、
ordered operand-owned expected constraint 2 個、candidate/fact/diagnostic/
deferred reason 0 個、pre-desugaring `Checked` `Inequality` 1 個を含まなければ
ならない。exact/near-miss test は別 label/operand/operator、status/recovery/
extra item、multiple binding/reserve、`set`、mode、structure、attributed、
argument-bearing、imported、ambiguous reserve head を拒否する。task-local
corruption probe は binding/ordinal drift、`BuiltinSet` substitution、collapsed
role、wrong source projection、missing expected input を拒否し、positive count/
status/constraint/canonical-source assertion と shared binary-formula output
validator が immutable checker table を固定する。real frontend/resolver
sidecar は active fixture を保護する。これは type/well-formedness checking
のみであり、inequality desugaring/equality truth、object/set coercion、fact、
implicit closure/order、theorem acceptance、proof execution、CoreIr/
ControlFlowIr/VC/proof payload は deferred のままである。checker source または
module-layout change は不要であった。

task 191 は exact distinct-binding shared-builtin-object equality `reserve x,
y for object; theorem DistinctReservedObjectVariableEqualityPayloadBoundary:
x = y;` だけを追加する。production route は real one-item/two-binding
shared-range reserve handoff と既存 builtin-object binary-formula consumer を
合成し、source-order ordinal 2/3 の use を `BindingId(0)` と
`BindingId(1)` に解決し、raw type input が shared written `object` range 1 個
を保持する distinct result/expected role site 4 個を維持しなければならない。
raw input 4 個はいずれも argument/attribute-free `BuiltinObject` であり、
reserve range を canonical anchor とする known builtin-object identity 1 個へ
normalize する。immutable checker result は `Inferred` variable 2 個、known
type entry 6 個、known normalized type 1 個、operand-owned ordered expected
constraint 2 個、candidate/fact/diagnostic/deferred reason 0 個、`Checked`
`Equality` 1 個を含まなければならない。exact/near-miss test は別 label、
reversed/same/unknown operand、別 operator、status/recovery/extra item、single/
extra/separate reserve binding、`set`、mode、structure、attributed、argument-
bearing、imported、ambiguous reserve head を拒否する。task-local corruption
probe は collapsed binding identity、ordinal drift、`BuiltinSet` substitution、
collapsed role、誤った shared source projection、missing expected input を
拒否し、positive count/status/constraint/canonical-source assertion と shared
binary-formula output validator は immutable checker table を固定する。real
frontend/resolver sidecar は active fixture を guard しなければならない。
これは type/well-formedness checking のみである。equality truth、object/set
coercion、fact、implicit closure/order、theorem acceptance、proof execution、
CoreIr/ControlFlowIr/VC/proof payload は deferred のままとする。checker
source または module-layout change は不要であった。

task 192 は exact distinct-binding shared-builtin-object inequality `reserve x,
y for object; theorem DistinctReservedObjectVariableInequalityPayloadBoundary:
x <> y;` だけを対象とする。production route は real one-item/two-binding
shared-range builtin-object reserve handoff と既存 pre-desugaring inequality
consumer を合成し、source-order use を ordinal 2 と 3 で `BindingId(0)` と
`BindingId(1)` に解決し、raw type input が shared written `object` range 1 個を
保持する distinct result/expected role site 4 個を残さなければならない。raw
input 4 個はいずれも argument/attribute-free `BuiltinObject` であり、reserve
range を canonical anchor とする known builtin-object identity 1 個へ normalize
しなければならない。immutable checker result は `Inferred` variable 2 個、
known type entry 6 個、known normalized type 1 個、operand-owned ordered expected
constraint 2 個、candidate/fact/diagnostic/deferred reason 0 個、`Checked`
`Inequality` 1 個を含まなければならない。exact/near-miss test は wrong label、
reversed/same/isolated-left/unknown operand、wrong operator、status/recovery/
extra item、single/extra/separate reserve binding、`set`、mode、structure、
attributed、argument-bearing、imported、ambiguous reserve head を reject する。
task-local corruption probe は collapsed binding identity、ordinal drift、
`BuiltinSet` substitution、collapsed role、wrong shared source projection、
missing expected input を reject し、positive count/status/constraint/canonical-
source assertion と shared binary-formula output validator が immutable checker
table を固定する。real frontend/resolver sidecar が active fixture を guard
する。これは type/well-formedness checking のみであり、inequality desugaring/
equality truth、object/set coercion、fact、implicit closure/order、theorem
acceptance、proof execution、CoreIr/ControlFlowIr/VC/proof payload は deferred
のままである。checker source または module-layout change は不要であった。

task 193 は exact multiple-reserve-declaration builtin-object equality
`reserve x for object; reserve y for object; theorem
MultipleObjectReserveDeclarationEqualityPayloadBoundary: x = y;` だけを対象と
する。production route は Task 124 の real two-item/two-binding/distinct-
written-range reserve handoff と builtin-object equality consumer を合成し、
source-order use を ordinal 2 と 3 で `BindingId(0)` と `BindingId(1)` に解決し、
raw type input が binding ごとの distinct written `object` range 2 個を保持する
distinct result/expected role site 4 個を残す。raw input 4 個はいずれも
argument/attribute-free `BuiltinObject` であり、先行する `x` reserve range を
canonical anchor とする known builtin-object identity 1 個へ normalize する。
immutable checker result は `Inferred` variable 2 個、known type entry 6 個、
known normalized type 1 個、operand-owned ordered expected constraint 2 個、
candidate/fact/diagnostic/deferred reason 0 個、`Checked` `Equality` 1 個を含む。
exact/near-miss test は wrong label、reversed/same/isolated-unknown operand、
other operator、status/recovery/extra theorem、shared/reordered/mixed/extra
reserve item、numeral operand、attributed/argument-bearing/local/imported/
ambiguous mode/structure head を reject する。corruption probe は binding/
ordinal/range/role/head/raw-source/canonical-source/expected-input/module drift
を reject し、positive checker-table/canonical-source assertion と real
frontend/resolver sidecar が active fixture を guard する。これは type/well-
formedness checking のみであり、equality truth、object/set coercion、fact、
implicit closure/order、theorem acceptance、proof execution、CoreIr/
ControlFlowIr/VC/proof payload、shared-range shape、broader multiple-reserve
object shape は deferred のままである。checker source または module-layout
change は不要であった。

task 194 は exact multiple-reserve-declaration builtin-object inequality
`reserve x for object; reserve y for object; theorem
MultipleObjectReserveDeclarationInequalityPayloadBoundary: x <> y;` だけを対象と
する。production route は Task 193 の real ordered two-item/two-binding/
distinct-written-object-range handoff と pre-desugaring builtin-object
inequality consumer を合成する。source-order use を ordinal 2 と 3 で
`BindingId(0)` と `BindingId(1)` に解決し、raw type input が binding ごとの
written `object` range 2 個を保持する distinct result/expected role site 4 個を
残す。raw input 4 個はいずれも argument/attribute-free `BuiltinObject` であり、
先行する `x` reserve range を canonical anchor とする known builtin-object
identity 1 個へ normalize する。immutable checker result は `Inferred`
variable 2 個、known type entry 6 個、known normalized type 1 個、operand-owned
ordered expected constraint 2 個、candidate/fact/diagnostic/deferred reason 0
個、pre-desugaring `Checked` `Inequality` 1 個を含む。exact/near-miss test は
wrong label、reversed/same/isolated-unknown operand、other operator、status/
recovery/extra theorem、shared/reordered/mixed/extra reserve item、numeral
operand、attributed/argument-bearing/local/imported/ambiguous mode/structure
head を reject する。corruption probe は binding/ordinal/range/role/head/raw-
source/canonical-source/expected-input/module drift を reject し、positive
checker-table assertion、route isolation、real frontend/resolver sidecar が
active fixture を guard する。これは type/well-formedness checking のみで
あり、inequality desugaring/equality truth、object/set coercion、fact、implicit
closure/order、theorem acceptance、proof execution、CoreIr/ControlFlowIr/VC/
proof payload、shared-range shape、broader multiple-reserve object shape は
deferred のままである。checker source または module-layout change は不要で
あった。

task 195 は ordered definition 4 個 `Outer -> Middle -> Inner -> Base -> set`、
`OuterThreeEdgeModeAssertedHead` reserve 1 個、
`ThreeEdgeLocalModeAssertedHeadPayloadBoundary: x is
OuterThreeEdgeModeAssertedHead;` を持つ exact three-edge set-terminal same-
outer-mode asserted-head source だけを対象とする。production route は Task 73
の real four-expansion AST handoff と Task 186 の same-symbol formula-side
asserted-head consumer を合成する。ordinal 1 を `BindingId(0)` に解決し、outer
symbol の raw reserve-subject と formula asserted-type の独立した site/range を
保持し、local bare argument/attribute/context/recovery-free expansion 4 個だけを
消費する。known type entry 3 個は base definition RHS を canonical anchor と
する `BuiltinSet` identity 1 個へ normalize する。immutable result は
`Inferred` variable 1 個、expected constraint 0 個、candidate/fact/diagnostic/
deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を含む。
exact structural/provenance guard は shorter、deeper、object-terminal、malformed、
unrelated-local、imported、ambiguous asserted-head shape を reject し、独立した
corruption probe、positive output check、route isolation、real frontend/resolver
sidecar が active runner 143 を保護する。これは mode declaration acceptance、
reachability/widening/`qua`、assertion truth/fact、implicit closure/order、theorem
acceptance、broader term/formula/child-graph semantics、proof/CoreIr/
ControlFlowIr/VC、general chain semantics を確立しない。checker source または
module-layout change は不要であった。

task 196 は ordered definition 4 個 `Outer -> Middle -> Inner -> Base ->
object`、`OuterThreeEdgeObjectModeAssertedHead` reserve 1 個、
`ThreeEdgeLocalObjectModeAssertedHeadPayloadBoundary: x is
OuterThreeEdgeObjectModeAssertedHead;` を持つ exact three-edge object-terminal
same-outer-mode asserted-head source だけを対象とする。production route は
Tasks 73/151 の real four-expansion object-terminal AST handoff と Task 187 の
same-symbol formula-side asserted-head consumer を合成する。ordinal 1 を
`BindingId(0)` に解決し、outer symbol の raw reserve-subject と formula
asserted-type の独立した site/range を保持し、local bare argument/attribute/
context/recovery-free expansion 4 個だけを消費する。known type entry 3 個は
base definition RHS を canonical anchor とする `BuiltinObject` identity 1 個へ
normalize する。immutable result は `Inferred` variable 1 個、expected
constraint 0 個、candidate/fact/diagnostic/deferred reason 0 個、normalized-
reflexive `Checked` `TypeAssertion` 1 個を含み、object/set coercion はない。
exact structural/provenance guard は shorter、deeper、set-terminal、malformed、
unrelated-local、imported、ambiguous asserted-head shape を reject し、独立した
`BuiltinSet`/canonical-source corruption probe、positive output check、route
isolation、real frontend/resolver sidecar が active runner 144 を保護する。これは
mode declaration acceptance、reachability/widening/`qua`、assertion truth/fact、
implicit closure/order、theorem acceptance、broader term/formula/child-graph
semantics、proof/CoreIr/ControlFlowIr/VC、general chain semantics を確立しない。
checker source または module-layout change は不要であった。

task 197 は ordered definition 5 個 `TooDeep -> Outer -> Middle -> Inner ->
Base -> set`、`TooDeepFourEdgeModeAssertedHead` reserve 1 個、
`FourEdgeLocalModeAssertedHeadPayloadBoundary: x is
TooDeepFourEdgeModeAssertedHead;` を持つ exact four-edge set-terminal same-
outermost-mode asserted-head source だけを対象とする。production route は
Tasks 74/152 の real five-expansion AST handoff と Tasks 186/195 の same-symbol
formula-side asserted-head consumer を合成する。ordinal 1 を `BindingId(0)`
に解決し、outermost symbol の raw reserve-subject と formula asserted-type の
独立した site/range を保持し、local bare argument/attribute/context/recovery-
free expansion 5 個だけを消費する。known type entry 3 個は base definition
RHS を canonical anchor とする `BuiltinSet` identity 1 個へ normalize する。
immutable result は `Inferred` variable 1 個、expected constraint 0 個、
candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked`
`TypeAssertion` 1 個を含む。exact structural/provenance guard は shorter、
deeper、reordered、object-terminal、malformed、unrelated-local、imported、
ambiguous asserted-head shape を reject し、独立した `BuiltinObject`/
canonical-source corruption probe、positive output check、route isolation、
real frontend/resolver sidecar が active runner 145 を保護する。これは mode
declaration acceptance、reachability/widening/`qua`、assertion truth/fact、
implicit closure/order、theorem acceptance、broader term/formula/child-graph
semantics、proof/CoreIr/ControlFlowIr/VC、general chain semantics を確立しない。
checker source または module-layout change は不要であった。

task 198 は ordered definition 5 個 `TooDeep -> Outer -> Middle -> Inner ->
Base -> object`、`TooDeepFourEdgeObjectModeAssertedHead` reserve 1 個、
`FourEdgeLocalObjectModeAssertedHeadPayloadBoundary: x is
TooDeepFourEdgeObjectModeAssertedHead;` を持つ exact four-edge object-terminal
same-outermost-mode asserted-head source だけを対象とする。production route は
Tasks 74/153 の real five-expansion AST handoff と Tasks 187/196 の same-symbol
formula-side asserted-head consumer を合成する。ordinal 1 を `BindingId(0)` に
解決し、outermost symbol の raw reserve-subject と formula asserted-type の
独立した site/range を保持し、local bare argument/attribute/context/recovery-
free expansion 5 個だけを消費する。known type entry 3 個は base definition
RHS を canonical anchor とする `BuiltinObject` identity 1 個へ normalize する。
immutable result は `Inferred` variable 1 個、expected constraint 0 個、
candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked`
`TypeAssertion` 1 個を含み、object/set coercion はない。exact structural/
provenance guard は shorter、deeper、full-reordered、set-terminal、malformed、
unrelated-local、imported、ambiguous asserted-head shape を reject し、独立した
`BuiltinSet`/canonical-source corruption probe、positive output check、route
isolation、real frontend/resolver sidecar が active runner 146 を保護する。
これは mode declaration acceptance、reachability/widening/`qua`、assertion
truth/fact、implicit closure/order、theorem acceptance、broader term/formula/
child-graph semantics、proof/CoreIr/ControlFlowIr/VC、general chain semantics
を確立しない。checker source または module-layout change は不要であった。

task 199 は既存の ordered definition `ChainMode6 -> ChainMode5 -> ChainMode4
-> ChainMode3 -> ChainMode2 -> ChainMode1 -> BaseMode -> set`、`ChainMode6`
reserve 1 個、`LongLocalModeAssertedHeadPayloadBoundary: x is ChainMode6;` を
持つ exact seven-expansion set-terminal same-`ChainMode6` asserted-head source
だけを対象とする。production route は Tasks 74/175 の real seven-expansion
AST handoff と Tasks 186/195/197 の same-symbol formula-side asserted-head
consumer を合成する。ordinal 1 を `BindingId(0)` に解決し、同じ symbol の
raw reserve-subject と formula asserted-type の独立した site/range を保持し、
local bare argument/attribute/context/recovery-free expansion 7 個だけを消費
する。known type entry 3 個は `BaseModeDef` RHS を canonical anchor とする
`BuiltinSet` identity 1 個へ normalize する。immutable result は `Inferred`
variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0
個、normalized-reflexive `Checked` `TypeAssertion` 1 個を含む。full-reverse、
connected-eighth-edge、structural/provenance、mutable-corruption、positive-
output、route-isolation、real frontend/resolver-sidecar guard が active runner
147 を保護する。これは mode declaration acceptance、reachability/widening/
`qua`、assertion truth/fact、implicit closure/order、theorem acceptance、
broader term/formula/child-graph semantics、proof/CoreIr/ControlFlowIr/VC、
general unbounded chain semantics を確立しない。checker source または
module-layout change は不要であった。

task 200 は既存の ordered definition `ChainObjectMode6 -> ChainObjectMode5 ->
ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2 -> ChainObjectMode1 ->
BaseObjectMode -> object`、`ChainObjectMode6` reserve 1 個、
`LongLocalObjectModeAssertedHeadPayloadBoundary: x is ChainObjectMode6;` を
持つ exact seven-expansion object-terminal same-`ChainObjectMode6` asserted-
head source だけを対象とする。production route は Tasks 74/179 の real seven-
expansion AST handoff と Tasks 187/196/198 の same-symbol formula-side
asserted-head consumer、Task 199 の depth-matched set-terminal sibling を合成
する。ordinal 1 を `BindingId(0)` に解決し、同じ symbol の raw reserve-
subject と formula asserted-type の独立した site/range を保持し、local bare
argument/attribute/context/recovery-free expansion 7 個だけを消費する。known
type entry 3 個は `BaseObjectModeDef` RHS を canonical anchor とする
`BuiltinObject` identity 1 個へ normalize する。immutable result は
`Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/
deferred reason 0 個、object/set coercion のない normalized-reflexive
`Checked` `TypeAssertion` 1 個を含む。full-reverse、connected-eighth-edge、
structural/provenance、mutable-corruption、positive-output、route-isolation、
real frontend/resolver-sidecar guard が active runner 148 を保護する。これは
mode declaration acceptance、reachability/widening/`qua`、assertion truth/
fact、implicit closure/order、theorem acceptance、broader term/formula/child-
graph semantics、proof/CoreIr/ControlFlowIr/VC、general unbounded chain
semantics を確立しない。checker source または module-layout change は不要
であった。

task 120 は exact source
`reserve x for set; theorem ReservedVariableMembershipPayloadBoundary: x in x;`
だけについて、その real identifier-term seam を拡張する。同じ source-range event
ordering から distinct lookup ordinal 1 と 2 を導出し、2 回の独立した
`BindingEnv::lookup` call が両 identifier term を記述された reserve binding に
解決する。shared producer は builtin `set` を 2 つの result role と、既存 checker
membership contract に従う右 operand 所有の 1 つの expected-type role に投影する。
production validation は 2 つの `Inferred` variable term、1 つの `Checked`
`FormulaKind::Membership`、右 operand の exact single expected-type constraint、
source range/spelling/head を保つ 3 つの exact role owner、empty
candidate/fact/deferred/diagnostic output を要求する。matched source の
construction または invariant failure は
`type_elaboration.checker.reserved_variable_membership.invalid_payload` を報告する。
`Checked` は type/well-formedness だけを表し、task 120 は membership truth/fact、
implicit closure、theorem acceptance、`formula_statement`、proof、CoreIr、
ControlFlowIr、VC payload を生成しない。non-exact label/operator/operand/reserve
shape/item count/order/recovery/status token/numeral operand は extraction gap に残る。
task 121 は exact sibling
`reserve x for set; theorem ReservedVariableInequalityPayloadBoundary: x <> x;`
を追加する。shared producer は independently resolved な 2 つの known-`set`
variable、2 result role、checker output に link された 2 expected role を供給する。
1 つの fact-free `Checked` `FormulaKind::Inequality` は pre-desugaring
type/well-formedness だけを記録する。construction/invariant drift は
`type_elaboration.checker.reserved_variable_inequality.invalid_payload` を報告し、
real frontend/resolver active-sidecar test が payload を guard する。two-expected-type
contract の根拠は checker-owned API coverage と task 119 の real role producer で、
task 107 は expected type を持たない partial numeral bridge のままである。task 121
は `not equality` desugaring、truth/fact、implicit closure、theorem acceptance、
proof、CoreIr、ControlFlowIr、VC を実装しない。
task 109 は task 102 の exact builtin `set` portion を supersede する:
`theorem BuiltinTypeAssertionPayloadBoundary: 1 is set;` は Chapter 13 の numeral
term と Chapter 14 の builtin type-assertion form を通じて parser / resolver 実行まで
到達し、source-derived checker `TermInput`、`FormulaInput`、asserted builtin
`set` `TypeExpressionInput` payload を渡してから missing numeric type payload と
partial formula checking で fail する。より広い asserted type payload extraction、
term inference、type-assertion semantic checking、partial-term diagnostic を超える
formula checking、recorded fact、theorem acceptance、dedicated `formula_statement`
runner、CoreIr、ControlFlowIr、VC、proof payload はまだ存在しない。
task 122 はその formula-side asserted-type producer と task 119 の real
reserved-variable producer を exact source
`reserve x for set; theorem ReservedVariableTypeAssertionPayloadBoundary: x is set;`
について結合する。また checker-owned type-assertion admissibility gate を修正し、
exactly one ready subject と one normalized asserted type を要求する。semantic
normalized identity だけが `Checked` を維持し、known non-identical pair は widening
evidence を捏造せず、
`FormulaDeferredReason::MissingTypeAssertionReachabilityPayload` と
`checker.formula.external.type_assertion_reachability_payload` を持つ `Partial`
になる。missing asserted payload は `checker.formula.missing_asserted_type`
(`Partial`)、invalid subject arity は
`checker.formula.type_assertion.subject_arity` (`Error`) を使う。source runner は
normalization 前の reserve-derived subject result input と formula node-derived
asserted input を独立に保持し、distinct source anchor と empty argument/attribute
を検証してから、checker が両者を同じ reflexive builtin-`set` semantic id に
link することを要求する。1 `Inferred` variable と 1 fact-free `Checked` type
assertion を記録する。task 109 の numeric subject は exact existing two
diagnostics のまま partial である。general reachability/widening/`qua`、broader
asserted type/attribute、truth/fact、implicit closure、theorem acceptance、
`formula_statement`、proof、CoreIr、ControlFlowIr、VC は deferred のままである。
task 113 は task 103 の exact positive imported attribute assertion variant を
supersede する:
`import parser.type_fixtures; theorem ImportedAttributeAssertionPayloadBoundary: 1 is empty;`
は Chapter 13 の numeral term、documented imported `parser.type_fixtures` の
`empty` attribute、Chapter 14 の attribute-assertion form を通じて parser /
resolver 実行まで到達し、imported `empty` provenance を検証してから
source-derived checker `TermInput` / `FormulaInput` payload を渡し、missing
numeric type payload、missing formula / attribute semantic payload、partial
formula checking で fail closed する。これは imported module AST extraction、
imported attribute assertion attribute-chain semantic payload extraction、theorem
formula 向け checker `AttributeInput` payload extraction、term inference、
attribute admissibility/semantic checking、formula checking、recorded fact、
theorem acceptance、dedicated `formula_statement` runner、CoreIr、ControlFlowIr、
VC、proof payload を credit しない。
task 114 は同じ term/formula boundary の exact attribute-level `non empty`
imported attribute assertion variant について task 104 を supersede する:
`import parser.type_fixtures; theorem ImportedNonEmptyAttributeAssertionPayloadBoundary: 1 is non empty;`
は Chapter 13 の numeral term、documented imported `parser.type_fixtures` の
`empty` attribute、Chapter 6 の attribute negation/composition、Chapter 14 の
attribute-assertion form を通じて parser / resolver 実行まで到達し、direct `non`
surface と imported `empty` provenance を検証して source-derived checker
`TermInput` / `FormulaInput` payload を渡してから、missing numeric type payload、
missing formula / attribute semantic payload、partial formula checking で fail
closed する。これは imported module AST extraction、negated attribute-chain
semantic payload extraction、theorem formula 向け checker `AttributeInput`
payload extraction、term inference、negated attribute admissibility/semantic
checking、formula checking、recorded fact、theorem acceptance、dedicated
`formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload を credit
しない。
task 111 は task 105 のうち exact set-enumeration theorem bridge だけを
supersede する:
`theorem SetEnumerationPayloadBoundary: {1, 2} = {1, 2};` は Chapter 13 の
set-enumeration term operand と Chapter 14 の builtin equality を伴って parser /
resolver 実行まで到達し、4 つの numeral item term、2 つの set-enumeration
term、equality formula の real source-derived checker payload を渡してから、
missing numeric type payload、missing set-enumeration result-type
payload、partial formula checking で fail closed する。broader
set-enumeration term extraction、term inference、equality/formula checking、
recorded fact、theorem acceptance、dedicated `formula_statement` runner、CoreIr、
ControlFlowIr、VC、proof payload は主張しない。sethood は missing
set-enumeration payload ではなく、Chapter 13 では set comprehension の
generator domain だけに課される requirement である。
task 112 は task 99 のうち exact connective / quantifier theorem formula bridge
だけを supersede する:
`theorem FormulaConnectiveQuantifierPayloadBoundary: contradiction implies for x being set holds not contradiction;`
は Chapter 14 の implication、universal-quantifier、negation surface を通じて
parser / resolver 実行まで到達し、implication、quantified formula、negation の
real source-derived checker `FormulaInput` shell を渡す。checker は implication と
negation shell では `FormulaDeferredReason::MissingFormulaPayload`、quantified
shell では `FormulaDeferredReason::MissingQuantifierPayload` で fail closed
しなければならない。task 117 はこの exact source だけをさらに進め、2 つの
source-derived `contradiction` constant site/range を
`FormulaKind::Contradiction` checker payload として渡し、同じ missing formula
payload diagnostic に留める。formula constant semantic truth value、
child-formula graph payload、quantifier binder/context payload、formula checking、
recorded fact、theorem acceptance、dedicated `formula_statement` runner、CoreIr、
ControlFlowIr、VC、proof payload はまだ存在しない。この bridge は broader formula
extraction や accepted formula fact を credit しない。
task 88 は対応する proof-block boundary を記録する:
`theorem ProofSkeletonPayloadBoundary: thesis proof thus thesis; end;` のような
theorem は Chapter 16 の proof block と Chapter 15 の conclusion statement を伴って
parser / resolver 実行まで到達するが、real proof skeleton payload extraction、
local proof context、formula payload extraction、recorded fact、theorem acceptance、
dedicated `formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload が
まだ存在しないため `type_elaboration.external_dependency.ast_payload_extraction` に残す。
task 89 は statement-level proof-justification boundary を記録する:
labeled `A: thesis proof ... end;` statement と final `thus thesis proof ... end;`
conclusion を含む theorem proof は parser / resolver 実行まで到達するが、real
statement proof payload extraction、nested proof skeleton payload、local proof
context、formula payload extraction、label-reference semantic checking、recorded
fact、theorem acceptance、dedicated `formula_statement` runner、CoreIr、
ControlFlowIr、VC、proof payload がまだ存在しないため
`type_elaboration.external_dependency.ast_payload_extraction` に残す。
task 90 は predicate/functor definition boundary を記録する:
`pred DefinitionPredicatePayloadBoundary: x boundary_rel y means thesis;` と
`func DefinitionFunctorPayloadBoundary: boundary_func x -> set equals x;` を含む
definition block は parser / resolver 実行まで到達するが、real predicate/functor
definition declaration payload extraction、definition-local context、definiens
formula/term payload、overload payload、recorded fact、dedicated
`formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload がまだ存在しないため
`type_elaboration.external_dependency.ast_payload_extraction` に残す。
task 91 は attribute definition boundary を記録する:
`attr AttributePayloadBoundary: x is marked means thesis;` を含む definition
block は parser / resolver 実行まで到達するが、real attribute definition
declaration payload extraction、definition-local context、formula-definiens
payload、attributed-type evidence、recorded fact、dedicated
`formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload がまだ存在しないため
`type_elaboration.external_dependency.ast_payload_extraction` に残す。
task 92 は mode/structure definition boundary を記録する:
`struct DefinitionStructPayloadBoundary where ... end;` と
`mode DefinitionModePayloadBoundaryDef: DefinitionModePayloadBoundary is set;`
を含む definition block は parser / resolver 実行まで到達するが、real
mode/structure definition declaration payload extraction、mode expansion、
structure base-shape / constructor / selector evidence、definition-local context、
recorded fact、dedicated `formula_statement` runner、CoreIr、ControlFlowIr、VC、
proof payload がまだ存在しないため
`type_elaboration.external_dependency.ast_payload_extraction` に残す。
task 93 は proof-local declaration statement boundary を記録する:
`let`、`given`、`consider`、`set`、`reconsider` statement を含む theorem proof は
parser / resolver 実行まで到達するが、real proof-local declaration payload
extraction、local proof context、formula / term payload、RHS term inference、
reconsider coercion / obligation evidence、recorded fact、dedicated
`formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload がまだ
存在しないため `type_elaboration.external_dependency.ast_payload_extraction`
に残す。
task 94 は proof-local inline definition boundary を記録する: `deffunc` と
`defpred` statement を含む theorem proof は parser / resolver 実行まで到達するが、
real inline definition formal/body payload extraction、local abbreviation
expansion、term / formula body payload、guard evidence、recorded fact、theorem acceptance、dedicated
`formula_statement` runner、CoreIr、ControlFlowIr、VC、proof payload がまだ
存在しないため `type_elaboration.external_dependency.ast_payload_extraction`
に残す。
task 95 は registration block boundary を記録する: existential cluster と
conditional cluster を含む top-level registration block は parser / resolver
実行まで到達するが、real registration-item payload extraction、correctness-condition /
proof-obligation payload、accepted activation / evidence status、cluster /
reduction semantics、recorded fact、dedicated `formula_statement` または
`advanced_semantics` runner、CoreIr、ControlFlowIr、VC、proof payload がまだ
存在しないため `type_elaboration.external_dependency.ast_payload_extraction`
に残す。これは Chapter 17 semantic cluster / reduction row を credit しない。
task 96 は redefinition / notation boundary を記録する: top-level と
definition-local の synonym / antonym alias、および attribute、predicate、
functor redefinition declaration は documented `parser.type_fixtures` symbol を
使って parser / resolver 実行まで到達するが、real redefinition payload
extraction、notation alias relation payload、redefinition target inference、
coherence proof-obligation payload、overload candidate payload、recorded fact、
dedicated `formula_statement` または `advanced_semantics` runner、CoreIr、
ControlFlowIr、VC、proof payload がまだ存在しないため
`type_elaboration.external_dependency.ast_payload_extraction` に残す。これは
Chapter 11 alias semantic resolution や Chapter 19 overload / redefinition
semantics を credit しない。
task 82 は task 79 の imported-mode provenance 部分だけを昇格する:
documented `parser.type_fixtures` import summary 由来の `TypeCaseMode` のような
reserve head は、可視 resolver symbol が `SymbolKind::Mode` で
`ImportedSource` contribution を持つ場合に checker-owned
`TypeHeadInput::Symbol` として渡してよい。ただし real imported mode definition
または module-summary expansion payload は存在しないため、runner は
`ModeExpansion` payload を引き続き渡さず、active case は generic AST payload
extraction gap ではなく `checker.type.external.mode_expansion_payload` に到達する。
これは imported module AST extraction、arity checking、positive imported mode
elaboration、imported structure、imported attribute、CoreIr、ControlFlowIr、VC、
proof payload を主張しない。
task 57 はさらに、RHS が type argument を持たない same-module
local structure head である bare same-module no-argument local mode expansion を許可する。
この case は real `ModeExpansion` を消費するため missing mode-expansion payload diagnostic を
出してはならない。ただし expanded structure radix は real base-shape /
constructor-witness evidence extraction が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。task 62 はさらに、
同じ structure-RHS diagnostic path を bare local-mode dependency edge 1 つだけに許可する。
unique / unrecovered / same-module / no-argument な terminal mode definition
`B is LocalStruct` と unique / unrecovered / same-module / no-argument な chain
definition `A is B` はどちらも reserve use より前に現れ、unique / unrecovered /
same-module structure definition は `B` より前に現れ、両方の mode definition は
definition-local context を持たず、runner は同じ `SurfaceAst` から real `B -> LocalStruct`
と `A -> B` expansion の両方を抽出しなければならない。expanded chain は real
base-shape / constructor-witness evidence extraction が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。attributed root、
attributed/deeper chain、imported / argument-bearing symbol、contextual /
parameterized definition はこの slice の外に残る。task 63 はさらに、同じ
attributed-builtin RHS diagnostic path を bare local-mode dependency edge 1 つだけに
許可する。unique / unrecovered / same-module / no-argument な terminal attributed-builtin mode definition
（`B is marked set` または `B is marked object`）と unique / unrecovered / same-module / no-argument な
chain definition `A is B` はどちらも reserve use より前に現れ、`B` は `A` より前に
現れ、両方の mode definition は definition-local context を持たず、runner は同じ
`SurfaceAst` から real `B -> marked set` と `A -> B` expansion の両方を抽出しなければ
ならない。expanded chain は real attributed-type existential evidence extraction が
存在するまで `checker.declaration.deferred.evidence_query` で fail closed する。
attributed root、attributed/deeper chain、imported / argument-bearing attribute や
mode、contextual / parameterized definition はこの slice の外に残る。

task 64 は task-56 chain の attributed-root variant を 1 つだけ許可する:
attributed local-mode reserve head `marked A` は、`A` が bare reserve head としても
使われておらず、`B` が attributed reserve head として使われておらず、両方の mode
definition が unique / unrecovered / same-module / no-argument で definition-local
context を持たず、source order が `B -> A -> reserve` である場合に限り、real one-edge
chain `A -> B -> set` / `object` を消費してよい。checker は両方の real expansion と
reserve-head attribute を消費し、real attributed-type existential evidence extraction が
存在するまで `checker.declaration.deferred.evidence_query` で fail closed する。
one-edge dependency が local structure RHS に終端する attributed root は task 64 の外に
残るが task 65 で許可される。attributed builtin RHS terminal は task 64 の外に残るが
task 66 で許可される。deeper chain、mixed bare/attributed use、import、argument、
contextual / parameterized definition、positive attributed-type acceptance はこの slice の外に残る。

task 65 は task-64 attributed-root chain の structure-RHS counterpart を許可する:
attributed local-mode reserve head `marked A` は、`A` が bare reserve head としても
使われておらず、`B` が attributed reserve head として使われておらず、`B is LocalStruct`
と `A is B` が unique / unrecovered / same-module / no-argument で definition-local
context を持たず、same-module structure definition が unique / unrecovered で `B` より
前に現れ、source order が `LocalStruct -> B -> A -> reserve` である場合だけ、real
one-edge chain `A -> B -> LocalStruct` を消費してよい。checker は両方の real expansion と
reserve-head attribute を消費し、real structure base-shape / constructor-witness evidence と
full attributed-type existential evidence extraction が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。attributed-builtin RHS
terminal、deeper chain、mixed bare/attributed use、attributed dependency、import、argument、
ambiguous symbol、contextual / parameterized definition、positive structure /
attributed-type acceptance、CoreIr、ControlFlowIr、VC、proof payload はこの slice の外に残るが、
task 66 は one-edge attributed-builtin RHS terminal を別途許可する。

task 66 は task-64/task-65 attributed-root chain の attributed-builtin-RHS counterpart を
許可する: attributed local-mode reserve head `marked A` は、`A` が bare reserve head としても
使われておらず、`B` が attributed reserve head として使われておらず、両方の mode
definition が unique / unrecovered / same-module / no-argument で definition-local
context を持たず、RHS attribute が argument-free same-module attribute symbol に resolve し、
source order が `B -> A -> reserve` である場合だけ、real one-edge chain
`A -> B -> marked set` または `A -> B -> marked object` を消費してよい。checker は両方の
real expansion、reserve-head attribute、terminal RHS attribute を消費し、real full
attributed-type existential evidence extraction が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。deeper chain、mixed
bare/attributed use、attributed dependency、import、ambiguous symbol、attribute / mode
argument、contextual / parameterized definition、positive attributed-type acceptance、
CoreIr、ControlFlowIr、VC、proof payload はこの slice の外に残る。

task 67 は reserve type expression 内の structure-qualified attribute reference の
境界を記録する。`LocalStruct.marked LocalStruct` のような source expression は
Chapter 3 と 6 の type-expression syntax として有効で、Chapter 5 の local structure
declaration を使うが、現在の checker-owned `AttributeInput` payload は resolved
attribute symbol、polarity、argument、range、spelling だけを保持し、structure
qualifier や attribute-owner provenance を持たない。
そのため active runner は structure-qualified attribute reference を unqualified
same-module attribute payload に書き換えず、
`type_elaboration.external_dependency.ast_payload_extraction` に残さなければならない。
これは diagnostic boundary coverage に限る。real qualified attribute payload を
昇格せず、same-module no-argument unqualified attribute slice を変更せず、
existential evidence、CoreIr、ControlFlowIr、VC、proof payload も捏造しない。

task 68 は reserve type expression 内の argument-bearing mode head の境界を記録する。
`Element of a` のような source は Chapter 3 の type-expression syntax として有効で、
same-module mode surface に現れることができるが、現在の reserve source bridge は
argument-free local mode / structure head だけを許可し、real term / type-argument
provenance payload を持たない。そのため active runner は checker mode expansion、arity
matching、positive type elaboration へ進む前に、この source family を
`type_elaboration.external_dependency.ast_payload_extraction` に残さなければならない。
これは diagnostic boundary coverage に限る。mode argument を `TypeExpressionInput` に
昇格せず、term payload を捏造せず、CoreIr、ControlFlowIr、VC、proof payload も昇格しない。

task 69 は reserve type expression 内の argument-bearing structure head の対応する境界を
記録する。`LocalStruct of a` のような source は Chapter 3 と Chapter 5 の
type-expression syntax として有効で、`of` parameter surface を持つ same-module
structure declaration を指せるが、現在の reserve source bridge は引き続き
argument-free local mode / structure head だけを許可し、real term / type-argument
provenance payload を持たない。そのため active runner は
structure argument payload extraction、arity matching、base-shape /
constructor-witness evidence、positive structure type elaboration へ進む前に、この
source family を `type_elaboration.external_dependency.ast_payload_extraction` に残さなければ
ならない。これは diagnostic boundary coverage に限る。structure argument を
`TypeExpressionInput` に昇格せず、term payload を捏造せず、CoreIr、ControlFlowIr、VC、
proof payload も昇格しない。

task 70 は reserve type expression 内の local mode head について bracket-form の対応境界を
記録する。`Family[set]` のような source は第 3 章と第 7 章により bracket
type-argument syntax として有効で、same-module bracket-parameter mode declaration と並んで
現れ得るが、現在の reserve source bridge は引き続き argument-free local mode /
structure head だけを許可し、real bracket `type_arg_list` / `qua`-argument provenance
payload を持たない。そのため active runner は bracket type-argument payload extraction、
mode-head resolution、arity matching、mode expansion、positive type elaboration へ進む前に、
この source family を `type_elaboration.external_dependency.ast_payload_extraction` に残さなければならない。
これは diagnostic boundary coverage に限る。bracket argument を `TypeExpressionInput` に
昇格せず、`qua` payload や term payload を捏造せず、CoreIr、ControlFlowIr、VC、proof
payload も昇格しない。

task 71 は reserve type expression 内の local structure head について bracket-form の対応境界を
記録する。`LocalStruct[set]` のような source は第 3 章と第 5 章により bracket
type-argument syntax として有効で、same-module bracket-parameter structure declaration と並んで
現れ得るが、現在の reserve source bridge は引き続き argument-free local mode /
structure head だけを許可し、real bracket `type_arg_list` / `qua`-argument /
structure argument provenance payload を持たない。そのため active runner は bracket
type-argument payload extraction、structure-head resolution、arity matching、
base-shape / constructor-witness evidence、positive structure type elaboration へ進む前に、
この source family を `type_elaboration.external_dependency.ast_payload_extraction` に残さなければならない。
これは diagnostic boundary coverage に限る。bracket argument を `TypeExpressionInput` に
昇格せず、`qua` payload、term payload、base-shape payload、constructor evidence を捏造せず、
CoreIr、ControlFlowIr、VC、proof payload も昇格しない。

task 60 はさらに、
mode definition が unique / unrecovered / preceding / no-argument で definition-local
context を持たず、structure definition が unique / unrecovered / same-module で mode
definition より前に現れ、同じ mode が同じ bridge input 内で bare reserve head としても
使われていない場合に限り、この direct structure-RHS expansion を attributed local-mode
reserve head に許可する。expanded attributed structure type は real base-shape /
constructor-witness evidence と full attributed-type existential evidence が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。mixed bare/attributed use、
dependency / chain、imported / argument-bearing symbol、attributed structure RHS はこの slice
の外に残る。task 58 はさらに、
RHS が attributed builtin `set` / `object` type である bare same-module no-argument
local mode expansion を許可する。この case も real `ModeExpansion` を消費するため
missing mode-expansion payload diagnostic を出してはならない。ただし expanded
attributed type は real attributed-type existential evidence extraction が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。task 61 はさらに、
mode definition が unique / unrecovered / preceding / no-argument で definition-local
context を持たず、同じ mode が同じ bridge input 内で bare reserve head としても
使われていない場合に限り、この direct attributed-builtin RHS expansion を attributed
local-mode reserve head に許可する。expanded attributed type は real full attributed-type
existential evidence extraction が存在するまで `checker.declaration.deferred.evidence_query`
で fail closed する。mixed bare/attributed use、dependency / chain、imported /
argument-bearing symbol、structure RHS、attributed structure RHS はこの slice の外に残る。
task 52 はさらに、
type argument を持たず attribute も付かない、unique な same-module `LocalSource`
`SymbolKind::Structure` entry に解決された reserve type head を許可する。これら
local-structure reserve declaration は declaration checking に到達し、real
base-shape / constructor-witness evidence extraction が存在するまで
`checker.declaration.deferred.evidence_query` で fail closed する。task 53 はその
local-structure slice に same-module source-derived attribute を持たせることを許可する。
この場合も、第 17 章が full normalized attributed type について existential evidence を
要求するため、positive acceptance には bare-structure base-shape evidence だけでは不十分で、
`checker.declaration.deferred.evidence_query` で fail closed する。この payload は
source/module identity、reserve item source range、各 binding の spelling と
declaration range、対応済み type-expression の spelling / range / head、および
対応済み same-module attribute の symbol / range / polarity、対応済み same-module
local-mode expansion payload を含まなければならない。
この seam は runner が successful bare-builtin slice と対応済み local-mode expansion
slice 用の既存 `TypedAst` / `ResolvedTypedAst` readiness check を組み立てるための
deterministic typed-site id を公開するが、`mizar-checker` が `mizar-syntax` を import すること、raw syntax を scan
すること、non-reserve declaration を accept すること、imported symbol を捏造すること、
mode expansion や existential / base-shape evidence を捏造すること、local mode head に
imported または argument-bearing source attribute を付けること、argument-bearing symbol
head を accept すること、CoreIr / ControlFlowIr / VC / proof execution を主張することは
許可しない。

必須 behavior:

- `let`、definition parameter、quantified variable、`given`、`consider`、`take`
  binder は `BindingId` と `TypedSiteRef` に link された `TypeEntry` を受け取る;
- reserved variable は、explicit default type-site payload がその occurrence は local
  binding に shadow されていないと示す場合だけ、その payload を使う;
- `set` declaration は explicit normalized type が供給される場合はそれを attach し、
  payload がまだない場合は right-hand-side inference について deferred diagnostic を記録する;
- `deffunc` と `defpred` の formal は explicit formal payload が供給される場合に local
  definition parameter として check する。body checking は term / formula inference へ defer する;
- `reconsider x as T` は current site で existing binding の type view を更新し、
  `reconsider y = t as T` は新しい local binding を導入する;
- attributed / constrained type を持つ declaration は、後続 sethood / existence handling
  が必要であることを mark する。coercion と evidence check が存在してから、task 10 が対応する
  `InitialObligation` を発行する;
- checked declaration 上の `such that`、`given`、assumption-like clause は、導入元
  context にだけ `Assumed` fact を追加する。導入元 declaration が partial または error
  の場合、task 8 はそれらの assumption payload を explicit diagnostic とともに drop し、
  active evidence として公開しない。full fact query API は task 11 が所有する。

invalid declaration は explicit diagnostic と partial entry を生成しなければならない。
known fact を捏造したり、registration を silently activate したり、source-shaped typed site
を drop してはならない。

## Task 9: term and formula type inference

task 9 がこの section を実装する。

term inference は各 typed term site に `TypeEntry` を記録する。formula inference は
well-formedness と formula structure が導入する task-9-local fact を記録する。
task 11 は、完全な deterministic fact query API と、task 9 に必要な最小 inference record を
超えた fact recording の拡張に責任を持ち続ける。

task 9 は checker-owned な term/formula payload を使う。現在の resolver は
AST 全体の typed term/formula table、built-in numeric type payload、
functor/predicate の candidate signature、selector と structure field payload、
source `qua` の coercion evidence、sethood / non-emptiness の evidence query をまだ
公開していない。そのため task 9 は raw syntax を歩いてこれらの入力を再構築してはならない。
caller が渡す明示 payload、すなわち term/formula site、reference 用の binding id または
resolver symbol、明示 result / expected type expression、`it` 用の current-result type
payload、後続 overload phase が root selection を完了する必要がある unresolved candidate
group を消費する。不足している resolver/source payload は `external_dependency_gap` または
deferred diagnostic として分類する。

実装表面は `TermFormulaChecker` である。これは normalized type expression、checked term /
formula record、task-local な `OpenCandidateSetTable`、`TypeTable`、`TypeFactTable`、
diagnostic を含む `TermFormulaInferenceOutput` を生成する。`TypedAst` はすでに
`TypeEntryActual::CandidateSet(OpenCandidateSetId)` を予約しているが、candidate-set payload
table を最初に所有するのは task 9 の `type_checker` である。後続の overload と
`ResolvedTypedAst` task は、その table を消費または投影し、candidate id だけを final overload
decision として扱わない。

`TermFormulaInferenceOutput::known_term_types` は同じ呼出しの要求 node に対応する
完全で一意な Known 型のみを返す。欠落・重複・非 Known の term/type record があれば
任意の検索を無効にする。この照会は新しい型付け証拠を与えない。

formula の well-formedness は checked-formula status と linked fact に記録し、成功した
term type を捏造しない。source-written `qua`、sethood check、non-emptiness check は task 9 で
deferred diagnostic と open type view を記録してよいが、`CoercionTable` entry と
`InitialObligation` を発行するのは task 10 だけである。

task 9 の分類:

- `external_dependency_gap`: AST 全体の term/formula extraction、numeric builtin、
  functor/predicate signature、selector/structure signature、source `qua` evidence の
  resolver/source payload 欠落。これらは degraded diagnostic と partial/skipped checked
  term または formula として記録する。
- `deferred`: task 10 が意図的に所有する sethood、non-emptiness、source-`qua` の
  coercion/obligation 発行。これらは deferred requirement marker または diagnostic として
  記録し、`CoercionTable` / `InitialObligationTable` entry としては記録しない。

term rules:

- variable reference は `BindingEnv` lookup result を消費し、selected binding または
  resolver symbol を typed site に付ける;
- `it` は current result type を提供する definition/property context 内でだけ valid である;
- numeral は resolver が公開する built-in numeric type payload を受け取るか、payload が
  欠ける場合は degraded external-gap type を受け取る;
- functor application は、final overload root selection が phase 6 で決定的でない場合、
  candidate group を保持してよい;
- selector access は、供給された result または candidate payload を記録し、selector/signature
  payload 欠落を MC-G017 として degrade する。field/property visibility validation は
  resolver-exposed selector signature を待つ;
- structure constructor は、供給された result payload を記録し、structure-field payload 欠落を
  MC-G017 として degrade する。field coverage と value-type checking は resolver-exposed
  structure signature を待つ;
- set enumeration は供給済みの set-like result type を記録し、result-type payload 欠落時は
  degrade する。Chapter 13 は enumeration に generator-domain sethood requirement を課さない;
- set comprehension も供給済み result type を記録する一方、外部 owner の generator-domain
  evidence 欠落は、generator ごとの payload ではなく、現行の粗い deferred sethood marker
  だけで表しうる;
- `the T` は choice-like typed term と `T` の deferred non-emptiness requirement を記録するが、
  proof-owned id は割り当てない;
- source-written `qua` は後続 checking が必要とする source view と deferred source-`qua`
  requirement を記録する。`SourceQua` coercion candidate を作るのは task 10 である。

formula rules:

- predicate application は candidate argument type を check するが、final root selection が
  ambiguous な場合は phase 8 のため candidate group を保持する;
- built-in `=`、`<>`、`in` form は term well-formedness を check し、appropriate
  expected-type constraint を追加する;
- type assertion は exactly one ready subject と normalized asserted type を要求し、
  normalized identity を reflexive admissible とする。known non-identical type は
  widening/`qua` evidence が得られるまで explicit external reachability payload gap
  上の partial に残す。attribute-assertion admissibility は real radix/parameter と
  attribute-chain semantic payload が得られるまで deferred のままにする;
- logical connective は formula type/well-formedness state を保持し、fact の結合は
  statement が所有する explicit assumption/conclusion rule を通じてのみ行う;
- quantified formula は `BindingEnv` を通じて binder context を作り、その下で body を check する。

site に matching typed candidate がないことを判断する十分な local payload がある場合、
checker は successful type を捏造せず `Unknown` または `Error` status を記録する。

## Task 10: coercion candidates and initial obligations

task 10 がこの section を実装する。

coercion entry は checker が見つけた candidate であり、final inserted view ではない。

task 10 は checker-owned な coercion と initial-obligation payload を使う。現在の
resolver/checker boundary は、AST 全体の coercion request table、active dependency-summary
fact database、structure inheritance graph、cluster-closure evidence、sethood evidence、
non-emptiness evidence、proof-query result をまだ公開していない。task 10 は明示された
source site、normalized source / target type payload、supporting fact id、obligation request
payload を消費する。不足する resolver/dependency payload は `external_dependency_gap` であり、
diagnostic 付きの blocked または rejected entry を生成する。raw syntax walk、registration
closure、proof search、fact の捏造によって修復してはならない。

実装表面は `CoercionObligationChecker` である。これは normalized type expression、
`TypeEntry`、`CoercionTable`、`InitialObligationTable`、必要なら obligation-backed fact、
diagnostic を含む `CoercionCheckingOutput` を生成する。supporting fact は明示的に渡され、
input fact table に consumable status で存在する場合だけ受け入れる。output は input fact を
保持し、coercion support id が handoff で有効なままになるよう local obligation fact を
追加する。built-in radix widening は checker-local builtin fact を追加してよい。
structure-inheritance と activated-summary evidence は supplied consumable supporting
fact id を必要とし、enum marker だけでは受け入れない。full fact query API は引き続き
task 11 が所有する。

必須 behavior:

- widening candidate が proof-free であるのは、known type fact、local builtin fact として
  記録された built-in radix widening、supplied fact で表された structure inheritance
  payload、または task-scoped seam を通じた supplied fact で表された already activated
  dependency summary に支えられる場合だけである;
- source-written `qua` は statically checkable upcast または compatible view に対してだけ
  valid であり、narrowing proof として使ってはならない;
- explicit な narrowing は、task 10 input が target type を既に支える `KnownFacts` evidence
  と consumable supporting fact id を supplied している場合を除き、`InitialObligation` を作る;
- task 47 は explicit payload 上で `reconsider` の explicit / omitted を区別する。
  `CoercionJustification::Explicit` は task-10 の obligation 経路を維持する。
  `CoercionJustification::Omitted` は、known local fact、built-in radix widening、
  structure inheritance、activated summary / cluster closure、static upcast、compatible view
  に由来する proof-free evidence が consumable fact に支えられる場合だけ受理する。evidence
  marker だけでは omitted form を discharge できない;
- omitted `reconsider` が proof-free evidence を欠く、または evidence が non-consumable なら、
  `type.narrowing_requires_proof` を emit し、rejected/degraded coercion を記録し、implicit
  obligation、proof search、hidden `by` は作らない;
- sethood と non-emptiness requirement は source assumption と deterministic local id を持つ
  `InitialObligation` を作る;
- failed / unsupported coercion は diagnostic 付きの `Blocked` または `Rejected` entry として残る。

`InitialObligationId` が phase-6 boundary である。task 10 は `VcId`、
`ObligationAnchor`、prover status、proof witness、accepted verifier status を割り当ててはならない。
context-sensitive な `Assumed` fact は omitted `reconsider` helper が直接 query しない。upstream
producer が fact-query / context boundary を使って consumable supporting fact id を先に供給する
必要がある。上記の限定 qua profile を超える source-derived reconsider/coercion extraction は MC-G019/MC-G020 の下で deferred の
ままである。

## Task 11: type facts and queries

task 11 がこの section を実装する。

type fact は declaration checking、inference、coercion checking、後続
registration/overload phase が共有する local currency である。

task 11 は declaration checking、term/formula inference、coercion checking が既に記録した
fact を使う。source walker や新しい registration fact inference は追加しない。現在の
resolver/checker boundary は、AST 全体の statement/proof assumption table、theorem acceptance
payload、phase-7 `ResolutionTrace` fact をまだ公開していない。これらは後続 task の
`external_dependency_gap` として残る。

実装表面は `TypeFactQueryEngine` である。これは `TypeFactTable` と optional な
`LocalTypeContextTable` を消費し、`TypeFactQuery` / `TypeFactQueryOutput` を通じて
deterministic point query に答える。query output は explicit な `Satisfied`、`Missing`、
`Contradicted` status、canonical order の matched fact id、contradiction 用 query-local
diagnostic を持つ。context で active visible fact を列挙してよいが、新しい fact の導出や
table entry の書き換えはしない。

`TypeFactQuery` は subject、predicate、polarity、optional local context id で match する。
provenance は point-query matching には参加しない。provenance は canonical output ordering、
traceability、後続 explanation のために保持する。positive query は subject/predicate の
active positive fact が少なくとも 1 つ visible で、同じ subject/predicate の active negative
fact が visible でない場合に `Satisfied` になる。negative query は対称である。matching-polarity
fact も opposite-polarity fact も active visible でない場合、query は `Missing` になる。

contradiction は visibility/status filtering 後に、同じ subject と predicate に対して
opposite polarity の active visible fact があることを意味し、provenance は無視する。
contradicted query は両 polarity の active same subject/predicate fact id を canonical order で返し、
query-local diagnostic を発行する。underlying fact table は変更しない。

Assumed fact は、query が context id を supplied し、engine が `LocalTypeContextTable` を持ち、
その context が fact を consume できる場合だけ visible である。engine が context table を持たない、
query が context を省く、context id が missing、または fact がその context の visibility chain の外に
ある場合、`Assumed` fact はその query では inactive である。これにより、local context を選んでいない
registration、overload、dependency-summary consumer に assumption が漏れない。

fact source:

- `Declared`: binding declaration と type-expression site;
- `Assumed`: local assumption、`such that`、`given`、proof-context assumption;
- `Inferred`: built-in widening や selector result typing などの direct checker rule;
- `Obligation`: claim が `InitialObligationId` で表現される fact;
- `Builtin`: `object`、`set`、equality、membership に関する built-in fact;
- `Registration`: `ResolutionTrace` step を持つ後続 phase-7 closure のために予約する。

query rules:

- `Known` fact だけが unconditional に consumable である;
- `Assumed` fact は、`LocalTypeContextTable` に記録された introducing context または visible
  descendant でだけ consumable である;
- `PendingObligation`、`Degraded`、`Rejected` fact は active evidence ではない;
- `TypeFactTable` の semantic key は subject、predicate、polarity、provenance を含む。
  assumption visibility は insertion order ではなく `LocalTypeContextTable` の
  `introduced_assumptions` / `visible_facts` で制御する;
- contradictory active fact は insertion order で解決せず、query diagnostic と explicit な
  `Contradicted` status を作る。

phase 6 は後続 registration resolution が必要とする fact を記録してよいが、phase 7 が
対応 derivation を所有する前に `Registration` provenance や trace step を作ってはならない。

## partial typing and recovery

recoverable error は explicit partial state を残さなければならない。

- unresolved / ambiguous type head は degraded `NormalizedType` と `TypeEntry` diagnostic を作る;
- unresolved term、missing binding payload、missing signature payload、impossible candidate group は
  `Unknown`、`Error`、`Skipped` entry を作る;
- degraded site から派生した fact/coercion は `Degraded`、`Blocked`、`Rejected` status を持つ;
- diagnostic は primary source range と stable secondary key を保持する;
- 後続 phase は type、fact、coercion、obligation entry を消費する前に status predicate を
  check しなければならない。

recovery は under-approximation policy である。checker は fact を省略して diagnostic を
出してよいが、verified fact を捏造したり、registration を activate したり、obligation を
accepted と mark してはならない。

## diagnostics

public checker diagnostic code-space が割り当てられるまで、task-local diagnostic は stable
message key を使う。

必須 diagnostic class:

- unknown / ambiguous type head;
- unsupported または missing resolver signature payload;
- wrong type-argument arity / kind;
- contradictory attribute;
- uninhabited / unsupported attributed declaration;
- illegal declaration / local-binding type;
- invalid `qua` target または obligation なしの narrowing;
- failed sethood / non-emptiness requirement;
- term/formula kind mismatch;
- ambiguous / impossible candidate group;
- partial-typing recovery boundary。

diagnostic は proof evidence ではない。degraded table entry を説明してよいが、supporting
fact として使ってはならない。

## determinism

task 7-11 implementation は deterministic output を保たなければならない。

- normalized type id は canonical type key で割り当てる;
- declaration、term、formula、coercion、obligation、fact、diagnostic の iteration order は
  hash-map iteration に依存しない;
- candidate group は resolver candidate identity、mandatory type constraint、source range、
  stable local id の順で sort する;
- debug rendering は host path、memory address、nondeterministic map order を含めず
  `typed-ast-debug-v1` を拡張する;
- 同等の `ResolvedAst`、`SymbolEnv`、`BindingEnv`、dependency summary、checker configuration は
  同等の `TypedAst` table を生成する。

## Public Enum Policy

task 31 は frontend task-25 の public-enum decision procedure をこの module に適用する。
`type_checker` の public checker-owned enum はすべて forward-compatible API surface であり、
`#[non_exhaustive]` を維持しなければならない。downstream consumer は wildcard または
fallback arm を保持する。checker 内部の match は、仕様化済み behavior を実装するために
現在表現されている variant へ exhaustive のままにしてよい。

| enum | decision |
|---|---|
| `CoercionRequestKind` | 前方互換; coercion request category は後続の view と obligation form とともに増える可能性がある。 |
| `CoercionJustification` | 前方互換; proof-block と artifact-backed evidence payload が着地すると justification class は増える可能性がある。 |
| `CoercionEvidence` | 前方互換; coercion evidence は proof、registration、artifact source とともに増える可能性がある。 |
| `CoercionDeferredReason` | 前方互換; deferred coercion reason は external payload gap が閉じるにつれて増える可能性がある。 |
| `InitialRequirementKind` | 前方互換; initial requirement category は VC/proof integration とともに増える可能性がある。 |
| `TypeFactQueryStatus` | 前方互換; fact query outcome は contradiction と evidence policy の成熟に伴い増える可能性がある。 |
| `TermKind` | 前方互換; term category は source-to-checker extraction とともに増える可能性がある。 |
| `TermReference` | 前方互換; term reference は追加の checker-owned identity anchor を得る可能性がある。 |
| `TermDeferredReason` | 前方互換; deferred term reason は source payload が入るにつれて増える可能性がある。 |
| `FormulaKind` | 前方互換; formula category は statement/proof extraction とともに増える可能性がある。 |
| `FormulaDeferredReason` | 前方互換; deferred formula reason は source payload が入るにつれて増える可能性がある。 |
| `CandidateIdentity` | 前方互換; open candidate identity はより豊かな overload extraction とともに増える可能性がある。 |
| `CandidateSetKind` | 前方互換; candidate-set category は後続 overload phase とともに増える可能性がある。 |
| `CandidateSetStatus` | 前方互換; candidate-set state は deferred と failed-site handling とともに増える可能性がある。 |
| `CandidateStatus` | 前方互換; candidate state は evidence と recovery handling とともに増える可能性がある。 |
| `TermStatus` | 前方互換; checked-term state は partial inference policy とともに増える可能性がある。 |
| `FormulaStatus` | 前方互換; checked-formula state は partial inference policy とともに増える可能性がある。 |
| `TermFormulaInferenceError` | 前方互換; final handoff validation は追加の syntax-free predecessor mismatch class を得る可能性がある。 |
| `StatementOwnerError` | 前方互換; theorem-owner validation は追加の provenance/ownership rejection class を得る可能性がある。 |
| `DeclarationKind` | 前方互換; declaration kind はより多くの Mizar binding form とともに増える可能性がある。 |
| `DeclarationDeferredReason` | 前方互換; deferred declaration reason は extraction gap が閉じるにつれて増える可能性がある。 |
| `DeclarationStatus` | 前方互換; declaration state は local recovery と handoff policy とともに増える可能性がある。 |
| `TypeHeadInput` | 前方互換; input type head は resolver と built-in payload とともに増える可能性がある。 |
| `AttributePolarity` | 前方互換; type predicate がより豊かな qualifier を得る場合、attribute polarity は増える可能性がある。 |
| `NormalizedTypeArgument` | 前方互換; 順序付き type/value/explicit-view actual は non-exhaustive。 |
| `TypeHeadRef` | 前方互換; normalized type head は structure、mode、built-in とともに増える可能性がある。 |
| `TypeHeadErrorKind` | 前方互換; type-head error category は resolver diagnostic とともに増える可能性がある。 |
| `NormalizedTypeStatus` | 前方互換; normalized type state は recovery と artifact handoff policy とともに増える可能性がある。 |

この module が所有する exhaustive public enum exception はない。

## task 7-11 の予定テスト

task 7 は Rust test で次を覆う。

- attribute sorting、deduplication、polarity、contradiction diagnostic;
- built-in singleton head、radix head のまま残る structure head、recursive
  type-argument normalization;
- explicit mode-expansion provider が payload を供給する場合の mode unfolding idempotence;
- signature payload 欠落時の degraded mode/type entry;
- unknown / ambiguous head、wrong arity/kind diagnostic、source-range
  preservation;
- deterministic normalized type id;
- type normalization が cluster closure で degraded type を repair しない guard。

task 8 は Rust test で次を覆う。

- `let`、quantified binder、definition parameter、reserved variable、`set`、
  `deffunc`、`defpred`、`reconsider` の binding type attachment;
- explicit reserved-variable default payload handling と reserve / source payload
  欠落時の deferred diagnostic;
- RHS または body payload がまだない場合の `set`、`deffunc`、`defpred` deferred diagnostic;
- `reconsider` の両形式と constrained declaration の deferred obligation diagnostic;
- local assumption visibility と context snapshot update;
- invalid declaration 後の partial entry;
- local-context、type-entry、diagnostic、debug-rendering order の determinism。

task 9 は Rust test で次を覆う。

- variable、numeral、selector、structure、set-expression、choice、`qua`、
  parenthesized term site;
- `it` validity と built-in `=` / `<>` / `in` expected-type constraint;
- predicate application、type assertion、attribute assertion、connective、
  quantified formula;
- overload resolution のため open に残る candidate group;
- sorted candidate group と deterministic term/formula/diagnostic rendering;
- recovery が successful type を捏造しない rule を含む unknown/error/skipped
  partial typing。

task 10 は Rust test で次を覆う。

- widening、source `qua`、narrowing coercion candidate;
- narrowing proof にならない invalid `qua` target;
- `Blocked` または `Rejected` のまま残る failed / unsupported coercion;
- sethood / non-emptiness initial obligation;
- `reconsider` obligation の source range と assumption list;
- coercion、obligation、diagnostic、debug-rendering order の determinism;
- `VcId` や proof-owned status を割り当てない boundary guard。

task 11 は Rust test で次を覆う。

- fact deduplication と canonical query order;
- `Known`、`Assumed`、`PendingObligation`、`Degraded`、`Rejected` の consumability rule;
- contradiction diagnostic;
- phase 7 trace ownership 前に `Registration` provenance が存在しないこと。

task 6 は documentation-only なので `.miz` checker-stage fixture は不要である。
最初の active `type_elaboration` corpus runner と traceability metadata は引き続き
task 12 が所有する。

## task 6 の分類

| class | finding | action |
|---|---|---|
| `spec_gap` | named phase-6 section について task 6 を block する spec gap は残っていない。chapter 03、chapter 08、chapter 13、architecture 04 が normalization、declaration checking、term-expression inference、coercion candidate、fact、recovery に十分な authority を与える。 | task 6 の review、verification、commit 後に task 7 へ進む。 |
| `test_gap` | active checker-stage `.miz` coverage と `type_elaboration` runner はまだ存在しない。 | task 7-11 が task-local Rust test を追加する。task 12 が active corpus coverage と traceability metadata を所有する。 |
| `design_drift` | architecture 04 の例は broad `TypeContext` と `CoercionCandidateTable` 名を使うが、既存 checker docs は `BindingEnv`、immutable `LocalTypeContextTable`、`CoercionTable` を使う。 | 本 spec は refined checker module split を保ち、`CoercionTable` entry を後続 phase が解決するまで candidate として扱う。 |
| `source_drift` | task 6 時点では `src/type_checker.rs` はまだ存在しなかった。 | task 7 が module を作成し `lib.rs` から export したことで解決済みである。task 6 では source repair しなかった。 |
| `external_dependency_gap` | 複数の実装 seam は mode unfolding、structure field、attribute、functor/predicate candidate、built-in、dependency activated summary の resolver-exposed signature payload に依存する。public checker diagnostic code も未割り当てである。 | 実装 task は公開済み resolver/artifact payload だけを消費する。不足 payload は external dependency gap または degraded diagnostic とし、direct raw-syntax reconstruction を追加しない。 |
| `deferred` | registration closure、reduction normalization、final overload selection、inserted overload-disambiguating `qua` view、VC generation、proof acceptance、kernel replay、artifact publication は task 6 と phase 6 の外に残る。 | 後続 checker task と downstream crate task がこれらの境界を所有する。 |


## task 201 exact one-edge formula-side immediate-radix local-mode asserted-head checker bridge

task 201 は `BaseModeRadixAssertedHeadDef` が `BaseModeRadixAssertedHead` を builtin `set` として定義し、`OuterModeRadixAssertedHeadDef` が `OuterModeRadixAssertedHead` をその base mode として定義し、outer mode の `x` reserve 1 個と `ChainedLocalModeRadixAssertedHeadPayloadBoundary: x is BaseModeRadixAssertedHead;` を持つ exact source だけを対象とする。runner は Tasks 56/146 の real AST-derived expansion 2 個と Task 184 の formula-side local asserted-type consumer を合成する。closed `Builtin` / `SameMode` / `BindingImmediateRadix` relation は既存 route をすべて保ち、outer binding expansion の real immediate radix である resolved base symbol だけを受理する。

route は distinct raw Outer/Base symbol、site、range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 2 個だけを消費し、known entry 3 個を `BaseModeRadixAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance、independent payload corruption、Task 146/184 isolation、real frontend/resolver-sidecar guard が active runner 149 を保護する。object-terminal、deeper、unrelated、imported、attributed、argument-bearing asserted head、general reachability/widening/`qua`、declaration/theorem acceptance、truth/fact、closure/order、broader child-graph semantics、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままとする。checker source または module-layout change は不要であった。


## task 202 exact one-edge object-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 202 は `BaseObjectModeRadixAssertedHead -> object`、`OuterObjectModeRadixAssertedHead -> BaseObjectModeRadixAssertedHead`、outer-mode `x` reserve 1 個、`ChainedLocalObjectModeRadixAssertedHeadPayloadBoundary: x is BaseObjectModeRadixAssertedHead;` だけを対象とする。Tasks 56/147 の real two-expansion object normalization、Task 185 の object formula consumer、Task 201 の closed `BindingImmediateRadix` relation を合成し、relation または既存 route は変更しない。

route は distinct Outer/Base resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 2 個だけを消費し、known entry 3 個を `BaseObjectModeRadixAssertedHeadDef` RHS anchor の `BuiltinObject` 1 個へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、object/set coercion のない `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance/corruption、real Tasks 147/185/201 bidirectional isolation、frontend/resolver-sidecar guard が active runner 150 を保護する。Task 201 以外の追加 set-terminal/deeper/unrelated/imported/attributed/argument-bearing head、reachability/widening/`qua`、acceptance/truth/fact、child graph、proof/CoreIr/ControlFlowIr/VC、general chain は deferred のままとする。checker source または module-layout change は不要であった。


## task 203 exact two-edge set-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 203 は `BaseTwoEdgeModeRadixAssertedHead -> set`、`MiddleTwoEdgeModeRadixAssertedHead -> BaseTwoEdgeModeRadixAssertedHead`、`OuterTwoEdgeModeRadixAssertedHead -> MiddleTwoEdgeModeRadixAssertedHead` という exact local definition 3 個、outer-mode `x` reserve 1 個、`TwoEdgeLocalModeRadixAssertedHeadPayloadBoundary: x is MiddleTwoEdgeModeRadixAssertedHead;` だけを対象とする。Task 72 の real three-expansion set producer、Task 186 の formula consumer、Tasks 201/202 の変更しない closed `BindingImmediateRadix` relation を合成する。real immediate Outer-to-Middle edge だけを受理し、two-hop reachability は導入しない。

route は distinct Outer-subject/Middle-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 3 個だけを消費し、known entry 3 個を `BaseTwoEdgeModeRadixAssertedHeadDef` RHS anchor の `BuiltinSet` identity へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance/corruption check、全 nonidentity definition reordering、duplicate/spelling/imported/ambiguous/deeper near miss、real Tasks 122/148/149/186/187/201/202 bidirectional isolation、frontend/resolver sidecar が active runner 151 を保護する。両 link をまたぐ Base assertion、object-terminal sibling、broader head/semantics、proof/CoreIr/ControlFlowIr/VC、general chain behavior は deferred のままとする。checker source または module-layout change は不要であった。


## task 204 exact two-edge object-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 204 は `BaseTwoEdgeObjectModeRadixAssertedHead -> object`、`MiddleTwoEdgeObjectModeRadixAssertedHead -> BaseTwoEdgeObjectModeRadixAssertedHead`、`OuterTwoEdgeObjectModeRadixAssertedHead -> MiddleTwoEdgeObjectModeRadixAssertedHead` という exact local definition 3 個、outer-mode `x` reserve 1 個、`TwoEdgeLocalObjectModeRadixAssertedHeadPayloadBoundary: x is MiddleTwoEdgeObjectModeRadixAssertedHead;` だけを対象とする。Task 72 の real three-expansion object producer、Task 187 の formula consumer、Tasks 202/203 の変更しない closed `BindingImmediateRadix` relation を合成する。real immediate Outer-to-Middle edge だけを受理し、two-hop reachability は導入しない。

route は distinct Outer-subject/Middle-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 3 個だけを消費し、known entry 3 個を `BaseTwoEdgeObjectModeRadixAssertedHeadDef` RHS anchor の `BuiltinObject` identity へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、object/set coercion のない normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance/corruption check、全 nonidentity definition order、duplicate/spelling/imported/ambiguous/deeper near miss、real Tasks 189/145/147/149/187/202 および set-terminal Tasks 148/186/203 bidirectional isolation、frontend/resolver sidecar が active runner 152 を保護する。両 link をまたぐ Base assertion、broader head/semantics、proof/CoreIr/ControlFlowIr/VC、general chain behavior は deferred のままとする。checker source または module-layout change は不要であった。

## task 205 exact three-edge set-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 205 は `BaseThreeEdgeModeRadixAssertedHead -> set`、`InnerThreeEdgeModeRadixAssertedHead -> BaseThreeEdgeModeRadixAssertedHead`、`MiddleThreeEdgeModeRadixAssertedHead -> InnerThreeEdgeModeRadixAssertedHead`、`OuterThreeEdgeModeRadixAssertedHead -> MiddleThreeEdgeModeRadixAssertedHead` という exact local definition 4 個、outer-mode `x` reserve 1 個、`ThreeEdgeLocalModeRadixAssertedHeadPayloadBoundary: x is MiddleThreeEdgeModeRadixAssertedHead;` だけを対象とする。Task 73 の real four-expansion set-terminal producer、Task 195 の formula consumer、Tasks 201/203/204 の変更しない closed `BindingImmediateRadix` relation を合成する。real immediate Outer-to-Middle edge だけを受理し、multi-hop Inner/Base reachability は導入しない。

route は distinct Outer-subject/Middle-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 4 個だけを消費し、known entry 3 個を `BaseThreeEdgeModeRadixAssertedHeadDef` RHS anchor の `BuiltinSet` identity へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance/corruption check、全 23 nonidentity definition order、missing/duplicate/label/spelling/radix および imported/ambiguous/deeper/multi-hop near miss、set Tasks 122/138/146/148/150/195/201/203 および object Tasks 189/145/147/149/151/196/202/204 との bidirectional isolation、frontend/resolver sidecar が active runner 153 を保護する。multi-hop Inner/Base assertion、matching object sibling、broader head/semantics、proof/CoreIr/ControlFlowIr/VC、general chain behavior は deferred のままとする。checker source または module-layout change は不要であった。

## task 206 exact three-edge object-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 206 は `BaseThreeEdgeObjectModeRadixAssertedHead -> object`、`InnerThreeEdgeObjectModeRadixAssertedHead -> BaseThreeEdgeObjectModeRadixAssertedHead`、`MiddleThreeEdgeObjectModeRadixAssertedHead -> InnerThreeEdgeObjectModeRadixAssertedHead`、`OuterThreeEdgeObjectModeRadixAssertedHead -> MiddleThreeEdgeObjectModeRadixAssertedHead` という exact local definition 4 個、outer-mode `x` reserve 1 個、`ThreeEdgeLocalObjectModeRadixAssertedHeadPayloadBoundary: x is MiddleThreeEdgeObjectModeRadixAssertedHead;` だけを対象とする。Task 73 の real four-expansion object-terminal producer、Task 196 の formula consumer、Tasks 201/204/205 の変更しない closed `BindingImmediateRadix` relation を合成する。real immediate Outer-to-Middle edge だけを受理し、multi-hop Inner/Base reachability または object/set coercion は導入しない。

route は distinct Outer-subject/Middle-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 4 個だけを消費し、known entry 3 個を `BaseThreeEdgeObjectModeRadixAssertedHeadDef` RHS anchor の `BuiltinObject` identity へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance/corruption check、全 23 nonidentity definition order、各 definition の missing/duplicate/label/spelling/radix および imported/ambiguous/deeper/multi-hop/local-other near miss、set Tasks 122/138/146/148/150/195/201/203/205 および object Tasks 189/145/147/149/151/196/202/204 との bidirectional isolation、frontend/resolver sidecar が active runner 154 を保護する。multi-hop Inner/Base assertion、broader head/semantics、proof/CoreIr/ControlFlowIr/VC、general chain behavior は deferred のままとする。checker source または module-layout change は不要であった。

## task 207 exact four-edge set-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 207 は ordered local definition 5 個 `BaseFourEdgeModeRadixAssertedHead -> set`、`InnerFourEdgeModeRadixAssertedHead -> BaseFourEdgeModeRadixAssertedHead`、`MiddleFourEdgeModeRadixAssertedHead -> InnerFourEdgeModeRadixAssertedHead`、`OuterFourEdgeModeRadixAssertedHead -> MiddleFourEdgeModeRadixAssertedHead`、`TooDeepFourEdgeModeRadixAssertedHead -> OuterFourEdgeModeRadixAssertedHead`、TooDeep-mode `x` reserve 1 個、`FourEdgeLocalModeRadixAssertedHeadPayloadBoundary: x is OuterFourEdgeModeRadixAssertedHead;` だけを対象とする。Task 74 の real five-expansion set-terminal producer、Task 197 の formula consumer、Tasks 201/203/205/206 の変更しない closed `BindingImmediateRadix` relation を合成する。real immediate TooDeep-to-Outer edge だけを受理し、multi-hop Middle/Inner/Base reachability は導入しない。

route は distinct TooDeep-subject/Outer-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 5 個だけを消費し、known entry 3 個を `BaseFourEdgeModeRadixAssertedHeadDef` RHS anchor の `BuiltinSet` identity へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact structural/provenance/corruption check、全 119 nonidentity definition order、各 definition/asserted-head near miss、全 symbol の imported/ambiguous check、declared set/object owner route 20 件との bidirectional isolation、frontend/resolver sidecar が active runner 155 を保護する。multi-hop Middle/Inner/Base assertion、matching object sibling、broader head/semantics、proof/CoreIr/ControlFlowIr/VC、general chain behavior は deferred のままとする。checker source または module-layout change は不要であった。

## task 208 exact four-edge object-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 208 は ordered local definition 5 個 `BaseFourEdgeObjectModeRadixAssertedHead -> object`、`InnerFourEdgeObjectModeRadixAssertedHead -> BaseFourEdgeObjectModeRadixAssertedHead`、`MiddleFourEdgeObjectModeRadixAssertedHead -> InnerFourEdgeObjectModeRadixAssertedHead`、`OuterFourEdgeObjectModeRadixAssertedHead -> MiddleFourEdgeObjectModeRadixAssertedHead`、`TooDeepFourEdgeObjectModeRadixAssertedHead -> OuterFourEdgeObjectModeRadixAssertedHead`、TooDeep-mode `x` reserve 1 個、`FourEdgeLocalObjectModeRadixAssertedHeadPayloadBoundary: x is OuterFourEdgeObjectModeRadixAssertedHead;` だけを対象とする。Tasks 74/153 の real five-expansion object-terminal producer、Task 198 の formula consumer、Tasks 202/204/206/207 の変更しない closed `BindingImmediateRadix` relation を合成する。real immediate TooDeep-to-Outer edge だけを受理し、multi-hop Middle/Inner/Base reachability または object/set coercion は導入しない。

route は distinct TooDeep-subject/Outer-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 5 個だけを消費し、known entry 3 個を `BaseFourEdgeObjectModeRadixAssertedHeadDef` RHS anchor の `BuiltinObject` identity へ normalize する。immutable output は `Inferred` variable 1 個、expected constraint/candidate/fact/diagnostic/deferred reason 0 個、normalized-reflexive `Checked` `TypeAssertion` 1 個を持つ。exact/corruption/all-119-orders/per-definition/reserve/formula/asserted-head/deeper/provenance guard、unrelated-import positive、全 symbol の imported/ambiguous check、expansion removal/corruption check、declared owner route 21 件との bidirectional isolation、immutable output、frontend/resolver sidecar が active runner 156 を保護する。multi-hop Middle/Inner/Base assertion、broader head/semantics、proof/CoreIr/ControlFlowIr/VC、general chain behavior は deferred のままとする。checker source または module-layout change は不要であった。

## task 209 exact seven-expansion set-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 209 は ordered `BaseMode -> set`、`ChainMode1 -> BaseMode` から `ChainMode6 -> ChainMode5`、ChainMode6 reserve 1 個、`LongLocalModeRadixAssertedHeadPayloadBoundary: x is ChainMode5;` だけを対象とする。Task 74 は real AST-derived expansion 7 個、Task 199 は formula consumer、Task 175 は builtin asserted-type sibling と reusable output guard を提供する。変更しない closed `BindingImmediateRadix` relation は real bare `ChainMode6 -> ChainMode5` immediate edge だけを受理し、multi-hop reachability を追加しない。

route は distinct ChainMode6-subject/ChainMode5-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 7 個を消費し、known entry 3 個を `BaseModeDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize する。immutable output は `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全 5,039 nonidentity order、宣言済み finite source/provenance/corruption matrix、Task 209 実装前の owner route 34 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 157 を保護する。multi-hop ChainMode4 から BaseMode、object sibling、imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままとする。checker source または module-layout change は不要であった。

## task 210 exact seven-expansion object-terminal formula-side immediate-radix local-mode asserted-head checker bridge

task 210 は ordered `BaseObjectMode -> object`、`ChainObjectMode1 -> BaseObjectMode` から `ChainObjectMode6 -> ChainObjectMode5`、ChainObjectMode6 reserve 1 個、`LongLocalObjectModeRadixAssertedHeadPayloadBoundary: x is ChainObjectMode5;` だけを対象とする。Task 74 は real AST-derived object-terminal expansion 7 個、Task 200 は formula consumer、Task 179 は builtin-object asserted-type sibling と reusable output guard、Task 209 は matching set-terminal immediate-radix sibling を提供する。変更しない closed `BindingImmediateRadix` relation は real bare `ChainObjectMode6 -> ChainObjectMode5` immediate edge だけを受理し、multi-hop reachability または object/set coercion を追加しない。

route は distinct ChainObjectMode6-subject/ChainObjectMode5-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 7 個を消費し、known entry 3 個を `BaseObjectModeDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize する。immutable output は `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全 5,039 nonidentity order、宣言済み finite source/provenance/corruption matrix、Task 210 実装前の owner route 35 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 158 を保護する。multi-hop ChainObjectMode4 から BaseObjectMode、imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、object/set coercion、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままとする。checker source または module-layout change は不要であった。

## task 211 exact two-edge set-terminal formula-side two-hop local-mode asserted-head checker bridge

task 211 は `BaseTwoHopModeAssertedHead -> set`、`MiddleTwoHopModeAssertedHead -> BaseTwoHopModeAssertedHead`、`OuterTwoHopModeAssertedHead -> MiddleTwoHopModeAssertedHead`、Outer reserve 1 個、`TwoEdgeLocalModeTwoHopAssertedHeadPayloadBoundary: x is BaseTwoHopModeAssertedHead;` だけを対象とする。Task 72 は real AST-derived expansion 3 個を供給し、既存 reserved-variable formula bridge は raw Outer subject と独立に resolve された Base asserted type を checker へ渡す。独立した closed `BindingTwoHopRadix` relation は pairwise-distinct symbol を持つ actual bare link 2 本と exact Base-to-set terminal を検証し、generic terminal traversal だけを relation evidence にしない。

route は distinct Outer-subject/Base-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 3 個を消費し、known entry 3 個を `BaseTwoHopModeAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize する。immutable output は `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全5 nonidentity definition order、finite structural/provenance/corruption matrix、既存 owner 36 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 159 を保護する。object sibling、他 distance、imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、general reachability、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 212 exact two-edge object-terminal formula-side two-hop local-mode asserted-head checker bridge

task 212 は `BaseTwoHopObjectModeAssertedHead -> object`、`MiddleTwoHopObjectModeAssertedHead -> BaseTwoHopObjectModeAssertedHead`、`OuterTwoHopObjectModeAssertedHead -> MiddleTwoHopObjectModeAssertedHead`、Outer reserve 1 個、`TwoEdgeLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is BaseTwoHopObjectModeAssertedHead;` だけを対象とする。Task 72 は real AST-derived object expansion 3 個を供給し、既存 reserved-variable formula bridge は raw Outer subject と独立に resolve された Base asserted type を checker へ渡す。Task 211 の closed `BindingTwoHopRadix` relation は pairwise-distinct symbol を持つ actual bare link 2 本と exact Base-to-object terminal を検証し、generic terminal traversal だけを relation evidence にしない。

route は distinct Outer-subject/Base-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 3 個を消費し、known entry 3 個を `BaseTwoHopObjectModeAssertedHeadDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize する。immutable output は object/set coercion なしで `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全5 nonidentity definition order、finite structural/provenance/corruption matrix、既存 owner 37 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 160 を保護する。他 distance、imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、general reachability、object/set coercion、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 213 exact three-edge set-terminal formula-side two-hop local-mode asserted-head checker bridge

task 213 は `BaseThreeEdgeModeTwoHopAssertedHead -> set`、`InnerThreeEdgeModeTwoHopAssertedHead -> BaseThreeEdgeModeTwoHopAssertedHead`、`MiddleThreeEdgeModeTwoHopAssertedHead -> InnerThreeEdgeModeTwoHopAssertedHead`、`OuterThreeEdgeModeTwoHopAssertedHead -> MiddleThreeEdgeModeTwoHopAssertedHead`、Outer reserve 1 個、`ThreeEdgeLocalModeTwoHopAssertedHeadPayloadBoundary: x is InnerThreeEdgeModeTwoHopAssertedHead;` だけを対象とする。Task 73 は real AST-derived expansion 4 個を供給し、Task 195 の reserved-variable formula bridge は raw Outer subject と独立に resolve された Inner asserted type を checker へ渡す。refine した `BindingTwoHopRadix` relation は actual bare Outer-to-Middle/Middle-to-Inner link を pairwise-distinct symbol とともに直接検証し続け、残る Inner-to-Base-to-set tail だけを cycle-safe terminal traversal で検証する。この traversal は relation evidence ではない。

route は distinct Outer-subject/Inner-asserted resolved symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 4 個を消費し、known entry 3 個を `BaseThreeEdgeModeTwoHopAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize する。immutable output は `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全23 nonidentity definition order、finite structural/provenance/corruption matrix、Task 211/212 focused regression、既存 owner 38 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 161 を保護する。object sibling、Base/full-distance assertion、deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、general reachability、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 214 exact three-edge object-terminal formula-side two-hop local-mode asserted-head checker bridge

task 214 は `BaseThreeEdgeObjectModeTwoHopAssertedHead -> object`、`InnerThreeEdgeObjectModeTwoHopAssertedHead -> BaseThreeEdgeObjectModeTwoHopAssertedHead`、`MiddleThreeEdgeObjectModeTwoHopAssertedHead -> InnerThreeEdgeObjectModeTwoHopAssertedHead`、`OuterThreeEdgeObjectModeTwoHopAssertedHead -> MiddleThreeEdgeObjectModeTwoHopAssertedHead`、Outer reserve 1 個、`ThreeEdgeLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is InnerThreeEdgeObjectModeTwoHopAssertedHead;` だけを対象とする。Task 73 は real AST-derived object expansion 4 個を供給し、Task 196 の formula bridge は raw Outer subject と独立に resolve された Inner asserted type を checker へ渡す。変更しない `BindingTwoHopRadix` relation は pairwise-distinct な Outer-to-Middle/Middle-to-Inner bare link を直接検証し、残る Inner-to-Base-to-object tail は cycle-safe terminal normalization だけで検証して relation evidence にはしない。

route は distinct Outer-subject/Inner-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 4 個を消費し、known entry 3 個を `BaseThreeEdgeObjectModeTwoHopAssertedHeadDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize する。immutable output は object/set coercion なしで `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全23 nonidentity definition order、finite structural/provenance/corruption matrix、Task 211/212/213 focused regression、既存 owner 39 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 162 を保護する。Base/full-distance assertion、deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、general reachability、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、object/set coercion、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 215 exact four-edge set-terminal formula-side two-hop local-mode asserted-head checker bridge

task 215 は `BaseFourEdgeModeTwoHopAssertedHead -> set`、`InnerFourEdgeModeTwoHopAssertedHead -> BaseFourEdgeModeTwoHopAssertedHead`、`MiddleFourEdgeModeTwoHopAssertedHead -> InnerFourEdgeModeTwoHopAssertedHead`、`OuterFourEdgeModeTwoHopAssertedHead -> MiddleFourEdgeModeTwoHopAssertedHead`、`TooDeepFourEdgeModeTwoHopAssertedHead -> OuterFourEdgeModeTwoHopAssertedHead`、TooDeep reserve 1 個、`FourEdgeLocalModeTwoHopAssertedHeadPayloadBoundary: x is MiddleFourEdgeModeTwoHopAssertedHead;` だけを対象とする。Task 74 は real AST-derived set expansion 5 個を供給し、Task 197 の formula bridge は raw TooDeep subject と独立に resolve された Middle asserted type を checker へ渡す。byte-for-byte 変更しない `BindingTwoHopRadix` relation は pairwise-distinct な TooDeep-to-Outer/Outer-to-Middle bare link を直接検証し、残る Middle-to-Inner-to-Base-to-set tail は cycle-safe terminal normalization だけで検証して relation evidence にはしない。

route は distinct TooDeep-subject/Middle-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 5 個を消費し、known entry 3 個を `BaseFourEdgeModeTwoHopAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize する。immutable output は object/set coercion なしで `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全119 nonidentity definition order、finite structural/provenance/corruption matrix、Tasks 211-214 focused regression、既存 owner 40 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 163 を保護する。test-first fixture 1 件と shared 5 + dedicated 1 backlink により、既存 expectation を変更せず 378 cases、342 requirements、type-elaboration coverage 210/198、pass/fail 194/184 を持つ。object sibling、Inner three-hop/Base full-distance assertion、deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、general reachability、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、object/set coercion、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 216 exact four-edge object-terminal formula-side two-hop local-mode asserted-head checker bridge

task 216 は `BaseFourEdgeObjectModeTwoHopAssertedHead -> object`、`InnerFourEdgeObjectModeTwoHopAssertedHead -> BaseFourEdgeObjectModeTwoHopAssertedHead`、`MiddleFourEdgeObjectModeTwoHopAssertedHead -> InnerFourEdgeObjectModeTwoHopAssertedHead`、`OuterFourEdgeObjectModeTwoHopAssertedHead -> MiddleFourEdgeObjectModeTwoHopAssertedHead`、`TooDeepFourEdgeObjectModeTwoHopAssertedHead -> OuterFourEdgeObjectModeTwoHopAssertedHead`、TooDeep reserve 1 個、`FourEdgeLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is MiddleFourEdgeObjectModeTwoHopAssertedHead;` だけを対象とする。Task 74 は real AST-derived object expansion 5 個を供給し、Task 198 の formula bridge は raw TooDeep subject と独立に resolve された Middle asserted type を checker へ渡す。byte-for-byte 変更しない `BindingTwoHopRadix` relation は pairwise-distinct な TooDeep-to-Outer/Outer-to-Middle bare link を直接検証し、残る Middle-to-Inner-to-Base-to-object tail は cycle-safe terminal normalization だけで検証して relation evidence にはしない。

route は distinct TooDeep-subject/Middle-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 5 個を消費し、known entry 3 個を `BaseFourEdgeObjectModeTwoHopAssertedHeadDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize する。immutable output は object/set coercion なしで `Inferred` variable 1 個、normalized-reflexive `Checked` `TypeAssertion` 1 個、constraint/candidate/fact/diagnostic/deferred reason 0 個を持つ。全119 nonidentity definition order、finite structural/provenance/corruption matrix、Tasks 211-215 focused regression、既存 owner 41 件すべてとの bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 164 を保護する。test-first fixture 1 件と shared 5 + dedicated 1 backlink により、既存 expectation を変更せず 379 cases、343 requirements、type-elaboration coverage 211/199、pass/fail 195/184 を持つ。Inner three-hop/Base full-distance assertion、deeper/imported-positive/attributed/argument-bearing/parameterized/contextual shape、widening/`qua`、general reachability、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、object/set coercion、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 217 exact three-edge set-terminal formula-side three-hop local-mode asserted-head checker bridge

task 217 は `BaseThreeEdgeModeThreeHopAssertedHead -> set`、`InnerThreeEdgeModeThreeHopAssertedHead -> BaseThreeEdgeModeThreeHopAssertedHead`、`MiddleThreeEdgeModeThreeHopAssertedHead -> InnerThreeEdgeModeThreeHopAssertedHead`、`OuterThreeEdgeModeThreeHopAssertedHead -> MiddleThreeEdgeModeThreeHopAssertedHead`、Outer reserve 1 個、`ThreeEdgeLocalModeThreeHopAssertedHeadPayloadBoundary: x is BaseThreeEdgeModeThreeHopAssertedHead;` だけを対象とする。Task 73 は real AST-derived set expansion 4 個、Task 195 は real formula/checker consumer を供給する。新しい closed `BindingThreeHopRadix` relation は pairwise-distinct な Outer-to-Middle、Middle-to-Inner、Inner-to-Base bare link を直接検証し、Base-to-set は cycle-safe terminal normalization のみに使い relation evidence にはしない。

route は distinct Outer-subject/Base-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 4 個を消費し、known entry 3 個を `BaseThreeEdgeModeThreeHopAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize した後、inferred variable 1 個と constraint/fact/candidate/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全23 nonidentity definition order、finite structural/provenance/corruption matrix、Tasks 211-216 focused regression、先行 owner 42 件との bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 165 を保護する。test-first fixture 1 件と shared 5 + dedicated 1 backlink により、既存 expectation を変更せず 380 cases、344 requirements、type-elaboration coverage 212/200、pass/fail 196/184 を持つ。object sibling、他 depth、generic reachability/widening/`qua`、declaration/theorem acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 218 exact three-edge object-terminal formula-side three-hop local-mode asserted-head checker bridge

task 218 は `BaseThreeEdgeObjectModeThreeHopAssertedHead -> object`、`InnerThreeEdgeObjectModeThreeHopAssertedHead -> BaseThreeEdgeObjectModeThreeHopAssertedHead`、`MiddleThreeEdgeObjectModeThreeHopAssertedHead -> InnerThreeEdgeObjectModeThreeHopAssertedHead`、`OuterThreeEdgeObjectModeThreeHopAssertedHead -> MiddleThreeEdgeObjectModeThreeHopAssertedHead`、Outer reserve 1 個、`ThreeEdgeLocalObjectModeThreeHopAssertedHeadPayloadBoundary: x is BaseThreeEdgeObjectModeThreeHopAssertedHead;` だけを対象とする。Task 73 は real AST-derived object expansion 4 個、Task 196 は real formula/checker consumer を供給する。byte-for-byte 変更しない `BindingThreeHopRadix` relation は pairwise-distinct な Outer-to-Middle、Middle-to-Inner、Inner-to-Base bare link を直接検証し、Base-to-object は cycle-safe terminal normalization のみに使い relation evidence にはしない。

route は distinct Outer-subject/Base-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 4 個を消費し、known entry 3 個を `BaseThreeEdgeObjectModeThreeHopAssertedHeadDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize した後、object/set coercion なしで inferred variable 1 個と constraint/fact/candidate/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全23 nonidentity definition order、finite structural/provenance/corruption matrix、Tasks 211-217 focused regression、先行 owner 43 件との bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 166 を保護する。test-first fixture 1 件と shared 5 + dedicated 1 backlink により、既存 expectation を変更せず 381 cases、345 requirements、type-elaboration coverage 213/201、pass/fail 197/184 を持つ。他 depth、generic reachability/widening/`qua`、declaration/theorem acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、object/set coercion、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 219 exact four-edge set-terminal formula-side three-hop local-mode asserted-head checker bridge

task 219 は `BaseFourEdgeModeThreeHopAssertedHead -> set`、`InnerFourEdgeModeThreeHopAssertedHead -> BaseFourEdgeModeThreeHopAssertedHead`、`MiddleFourEdgeModeThreeHopAssertedHead -> InnerFourEdgeModeThreeHopAssertedHead`、`OuterFourEdgeModeThreeHopAssertedHead -> MiddleFourEdgeModeThreeHopAssertedHead`、`TooDeepFourEdgeModeThreeHopAssertedHead -> OuterFourEdgeModeThreeHopAssertedHead`、TooDeep reserve 1 個、`FourEdgeLocalModeThreeHopAssertedHeadPayloadBoundary: x is InnerFourEdgeModeThreeHopAssertedHead;` だけを対象とする。Task 74 は real AST-derived set expansion 5 個、Task 197 は real formula/checker consumer を供給する。byte-for-byte 変更しない `BindingThreeHopRadix` relation は pairwise-distinct な TooDeep-to-Outer、Outer-to-Middle、Middle-to-Inner bare link を直接検証し、Inner-to-Base-to-set tail は cycle-safe terminal normalization のみに使い relation evidence にはしない。

route は distinct TooDeep-subject/Inner-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 5 個を消費し、known entry 3 個を `BaseFourEdgeModeThreeHopAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize した後、inferred variable 1 個と constraint/fact/candidate/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全119 nonidentity definition order、unconnected unsupported deeper asserted head と actual connected sixth-definition/sixth-edge asserted head の独立 guard を含む finite structural/provenance/corruption matrix、Task 207 と Tasks 211-218 focused regression、先行 owner 44 件との bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 167 を保護する。active fixture 1 件と shared 5 + dedicated 1 backlink により、既存 expectation を変更せず 382 cases、346 requirements、type-elaboration coverage 214/202、pass/fail 198/184 を計上する。object sibling、Base full-distance assertion、generic reachability/widening/`qua`、declaration/theorem acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 220 exact four-edge object-terminal formula-side three-hop local-mode asserted-head checker bridge

task 220 は `BaseFourEdgeObjectModeThreeHopAssertedHead -> object`、`InnerFourEdgeObjectModeThreeHopAssertedHead -> BaseFourEdgeObjectModeThreeHopAssertedHead`、`MiddleFourEdgeObjectModeThreeHopAssertedHead -> InnerFourEdgeObjectModeThreeHopAssertedHead`、`OuterFourEdgeObjectModeThreeHopAssertedHead -> MiddleFourEdgeObjectModeThreeHopAssertedHead`、`TooDeepFourEdgeObjectModeThreeHopAssertedHead -> OuterFourEdgeObjectModeThreeHopAssertedHead`、TooDeep reserve 1 個、`FourEdgeLocalObjectModeThreeHopAssertedHeadPayloadBoundary: x is InnerFourEdgeObjectModeThreeHopAssertedHead;` だけを対象とする。Task 74 は real AST-derived object expansion 5 個、Task 198 は real formula/checker consumer を供給し、Task 208 は immediate-edge sibling を guard する。byte-for-byte 変更しない `BindingThreeHopRadix` relation は pairwise-distinct な TooDeep-to-Outer、Outer-to-Middle、Middle-to-Inner bare link を直接検証し、Inner-to-Base-to-object tail は cycle-safe terminal normalization のみに使って relation evidence にはしない。

route は distinct TooDeep-subject/Inner-asserted symbol/site/range を保持し、ordinal 1 を `BindingId(0)` に解決し、expansion 5 個を消費し、known entry 3 個を `BaseFourEdgeObjectModeThreeHopAssertedHeadDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize した後、inferred variable 1 個と object/set coercion なしの constraint/fact/candidate/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全119 nonidentity definition order、unconnected unsupported deeper asserted head と actual connected sixth-definition/sixth-edge asserted head の独立 guard を含む finite structural/provenance/corruption matrix、Tasks 208 と 211-219 focused regression、先行 owner 45 件との bidirectional isolation、immutable output、real frontend/resolver sidecar が active runner 168 を保護する。active fixture 1 件と shared 5 + dedicated 1 backlink により、既存 expectation を変更せず 383 cases、347 requirements、type-elaboration coverage 215/203、pass/fail 199/184 を計上する。Base full-distance assertion、generic reachability/widening/`qua`、declaration/theorem acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、object/set coercion、general chain semantics は deferred のままである。checker source/module-layout change は不要であった。

## task 221 exact four-edge set-terminal formula-side four-hop local-mode asserted-head checker bridge

task 221 は `BaseFourEdgeModeFourHopAssertedHead -> set`、`InnerFourEdgeModeFourHopAssertedHead -> BaseFourEdgeModeFourHopAssertedHead`、`MiddleFourEdgeModeFourHopAssertedHead -> InnerFourEdgeModeFourHopAssertedHead`、`OuterFourEdgeModeFourHopAssertedHead -> MiddleFourEdgeModeFourHopAssertedHead`、`TooDeepFourEdgeModeFourHopAssertedHead -> OuterFourEdgeModeFourHopAssertedHead`、TooDeep reserve 1 個、`FourEdgeLocalModeFourHopAssertedHeadPayloadBoundary: x is BaseFourEdgeModeFourHopAssertedHead;` だけを対象とする。Task 74 は real AST-derived set expansion 5 個、Task 197 は real formula/checker consumer を供給する。active closed `BindingFourHopRadix` relation は pairwise-distinct な TooDeep-to-Outer、Outer-to-Middle、Middle-to-Inner、Inner-to-Base bare link を直接検証し、Base-to-set は cycle-safe terminal normalization のみに使って relation evidence にはしない。

active route は distinct TooDeep-subject/Base-asserted symbol/site/range、ordinal 1 / `BindingId(0)`、expansion 5 個、`BaseFourEdgeModeFourHopAssertedHeadDef` RHS anchor の `BuiltinSet` identity 1 個へ normalize する known entry 3 個、inferred variable 1 個、constraint/fact/candidate/diagnostic/deferred 0 個の checked type assertion 1 個を保持する。finite contract は全119 nonidentity definition order、全 definition structural variant、四つの relation link と terminal corruption を含む完全な reserve/formula/head/provenance/removal/corruption matrix、unconnected-deeper と actual connected fifth-link の独立 guard、Task 207 と Tasks 211-220 focused regression、先行 owner 46 件との bidirectional isolation、immutable output、real frontend/resolver sidecar を網羅する。active fixture 1 件と shared 5 + dedicated 1 backlink は、既存 expectation を変更せず 384 cases、348 requirements、type-elaboration coverage 216/204、pass/fail 200/184 内の active runner 169 を計上する。object sibling、longer chain、imported-positive definition、attributed/argument-bearing shape、generic reachability/widening/`qua`、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままとする。checker source/module layout は変更しなかった。

## task 222 exact four-edge object-terminal formula-side four-hop local-mode asserted-head checker bridge

task 222 は `BaseFourEdgeObjectModeFourHopAssertedHead -> object`、`InnerFourEdgeObjectModeFourHopAssertedHead -> BaseFourEdgeObjectModeFourHopAssertedHead`、`MiddleFourEdgeObjectModeFourHopAssertedHead -> InnerFourEdgeObjectModeFourHopAssertedHead`、`OuterFourEdgeObjectModeFourHopAssertedHead -> MiddleFourEdgeObjectModeFourHopAssertedHead`、`TooDeepFourEdgeObjectModeFourHopAssertedHead -> OuterFourEdgeObjectModeFourHopAssertedHead`、TooDeep reserve 1 個、`FourEdgeLocalObjectModeFourHopAssertedHeadPayloadBoundary: x is BaseFourEdgeObjectModeFourHopAssertedHead;` だけを対象とする。Task 74 は real AST-derived object expansion 5 個、Task 198 は real formula/checker consumer を供給する。変更しない closed `BindingFourHopRadix` relation は pairwise-distinct な TooDeep-to-Outer、Outer-to-Middle、Middle-to-Inner、Inner-to-Base bare link を直接検証し、Base-to-object は cycle-safe terminal normalization のみに使って relation evidence にはしない。

active route は distinct TooDeep-subject/Base-asserted symbol/site/range、ordinal 1 / `BindingId(0)`、expansion 5 個、`BaseFourEdgeObjectModeFourHopAssertedHeadDef` RHS anchor の `BuiltinObject` identity 1 個へ normalize する known entry 3 個、inferred variable 1 個、constraint/fact/candidate/diagnostic/deferred 0 個の checked type assertion 1 個を object/set coercion なしで保持する。finite contract は全119 nonidentity definition order、全 definition structural variant、四つの relation link と `BuiltinSet` terminal corruption を含む完全な reserve/formula/head/provenance/removal/corruption matrix、unconnected-deeper と actual connected fifth-link の独立 guard、Task 208 と Tasks 211-221 focused regression、先行 owner 47 件との bidirectional isolation、immutable output、real frontend/resolver sidecar を網羅する。active fixture 1 件と shared 5 + dedicated 1 backlink は、既存 expectation を変更せず 385 cases、349 requirements、type-elaboration coverage 217/205、pass/fail 201/184 内の active runner 170 を計上する。relevant-crate と workspace verification は成功した。longer chain、imported-positive definition、attributed/argument-bearing shape、generic reachability/widening/`qua`、object/set coercion、acceptance、truth/fact、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred のままとする。checker source/module-layout change は不要であった。

## task 223 exact transparent parenthesized reserved-variable equality checker bridge

task 223 は `reserve x for set;` と、それに続く `ParenthesizedReservedVariableEqualityPayloadBoundary: (x) = x;` だけを対象とする。Chapter 13 は parenthesized expression が inner expression の型を保持し、FOL encoding を変えないことを要求する。active route は direct `(` / `)` token、nested `TermExpression` 1 個、identifier `TermReference` 1 個を持つ real unrecovered `ParenthesizedTerm` 1 個を消費する。Task 119 は real reserve extraction、`BindingEnv`、builtin-set type projection、equality consumer を供給する。

active route は source payload metadata で独立 wrapper/inner-reference/direct-right site/range を保持し、inner/right `x` use を source-order ordinal 1/2 で `BindingId(0)` へ解決し、inner reference の reserve-derived builtin-set type/value を既存 equality path へ再利用して wrapper を透明に lower する。別個の parenthesis type/axiom/fact/FOL node/synthetic child payload は許可しない。finite contract は direct/right/both/nested/empty/non-identifier/recovered/malformed variant と non-exact reserve/theorem/formula shape を reject し、独立 provenance/lookup/type-input/matched-output/immutable-output corruption を網羅し、real frontend/resolver sidecar とともに先行 reserved-variable binary-formula owner 52 件を双方向に isolate する。active fixture 1 件と shared 4 + dedicated 1 backlink は、既存 expectation を変更せず 386 cases、350 requirements、type-elaboration coverage 218/206、pass/fail 202/184 内の active runner 171 を計上する。focused、relevant-crate、workspace verification は成功した。arbitrary nesting/operand/precedence、formula grouping、implicit-closure materialization、equality truth/fact、theorem acceptance、proof/CoreIr/ControlFlowIr/VC、general child graph、broader term/formula semantics は deferred のままとする。checker source/module-layout change は不要であった。

## task 224 exact seven-expansion set-terminal formula-side two-hop local-mode asserted-head checker bridge

task 224 は ordered bare definition 7 個 `BaseMode -> set`、`ChainMode1 -> BaseMode` から `ChainMode6 -> ChainMode5`、`ChainMode6` reserve 1 個、`LongLocalModeTwoHopAssertedHeadPayloadBoundary: x is ChainMode4` だけを対象とする。Task 74 は real AST-derived expansion、Task 199 は real formula/checker consumer、Task 211 は byte-for-byte unchanged closed `BindingTwoHopRadix` を供給し、Task 209 は immediate-edge sibling guard のみに使う。

active route は distinct `ChainMode6` subject/`ChainMode4` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4` link を直接検証する。残る tail は cycle-safe terminal normalization のみである。known entry 3 個は BaseModeDef-RHS `BuiltinSet` identity 1 個へ normalize し、inferred variable 1 個と constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 48 件、immutable output、focused sibling、real sidecar が route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 225 exact seven-expansion object-terminal formula-side two-hop local-mode asserted-head checker bridge

task 225 は ordered bare definition 7 個 `BaseObjectMode -> object`、`ChainObjectMode1 -> BaseObjectMode` から `ChainObjectMode6 -> ChainObjectMode5`、`ChainObjectMode6` reserve 1 個、`LongLocalObjectModeTwoHopAssertedHeadPayloadBoundary: x is ChainObjectMode4` だけを対象とする。Task 74 は real AST-derived object expansion、Task 200 は real formula/checker consumer、Task 211 は byte-for-byte unchanged closed `BindingTwoHopRadix` を供給し、Task 210 は immediate-edge sibling、Task 224 は set-terminal two-hop sibling とする。

active route は distinct `ChainObjectMode6` subject/`ChainObjectMode4` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4` link を直接検証する。残る tail は cycle-safe object-terminal normalization のみである。known entry 3 個は BaseObjectModeDef-RHS `BuiltinObject` identity 1 個へ normalize し、inferred variable 1 個と constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を object/set coercion なしで生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 49 件、immutable output、focused sibling、real sidecar が route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 226 exact seven-expansion set-terminal formula-side three-hop local-mode asserted-head checker bridge

task 226 は ordered bare definition 7 個 `BaseMode -> set`、`ChainMode1 -> BaseMode` から `ChainMode6 -> ChainMode5`、`ChainMode6` reserve 1 個、`LongLocalModeThreeHopAssertedHeadPayloadBoundary: x is ChainMode3` だけを対象とする。Task 74 は real AST-derived set expansion、Task 199 は real formula/checker consumer、Task 217 は byte-for-byte unchanged closed `BindingThreeHopRadix` を供給する。Task 219 は set-terminal three-hop longer-tail sibling、Tasks 209/224 は immediate/two-hop long-chain guard とする。

active route は distinct `ChainMode6` subject/`ChainMode3` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3` link を直接検証する。残る tail は cycle-safe set-terminal normalization のみである。known entry 3 個は BaseModeDef-RHS `BuiltinSet` identity 1 個へ normalize し、inferred variable 1 個と constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 50 件、immutable output、focused sibling、real sidecar が route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、object-terminal/broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 227 active exact seven-expansion object-terminal formula-side three-hop local-mode asserted-head checker bridge

task 227 は ordered bare definition 7 個 `BaseObjectMode -> object`、`ChainObjectMode1 -> BaseObjectMode` から `ChainObjectMode6 -> ChainObjectMode5`、`ChainObjectMode6` reserve 1 個、`LongLocalObjectModeThreeHopAssertedHeadPayloadBoundary: x is ChainObjectMode3` だけを対象とする。Task 74 は real AST-derived object expansion、Task 200 は real formula/checker consumer、Task 217 は byte-for-byte unchanged closed `BindingThreeHopRadix` を供給する。Task 220 は object-terminal three-hop longer-tail sibling、Task 226 は depth-matched set sibling、Tasks 210/225 は immediate/two-hop object long-chain guard とする。

active route は distinct `ChainObjectMode6` subject/`ChainObjectMode3` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3` link を直接検証する。残る tail は cycle-safe object-terminal normalization のみに使う。known entry 3 個は BaseObjectModeDef-RHS `BuiltinObject` identity 1 個へ normalize し、inferred variable 1 個と object/set coercion なしの constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 51 件、immutable output、focused sibling、real sidecar が route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、set-terminal/broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 228 exact seven-expansion set-terminal formula-side four-hop local-mode asserted-head checker bridge

task 228 は ordered bare definition 7 個 `BaseMode -> set`、`ChainMode1 -> BaseMode` から `ChainMode6 -> ChainMode5`、`ChainMode6` reserve 1 個、`LongLocalModeFourHopAssertedHeadPayloadBoundary: x is ChainMode2` だけを対象とする。Task 74 は real AST-derived set expansion、Task 199 は real formula/checker consumer、Task 221 は byte-for-byte unchanged closed `BindingFourHopRadix` を供給する。Tasks 224/226 は two/three-hop long-chain guard、Task 222 は object-terminal relation guard、Task 227 は latest terminal guard とする。

active route は distinct `ChainMode6` subject/`ChainMode2` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2` link を直接検証する。残る tail は cycle-safe set-terminal normalization のみに使う。known entry 3 個は BaseModeDef-RHS `BuiltinSet` identity 1 個へ normalize し、inferred variable 1 個と constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 52 件、immutable output、focused sibling、real sidecar が route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、object-terminal/broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 229 active exact seven-expansion object-terminal formula-side four-hop local-mode asserted-head checker bridge

task 229 は ordered bare definition 7 個 `BaseObjectMode -> object`、`ChainObjectMode1 -> BaseObjectMode` から `ChainObjectMode6 -> ChainObjectMode5`、`ChainObjectMode6` reserve 1 個、`LongLocalObjectModeFourHopAssertedHeadPayloadBoundary: x is ChainObjectMode2` だけを対象とする。Task 74 は real AST-derived object expansion、Task 200 は real formula/checker consumer、Task 221 は byte-for-byte unchanged closed `BindingFourHopRadix` を供給する。Tasks 225/227 は two/three-hop object long-chain guard、Task 222 は object-terminal relation guard、Task 228 は depth-matched set guard とする。

active route は distinct `ChainObjectMode6` subject/`ChainObjectMode2` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2` link を直接検証する。残る tail は cycle-safe object-terminal normalization のみに使う。known entry 3 個は BaseObjectModeDef-RHS `BuiltinObject` identity 1 個へ normalize し、inferred variable 1 個と object/set coercion なしの constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 53 件、immutable output、focused sibling、real sidecar が route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、set-terminal/broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 230 active exact seven-expansion set-terminal formula-side five-hop local-mode asserted-head checker bridge

task 230 は ordered bare definition 7 個 `BaseMode -> set`、`ChainMode1 -> BaseMode` から `ChainMode6 -> ChainMode5`、`ChainMode6` reserve 1 個、`LongLocalModeFiveHopAssertedHeadPayloadBoundary: x is ChainMode1` だけを対象とする。Task 74 は real AST-derived set expansion、Task 199 は real formula/checker consumer を供給する。新規 closed `BindingFiveHopRadix` が written link 5 本を直接検証し、Tasks 224/226/228 は shorter-distance guard、Task 229 は latest terminal sibling とする。

active route は distinct `ChainMode6` subject/`ChainMode1` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2 -> ChainMode1` link を直接検証する。`ChainMode1 -> BaseMode -> set` は cycle-safe terminal normalization のみに使う。known entry 3 個は BaseModeDef-RHS `BuiltinSet` identity 1 個へ normalize し、inferred variable 1 個と constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 54 件、immutable output、focused sibling、real sidecar で route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、object-terminal five-hop、broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 231 active exact seven-expansion object-terminal formula-side five-hop local-mode asserted-head checker bridge

task 231 は ordered bare definition 7 個 `BaseObjectMode -> object`、`ChainObjectMode1 -> BaseObjectMode` から `ChainObjectMode6 -> ChainObjectMode5`、`ChainObjectMode6` reserve 1 個、`LongLocalObjectModeFiveHopAssertedHeadPayloadBoundary: x is ChainObjectMode1` だけを対象とする。Task 74 は real AST-derived object expansion、Task 200 は real formula/checker consumer、Task 230 は byte-for-byte unchanged closed `BindingFiveHopRadix` を供給する。Task 229 は shorter-distance object sibling、Task 230 は depth-matched set sibling とする。

active route は distinct `ChainObjectMode6` subject/`ChainObjectMode1` asserted symbol/site/range、ordinal 1 / `BindingId(0)`、exact expansion 7 個を保持し、pairwise-distinct bare `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2 -> ChainObjectMode1` link を直接検証する。`ChainObjectMode1 -> BaseObjectMode -> object` は cycle-safe terminal normalization のみに使う。known entry 3 個は BaseObjectModeDef-RHS `BuiltinObject` identity 1 個へ normalize し、inferred variable 1 個と object/set coercion なしの constraint/candidate/fact/diagnostic/deferred 0 個の checked type assertion 1 個を生成する。全5,039 nonidentity order、finite structural/provenance/corruption coverage、先行 owner 55 件、immutable output、focused sibling、real sidecar で route を保護する。focused、relevant-crate、workspace verification は成功した。generic reachability、imported-positive definition、broader chain、proof/CoreIr/ControlFlowIr/VC、downstream payload は deferred のままとし、checker source/module-layout change は不要であった。

## task 233 active exact transparent parenthesized builtin-object reserved-variable equality checker bridge

task 233 は `reserve x for object;` と、それに続く `ParenthesizedReservedObjectVariableEqualityPayloadBoundary: (x) = x;` だけを対象とする。Chapter 13 は real unrecovered `ParenthesizedTerm` が inner identifier の型を保持し、FOL meaning を追加しないことを要求する。Task 223 は exact single-left-wrapper producer、Task 188 は real object reserve extraction、`BindingEnv`、builtin-object projection、equality consumption を供給する。active implementation は private parenthesized extraction/output assertion path だけを exact static config で parameterize する。Task 223 は object reserve を、Task 188 は parenthesized operand を引き続き reject し、新 public route は両者の exact intersection だけを所有する。

route は独立 wrapper/inner-reference/direct-right site/range を保持し、二つの `x` use を source-order ordinal 1/2 で `BindingId(0)` へ解決し、canonical `BuiltinObject` identity 1 個を inferred variable 2 個、ordered expected constraint 2 個、fact/candidate/diagnostic/deferred 0 個の checked equality 1 個へ透明に再利用する。独立 wrapper type/value、object/set coercion、axiom、fact、FOL node、child payload は作らない。finite contract は non-exact wrapper/reserve/theorem/formula shape を reject し、provenance/lookup/type/matched-output corruption、immutable output、先行 binary-formula owner 53 件との bidirectional isolation、real frontend/resolver sidecar を検証する。arbitrary parenthesis/operand/precedence、formula grouping、closure/order materialization、equality truth/fact、theorem acceptance、proof/CoreIr/ControlFlowIr/VC、child graph、broader semantics は deferred。checker source/module-layout change は不要であった。

## task 234 active exact seven-expansion set-terminal formula-side six-hop local-mode asserted-head checker bridge

task 234 は ordered bare definition 7 個 `BaseMode -> set` から `ChainMode6 -> ChainMode5`、`ChainMode6` reserve 1 個、`LongLocalModeSixHopAssertedHeadPayloadBoundary: x is BaseMode` だけを対象とする。specs 03/04/07/13/14/16 は mode unfolding、reserved theorem-variable typing、asserted type の static admissibility を直接要求する。Task 74 は real AST-derived expansion 7 個すべて、Task 199 は real reserve/BindingEnv/type-assertion checker consumer を供給する。

active implementation は pairwise-distinct bare link 6 本 `ChainMode6 -> ChainMode5 -> ChainMode4 -> ChainMode3 -> ChainMode2 -> ChainMode1 -> BaseMode` を直接検証する closed `BindingSixHopRadix` relation を追加し、`BaseMode -> set` は terminal-normalization evidence のみに使う。distinct raw subject/asserted symbol/site/range、ordinal 1 の `BindingId(0)`、BaseModeDef-RHS `BuiltinSet` 1 個へ normalize する known type entry 3 個、inferred variable 1 個、constraint/fact/candidate/diagnostic/deferred 0 個の checked assertion 1 個を保持する。contract は全5,039 nonidentity expansion order、finite structural/provenance/removal/corruption case、immutable output、先行 owner route 56 件との bidirectional isolation、focused sibling、real frontend/resolver sidecar を検証する。generic reachability/widening/`qua`、object-terminal/imported-positive/attributed/argument-bearing head、acceptance、truth/fact、child graph、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred。checker source/API/module-layout change は不要であった。

## task 236 active exact seven-expansion object-terminal formula-side six-hop local-mode asserted-head checker bridge

task 236 は ordered bare definition 7 個 `BaseObjectMode -> object` から `ChainObjectMode6 -> ChainObjectMode5`、`ChainObjectMode6` reserve 1 個、`LongLocalObjectModeSixHopAssertedHeadPayloadBoundary: x is BaseObjectMode` だけを対象とする。specs 03/04/07/13/14/16 は mode unfolding、reserved theorem-variable typing、asserted type の static admissibility を直接要求する。Task 74 は real AST-derived object expansion 7 個すべて、Task 200 は real reserve/BindingEnv/type-assertion checker consumer を供給する。

active implementation は closed `BindingSixHopRadix` を byte-for-byte unchanged で再利用し、pairwise-distinct bare link 6 本 `ChainObjectMode6 -> ChainObjectMode5 -> ChainObjectMode4 -> ChainObjectMode3 -> ChainObjectMode2 -> ChainObjectMode1 -> BaseObjectMode` を直接検証し、`BaseObjectMode -> object` は terminal-normalization evidence のみに使う。distinct raw subject/asserted symbol/site/range、ordinal 1 の `BindingId(0)`、BaseObjectModeDef-RHS `BuiltinObject` 1 個へ normalize する known type entry 3 個、inferred variable 1 個、constraint/fact/candidate/diagnostic/deferred 0 個の checked assertion 1 個を object/set coercion なしで保持する。contract は全5,039 nonidentity expansion order、finite structural/provenance/removal/corruption case、immutable output、先行 owner route 57 件との bidirectional isolation、focused sibling、real frontend/resolver sidecar を検証する。generic reachability/widening/`qua`、imported-positive/attributed/argument-bearing head、acceptance、truth/fact、child graph、proof/CoreIr/ControlFlowIr/VC、general chain semantics は deferred。checker source/API/module-layout change は不要であった。

## Task 241 Active Exact Transparent Parenthesized Reserved-Variable Inequality Checker Bridge

active source は exact `reserve x for set; theorem
ParenthesizedReservedVariableInequalityPayloadBoundary: (x) <> x;`。Chapter
04/13/14/16 から、reserved theorem variable が written builtin-set type を持つ
こと、parenthesis が FOL meaning を追加せず type を保持すること、`<>` が
builtin atomic inequality 1 個であること、formula が theorem statement で
あることを直接導く。Task 223 は real unrecovered one-child
`ParenthesizedTerm`、Task 121 は既存 real inequality consumer を供給する。

route は child identifier `x` 1 個の wrapper と direct right `x` 1 個を検証し、
inner/right reference を ordinal 1/2 で `BindingId(0)` に解決し、reserve-derived
canonical `BuiltinSet` 1 個を透過的に再利用する。inner/right site だけが
inferred variable term 2 個と ordered expected constraint 2 個を生成し、wrapper
は独立 term/type/formula node を生成しない。結果は desugaring 前の fact/
candidate/diagnostic/deferred 0 個の `Checked Inequality` 1 個。distinct Task 241
key/config/role は private binary-formula-generic parenthesis helper を呼び、
Task 223/233 equality wrapper/config/route は closed のまま維持する。

executable contract は direct/right/both/nested/empty/nonidentifier/recovered/
malformed operand、wrong label/operator/reserve/type/status/item、exact
parenthesized membership、exact builtin-object `<>` を reject し、wrapper/inner/
right provenance、binding/ordinal、role/expected input、canonical source、matched
config を独立に corrupt し、output immutability、focused Task 223/233 behavior、
direct 52 + parenthesized equality 2 owner との bidirectional isolation、real
frontend/resolver sidecar を検証する。parenthesized membership、imported/other
parenthesized variant、arbitrary parenthesis/precedence、formula grouping、closure/
order、inequality desugaring/truth、acceptance、proof/CoreIr/ControlFlowIr/VC、
child graph、downstream payload は Task 241 の credit 外。checker source/API/
module-layout change は不要であった。

## Task 242 Active Exact Transparent Parenthesized Builtin-Object Reserved-Variable Inequality Checker Bridge

active source は exact `reserve x for object; theorem
ParenthesizedReservedObjectVariableInequalityPayloadBoundary: (x) <> x;`。
Chapter 03/04/13/14/16 から builtin-object typing、reserved theorem-variable
typing、type/FOL-transparent parenthesization、atomic inequality、theorem formula
を直接導く。Task 233 は real unrecovered one-child object `ParenthesizedTerm`、
Task 190 は既存 real builtin-object inequality consumer を供給する。

route は inner identifier `x` 1 個の wrapper と direct right `x` 1 個を検証し、
inner/right reference を ordinal 1/2 で `BindingId(0)` に解決し、written
`object` anchor の canonical `BuiltinObject` 1 個を透過的に再利用する。
inner/right site だけが inferred term 2 個、type entry 6 個、ordered expected
constraint 2 個を生成し、wrapper は独立 term/type/formula node を生成しない。
結果は desugaring 前の fact/candidate/diagnostic/deferred 0 個の `Checked
Inequality` 1 個で object/set coercion はない。distinct Task 242 key/config/
role は unchanged private binary-formula parenthesis helper を呼ぶ。先行 Task
188 route と Tasks 190/223/233/241 route は closed のまま変更しない。

executable contract は direct/right/both/nested/empty/nonidentifier/recovered/
malformed operand、wrong label/operator/reserve/type/status/item、exact
parenthesized membership、builtin-set variant を reject し、wrapper/source-
wrapper、inner/right provenance、binding/ordinal、builtin head、role/source
range/canonical bridge、expected input、matched Task 233/241 config を独立に
corrupt し、immutable output と mismatched-module rejection、direct 52 +
parenthesized 3 owner との bidirectional isolation、focused Tasks 190/223/233/
241 behavior、real frontend/resolver sidecar を検証する。parenthesized
membership、imported/other parenthesized variant、arbitrary parenthesis/
precedence、formula grouping、inequality desugaring/truth、acceptance、child
graph、downstream payload は Task 242 の credit 外。未成立 imported expansion/
evidence/signature payload と proof/CoreIr/ControlFlowIr/VC は deferred。
checker source/API/module-layout change は不要であった。

## Task 243 Active Exact Transparent Parenthesized Reserved-Variable Membership Checker Bridge

active source は exact `reserve x for set; theorem
ParenthesizedReservedVariableMembershipPayloadBoundary: (x) in x;`。Chapter
04/13/14/16 から reserved theorem-variable typing、type/FOL-transparent
parenthesization、atomic membership、theorem formula を直接導く。Task 223 は
real unrecovered one-child `ParenthesizedTerm`、Task 120 は direct-right
expected-set producer を含む既存 real membership consumer を供給する。

route は inner identifier `x` 1 個の wrapper と direct right `x` 1 個を検証し、
両 reference を ordinal 1/2 で `BindingId(0)` に解決し、written `set` anchor
の canonical `BuiltinSet` 1 個を透過的に再利用する。inner/right site だけが
inferred term 2 個を生成する。exact membership contract は type entry 5 個、
right-owned expected-set constraint 1 個、left expected input 0 個を持ち、
wrapper は独立 term/type/formula node を生成しない。結果は fact/candidate/
diagnostic/deferred 0 個の `Checked Membership` 1 個である。

executable contract は direct/right/both/nested/empty/nonidentifier/recovered/
malformed operand、wrong label/operator/reserve/type/status/item、object reserve、
先行 parenthesized equality/inequality shape を reject し、wrapper/inner/right/
formula provenance、binding/ordinal、result head、role/source range/canonical
bridge、unexpected left expected input、wrong/missing right expected input、先行
matched config を独立に corrupt する。immutable output、mismatched module、
direct 52 + parenthesized 4 owner との bidirectional isolation、focused Tasks
120/223/233/241/242、real frontend/resolver sidecar も検証する。旧 extraction
gap の解除は上記 exact source だけ。object-left/set-right parenthesized
membership、active imported provenance、arbitrary parenthesis/precedence、formula
grouping、truth/fact、acceptance、child graph、downstream payload は Task 243 の
credit 外。未成立 imported expansion/evidence/signature payload と proof/
CoreIr/ControlFlowIr/VC は deferred。checker source/API/module-layout change は
不要であった。

## Task 244 Active Exact Transparent Parenthesized Heterogeneous Reserved-Variable Membership Checker Bridge

active route は次の exact source だけを受理する。

```mizar
reserve x for object;
reserve y for set;
theorem ParenthesizedHeterogeneousReserveMembershipPayloadBoundary: (x) in y;
```

Task 233 の real object `ParenthesizedTerm` producer が wrapper/inner provenance
を供給し、Task 125 の real heterogeneous membership consumer が two-binding
formula path と direct-right expected-set input を供給する。private helper の
finite config は exact reserve count、ordered binding spelling/type head、
left/right binding index、shared/distinct type-range requirement を持つ。
missing/reordered/merged/repeated/attributed/extra reserve と collapsed/reversed
type range を拒否する。従来5 parenthesized route の config/output contract は
維持する。

inner `x` と direct-right `y` は完全な source-ordered environment 上の ordinal
2/3 で `BindingId(0)` / `BindingId(1)` に解決する。transparent lowering は
wrapper value/type/formula reference を生成しない。checker output は inferred
operand 2件、type entry exactly 5件、written reserve range に anchor された
別々の normalized `BuiltinObject` / `BuiltinSet` identity、left expected なし、
right-owned expected-set constraint exactly 1件、fact/candidate/diagnostic/
deferred なしの checked membership を持つ。object/set coercion は行わない。

finite positive/near-miss matrix、payload-corruption/immutable-output probe、
既存 owner 57件の双方向 isolation、Tasks 120/125/223/233/241/242/243 focused
regression、既存2 diagnostic key を保つ real active imported-mode-gap fixture、
real frontend/resolver sidecar が boundary を定める。active runner は186、
metadata 401/365、type 233/221、pass/fail 217/184。shared reference 5件と
dedicated requirement 1件で trace する。extraction gap の解除は exact source
だけ。その他 parenthesized operand/shape、imported-positive provenance、
precedence/formula grouping、implicit closure materialization、membership truth/
fact、theorem acceptance、child graph、downstream payload は Task 244 credit 外。
未成立 imported expansion/evidence/signature payload と proof/CoreIr/
ControlFlowIr/VC は deferred。checker source/API/module-layout change は不要。

## Task 245 Active Exact Transparent Right-Parenthesized Reserved-Variable Membership Checker Bridge

active route は次だけを受理する。

```mizar
reserve x for set;
theorem RightParenthesizedReservedVariableMembershipPayloadBoundary: x in (x);
```

parser は right operand に unrecovered one-child `ParenthesizedTerm` 1件を
生成する。Task-245-only config/key/left-result/right-result/right-expected roles
と explicit `Right` side を extracted/built payload に保持する。direct-left
range は wrapper より前、wrapper は right-inner range だけを strict に包み、
formula は両 operand を包む。wrapper/left/right-inner/formula site は distinct。

両 semantic identifier は ordinal 1/2 で `BindingId(0)`。transparent lowering
は inferred variable 2件、written-range-anchored `BuiltinSet` 1件を共有する
type entry exactly 5件を生成する。left expected はなく、sole expected-set
constraint は right-inner-owned。wrapper-owned semantic output はない。

finite near-miss/corruption、side/config/range/constraint、Task-243 cross-route、
immutable/module、既存 owner 58件の双方向、Left config 6件、Task 120、real
sidecar を検証する。runner 187、plan 402/366、type 234/222、pass/fail
218/184、shared 4 + dedicated 1 backlink。その他 operands/nesting/truth/
acceptance/imported-positive/child/downstream は credit 外または deferred。
checker source/API/module-layout change は不要。

## Task 246 Active Exact Transparent Parenthesized Two-Edge Local-Mode Reserved-Variable Equality Checker Bridge

route は ordered Base-to-set、Middle-to-Base、Outer-to-Middle bare definition、
Outer reserve、`(z) = z` の exact source だけを受理する。Task-246-only config
は mode definition を期待する場合だけ private parenthesized node guard を
拡張する。wrapper/formula/inner-left/direct-right site を分離し、ordinal 1/2
を `BindingId(0)` に解決し、real `ModeExpansion` 3件と raw Outer role input
4件を unchanged equality checker へ渡す。output は Base-RHS `BuiltinSet`
1件、inferred variable 2件、type entry 6件、ordered expected constraint 2件、
facts/candidates/diagnostics/deferred/wrapper-owned entry なしの checked equality
1件。finite order/shape/provenance/corruption、immutable/module、Tasks 134/223、
既存 owner 59件、real sidecar を guard。runner 188、plan 403/367、type
235/223、pass/fail 219/184。broader/downstream は credit 外。

## Task 266 exact Task-180 final statement handoff

Task 266 は既に checked である Task-180 contradiction leaf を final checker
boundary まで保持する。`TermFormulaInferenceOutput` は source/module identity
を保持し、`try_infer` は resolver/binding module mismatch を拒否する。
`FormulaInput` と `CheckedFormula` は formula source range と recovery state
を保持する。`CheckedStatementOwner::validate_exact_local_theorem` が本 task
唯一の resolver-environment seam であり、symbol、theorem definition、
contribution、range、module、semantic origin が一致する unrecovered な
same-source local theorem 1件だけを受理する。

対象 source は引き続き
`SourceDerivedContradictionConstantBoundary: contradiction` だけである。
checker consumer は terms/asserted type/expected constraints/candidates/facts/
deferred reasons/diagnostics を持たない normal `Checked`
`FormulaKind::Contradiction` 1件を生成しなければならない。owner の欠落、
重複、recovered、imported、conflict、cross-module、その他 mismatch は final
projection 前に fail closed とする。この contract は truth/fact を公開せず、
theorem を accept せず、proof status/skeleton/terminal goal/CoreIr/
ControlFlowIr/VC payload を作らない。Task 267 が omitted-justification proof
contract を、Task 268 が後続 implementation を所有する。

### Task 267 authenticated owner visibility target

Task 267はTask 268にliteral proof-intent valueをtrustさせず、
`CheckedStatementOwner`を拡張させる。`validate_exact_local_theorem`はexact
resolver `SymbolEntry`が`Visibility::Public`かつ`ExportStatus::Exported`で、
theorem definitionがalready validated origin/contributionとmatching public
visibilityを持つことを独立validationし、2 resolver factを
`CheckedStatementOwner`に保持する。Public/exportedはname-visibility propertyで
ありtheorem acceptanceではない。
Task 268はstored fieldをprivateに保ち、public `visibility()`/
`export_status()` getterを公開する。

Task-268 proof bundleはauthenticated ownerをreferenceで受ける。
`ResolvedTypedAst` assemblyはproof tableをpublishする前にproof-intent rowのowner
visibility/export statusをpreserved owner fieldと比較する。testはauthenticated
ownerをrowとは独立にmutateし、各row fieldもownerとは独立にmutateする。全mismatch
はerrorかつproof/proof-node/terminal tableなしになる。このexact extensionは
formula checking/fact/acceptance/broader owner kind/raw-syntax boundaryを変更しない。

### Task 268 authenticated owner visibility completion

`validate_exact_local_theorem`はnon-public/non-exported resolver symbolと、
visibilityがpublicでないtheorem definitionを独立にrejectする。
`CheckedStatementOwner`はvalidated visibility/export factをprivateに保持し、
read-only getterを公開する。unit testはsymbol visibility、export status、
definition visibilityを独立にcorruptし、proof assemblyはauthenticated ownerと
intent rowのmismatchを別にrejectする。これらはresolver name-visibility evidence
だけで、theorem acceptanceを付与しない。

### Task 258A frozen owner reuse

Task 258Aはstricter source-statement transactionの一部として
`CheckedStatementOwner::validate_exact_local_theorem`をreuseする。new
producerはexact resolver theorem `LabelEntry`/contribution identityも
cross-checkするが、別owner constructorを追加せず、single-local-theorem、
normal-origin、public/exported contractをrelaxしない。checked ownerは
provenance evidenceだけ。formula checking、fact recording、proof intent、
theorem acceptanceは`type_checker`へ入らない。

## Step 5C.1 variable semantics

checker は resolver-authenticated binding 上の syntax-free transaction で explicit/
reserved type、builtin widening、proof-required narrowingを扱う。`BindingEnv`へ
identityを写像した後、transparent local definitionと限定された`let`/`take`
thesis遷移を所有する。proof search/theorem acceptanceはdownstreamのまま。
implicit `let` は authenticated prior root reservation だけを継承し、local alias は
binding identity で簡約し、recursive inline definition は cycle guard で fail closed
にする。

## Unbounded template type checking

`check_source_unbounded_template_types(&SurfaceResolvedArena, &SymbolEnv) -> Result<(), String>` はローカルなソースと環境の由来を認証し、明示引数を持つ恒等関手と述語仮引数の定理を型検査する。resolver の宣言 ID によって抽象型・述語・項の仮引数を区別し、抽象型を builtin set や架空のシンボルへ置換しない。シグネチャ、角括弧の位置、返却型、本体の型・束縛同一性を先に検査し、実際の set 型引数を代入した後で既存の具体型・項検査を用い、定理と証明内の呼出しを別々に検査する。
述語の各量化引数は実際の `pred(T)` の定義域に照合し、結合子と量化の型も検査するが、真理・証明の承認は与えない。明示引数の個数不一致だけが `templates.argument.arity_mismatch` を返す。省略引数の推論は未対応で、このキーには分類しない。未対応のシグネチャ・本体・スコープ・上界・実引数は拒否する。この resolved-shape reader は checker が所有し、registration intake と同様に厳密な `use mizar_syntax::ast::{SurfaceNodeKind as K, SurfaceTokenKind};` のみ許す。他の構文 import・依存制限は維持する。承認済み事実、集合性、Core/VC、Task277B の実績は生成しない。
テストは実ソースの抽象・具体型判断、両呼出し、改名、別由来・重複・回復済み所有者、仮引数・本体・定義域の変異、省略と明示引数の区別を対象とする。

同じ操作は、先行する必須 builtin-set field 一つの bare structure、その実際の構造を上界とする型仮引数、selector を本体とする set 結果の関手も受理する。既存の定義専用 structure checker が構築子・member・必須 field の witness を認証し、ソース仮引数の同一性と global symbol を区別する。
実際の T トークンは schema 構造 object の definition-parameter binding を与える。T.carrier は実際の member を参照し、宣言どおり set 型でなければならない。x:T と関手 locus は symbolic element-type identity のままで構造自体へ正規化せず、架空の SymbolId(T)、生成 object 同一性、集合性の事実を作らない。
定理・証明の両呼出しを認証した後でのみ、対応する builtin 実引数が実際の構造上界を持たない場合に templates.argument.bound_violation を返す。宣言のみの正しい本体は架空のインスタンス化なしに成功する。その他の実引数・view・継承・属性 profile は上界違反ではなく未対応とし、証明・coherence 承認・Task277B の実績を与えない。

## Source functor property typing

`TermFormulaChecker::check_source_functor_property(&SurfaceResolvedArena, &SymbolEnv, &TypedArena)` は既存 `(BindingEnv, TermFormulaInferenceOutput, InitialObligationTable)` を `Result<_, String>` で返す。完全な source/env/neutral-typed 対応、builtin-set 二項関手、順序付き束縛 loci、operator 宣言、実際の2要素集合列挙本体、宣言された set 返却型、commutativity 所有者と justification を認証する。全本体 occurrence と実 binding を検査し、arity だけで成功させない。
唯一の初期 obligation は Pending FunctorPropertyCorrectness とし、既存 goal/provenance key で実関手・property・順序付き loci に結び付ける。checker-local request は canonical formula や証明ではなく、非対称でも well-typed な本体には未証明 obligation が残る。汎用 TypedAst installation は所有 source path のない同 kind を拒否し、受理・rewrite rule・Core/VC handoff・Task260 profile 拡張を与えない。

## Ordinary predicate application checking

`check_source_distinct_loci_overloads` の single-candidate profile は必須 builtin-set field を持つ bare local structure 上の binary predicate も検査する。順序付き loci、実際の束縛、selector 等式の本体、segment 極性と両 call を認証し、predicate candidate に項の結果型を付けない。
認証済み引数位置での実際の Known set→structure viability rejection だけを `predicates.application.argument_type_mismatch` に写像する。汎用 MissingEvidence/NoMatch や無関係な診断では不足する。証明・展開・承認を与えず、C13/C3 profile と atomic-formula transport の境界を維持する。

`TermFormulaChecker::check_source_predicate_statements(&SurfaceResolvedArena, &SymbolEnv, &TypedArena)` は local な binary builtin-set predicate と theorem header・proof-local の両 call を認証し、既存の `(BindingEnv, TermFormulaInferenceOutput, TypedAst)` を返す。
source/environment を再照合し、実 declaration・順序付き loci・等式または否定等式の本体・別個の量化/proof binding を検査する。既存 inference で実引数型と期待型が Known で同じ正規化済み identity を持つことを確定し、open predicate candidate を完全な検査結果とは扱わない。
返却 AST は両call contextの有限local binary chainを既存primary/atomic handoffへ組み込む。実operandは一度だけ保持し、隣接segmentは実boundary edgeを共有し、各segmentは実predicate identityとpositive/`does not`/`do not` polarity siteを保つ。共有operandの両formal位置を実際のwritten formal typeで認証する。本体の否定でcallの否定を相殺せず、header/proofの一致やtheoremの真偽は検証しない。
この直接操作だけが限定 statement-check 結果を与え、transport request は未解決データのままである。unfolding・fact・証明受理・Task274・Core/VC・新たな source-family install authority は与えない。

## Source functor synonym typing

`check_source_functor_synonym_types(&SurfaceResolvedArena, &SymbolEnv, &TypedArena, RelationKind)` は既存 `(TypeNormalizationOutput, OverloadCollectionOutput, CandidateViabilityOutput)` を `Result<_, String>` で返す。builtin-set 2 loci の引数を返す関手、実際の synonym-target relation と locus 全単射を認証し、定理と証明内の両 call・引数・返却型・等式オペランド型を検査する。
collection の arguments は元 constructor 順の実 occurrence site とし、ソースの綴りと束縛同一性を維持する。全 actual viability 判定の成功後だけ出力を返す。展開・定理/coherence 証明・登録承認・一般 overload 選択を与えず、C3/C13 profile と source-application transport は変更しない。

明示的 Synonym profile は上記 functor 動作を維持する。Antonym は builtin-set 二項述語の実否定等式本体と2つの正の predicate segment を認証し、candidate は result=None と元 root 順の実引数を保持する。既存 RelationMetadata(Antonym, target) で本体の否定と別に反転を保持し、逆 fact や canonical formula を創作しない。他 relation kind と符号付き・連鎖 segment は拒否する。

## Distinct-loci overload source checking

`check_source_distinct_loci_overloads(&SurfaceResolvedArena, &SymbolEnv, &TypedArena, single_structure_candidate: bool, registrations: Option<&RegistrationDatabase>)` は既存の `(TypeNormalizationOutput, OverloadCollectionOutput, TemplateExpansionOutput, CandidateViabilityOutput, SpecificityGraphOutput, OverloadSelectionOutput, Option<(ExistentialGateOutput, CoercionCheckingOutput)>)` を `Result<_, String>` として返す。ソース・環境・typed arena の完全な対応を認証し、通常の仮引数と定理・証明の束縛を解決し、set の恒等定義と構造体 selector の定義を検査し、全シグネチャと実引数型を同じ表で正規化する。定義だけを構造体 checker に渡して実際のメンバー同一性を認証する。source intake が必須フィールドの builtin set 型を確認して §17.3.4 の constructor-witness 規則を適用する。変数シンボルや承認済み登録を捏造しない。
strict profile ではソースの両呼出しで可視な両 ordinary root を収集し、既存 overload 段階を変更せず消費する。実引数型で適合性を判断し、選択された宣言から結果型を導く。定理の期待型や引用は root を選択しない。未対応 profile、属性付き実引数、template、再定義、曖昧性入力を拒否し、証明・登録承認・view・Core/VC の実績を与えない。明示ペイロード境界と構文 import 制限を維持する。テストは全既存出力、両 root と呼出し、構造体引数による別 root 選択、改名、所有者・束縛・メンバー・型・順序の変異、完全な由来を検査する。

C13 正常系は `(false, None)` で従来の2 root と正常 selection を要求する。C3 は `true` で通常の structure-selector
functor 1個と theorem/proof-local の両 call だけを検査し、citation を要求しない。宣言・member・binder・型の
認証と builtin-field constructor の存在性を維持し、既存出力 table の真の `NoMatch` を許す。
Known builtin set actual と実際に認証された structure parameter の viability rejection だけを
`types.application.argument_type_mismatch` に写像できる。汎用 `MissingEvidence`、空 graph、無関係な診断では不足する。
正常 control を含め全 call を照合し、拒否 call に selected root/exposed result を創作しない。
両 profile とも属性付き・継承・import target、synthetic accepted fact、証明の受理は対象外とする。

### Attributed-set overload consumer

実装した `(false, Some(registrations))` profile は [registration intake](./registration_resolution.md#three-registration-source-proof-extension) が認証する同じ属性2件・登録3件の source を受理する。他 profile は `None` を渡し、従来の動作を維持する。
呼出側は同一の不変 source・typed arena・environment に対し [fresh proof facade](../../mizar-proof/ja/status.md#three-registration-source-proof-extension) を直前に実行する。database と source の照合は構造検証であり、証明の認証や譲渡可能な receipt ではない。
実際の ordinary 宣言2件、別々の仮引数・header・proof 束縛、全 term/type owner と登録完了後の使用順序を認証する。全 signature と actual を同じ表で正規化し、属性の同一性と引数を spelling・source range とは独立に比較する。
各属性付き binder の完全な pattern を同一 source の実登録で gate 検査する。対象は両 functor 仮引数と theorem/proof-local binder であり、bare-set witness や singleton 登録の併合では conjunction binder を認めない。
両 identity 本体から bare-set return への関係と、各 call から各 parameter への関係を実際の共通 radix・正規化引数・属性包含で検査する。source から導いた成功関係だけを既存 widening/coercion checker に渡し、汎用 BuiltinRadix 指定だけを互換性の根拠にしない。実 site、source/target 型、利用可能 coercion と Known support fact を保ち、pending・degraded・assumed evidence を使わない。
この profile は conditional registration を持たず、宣言属性集合がその closure となる。実集合から parameter 比較を導き、既存 collection・expansion・viability・specificity・selection の明示ペイロード境界を維持する。比較の欠落は blocked であり incomparable ではない。
変更しない ambiguity source は両 call で適合する別々の root、その実際の比較不能性と `Ambiguous` を返す。singleton actual の control は実際の拒否と一意選択を返す。期待結果型・同じ本体や return・名称・ソース順序で同率を解消せず、曖昧 call に選択結果を作らない。
追加出力はこの profile で `Some((ExistentialGateOutput, CoercionCheckingOutput))`、他では `None` とし、coercion/type 参照は返却 normalization と同じ表に属する。theorem/coherence 受理、汎用 closure/import、C3 widening、Step6/MVM は対象外。

## Static source algorithm checking

`check_source_algorithm_types` は限定的な block/引数数の検査より先に、
型付き・回復なし・実セミコロン終端の本体なし宣言直下の
`AlgorithmDecreasingClause` を、その節の byte range を含む内部理由
`algorithms.external_decreasing:<start>..<end>` で拒否する
（§20.1.1、#252 R2 / #245 D3）。source/typed 対応と回復による拒否が先行する。
本体内や別宣言の節を他の宣言に帰属させない。型・引数数の受理、公開診断、
Native Binding、証明権限は変更しない。

構造的 range/collection profile は最上位 loop 一つと後続 return、変数オペランド、等式 invariant/assert を認める。bound/domain/step は外側 context、暗黙 immutable binder とその参照は独立 loop context/scope を使い、記述された型 guard はない。object は普遍的最上位型のみで、Nat/正 step・有限/set/sequence・停止の事実を与えない。binder escape/mutation、processed、入れ子、宣言は拒否し、Core は計算上の権限なしに shell を保持する。

### Selected direct-call dependencies
`check_source_algorithm_call_targets(source, symbols, typed)` は中立ソース射影の完全な対応を認証し、通常 definiens の参照、algorithm 本体の application、元 synonym 宣言の map を別々に返す。`SymbolRef` は実際の使用位置または宣言の range を保持する。
多引数 object Algorithm 呼出しでは、元の引数経路と個数を照合してから呼出し側の仮引数を選択する。同じ変数の各読出し位置を区別し、依存先の選択だけを行う。[Ground profile](#typed-ground-invocations) は明示的な単純 object 署名の algorithm に、順序付き数詞実引数の選択を追加する。
名前・scope・宣言同一性・依存および group graph は Resolver が所有する。private `source_overload` 処理は既存の normalization、collection、expansion、viability、specificity、selection 段階で検査済み選択を行う。候補一つでも実引数の型 evidence を必要とする。
初期 profile は builtin set/object signature と definition parameter の実引数を持つ同一 module の単項直接呼出しであり、locus の全単射を検査した直接 synonym chain を含む。overload、local binder、reserve/import-alias lookup、template、属性型、変換、修飾・import callee は未選択のままとし、不正な source/environment/typed 対応は原子的に拒否する。
test consumer は参照・application の各 map と元 target link を既存 Resolver の依存・再帰 group API に渡す。本体の選択が不足すれば group は未確定のままである。map が示すのは依存同一性だけであり、以下の algorithm 型 seal、一般的な呼出し lower、証明・停止性・昇格・循環の受理とは独立する。

`check_source_algorithm_types(&SurfaceResolvedArena, &TypedArena, &SymbolEnv)` はソース・環境・中立 typed 表と algorithm 所有者の完全な対応を認証し、借用型の opaque `SourceAlgorithmCheck` を返す。単項 set 宣言では結果型も set とし、一つの変数を直接返す本体に限る。既存 BindingEnv と項・式推論で仮引数、順序付き初期化 var/const/ghost-var、宣言・使用同一性、推論型と期待 return 型を保持する。平坦な契約 profile は直接変数への代入、等式または prefix not 一つで否定した等式 assert、末尾 return も受理し、代入先には値を読み出さず実際の BindingId を渡す。result は任意の等式 ensures だけに可視とし、宣言順序で shadowing・前方参照を判定し、assert と ensures の所有者を区別してどちらも仮定しない。prefix 否定は assert・限定 if 条件・限定 while guard に対応し、実 node・等式の子・個別に検査した項出現を保持する。否定した ensures/requires や式の置換による近道は認めない。封印は不変の typed・binding・inference・owner データだけを公開し、生の resolver 権限を渡さない。field 代入先、対応 loop invariant 以外の注釈、justification、他の契約、記載された有界 shell 以外の制御、入れ子 snapshot、呼出し、引数なし object の数値 `0` 以外のリテラルは未対応とする。別の空 interface profile は、仮引数なし・bare return の先行 void algorithm と後続 claim target を実 local algorithm symbol により認証し、空 binding/inference table はその algorithm のみを表す。入れ子 theorem は `check_theorem_skeletons` が所有し、証明・全域性・登録承認を与えない。

A-BOOL の `check_source_boolean_algorithm_types` は実 library Mode symbol/environment を渡して同じ checker を使う。`TypeHeadRef::Mode`、完全な source/typed 対応、明示 base.boolean import、不変 input/result と false/true の出現を保持する。private 推論経路は引数・属性のない指定された厳密な nominal Mode だけを保持し、通常の正規化は変更しない。各末尾分岐に完全な値 return または明示 fail を要求し、実行 choice を拒否する。これは仮の型検査であり、foundation と E2/E4 の承認は選択 library を認証する VC consumer が担う。 terminating Boolean Algorithm では、省略可能なラベルとコロンを実際の公開名と区別して検査する。

後続の公開定理では Boolean リテラルの等式、先行する局所定理の引用、同じ解決済み Algorithm の順序付き適用を保持する。各計算は呼出しの後に独自の evidence、timeout、nest を持つ。不正、重複、廃止済み、順序違反の指定は拒否する。この検査で事実は承認しない。


object profile の有界 if 分岐では、既存の束縛推論を用いて入れ子 return・fail・if 文と等式条件を認証する。失敗は `fail("literal");` の形で nonterminating object algorithm の runtime に限り、分岐内の宣言・snapshot は拒否する。

### Algorithm ordinary occurrence intake
既存symbol/source/neutral認証後、object結果branchは[Resolver通常occurrence](../../mizar-resolve/ja/names.md#algorithm-ordinary-variable-occurrences)を取り込む。元binder node/range/kind/scopeで各宣言を従来の挿入位置のChecker BindingIdへ対応させ、生成resultは分離する。全参照の網羅とrole/identity検査によりResolver targetを通常useに使用し、BindingEnv名lookupへのfallbackやid/ordinal castは行わない。
局所 object profile はまとめた let と個別の let を受け取り、未使用入力を含む全宣言を header 順に一回ずつ選択する。各 header 出現は固有の推論行と解決済み BindingId を持ち、宣言は各自の type site と宣言順 ID を保持する。結果の宣言型は入力とは独立に検査する。let のない明示空 header では、既存 numeral/object 推論により閉じた数値 `0` だけを追加の object 項として認める。snapshot は BindingEnv の可視性で選択し、初期 capture は header 順とする。set・Boolean・runtime choice は単項制限を保持し、object の requires と依存型は拒否し、複数の通常 ensures は本体が単一の if の場合に限る。厳密な ensures 特殊 result だけ独立した生成 binding を使う。既存の引数なし void/claim branch は変更しない。scope失敗はalgorithms.unsupported_source_typesへ変換し、先行SymbolEnv errorを優先する。既存API基礎テストと実sourceの下位表で初期化shadowing、全参照role、result scope、出力同一性を検証する。

Boolean profile を複数の requires/ensures、否定等式、初期化済みの最上位の通常・ghost var/const、入れ子分岐内の代入、文字列リテラル付き fail へ拡張する。unsafe ensures は型検査のみ、unsafe terminating の `declared_terminating()` は false であり、証明権限を与えない。未選択分岐を含む全経路の形を検査する。入力と const は不変とする。ghost var への代入は通常の構文を使い、代入の ghost 接頭辞、実行 choice、末尾の不完全分岐を拒否する。任意の先行 local automatic structure は Boolean の保存 field をちょうど二つ持つ。実際の constructor と所有 selector を source symbol environment で認証し、`field_index(site)` が FieldArgument・field Lvalue・SelectorAccess の宣言順を示す。selector 読書きは root Binding 参照を保持し、constructor 引数と保存した scalar 読取りには通常の推論を使う。aggregate 全体のアクセスは拒否する。scalar 同時代入は相異なる非 ghost の mutable target 二つと純粋 Boolean 変数の通常の Kuratowski 集合列挙だけを許し、三つの参照すべてと反復成分の binding 同一性を検査する。成分 lowering、読取りの固定、証明義務は Core が担う。

`check_importing_boolean_algorithm_types` は固定した入口と元の Algorithm 記号を使う。本体の通常項と ghost 項の単項呼出しごとに固有の `AlgorithmApplication` 箇所と明示 Boolean 引数を保持する。VC は同じ Base Mode で独立に検査した現行の本体と各参照を照合する。局所入口は追加 import を拒否する。型検査から数学的適用や証明は導かない。

付随 Boolean recipe は通常の timeout・nest・evidence option 型検査を共有し、root の順序、節の同一性、明示 run mode を保持する。run 省略、unsafe mandatory、不正 option を拒否する。契約の連言・否定・括弧は式全体を保持する。bare / option のみの通常参照は site・timeout_ms・nest・evidence を持つ `BooleanTheorem.primitives: Vec<BooleanOptions>` となり、fact を与えない。

## Source attributed argument widening

`check_source_attribute_widening_types(&SurfaceResolvedArena, &TypedArena, &SymbolEnv, &RegistrationDatabase)` は既存 `(ExistentialGateOutput, CoercionCheckingOutput, OverloadCollectionOutput, CandidateViabilityOutput)` を `Result<_, String>` で返し、新 payload・proof receipt は追加しない。
根拠は Chapters 3 §§3.5/3.7、6 §§6.1–2/6.8、17 §§17.1/17.3.4。local attribute/registration/functor/theorem 全体、中立 node・range・recovery、実 identity body/result/coherence wrapper と citation を認証する。同名の四宣言は resolver の異なる binding identity で解決する。
database は確立済み typing premise であり、自身の kernel authenticity を証明しない。runner は同じ不変 source/nodes/symbols で [proof status](../../mizar-proof/ja/status.md#source-existential-registration-proof) を fresh 実行した直後に本 API を呼ぶ。外部・再利用・捏造 database を経路の権威にせず、構造的に foreign/pending/mismatched な入力も拒否する。
実際の quantifier/proof-let 両 attributed type site で attribute SymbolId と builtin-set の全 pattern を導き、登録 block 完了後の一致する activated entry を要求する。両 gate はその entry を伴う Satisfied とし、bare-set base evidence で代用せず、定理と証明内の context/binding を分離する。
実 `wbox X` 二呼出し、各一 local candidate、bare-set locus/result、等式 RHS を認証する。実 singleton-attribute set から属性だけを除き radix/arguments を保つことを検査してから既存 coercion checker の Known builtin support と義務・診断なし Candidate coercion を作る。Candidate は受理済み証明ではない。
両 call の support は `ArgumentViabilityEvidence::FactWidening` とし non-Exact view を維持する。actual/target/candidate ID は同じ coercion 出力の正規化表を使い、別 inference 表とは認証済み構造/site で比較する。既存 expansion/viability と通常の項・式推論で両 call/result/equality operand を検査し、等式や coherence を証明しない。
全出力・両 gate/call・改名・独立 binder/type/callee 変異、source/recovery/owner、欠落/pending/異 pattern 登録、順序、欠落/degraded/異型 support を検査する。positive は必ず fresh proof status を経由し既存 kernel/policy 拒否を保つ。余分な call/宣言/候補/変換は拒否し、C13・negative C3・general Task274/import・cluster/reduction・最終 overload selection・定理受理は対象外とする。

## Source dependent functor return typing

`TermFormulaChecker::check_source_dependent_functor_types(&SurfaceResolvedArena, &SymbolEnv, &TypedArena)` は既存 `(BindingEnv, TermFormulaInferenceOutput, InitialObligationTable)` を `Result<_, String>` で返す。
順序付き2 definition block の完全な source/environment/neutral-typed 対応を認証する。
builtin-set 単項 mode の定数 plain-set RHS に続き、単項 `means` functor が自身の formal を mode に適用した返却型を持つ。
同名でも定義ごとの context を分離し、実 declaration identity を維持する。
mode/formal、functor/formal、返却型引数、全 body occurrence を個別解決し、
mode-formal BindingId → functor-actual BindingId の順序付き代入を検査してから formal を含まない RHS を具体化する。
実引数は Variable TermInput とし、Known 型が mode-formal guard を満たすことを明示検査する。
項引数を TypeExpressionInput.args や架空 SymbolId に変換しない。具体化した完全 RHS は builtin set に正規化し、
既存 builtin 規則だけで宣言の inhabitation を検査する。
実 `it` は認証済の現在返却型を持つ TermKind::It とし、合成 binder を作らず、
別 occurrence の `it = it` も含めて実等式の順序付き両辺を既存 inference で検査する。
実 clause に対応する FunctorExistence/FunctorUniqueness request 2件を Pending として返す。
既存 goal/provenance key は functor、guard 付き formal、返却型適用・代入、body owner を保持する。
空 assumptions は承認済事実を公開しない。canonical goal、証明、Task260 installation、Task274 acceptance、
call-site result、rewrite、Core/VC、Step6/MVM の動作は追加しない。
属性付き・非定数 RHS、複数 parameter、一般の依存代入は未対応のままとする。

## Flat snapshot capture

実装済みの平坦 snapshot 拡張は `snapshot name;` と algorithm 内の名前の一意性を認証する。ソース順序と BindingEnv lookup で ghost・仮引数の shadowing を含む可視宣言を求め、result・後続宣言を除く。
`SourceAlgorithmCheck::snapshots()` は既存 seal 内の非公開 `BTreeMap<TypedNodeId, (String, Vec<BindingId>)>` を借用する。捕捉順序は実宣言同一性を保持し、推定値や受理済み事実を作らず、Core は既存変数対応で変換する。
不正所有者・重複名・回復 node・未対応の入れ子 snapshot を拒否し、ghost から runtime への流出制限を保つ。

## Source phrase predicate theorem checking

限定 phrase 経路は `check_source_predicate_statements` を再利用し、実際の二つの set 引数を持つ等式定義と二箇所の正の自己適用を検査する。
`SourceVariableSemanticsChecker::check_theorem_skeletons` は借用した中立ソースと resolver 環境から同じ producer を再実行し、TypedAst 全体の一致を確認して封印する。receipt フィールドやシグネチャは追加しない。
その厳密な再実行の場合に限り producer 所有の predicate/formula/head/segment 種別写像を認め、全ノード、辺、anchor、recovery、token 検査を維持する。
定義の二仮引数、量化変数、証明局所変数を四つの別 binding とし、定理 scope と producer binding は数値 index の一致でなく実際の出現と宣言の同一性で対応させる。
一つの完了済み predicate 定義、set 上の全称定理、局所 set binder と引用のない正の終端呼出しだけを扱い、property、他の本体や guard、引用、algorithm wrapper は除外する。
[Core consumer](../../mizar-core/ja/elaborator.md#source-phrase-predicate-theorem) が guard 付き定義と open obligation を所有し、この seal は証明や大域的な accepted-definition 効果を与えない。

**限定 symbolic 拡張。** 既存 predicate producer と theorem seal replay を拡張し、set 二引数 predicate の本体として object 量化一つと membership 前件・後件を扱う。実 symbolic head、入れ子束縛子と formal 参照、quantifier/st/holds 構造、object/set オペランド推論、二つの正の自己適用を認証する。入れ子文脈は両 definition formal を継承し、theorem・proof 束縛子は独立とする。宣言・出現対応から body binding を導出し、引数順や同じ数値 ID で代用しない。追加量化・結合子・property・citation・外部参照は未対応とし、seal field や公開 API は増やさない。

## 限定 while 検査

`check_source_algorithm_types` は初期化済み実行時ローカル一つ、while 一つ、等式 invariant 一つ、否定等式 guard、ローカル代入一つ、最後の return を扱う。注釈・本体の所有者、入れ子文の完全な対応、出現スコープと BindingId を認証し、result は ensures 内に限る。既存推論でオペランドと代入型を検査する。入れ子は不変 typed node に保持し seal のフィールドを増やさない。入れ子ループ、追加注釈、decreasing、break/continue、ghost オペランド、追加本体文は拒否する。

## 限定 means-prefix functor theorem 検査

既存 source-statement producer と theorem replay を、set 一引数 functor の `means it = X`、空の existence/uniqueness 節、量化・証明局所 prefix 適用へ拡張する。実 symbol、宣言・出現同一性、`it` role、戻り型、節所有者、適用の引数・結果型を認証し、Core obligation lowering に渡す sealed source tree 内に二つの未証明 correctness 節を保持する。primary/application/equality graph と順序付き節所有者を replay し、raw typed obligation table は空に保ち、public constructor の guard を変更しない。型検査と未解決 goal のみを与え、節を証明受理せず、定義等式を定理の前提にしない。

## 限定された実行位置の set choice

object を返す return のみの algorithm では、等式 ensures と `return the set` を扱う。実際の ChoiceExpression、bare builtin target、return 文の所有、source/environment/typed の完全な対応を認証する。既存 Choice typing と builtin-set existential gate で inhabited set の許可を確認し、実際の set から object への返却互換性を検査する。既存 seal に choice 出現を保持し、仮引数参照・registration・stable-choice origin を捏造しない。他の choice target、実行位置、追加契約・文はこの profile の範囲外とする。

## 限定 equals-infix functor theorem 検査

既存 statement producer と theorem replay を、新規の二引数 set functor、仮引数参照の equals RHS、空の coherence 節一つ、実 left 結合・優先度80の infix 宣言、二つの二項適用へ拡張する。宣言・出現対応、引数順序、結果型、演算子の綴り・token、既存 infix 結合情報と left 宣言の一致、独立した仮引数・定理・局所の六束縛を認証する。term/application/equality graph 全体と節所有者を replay する。既存 seal で節を Core へ運び、registration/narrowing 義務への誤分類や public initial-obligation kind の追加をしない。RHS の静的型検査は coherence 証明・定義等式の前提・定義受理を与えない。

## Narrower-loci predicate declaration checking

限定 source producer は [proof status](../../mizar-proof/ja/status.md#source-existential-registration-proof) の同一呼出し由来 registration database を受け、source-local full pattern を認証し、両 grouped formal が共有する実際の属性付き type site に既存 inhabitation gate を適用する。既存 radix/属性 closure 関係で元と限定後の順序付き signature を正規化し、両 loci が広がらず少なくとも一つが真に狭い場合だけ、同一 predicate head/arity の可視な先行 ordinary root 一つを推論する。独立の宣言 binding で実際の両等式本体を型検査し、限定 guard 下の同値性について root・新宣言・完全な coherence 節に結ぶ Pending PredicateRedefinitionCoherence request 一つを保持する。記述された `thus thesis` は受理を与えず、use-site refinement・定義公理・theorem/Core/VC credit・汎用 Task274 import は行わない。

## Original-source theorem equality producer

`TermFormulaChecker::check_source_theorem_equalities(&SurfaceResolvedArena, &SymbolEnv, &ResolvedVariableScope) -> Result<(BindingEnv, TermFormulaInferenceOutput, TypedAst), String>` は、import のない通常状態の proof 付き theorem/lemma（既定公開の直接項目または正確な public/private wrapper）、裸の Set/Object 全称変数、証明内の明示 Set/Object let、変数等式、既存の先行モジュール内引用について、ソース抽出と実際の型推論を所有する。独立した完全ソース範囲として、トップレベルの単一識別子・裸の set 予約一つに続く、既定公開・無修飾で、その予約変数の直接等式を持ち justification を省略した theorem 一つを認める。限定された型生成であり、暗黙の全称閉包、定理受理、意味フェーズ全体の完了ではない。
抽出前に既存 validate_source_proof_occurrences で中立ソース全体、拡張前の宣言収集環境、順序付き束縛・参照全行を認証する。元環境のエラーを先に、その内部 occurrence-mismatch String をそのまま返し、拡張済み resolver 候補環境で代用しない。Syntax 再構築と出現再解決は Resolver の非公開処理に残し、このメソッドは元の中立 arena だけを使い、正確な Universal 種別と grouped/nested 束縛構文を保持する。未使用束縛を含む全宣言・参照を元サイトと記載された裸の Set/Object 型に照合する。既存 occurrence_binding_env の射影を使い、primary 行 ID とソース束縛 ID は実際のサイトと生成順序で対応させる。
入力全体を調べ、未対応または回復済みのバッチは内部 String エラーで全体を拒否する。実際の Root → CompilationUnit → 空でない ItemList の連鎖を要求し、token や式を根とする arena は拒否する。VisibilityMarker は public/private token 一つ、VisibleItem は marker と theorem/lemma 一つとし、両 wrapper node を保持する。予約変数の独立範囲以外は元の全称・proof 文法を保ち、正確な裸の `open`/`assumed`/`draft theorem` header を実際の binder/equality 型付けで扱い、modifier token と独立した Draft origin を保持する。これらの header は proof/justification を持たず、Core/VC/Kernel の受理を与えない。import、justification 付きの modified status または conditional、定義、その他の reserve 形、属性、数値/computation、membership、一般の項適用・結合式、入力の部分抽出は扱わない。既存の広い経路とエラー、公開診断、証明骨格の受理条件は変更しない。
全中立ノードから TypedArena を作り、根、子と順序、アンカー、回復状態、resolver リンクを保持する。実際の変数参照と等式だけに既存の source-term/atomic タグを付ける。既存 SourcePrimaryTermProducer::build_from_occurrences と SourceAtomicFormulaProducer を使い、実際の束縛・オペランドから TermFormulaChecker::infer を実行する。builtin Set/Object 項と等式の推論は完全かつ非保留で成功し、診断や候補・事実・義務を捏造せず、完全な推論結果を返す組に保持する。 Inferred でない項や保留項、Checked でない式や保留式は拒否し、対象サイトを全て保持する。
既存 TypedAst の構築・インストールで不変なソース/primary/atomic 輸送を返す。空の輸送表は別途返す推論型や TypedAst フェーズ全体の完了を表さない。新しい結果型、フィールド、helper、adapter、依存、並行する項/式表現を追加しない。既存生成器、定理 seal、Core/VC/証明方針、プロファイルとガードを保持する。

予約変数の範囲は連結したソース・識別子・宣言・参照を全数照合し、実 Reserve binder 一つを segment の直接識別子と記載された裸の set 型へ、実際の異なる二参照をその winner へ結ぶ。実サイトと native 参照順序を使い、暗黙の全称閉包 node や後段の意味 receipt は作らない。既存 typed-table / expression-metadata wrapper は実際の下位型・link と二項/一式の record を引き継ぐ。共通 lexical binding 射影は base 認証・推論の直後に Reserve を `theorems.equality.unsupported_source_types` で拒否し、上位 context/type/declaration/metadata 境界を維持する。[元 Proof 入力](../../mizar-proof/ja/status.md#original-source-witness-draft-acquisition)も別途拒否を維持する。元 environment/occurrence error はこれらの拒否より先に保つ。

### Producer tests and consumers
同じ既存 term_proof_tests leaf に予約変数の型・metadata と拒否境界の test を追加し、local import を使って新 helper は作らない。未変更の予約変数等式 fixture と、任意の変数・定理名および layout/comment variant を使う。実際の解析/Frontend、元の宣言収集と resolver 出現/ラベル生成器で正例を作り、変更しない [lemma 引用ソース](../../../../tests/miz/pass/theorems/pass_proof_verification_lemma_reference_001.miz)、名前変更、利用可能な実際の Disk/OpenBuffer 捕捉を使う。
元ノード全体の構造・範囲・リンク、宣言と使用の順序、primary/atomic ペイロード全体、実際に推論された set 型と等式オペランドを独立に確認する。全称・証明内・予約変数の束縛は実際の出現で区別する。適用可能な既存 harness の生成物とも比較し、任意の resolver リンクの有無をソース同一性の代用にしない。再実行と入力全体の不変性を確認する。元の範囲では異なる変数間の型が正しい等式も扱い、真理や受理を導かない。
元の全称/proof 範囲では、その輸送と実際のラベル/スコープから既存 check_theorem_skeletons を構成し、その実際の seal を既存 Core lowering と VC 生成へ渡す。保留義務、正規化された目標/文脈/引用、元ソースの所有を既存の実生成経路と比較する。テスト製 TypedAst/VC や受理結果で代用しない。不正な根、未対応/回復/別ソース・環境・スコープ、宣言型/オペランドの改変、実際の justification 付き modified/import/数値入力は所有段階で拒否し、既存 fixture 意図・状態ガード・全旧テストを保持する。
完全な resolver/checker/VC service 登録、Complete、公開 artifact、証明/witness token、受理、完全 footprint、cache Hit を意味しない。上位 coverage/owner/deferral は変更しない。既存の機械的ソース目録は整形後の type_checker.rs の実際の行数セルだけ更新し、境界と公開項目の判断は変更しない。

## Original-source theorem typed inference
`TermFormulaChecker::check_source_theorem_equalities_with_typed_tables` は[元の等式推論](#original-source-theorem-equality-producer)と同じ SurfaceResolvedArena・SymbolEnv・ResolvedVariableScope の借用を受け、既存の所有済み `(BindingEnv, TermFormulaInferenceOutput, TypedAst)` または String を返す。最初に未変更の元メソッドを一度だけ呼び、エラーをそのまま伝える。呼出側の inference・表・status は受けない。normalized types と元の type-entry owner/id を含む bindings/inference 全体を保つ。
所有済み TypedAst だけを同じ実推論の type_entries・facts・diagnostics で再構築し、元 source identity/root、全 node kind/anchor/resolved link/child/order/recovery、context・coercion・initial obligation・source context/type/attribute を保つ。実 primary/atomic handoff 全体を既存の検証付き constructor/installer で保持し、別の source handoff・表・意味 profile は作らない。
実 Inferred term ごとに元 typed site を保ち、その source node を既存 term.type_entry へ link して当該 node だけ Successful にする。参照先の Known result entry は元から当該 term の実 Node site に属する。owner/id と、別に存在する記述型 Role entry 全体を保つ。TypeEntryId と NormalizedTypeId を混同せず、owner の変更や代用 entry の捏造をしない。実 Checked formula の node は型を捏造せず Successful にする。他の typing/link は不変。BindingContextId を存在しない LocalTypeContextId に変換せず、context/thesis/coercion/fact や構造・宣言 node の検査済み状態を仮定しない。内部 node/type 対応欠落は元呼出し後の内部 String で拒否する。
返す別の inference が normalized-type/checked-term/formula 表を所有し続ける。TypedAst link は完全な型フェーズや全式 census/renderer を意味しない。元の source-only API と既存 Proof 消費者は不変。異なる変数の実型付けは等式の真理や Accepted/Complete/Hit/公開を与えない。
### Typed inference tests
既存 term_proof_tests に source_theorem_typed_inference_retains_real_site_types_and_consumers と source_theorem_typed_inference_preserves_upstream_errors だけを追記する。各新成功の前に元 collector/occurrence から未変更の推論を独立取得し、bindings/inference 全体・実 installed 表と source handoff・全元 node・正確な term-site/type-id/owner 関係を比較する。normalized builtin-set 型を実表から確認し、grouped/nested/unused binder、proof-local rename、型付け可能な異なる変数の等式、反復・入力不変性、native Disk/OpenBuffer と未変更 lemma-reference fixture を保つ。
新しい実 TypedAst を元 label/scope とともに未変更の theorem seal・Core lower・VC generate へ通し、元/new の生成物全体と実 pending/Open obligation・goal・context を比較する。正例に架空 TypedAst/VC/token/Accepted は使わない。unsupported/recovered/foreign source/env/scope と複合優先順では、同じ入力の元 producer error を先に得て新 error と比較する。下位 parser/type 行列を複製せず、既存 fixture/test 意図を弱めない。private な対応破損 guard が構成不能なら静的 review とする。

## Original-source theorem expression metadata
`TermFormulaChecker::check_source_theorem_equalities_with_expression_metadata` は[型表結合](#original-source-theorem-typed-inference)と同じ SurfaceResolvedArena・SymbolEnv・ResolvedVariableScope の借用を受け、既存の所有済み `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` または String を返す。最初にそのメソッドを一度だけ呼び、エラーと元の三出力全体を保持する。呼出側の inference・TypedAst・式行・status は受けない。
同じ呼出しで検査した実 primary 変数参照と atomic 等式 site だけを出力する。各 handoff の検証済み source ordinal から既存 ExprId 文字列 `source.theorem.term.{source_ordinal}`・`source.theorem.formula.{source_ordinal}` を割り当て、term、formula の順でそれぞれ元 ordinal 順に並べる。ID は当該ファイル版内で一意・決定的な不透明値とし、capture SourceId や dense type/metadata ID に依存させない。版を越える同一性や再利用権限は与えない。
既存 ExpressionMetadataInput は実 handoff の TypedSiteRef をそのまま持ち、local_context は None、cluster-fact 参照は空とする。binding context/type fact を別 ID 名前空間へ変換せず、fact や global cluster closure を捏造しない。補助的な記述型 Role 行を別の式 site にしない。元 Node/Role 型行・normalized type・source handoff・全 node field を保持し、内部 handoff 欠落は元呼出し後の内部 String で拒否する。
この source producer は[既存 assembly 入力](resolved_typed_ast.md#データ形状)を供給する。assembler は引き続き caller row を検証し、構文走査をしない。他の AST 式種別・surface/type/symbol 表示・位置ごとの thesis・全式 census・完全 phase・artifact/受理/currentness/reuse は保留する。等式の結果型を捏造せず、異なる変数の型付けから等式の真理を導かない。
### Expression metadata tests
term_proof_tests に source_theorem_expression_metadata_retains_genuine_sites_and_consumers と source_theorem_expression_metadata_preserves_upstream_errors だけを追記する。各成功前に実型表 producer を独立実行し、三出力全体・新行集合全体・元 node/range/ordinal/binding 対応・一意性・反復と同じテキストの native Disk/OpenBuffer 間の ExprId lookup 安定性を比較する。未変更 lemma fixture、rename、grouped/nested/unused binder、異なる変数を含め、入力全体と source identity を保持する。dense row 順を式同一性にしない。
返された実際の行と TypedAst を未変更 metadata assembler へ渡し、この変数/builtin 等式 profile で実際にゼロの overload request を既存 engine で処理する。全出力 site/range/final normalized type/context/fact 参照を実 source/inference と比較し、記述型 Role 行と等式の結果型不在を保持する。架空の正例 TypedAst・stage payload・VC・受理 token や空 request からの完全 phase credit は作らない。既存 theorem seal が通る lemma/rename は実 Core/VC 全体と pending/Open を比較し、広い型付け control の元 theorem 拒否を保つ。
unsupported/recovered/foreign source/env/scope と複合優先順は、同じ入力の既存型表メソッドのエラーを先に得て新エラーと比較し、反復・入力不変性を保つ。構成不能な内部対応欠落は静的 guard review とし、下位行列の複製や既存 fixture/expectation/source profile/証明方針の変更はしない。

## Original-source theorem binding contexts
Binder 字句投影は認証済み Resolver candidate の root/body/head 順序と入力 scope、および各 head の直近の外側 binding と最終的な物理型 node を消費する。型 site は Missing のままで、carrier や形成を認証しない。
`SourceVariableSemanticsChecker::source_pattern_binding_env` は head の解釈前に認証済みの構築位置を消費する。未確定 pattern 名を実 MatchCase 所有の Block context に投影し、構造上の branch 親と source-local identity を保持する。pattern 内の同名反復は一つの名前を共有し、captured UID や型は付けない。theorem intake は fresh head の確定前に Mathematical candidate を選び、algorithm 型検査は位置 intake を消費した後も Binder pattern と未対応 mode を拒否する。
`SourceVariableSemanticsChecker::source_theorem_binding_env` は元 SurfaceResolvedArena・SymbolEnv・ResolvedVariableScope を借用し、所有済み BindingEnv または String を返す。FunctionBinder/Comprehension 宣言がない場合は既存の等式推論呼出し・binding 行・default overlay・error 優先順を保つ。Binder receipt は先に既存の [Resolver 実二表](../../mizar-resolve/ja/symbols.md#original-source-proof-lexical-maps)で認証し、実 flat 行を型推論なしの字句 metadata に投影して全 Missing type site を保つ。FunctionBinder 経路は名前が重複しない Reserve と Quantifier/Let/FunctionBinder 宣言だけを認める。caller context/map は受けず、Resolver の宣言・型の選択を構文から再構成しない。
Comprehension metadata profileは明示型のQuantifier/LetとComprehensionGeneratorを認め、Reserve/default取得、Witness構文、FunctionBinder混在を除外する。同じ元の字句mapを型推論なしで認証し、実Comprehension scope境界を実rangeのSourceComprehension/Expressionへ対応付ける。元の宣言行とMissing type siteを保持する。先行する通常definition block一つだけは、相異なるbare Set/Object仮引数二つのgrouped Let一つと、その順序のidentifier-infix二項predicate一つ（label付き・同じ仮引数の直接Equality body）を認める。他の定義形・混合/後置blockは元collector/map認証後に拒否する。実range/scope/parentは空のSourceStatement/Declaration contextを所有する。Resolverは定義仮引数とbody参照を意図的に除外するため、このtheorem/proof receiptにdefinition parameterやdefinition-body環境は追加しない。完全なscoped Primary prefixは宣言前のgenerator mapper参照を元のResolver勝者とscopeで認証し、宣言・参照clockを保持する。Generic/flat Primaryはsource-order拒否を維持する。generator-domain、Set/Atomic/C2、型・fact・proof evidenceを与えない。
normal な module context 0 は親・lexical scope を持たない。実親と scope が異なる実 node ごとに context を作り、量化式の実 range は SourceFormula/Expression、proof block の実 range は SourceStatement/Proof の owner とする。Binder の実際の最後の TermExpression body は、実親 Binder range を持つ SourceFunctionBinder/Expression を所有する。head token と宣言の scope を同一視せず、実 head の順序・所属と body scope を認証する。他の boundary は元 admission 後に閉じて拒否する。非 root は (scope path 長, scope path) 順で、二表の実親 context と Some(実 lexical scope) を持ち、未使用 boundary も保持する。source/module/range は実 identity を保つ。
元 binding ID/順序と全 field を保ち、owner_context だけを認証済み宣言 scope に対応する実 context にする。own list は対応行だけ、visible snapshot は自分と祖先の行だけを重複なく整列し、兄弟 scope を混ぜない。元 diagnostics/type-site/status/identity/captures/recovery を保ち、既存 BindingEnv constructor で検証する。fact・型・診断・generated owner を追加しない。
Resolver の参照 ordinal と宣言 visibility ordinal は別 clock とする。lookup request は実宣言の終了位置が occurrence 開始以前の個数を使い、参照 ordinal は使わない。認証済みgenerator mapperだけは[scoped Primary](source_term.md#original-source-theorem-scoped-primary-references)が所有する非公開の可視性調整を使う。既存の non-Binder occurrence_binding_env・primary/atomic constructor・TypedAst local context・元推論/Proof/Core/VC consumer は保ち、新 env を module-context-only handoff に入れたり LocalTypeContextId に変換しない。完全 context/type phase・composite/composition admission・Artifact・受理/currentness/reuse は保留する。
### Lexical context tests
実 native Disk/OpenBuffer・未変更 lemma fixture・rename・grouped/nested/unused binder・lexical shadowing から元等式出力と元 Resolver 認証を先に得る。元出力全体/入力不変性、全 raw map と実親/boundary、全 context/parent/range/scope/own/visible 行と binding field 保持、反復、capture に依存しない局所 graph 形状を確認する。二つの ordinal clock を区別し、宣言 clock の既存 BindingEnv.lookup が実 Resolver winner を選ぶこと、兄弟/proof/thesis 分離と未使用宣言の保持を確認する。架空の正例 AST/env/map/VC/token は使わない。
fixture/rename は未変更の実 theorem/Core/VC 全体と pending/Open を比較し、広い型付け control は元 theorem 拒否を保つ。non-Binder の Resolver 専用入力は元の raw map admission と等式拒否を保ち、Binder metadata の取得後も実 lower・型付け・形成の拒否を保つ。foreign source/env/scope・recovered/unsupported・複合故障は各元 error を先に得て新 error/反復/入力不変性を比較する。構成不能な内部対応は静的 review とし、下位行列の複製や既存 fixture/expectation/証明方針/source profile の変更はしない。

## Original-source theorem local type contexts
`TermFormulaChecker::check_source_theorem_equalities_with_local_contexts` は[式 metadata](#original-source-theorem-expression-metadata)と同じ SurfaceResolvedArena/SymbolEnv/ResolvedVariableScope を借用し、同じ所有 tuple `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` または String を返す。最初に既存メソッドを一度呼び、元のエラーをそのまま伝える。呼出側の表・node・context・status は受け取らず、その後既存の[実 binding context](#original-source-theorem-binding-contexts)と[Resolver map](../../mizar-resolve/ja/symbols.md#original-source-proof-lexical-maps)を取得する。
実 BindingEnv context ごとに既存 LocalTypeContext を親から順に構築する。Module owner は実 typed root、非 root owner は実 boundary の kind/range/lexical scope と resolver link で既存 typed node に結合する。Module/Expression/Proof layer と親子関係、未使用の量化・proof boundary を保持する。BindingContextId は insert が返した実 LocalTypeContextId に対応付け、index の変換・同一視をしない。
bindings は各 context の own binding 行だけを元の順で BindingTypeRef::Site(Node(実宣言 typed node)) として記録する。既存 Resolver binding の scope/range/ordinal と実 source-to-typed link を検証し、再 lookup や宣言 node/role の新造をしない。assumption/visible-fact は空、recovery は Normal を保持し、型 guard・thesis・fact・真理を作らない。
全元 typed node の resolved link を完全な実 scope map と構築済み local context に結び links.context だけを設定する。各元 expression 行の local_context は実 typed-site node の link から設定し、ExprId/site/順序/cluster 参照を保持する。その他の node field、返却する元 BindingEnv/inference 全体、全 typed table と primary/atomic handoff を保持する。既存 TypedArena/TypedAst constructor で再構築し、同一の実 handoff を再配置する。私的な対応の欠落は upstream 呼出後の内部 String で fail closed とする。
元の返却 BindingEnv と source primary/atomic/inference context は既存の flat projection のまま。この local typed snapshot と式 link は SourceBindingContextHandoff を配置せず、既存 consumer に scoped BindingEnv を導入せず、一般の binding-to-typed handoff を認証しない。既存 source-context role/検証、全旧 producer、定理受入・証明方針を変更しない。完全な context/type phase、composite/composition、Artifact、publication/currentness/reuse、受理は保留する。
### Local type context tests
既存 term_proof_tests に source_theorem_local_type_contexts_retain_real_sites_and_consumers と source_theorem_local_type_contexts_preserve_upstream_errors の二つだけを追記する。実 native Disk/OpenBuffer、元 collector/occurrence、既存 lemma fixture、改名、grouped/nested/未使用 binder、shadowing、空 proof boundary から旧 expression-metadata baseline を先に取得する。全実 context の owner/parent/layer/own 宣言 site と全元 node の実 scope を返却 local ID に独立に結合し、完全性・source identity・空 fact・元 field/table/handoff/inference/binding の保持・式行の正確な差分・再実行/入力純粋性・capture 非依存 graph shape を検証する。数値 ID の一致を仮定しない。
既存 lemma/改名の許容入力では元と新 enriched 入力の実 theorem seal/Core/VC および pending/Open 状態を比較し、広い型入力の定理拒否を維持する。未対応・recovered・foreign・複合 fault は先に旧 expression-metadata error を得て同一性を検証する。必要な既存の広い Resolver/equality control を使い、下位 matrix の重複や架空の正 AST/context/phase/VC/token を作らない。構築不能な私的対応は静的 review とし、既存 fixture・期待値・証明方針を変えない。

## Original-source theorem scoped inference
`TermFormulaChecker::check_source_theorem_equalities_with_scoped_inference(source, symbols, scope)` は既存の borrowed SurfaceResolvedArena、SymbolEnv、ResolvedVariableScope を受け、owned `(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>)` または String を返す。最初に変更しない [local-context variant](#original-source-theorem-local-type-contexts) を一度呼び、その error をそのまま返す。caller の node/table/context は受け取らず、その後 genuine lexical BindingEnv と resolver scope maps を取得する。
original primary input の context だけを genuine use scope から導き、[authenticated scoped-primary entry](source_term.md#original-source-theorem-scoped-primary-references) を呼ぶ。他の term field と original reference/numeric-request payload 全体を保持する。既存 ID は各 table 内で用い、binding/typed-context/type-entry/normalized-type、source/typed-node の namespace 間で cast しない。
各 actual original reference と declaration から raw variable TermInput を再構成する。実 declaration の TypeExpression child を実 typed node に join し、original normalization TypeEntry の Role site `theorem.equality.use:<original term source_ordinal>` を再利用する。raw range と Set/Object の spelling/head は、その実 written declaration type と reserved keyword から得る。args/attributes は空のまま保持する。variable-use range/spelling で代用せず、per-input archive ではない canonical NormalizedType.Source から raw input を復元しない。
各実 equality formula の context を real typed resolved link を通して resolver scope map から導く。context 以外の original atomic formula field と exact edges/requests を保持し、未対応 payload を捨てず他 atomic family が空であることを要求する。genuine symbols/env/new primary/arena と既存 SourceAtomicFormulaProducer::build で再構成し、exact operand-context と primary-fingerprint guard を保持する。対応する actual ordered FormulaInput operands を構成し、fact/candidate/constraint を創作しない。
lexical env で実 default infer を実行する。term/formula 件数の完全一致、Known type entries、deferred のない Inferred terms/Checked formulas、空 diagnostics/candidate/fact tables を要求し、不成立なら internal String を返して部分公開しない。構成不能な private association も upstream 呼び出し後に fail closed とし、新しい public diagnostic/error variant を加えない。
返却された inference type/fact/diagnostic tables と、owner site を確認した実 term TypeEntry ID を用い既存 TypedArena/TypedAst constructor で再構成する。その他の全 node field、genuine local-context table と node context link、expression metadata、他の source handoffs、残る typed tables を保持し、新たな genuine primary/atomic handoff を再 install する。lexical env と実新 inference を返し、source identity/replay/input purity を保つ。
先行 flat producer、original theorem consumer、proof policy は変更しない。この独立構成は general SourceBindingContextHandoff を install せず、scoped theorem/Core/VC/proof intake を採用しない。完全な context/type phase、composition、Artifact/publication/currentness/reuse/acceptance は deferred のままとする。
### Scoped inference tests
既存 term_proof_tests に source_theorem_scoped_inference_retains_real_types_and_contexts と source_theorem_scoped_inference_preserves_upstream_errors だけを append する。genuine native Disk/OpenBuffer、original collectors/occurrences、変更しない lemma/rename、grouped/nested/unused/shadowed binders と空 proof 境界から先に既存 local-context baseline を取得する。実 term/formula use scope と declaration type-role site を独立に join し、normalized/type/fact/diagnostic payload 全体、実 context 以外の original term/reference/atomic field、正確な typed table/link/metadata delta、完全 ancestry、source identity、install、replay/purity、capture-independent graph shape を確認する。正規化で失われる per-input range を観測可能とはせず、実 source からの構成を直接 review する。
unsupported/recovered/foreign と combined fault は先に既存 local-context variant の error を取得し、新 error と replay/purity を比較する。genuine wider-source upstream refusal と未使用の空境界を保持し、構成不能な private association は static review とする。下位 guard matrix を再利用し、old flat output を保持する。positive AST/env/phase/VC/accepted payload の創作、fixture/expectation の変更、下流 acceptance の主張は行わない。

## Original-source theorem declaration checking
`DeclarationChecker::check_source_theorem_equalities(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope)` は `Result<((BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>), DeclarationCheckingOutput), String>` を返す。最初に真正な [written-type producer](source_type.md#original-source-theorem-written-types) を一度呼び、正確なエラーを保持する。元の所有 tuple 全体を変更せず実宣言チェック結果と対で返し、caller の row/context/type/result は受け取らない。
真正な source-context link ごとに、実 binding context と typed local-context の owner site/range から既存 DeclarationContextInput を作る。元の宣言ごとに、実 binding/context/declaration site/range、QuantifierBinder には QuantifiedVariable、ProofLet には Let の DeclarationInput を作る。認証済み source-type application/root から実 written type node/range/spelling と 対応する builtin Set/Object head を得る。canonical NormalizedType.Source や変数使用側の metadata で代用しない。
宣言の TypeExpressionInput は同じ実 written-type node 上の既存 Role site とし、TypeRole は `theorem.declaration.type:<実 BindingId.index()>` とする。これにより grouped な論理的正規化使用を区別し、AST node や共有 raw expression を複製しない。継承した限定 profile では argument/attribute/reserved default/deferred/明示 assumption は空とする。binding type-site overlay や新 type/field/helper を加えない。
真正な入力で既存の default DeclarationChecker::check を実行する。全 declaration/context の網羅、deferred/fact のない Checked declaration、引数/属性のない 対応する Known BuiltinSet/BuiltinObject normalized row を参照する Known declaration type entry、空 diagnostics/facts を要求する。不成立なら内部 `theorems.equality.invalid_source_declaration_association` を返し、部分結果を返さない。宣言順・context・ID は既存 checker の結果を保持し、実 binding/site/owner/parent で source row と結び、table 間の index cast をしない。
normalized/type/declaration/context/fact/diagnostic table 全体を既存 output に保持する。その NormalizedTypeId/TypeEntryId はその table のもので、変更しない term/formula inference と TypedAst とは別の名前空間である。下位 tuple への統合・再解釈・取り付けはせず、完全 phase と proof/acceptance は別に残す。generic declaration checking と下位 producer は変更せず独立して呼べる。
### Declaration checking tests
既存 term_proof_tests に `source_theorem_declaration_checking_retains_real_types` と `source_theorem_declaration_checking_preserves_upstream_errors` のみを追記する。真正な Frontend/resolver から、既存 lemma/label 改名、grouped distinct/未使用 binder、入れ子の同名 quantifier、空 proof を disk/open-buffer で検査する。written-type baseline と元 AST/scope に基づく binding/type/site/context oracle を先に得る。返却下位 tuple 全体、再実行、入力/capture 純粋性、各 checked declaration field と type-entry owner/provenance/status、元 node 上の正確な論理 type site、実 normalized target/head/source、全 table の網羅、context owner/parent/layer/binding-site 対応を確認する。数値名前空間の一致を仮定しない。grouped raw root は共有したまま論理 site を区別し、未使用宣言も実 checked type を得る。空 fact/diagnostics/deferred と独立 table 内の正規化を検査し、正規化が全入力 range を保持するとは主張しない。
異なる source/module/scope、空 env、recovered/未対応型、複合不正では真正な下位エラーを先に得て、新エラー・再実行・純粋性を比較する。generic normalization で失われる per-input range と構築不能な私的 postcondition は実 source の静的 review で確認する。test-only capture seam、架空の正例 output、下位全 guard matrix の重複は加えない。広い型形状と下流 consumer は保留する。

## Original-source theorem typed declarations
`DeclarationChecker::check_source_theorem_equalities_with_typed_declarations(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope)` は `Result<(BindingEnv, TermFormulaInferenceOutput, TypedAst, Vec<ExpressionMetadataInput>), String>` を返す。最初に実際の[宣言検査](#original-source-theorem-declaration-checking)を一度呼び、そのエラーをそのまま伝播する。呼出側の結果は受け付けず、BindingEnv と式メタデータを保持する。推論の変更は宣言型集合の正準統合と正規化 ID の対応付けに限る。
裸の Set/Object 宣言の真正な検査済み正規化型を、既存 interning で参照推論の型集合と統合し、型キー順に正準化する。一致する既存推論行の正準 source/status は変更せず、欠ける検査済み head だけ intern する。宣言 ID は統合前後の明示対応表で変換し、別表の数値 ID 比較や未使用型のための変数使用を捏造しない。推論 TypeTable、term expected type、formula asserted/expected constraint と元 TypedAst TypeTable の正規化参照を変換し、owner・type-entry ID・provenance を保持する。candidate/fact は空を保持し、正準ソースを生入力アーカイブと見なさない。
元 TypeTable の行順と ID は保持し、正規化参照を明示変換する。真正な宣言検査 entry は TypeEntryDraft/TypeTable::insert で追加し、owner/status/provenance と実際の挿入 TypeEntryId 対応を保持する。expected/actual は対応表で変換し、fallback や namespace cast を使わない。
各検査済み宣言の実際のsiteと対応先エントリを使い、元の宣言ノードのtypingをSuccessful、links.type_entryを挿入先IDにする。この二項目以外のノード情報、書かれた型の根、既存term/formulaリンクを保持する。元のcontexts/source-context、raw source types、残りの表と実際のprimary/atomic handoffを保持し、既存TypedArena/TypedAstコンストラクタと再インストールで再構築する。他の任意handoffは継承した不在状態のままで、新しいpayloadや並行ASTを作らない。
内部の対応・インストール失敗は `theorems.equality.invalid_typed_declaration_association` とし部分結果を公開しない。汎用メソッド、BindingEnv の型 site 状態、証明方針と既存 consumer の規則は保持する。宣言型のみの別経路であり、完全な型フェーズ、registration/overload、Core/VC/Artifact/publication/currentness/reuseと受理は引き続き対象外。
### Typed declaration tests
既存の宣言型テストの native baseline を保持し、Object ケースも同じ真正な元ソース経路から追加する。新経路の前に実際の宣言検査baselineと元AST/scopeから独立したbinding/site oracleを作る。既存lemma・ラベル改名、複数/未使用binder、同名shadowing、空proofを実際のDisk/OpenBufferと古いdiskで確認する。未使用の独立した型を使用型より前に書き、宣言と推論の正準ソースが異なる場合を含める。ID差のために正規化行を捏造しない。
BindingEnv/metadata と、明示した正準 ID 変換後の全推論 field、元 type-entry ID、node/link、追加宣言 entry と正確な宣言 node の差を検証する。Object 未使用・Set 使用とその逆、全等式 expected constraint、共有 raw 根、source/入力不変性と再実行を含める。ID 差のために正規化行や変数使用を捏造しない。
異なるsource/module/scope、空env、回復/未対応型、複合不正では、実際の宣言検査のエラーを先に取得して新経路のエラー・再実行・不変性を比較する。下位の網羅的guard行列を再利用し、成功結果の手製構築、新fixture/期待値変更、追加helper、後段受理の主張はしない。

## Original-source theorem registration closure
`check_source_theorem_registration_closure(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope, typed: &crate::typed_ast::TypedAst) -> Result<crate::cluster_trace::ClusterClosureOutput, String>` は既存の限定closureを所有値として返す。check_source_theorem_metadata直前に挿入し、同entryと下位ownerは変更しない。既存source inventory行ではこの関数名と整形後の実際の行数だけを更新する。
最初に実DeclarationChecker::check_source_theorem_equalities_with_typed_declarationsを1回呼び、渡されたtyped値の検査より先に正確なStringを保持する。元の受理済み native 変数/builtin equality theoremの全source受理と、source/environment/scope全体の認証を継承し、受理logicを複写しない。実TypedAst全体と渡された値が異なれば、内部String `theorems.equality.invalid_registration_closure_association` を返す。
継承した実registration input censusの空性を確認する。TypedAstのfacts/coercions/initial obligationsと、返されたinferenceのfacts/ordinary candidate setsが空でなければならない。実RegistrationDatabase::from_symbol_env(symbols, [])を構築し、実pending/activated/rejected/diagnostics/initial-obligation tableすべての空性を要求する。census不一致は内部String `theorems.equality.unsupported_registration_closure_inputs` とし、空のactivation引数や空closureを不在証明にしない。既存認証sourceにはimports/dependency/source registrations、attributes、registration-rule requestsがない。非空のatomic OperandExpectedType requestsは保持されたsource intentであり、ordinary candidateやregistration ruleとして扱わない。
その実database、実source/module identity、認証済み空fact/rule入力で、実ClusterTraceBuilder::default().closeを呼ぶ。計算されたstatusがCompleteでなければ既存 `theorems.equality.incomplete_metadata_closure` を返し、成功時はtrace/profile、facts、diagnosticsを含む計算結果全体を返す。既存default traversalのordering/cache-key情報とboundsはtraceに保持する実入力である。default outputの構築、status代入、registrationの除外、accepted evidence捏造は禁止する。
pureなowner呼出であり、SourceId割当、phase/artifact公開、入力変更を行わない。一般RegistrationResolution、非空registration/fact/rule、可変traversal、codec/hash、service、runtime lease、footprint/cache/reuse、proof/acceptance権限は与えない。後続producerはencode前にsource/typed対応を認証し、空closure同士の一致で代用しない。
既存term_proof_testsのsource_theorem_typed_declarations_retain_real_types直前に、source_theorem_registration_closure_retains_native_inputsとsource_theorem_registration_closure_preserves_upstream_errorsだけを挿入する。実Frontend/collection/arena/scope ownerとlocal importを使い、新helper/holderは作らない。Disk/OpenBufferとstale diskを用い、未変更lemma、一貫した名前/binder変種、既存typed-declaration testのgrouped/unused/nestedまたはempty-proof metadata代表例を使う。呼出前に実typed/inference全体と実DB/closure engineのoracleを取得し、実空census、計算されたComplete、trace source/module/profile、facts/diagnostics、全出力一致を確認する。未解決atomic requests、入力/source不変性、反復決定性、実SourceId再束縛と取得後source固定を確認し、旧type-field matrixを重複させずproof成功を主張しない。
実unsupported/foreign source/env/scopeと複合不正では、先に既存typed-declaration errorを取得し、無関係なTypedAstを渡しても正確に伝播することを比較する。実private fixtureではtyped-declarationの成功を要求した後、無関係なTypedAstとの対応を拒否する。既存の実SourceIdに別の実sourceを再構築し、実下位ownerから得たTypedAstを用いてSourceIdだけではない全体不一致を確認する。正例semantic rowはテストで作らない。registrationを含むsourceは全source認証で拒否し、黙って除外しない。正しい受理後に到達不能なcensus/incomplete分岐は静的に確認し、偽正例stage、強制mutation、設定seamを作らない。既存source、test/helper/import、semantic/coverage境界を保持する。

## Original-source theorem final metadata
`mizar_checker::type_checker::check_source_theorem_metadata(source: &SurfaceResolvedArena, symbols: &SymbolEnv, scope: &ResolvedVariableScope)` は `Result<(BindingEnv, TermFormulaInferenceOutput, TypedAst, ResolvedTypedAst), String>` を返す。元ソースの入口が各段階を既存ownerへ委譲し、最終assemblerへ抽出責務を移さない。最初に実際の[宣言型producer](#original-source-theorem-typed-declarations)を一度呼び、元のエラーと先頭三出力全体を保持する。呼出側の段階結果は受け取らない。
下位producerのソース全体の受理済み native 変数・組込み等式の定理範囲と、実際の空のfact/coercion/obligation/candidate出力を継承する。下位のresolver認証はSymbolEnv全体を元ソースの実再収集結果と比較し、許容ソースに登録がないため実際の登録一覧は空となる。その受理検査を重複せず、pending登録を捨てず、activation入力の欠如から空を推定しない。この範囲には属性・登録規則・通常の定義選択要求がなく、存在するoperand要求は別のソース意図として保持する。
実際の `RegistrationDatabase::from_symbol_env(symbols, [])` と、元のsource/moduleおよび本当に空のfact/rule入力による `ClusterTraceBuilder::default().close` を呼ぶ。計算されたstatusがComplete以外なら内部String `theorems.equality.incomplete_metadata_closure` を返し、実際の `closure_facts()` のみを使う。継承した空の通常overload入力に対しcollection・template expansion・viability・specificity・selectionを順に実行する。default段階結果・空fact表constructor・捏造status/receiptで代用しない。
実際のTypedAst・expression行・各段階の出力を、node hintや任意のstatement/proof bundleなしで既存 `ResolvedTypedAst::assemble` へ渡し、そのエラーは既存String表示を返す。normalized IDの所有者である推論出力をメタデータと共に保持する。OperandExpectedType要求は未解決のまま保存し、target制約・互換性回答・等式の真偽・statement/proof受理・全phase完了・公開/reuse権限を与えない。
### Final metadata tests
既存 `term_proof_tests` へ `source_theorem_final_metadata_retains_native_inputs` と `source_theorem_final_metadata_preserves_upstream_errors` のみ追加する。実際のFrontend/resolverのDisk・OpenBufferと古いdisk、未変更lemma fixture、grouped/unused/shadowed/distinct-variable/empty-proofの小行列を使う。入口前に元ソース/scopeのsiteと実際の宣言型baselineを独立に得て、bindings/inference/TypedAst全体・全node/site/range/type/contextメタデータ・元handoff/未解決要求・空の下流表・replay/capture間のExprId・入力不変性を検証する。normalized参照は推論自身の表で解決し、namespace castや正例AST/段階/proof payloadの捏造をしない。
unsupported/recovered/異なるsource/environment/scopeと複合失敗は先に下位の実際のエラーを得て入口の完全一致と不変性を比較する。実際の登録を含むソースも使い、未対応itemを除去せず呼出全体を拒否することを示す。変更した環境には既存の全環境認証を適用する。架空の成功fixtureや下位行列の重複を加えない。

## Scoped source theorem skeleton intake
認証済みの通常 scoped 経路だけで正確な VisibleItem を展開し、内部 item の site/range と実 symbol/definition の可視性を使い、TypedAst の wrapper は保持する。flat・definition・computation・algorithm・公開 formula/organization の受理範囲は広げない。
既存 `SourceVariableSemanticsChecker::check_theorem_skeletons` は [元ソース metadata](#original-source-theorem-final-metadata) の実字句 context 表現も消費し、公開 signature と opaque borrowed result は保つ。既存の通常 non-definition/non-computation formula 分岐で source_context が None なら元の flat 動作を保つ。Some なら実 SourceBindingContextProducer::build_source_theorem_equalities(source, symbols, scope) を一度呼び、元 String error を保持する。全 source_context・source_term・source_atomic_formula handoff と渡された TypedAst の一致を要求し、不一致は既存内部 theorems.source.invalid とする。
返された実 BindingEnv のみを optional shared borrow で既存 private formula replay へ渡す。省略時は occurrence_binding_env(scope) を保ち、公開 check_formula_statements と check_proof_organization は None を渡す。数値 ID から context を推定せず、generic handoff の無条件信頼・新 TypedAst の flat 化・旧 transport 代用を行わない。env の寿命は検査までとし、SourceTheoremCheck は元の typed/scope/label borrow を保つ。holder や意味論表現を増やさない。
既存の source/scope/node/recovery、定理 role/status/visibility、generalization/thesis/conclusion と実 label/citation の全条件・意味論 error を保つ。definition・computation・algorithm と二つの公開 formula/organization 入口は新 intake を得ない。empty proof・let-only proof は拒否し、pending Core/VC を proof 受理にしない。元 normalized owner・未解決 atomic intent を保持し、target・discharge・service・Complete・publication/reuse/LSP・Steps6–8 完了権限を与えない。
### Scoped skeleton intake tests
既存 term_proof_tests 内に source_theorem_scoped_skeleton_intake_preserves_genuine_consumers と source_theorem_scoped_skeleton_intake_preserves_refusals のみ追記する。実 native Frontend Disk/OpenBuffer capture（buffer 下 stale disk を含む）、元 arena/env と実 source_proof_inputs を使う。scoped intake より前に実 metadata と、同じ元ソースから独立した旧実 flat skeleton/Core/VC baseline を得る。未変更 lemma fixture・alpha rename・既存 singleton let/thus equality を使い、実 opaque scoped check を未変更 Core/VC owner へ渡す。全成果物とソース由来の非空 owner/binder/goal/citation・Pending/Open 状態、実引数/source 不変性と replay を検査する。正例 TypedAst/stage/check/Core/VC の自作や metadata field 行列複製を行わない。
未変更 [incomplete-proof fixture](../../../../tests/miz/fail/theorems/fail_formula_statement_incomplete_proof_001.miz)、metadata では有効な empty proof と少数の広い形状 control は、実 metadata 生成後も旧 skeleton の実 error を保持し、metadata を proof 受理と見なさない。実 foreign source/env/scope/label 拒否と優先順を既存実 control で保ち、新呼出し前に下位/旧結果を得る。構成不能な private handoff 不一致は直接ソースレビューとし、架空正例 receipt や test-only seam を加えない。全旧 test/helper/import byte を保持し、format 後の機械 inventory 行数 cell のみ更新する。public-item list と boundary policy は変えない。

## Original-source reserved statement inputs
crate-private `TermFormulaChecker::check_source_reserved_statement_inputs`はproofless reserve equality、限定B1 compact-proof/local citation、B2 single-assumption transport、B3 unnamed-witness transport、B3N unused named-witness syntax、B3M1 mixed named/unnamed witness syntax、B5A ancestor-label/descendant citationを読む。既存statement input・全binding環境・正規base・任意reference input/label-only AST/全proof-label collection/resolution tupleと任意の既存witness inputを返す。構文解釈は既存intake境界だけが担う。
全original occurrence/equalityを認証し、B1/B5Aでは全proof inputsの先行owned proof-label winnerも認証する。B1はouter proof内のchild proofと直接citation conclusion、B5Aは二つのchild proofと後者のconclusion内citationを持つ。実mapから全proof contextのparent/range/scopeを導き、兄弟を連鎖へ誤変換しない。reservationはmodule所有のvisibilityだけを継承し、logical binder/proof-local closureを作らない。既存public scoped binding/primary APIのReserve拒否とnonreserved挙動は維持する。
citing statementは実source祖先、citationのlabel scopeは実candidateから導く。全Resolver resultで祖先label visibilityと先行順を認証し、scope policyを再実装したりvariable scopeをlabel scopeに代用しない。未解決・非owned target、unsupported/recovered sourceをnative baseで拒否する。
nested reserve-proofは実base成功後にtyped-tableで拒否しexpression-metadataへ継承する。proofless reserve/quantified typing・metadata、上位Reserve guard、Proof intake、Driver activation、元lower-error優先順を維持する。
reference snapshotは元の全structural nodeと実label-reference ID/resolutionだけを保持する。name/import tableは限定role censusとbuiltin-set typingにより空でありordinary-name phase完了ではない。共有candidate/AST APIは不変。spellingは実token順ASCII空白連結、全node対応と既存term/equality retag・実citation metadataだけを検証する。
native B2：bare-set reserve一つとdefault-public/unmodified theorem一つだけを認め、唯一のreserved identifierによる三つのdirect equalityをtheorem proposition、proof内のunlabeled single assumption、明示justificationなしのdirect conclusionの順に要求する。全接続grammarとidentifier-role censusを実source/symbols/scopeから認証し、合法なname/layoutを認める一方、fixture名・offset・node IDに依存せずrecovered/reordered/extra/unsupported構文を拒否する。実Resolver mapからmoduleと単一proofのcontext/parent/visibilityを導き、reference tupleを返さない。実base成功後の上位typed-table/expression-metadata・Proof拒否を維持する。
元のB2 `SymbolEnv`には歴史的なenriched label行を置かず、`source_proof_inputs`がowner label collectionを別に収集する。
native B3はbare-set reserve一つとdefault-public/unmodified direct-equality theorem一つを認め、唯一のreserved identifierのunnamed `take`一つに続く明示justificationなしのdirect equality conclusionを要求する。全接続grammarとidentifier-role census、両equality operand pairと独立witness operandの実source順を認証し、fixture名・offset・IDを使わずnamed/multiple/reordered/recovered/extra構文を拒否する。既存private input tupleだけを任意の既存witness inputで拡張し、元environmentと上記の別owner-label所有を維持する。
native B3Nはreservationと異なる未使用name token一つ、identifier/equals/RHSのWitness順序、全identifier-role census、元のreserved reference五つを認証する。現resolverが外側reservationを再利用できてもalias useとshadowingは拒否し、既存name/witness syntax inputだけを返しlocal bindingやactivation clockを作らない。
native mixed B3M1 inputはordered childがnamed witness、unnamed witnessの順であり、両方のRHSが唯一のreserved identifierであるTake一つだけを認める。全接続grammar、unusedかつdistinctなname role、元のreserved reference全6件、実scope joinとResolver clockを認証し、既存witness inputで2行を返す。元の`SymbolEnv`同一性と別owner-label collectionを維持し、intake tupleやbinding/use authorityを追加しない。
native B3M2B1は唯一のbare-set reserved identifierを包む`ParenthesizedTerm`一段だけのunnamed witnessと、括弧のないreflexive theorem/conclusion equalityを認める。実nodeのwrapper-child edgeを認証し、primary site 6件と実reference 5件を保持し、wrapper 2にはreferenceを置かない。全reference scope/clockはresolver occurrenceから導きprimary ordinalを使わない。検査済みchildのreservation TypeExpression node/rangeと同じ正規型を使い、wrapperには既存TypeRoleの一意なroleを割り当て、二つのtyped siteを別ownerにする。全termの`Known`/`Inferred`、formulaのChecked、diagnostic/candidate/fact/deferredの空を要求し、default typeやinference relaxationを加えない。
単一unnamed reserved-variable witnessの任意の有限parsed group深さについて、実Take/Witness rootからbare-set reservation referenceまで全wrapper/expression edgeとdelimiterを認証する。全group censusがその単一chainと一致することを要求し、固定深さ上限ではなく有限inputで反復を制限する。全source node、実Resolver reference/clock 5件とChecked equality 2件を保つ。同じ実written Reserve TypeExpression node/rangeから全term siteをtypingし、actual-use role 5件とwrapperごとの異なる既存roleを使い、checked ownerを分離してnormalized setを共有する。complete inferenceと上位Reserve/Proof拒否を維持し、default type/inference relaxationを加えない。

## Original-source empty-enumeration lower acquisition
既存bare-set reserve/direct-reflexive shellの単一unnamed witness配下にあるbare empty SetEnumerationだけをoriginal equality lowerで別途認証する。実Take/Witness/TermExpression祖先・brace token二つ・空element census・全grammar/identifier/scope ownershipと実variable use四つを要求する。独立reserved-binding readerはその認証済みnonreference operandだけを除外し、primary構築は実Resolver clockを保ちset primaryや合成referenceを作らない。
実typed site/rangeとproof contextから既存source-set row/requestを構築し、既存primary/set/atomic installerで保持する。source functor enumeration typingと同様、TermKind::SetEnumerationに実site/rangeを持つ自身のTypeExpressionInputとintrinsic BuiltinSetを与える。reservation typeを空集合のwritten typeとしない。variable-use roleは実Reserve TypeExpressionを保ち、semantic set interningがnormalized IDと先行canonical provenanceを共有しても各input/checked ownerは変えない。全primary/set siteのKnown/Inferred termとChecked equalityを網羅し、diagnostic/candidate/fact/deferredが空である既存要件を保つ。canonical node hint/semantic tableはsyntax-onlyのまま、original statement-pair組込みと上位Reserve/Proof拒否を別に維持する。

## Original-source empty-enumeration statement input
認証済みの単一bare unnamed空集合witnessについて、既存private original statement intakeは実typed witness siteとproof contextから既存SetTerm targetを選ぶ。実primary/reference四つと直接atomic equality joinを保持し、空集合でprimary/reference/nameを増やさない。同じprivate tupleを返して実canonical base/set dependencyを保持する。target/fingerprintはstatement/final ownerが別に検証し、完全lower typingと上位Reserve/Proof拒否方針を変えない。

## Original-source singleton-enumeration lower acquisition
original equality lowerは唯一のreserved identifierを要素とするbare unnamed単元集合witnessも認証する。全grammar/identifier censusと実occurrence五つを保ち、独立reserved-binding readerはenumerationではなく内部の実referenceをoperandに含める。実Primary element edgeとenumeration自身のsite/rangeのintrinsic BuiltinSetからSourceSet Enumeration一つを構築し、variable-use typeはReserveのwritten siteを保つ。完全inferenceとcanonical syntax-only tableを維持し、original statement pair・上位Reserve/Proof admission・raw profile撤去は別段階とする。

## Original-source builtin-set choice lower acquisition
original equality lowerと独立reserved-binding readerはbare unnamed `the set` witness一つを認証し、実reserved-variable occurrence四つをchoice primary/bindingを作らず保持する。実ChoiceTermとwritten target expression/headだけをSourceSet用にretagし、全original graph・source/scope census・syntax-only baseを保つ。Choice result inputはReserve-use typingやcanonical normalized provenanceから独立に、実written target site/rangeから導く。完全inferenceの前に実SymbolEnv databaseから既存builtin-set existential gateを評価し、正確なBuiltinSet/Builtin evidenceとregistration/fact/diagnosticなしの単一satisfied結果を要求する。SourceSet ChoiceNonempty/ResultTypeはrequest intentを保持し、Core stable identity・local semantic fact・Core obligation・native pair/final admission・proof/Driver acceptanceは別段階に残す。

## Original-source universal composition intake
native量化入口は、moduleに実量化子がある場合、明示型だけの量化子と未使用hintも含め、名前が重複しないmodule-level bare Set/Object reserveを認める。元sourceとResolver宣言から同名の一意な先行Reserve identifier/segment/typeを認証し、型の等しさだけから出所を推測せず、省略箇所にTypeExpressionを作らない。省略された量化変数とproof Letの型に先行defaultを適用し、明示型は個別に優先する。自由reserved参照・暗黙閉包・重複reserveを拒否する。旧reserve-only経路の受理とerrorは維持する。
明示Set/ObjectのUniversal/Existential rootと入れ子bodyは実st/holds condition/body ownership・lexical context・source-type根拠を保持する。組込みbinder headは実declaration/applicationと記述type/head/tokenに対応し、正規化型の等しさからownerを選ばない。SourceContextとTypedの整合性は正確なquantifier-kind/opening-token対応を保ち、coherent source対応全体はoriginal replayが認証する。
実lower入口とfresh original replayは、headerのrootまたは内部の固定And/Or/Implies/Iff/Not、明示Set/Object quantifier、有限な透過的括弧を認める。atomic wrapperのtag・source ownership・contextを導き直したmetadataをscoped re-inferenceで保ち、proof conclusion grammarは別に維持する。結合式と括弧はcontextやchecked composite resultを作らず、bound-use clockをedge割当てから独立に保つ。
native universal intake は、保持した original node graph を実 theorem-equality の source context/type/BindingEnv および primary/atomic result と照合する。既存 composite/composition row を導出し、構築と fresh replay の双方で owner/header/proof 構造全体・共有 written type・実 lexical scope・declaration/reference clock を認証する。primitive typing と旧 raw-family intake を保持し、proof goal の正規化や universal truth の確立は行わない。
canonical 入口は実 TypeTable 全体をそのまま保持する。final source replay は owner/status と構造的な source-type 対応を検証する。opaque な Known normalized ID の意味は既存 lower ABI の所有であり、その normalized universe と SymbolEnv は Resolved input に保持されない。source transport は normalized-type certificate を追加しない。

## Native quantified statement inputs
statement interpreterはnative input familyを単一の通常default-public universal-root theorem、proof内Let宣言に続く直接等式結論一つ、citationなしに限定して用いる。original node、実declaration/type application、実primary referenceからstatement shell・source ordinal・incoming/proof context・LetTypeGuard inputを導出する。header binder guardは量化式内部に保ち、proof-local identityと置き換えない。fresh joint validationもこの解釈を共有し、opaque typeの正規化やtheorem受理を行わない。
owner認証は完全検証済みoriginal graphから既存original SurfaceAstを一時再構築し、実resolver declaration/signature collectorを再実行する。opaque symbol identityを解釈せず、得られた実sealとcontributionを比較し、並列ASTは保持しない。

## Typed ground invocations

`check_source_ground_invocations(source, symbols, typed)` は非空の数詞実引数と明示的な単純 object 仮引数・戻り型を持つ同一モジュールの algorithm 本体の直接呼出しに、不透明な借用 `SourceGroundInvocationCheck` を返す。既存の選択エンジンが仮引数順に全実引数を検査し、元ソース・環境・中立 typed 射影の完全な対応を認証する。元入力、対象・application・呼出し元の識別子、順序付き数詞位置、BindingEnv と推論結果は不変である。数詞は §3.4 に従って Known object と推論される。本体文脈は来歴のみを保持し、名前検索・UID・C の権限を与えない。
未対応・曖昧・型不一致の位置は出力せず、不正な対応は全体を拒否する。数詞 payload は元 arena に保持する。物理的な現在性と R4 loader join は呼出し側の責務であり、実行・前提条件の証明・Core lowering・SourceAlgorithmCheck 拡張・受理は含まない。


## Ordered dependent actuals

同じ normalized owner が [固定 structure view](./source_structure_semantics.md) を扱う。Formal head は型仮引数の lexical identity、Select/Field は解決済み selector・依存 owner、StructuralView は完全な子から祖先への辺経路を保持する。semantic encoding・構造順序・remap は全 role を扱う。従来の M-ACT wrapper と拒否範囲は上記の限定 profile を維持する。

`check_source_actual_spine(source, typed, symbols)` は元 arena 全体、neutral typed node、
元 resolver environment を認証し、[interface](../../mizar-resolve/ja/symbols.md#constructor-actual-roles)
を消費する。対象は明示 type formal、その型に依存する value formal、object value formal、
単一 set field の local Structure と、builtin 明示量化、単一 application、反射等式の theorem wrapper。
actual value は先行量化 binder であり reserve default ではない。未対応/recovered shape は拒否し、
diagnostic と parser recovery は変更しない。

既存 `NormalizedType.args` の `NormalizedTypeArgument::{Type, Value, View}` は既存型 table を参照する。
Value は module、semantic lexical path、group 内 ordinal、宣言型を保持する。path は theorem item/
formula/body の構造的役割であり node ID ではない。View は元 value と target を保持する。
legacy type-only input と arity 拒否を維持し、intern/構造順序/remap は全 role を保存する。
Core は未解釈の mixed argument を拒否する。`NormalizedTypeArgument` は non-exhaustive。

plain builtin actual を先に代入して dependent value を検査する。§17.3.4 foundation inhabitation は
認証済み plain Set/Object のみ、explicit view は builtin Set-to-Object のみ。
既存 BindingEnv、DeclarationCheckingOutput、CoercionTable と元 formal/actual node 対を返す。
Checked declaration は量化の formation であり、assumed guard fact は完全な `mizar-type:` hex key を保持する。
SourceQua は元 site/range、from/to 型、元 guard fact を別保持する。Structure constructor/inhabitant、
宣言承認、証明 receipt を与えない。`validate_source_actual_spine` は current source から全出力を再生比較し、
同一 semantic key だけでは local correspondence を認証しない。

`NormalizedTypeTable::semantic_key` は Known 型の完全再帰内容を version 付き binary framing に符号化する。
approved builtin key、完全 symbol identity、順序付き role、canonical attribute を含み、metadata/割当 ID は含まない。
`resolve_semantic_key` は current checked entry との全 byte 比較だけを行い、未知/malformed/noncanonical key から
型や correspondence を生成しない。source test は独立 framing、dependency/role、fresh reconstruction、shadowing、
currentness と directed-view 拒否を検査する。一般 constructor/compound term/view admission/Template deduction と
完全な型 phase installation は引き続き deferred。

依存 actual の検査では型 actual を先に代入し、同型または組込み Set→Object widening を許す。値の元の宣言型を保持し、Object→Set は拒否する。
