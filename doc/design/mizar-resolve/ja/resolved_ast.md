# mizar-resolve: ResolvedAst

> 正本は英語です。英語版: [../en/resolved_ast.md](../en/resolved_ast.md)。

## 言語 prelude の同一性

`ModuleId::language_core` と `BuiltinId::language_core` は、検証済みの
[内蔵 TG 同一性](#builtin-tg-declarations) から既存の canonical JSON により仮想モジュールと
`object`/`set`/`in` のキーを導出する。package 成分は仮想検索の表現であり Cargo の権威ではない。
ソースから得た組込み membership の消費には同じピンによる元ソース再検証が必要。
永続出力・キャッシュ移行と Foundation 対応は別の責務である。

## 目的

`ResolvedAst` は、1 つのモジュールに対する resolver 所有の、ソース形状を保つ
意味論的 snapshot である。後続の診断や editor 機能が必要とする `SurfaceAst`
の形を保ちながら、後続 phase が名前解決をやり直さずに消費できる安定した
module、name、label、import、origin 情報を付与する。

この文書は以下を精緻化する。

- [architecture 01](../../architecture/ja/01.ir_layers.md) の `ResolvedAst`
- [architecture 03](../../architecture/ja/03.module_and_symbol_resolution.md) の
  interface definition と recoverability policy

## 境界

`ResolvedAst` が所有するもの:

- 解決対象 source unit の canonical module identity
- semantic import/export resolution result
- namespace と symbol reference の解決結果
- label reference の解決結果
- 未解決・曖昧参照の明示表現
- 回復可能な構文に対する recovered semantic shell
- 正規化された semantic origin と provenance

`ResolvedAst` が所有しないもの:

- parsing、parser recovery、syntax vocabulary の変更
- type inference、selector type checking、overload winner selection
- cluster firing、coercion insertion、registration activation
- proof obligation generation や proof validity
- artifact schema emission

既知の gap: resolver 専用の public diagnostic code range は、外部診断仕様にまだ
予約されていない。`ResolvedAst` は structured diagnostic anchor や crate-local
diagnostic handle を保持してよいが、この仕様は user-facing な public resolver
code を創作しない。

## トップレベル形状

トップレベル形状は次のとおりである。

```rust
struct ResolvedAst {
    source_id: SourceId,
    module_id: ModuleId,
    nodes: ResolvedArena,
    name_refs: NameRefTable,
    label_refs: LabelRefTable,
    imports: ResolvedImports,
}
```

`source_id` は source-map lookup のための session-owned source identity である。
`module_id` は resolver の module-index 入力から得た canonical module identity
である。`nodes` はソース形状を持つ resolved node の arena である。reference
table は構造的な node arena と分離して意味論的判断を記録し、後続 phase が
source shape と reference outcome のどちらも直接 inspect できるようにする。

## 安定 identity

### Builtin TG declarations

`builtin_tg_interface` と `TgDeclarationIdentity` の正本:
[英語版](../en/resolved_ast.md#builtin-tg-declarations)。Issue 56 の置換候補はマージ前に Owner 承認が必要です。processor 内の固定
record だけが識別子を供給し、外部の引数は一致条件です。Cargo identity と区別し、
識別子だけでは名前解決、source admission、Kernel inference を認めません。
定理の型参照経路は検証済みの `BuiltinId::language_core` の `set` と `object` key を
投影します。key だけでは source、proof、Kernel admission を認めません。
従来の Foundation source pin は edition 2025 のままであり、edition 2026 の
builtin に適合する source binding にはなりません。

### Edition-bound frontend intake

`SurfaceResolvedArena::lower_edition_bound_frontend(&FrontendOutput<SurfaceAst>, Option<&SourceUnit>, Option<&CommentMetadata>) -> Result<Self, String>` は disk snapshot を束縛する。独立に取得した期待 source context と既存の実 parser 証跡による出力全体の一致を要求する。文脈・証跡の欠落、edition 不適合、SourceUnit 不一致、元 disk bytes の変更、診断、AST 欠落・回復、canonical storage 不正、source ID・前処理の不整合を拒否する。検証済み source のみから module を導出し、構造 lowering 検証を維持する。processor の digest と `TgDeclarationIdentity::from_builtin` により edition を確認する。

検証済みの不変な `SourceUnit` を private に保持し、`source_context()` で読み取り専用に公開する。Checker は `check_source_predicate_statements` と定理 replay で primitive Membership を構成する前に適合する context を要求する。文脈なしの `lower` は通常の構造 profile に利用できる。snapshot admission は proof・Kernel・永続 cache の credit を与えない。Checker は disk を再読込みせず、新たな intake が現在の bytes と照合し、古い source・証跡の組合せを拒否する。Foundation 対応は別の統合義務として維持する。

### `ModuleId`

`ModuleId` は canonical かつ alias-independent である。package identity と
正規化された module path から成る。local import alias、relative import spelling、
source file spelling は `ModuleId` の一部ではない。

`ModuleId` は `SourceId`、絶対 host path、session-local allocation counter、
display-only alias を含んではならない。

### `SymbolId`

`SymbolId` は安定しており、完全修飾される。構成要素は次のとおりである。

- 宣言元の `ModuleId`
- declaration kind と module 内の決定的な declaration position から導かれる
  resolver-owned local symbol identity
- artifact、deterministic debug rendering、candidate ordering に使う fully
  qualified name projection

複数の declaration が同じ surface spelling を共有する場合、local symbol identity
は `symbols.md` が指定する deterministic overload slot、relation ordinal、または
declaration ordinal を含まなければならない。hash iteration order、memory
address、`SourceId`、local import alias に依存してはならない。

`SymbolId` は、resolver が semantic declaration として表現できる declaration に
のみ割り当てる。未解決または曖昧な参照に、作り物の `SymbolId` を与えてはならない。

## node arena

`ResolvedArena` は安定した `ResolvedNodeId` を持つ `ResolvedNode` を格納する。

必須 node data:

- 元の `SurfaceAst` 形状に対応する source-shaped node kind
- source range、または generated/recovered anchor
- source order の 0 個以上の child `ResolvedNodeId`
- `RecoveryState` flag
- node 自身が resolver outcome を持つ場合に、resolved、unresolved、ambiguous、
  deferred、not-applicable node を区別する `NodeResolutionState`
- node-local な reference/import outcome に対する `NameRefTable`、
  `LabelRefTable`、`ResolvedImports` への安定 key
- 正規化された `SemanticOrigin`
- resolver-owned fact のための任意の node-local payload

arena invariant:

- すべての child id は同じ arena で確保された node を指す。
- root node は `module_id` に属する。
- parent/child edge は acyclic である。
- child order は決定的で、source-shaped である。
- 同等の入力を再解決すると同じ id と ordering が得られる。
- parser が recoverable surface node を生成した場合、未知または未対応の recovered
  syntax は黙って捨てず、recovered shell として表現する。

`NodeResolutionState` は traversal semantics のために必須である。後続 phase が
arena を walk する時、reference table を調べる前でも node が degraded であることを
観測できなければならない。詳細な candidate と failure class は、canonical な格納
場所を 1 つに保つため table 側に残す。

arena は inferred expression type、checker fact、final overload result、proof
obligation を格納してはならない。

## name reference table

`NameRefTable` は、resolver が解決を試みた name-use site を `NameResolution`
result に対応付ける。name-use site は node 全体、node 内 token、または
resolver-created reference anchor であってよいが、その key は `ResolvedAst` 内で
安定していなければならない。

必須 result variant:

- 解決済み declaration を表す `Resolved(SymbolRef)`
- 通常の source declaration ではない built-in identity を表す
  `ResolvedBuiltin(BuiltinRef)`
- dotted syntax が term base を持ち、残りの selector 判断に型情報が必要な場合の
  `DeferredSelector(DeferredSelectorRef)`
- 決定的な candidate list を持つ `Ambiguous(AmbiguousNameRef)`
- 試みた spelling と失敗した lookup class を持つ `Unresolved(UnresolvedNameRef)`

`SymbolRef` は target `SymbolId`、use-site range、任意の import/provenance 情報を
記録する。診断用に use site の local spelling を含めてよいが、identity は
`SymbolId` である。

曖昧 candidate list は canonical fully qualified name、module id、source range の
順に sort する。未解決または曖昧な root は明示的でなければならない。これにより、
後続 phase は作り物の semantic identity を cascade させず、依存 node を skip または
degrade できる。

## label reference table

label は ordinary symbol とは別 scope なので、`LabelRefTable` は `NameRefTable`
から分離する。

必須 result variant:

- theorem、definition、proof-step、registration label の解決を表す
  `Resolved(LabelRef)`
- 決定的な candidate を持つ `Ambiguous(AmbiguousLabelRef)`
- 試みた label spelling と expected scope family を持つ
  `Unresolved(UnresolvedLabelRef)`。expected family は具体的な label kind、または
  `by` reference 用の proof-step-or-theorem のような mixed citation family でよい。

`LabelRef` は canonical serialization の label-origin path と use-site range を
記録する。canonical serialization は identifier spelling を normalize せず、
exact parser token byte を保持する。
label-origin path は後続の `ObligationAnchor` 構築に十分な安定性を持たなければ
ならないが、resolver が obligation を生成することを意味しない。

詳細な label scope rule は `labels.md` で指定する。この文書は storage shape と
invariant だけを定義する。

## resolved imports

`ResolvedImports` は module import/export directive に対する resolver outcome を
格納する。

必須内容:

- source order のすべての import directive
- source order のすべての export directive
- 各 import/export directive outcome を所有する `ResolvedNodeId`
- 解決済み import/export の canonical module target
- 存在する場合の local alias spelling
- source spelling、range、failure class を持つ unresolved import/export entry
- import が candidate を可視にした場合、name/label reference からその import edge
  へ戻る provenance link

canonical dependency projection は決定的な `ModuleId` order で公開してよいが、
診断のために source-order record を残さなければならない。未解決 import は明示的に
表現し、module の残りの解決を中断しない。
node-local な import/export key は、同じ arena node を owner とする entry を
指さなければならない。

alias、relative-prefix、cycle rule の詳細は `imports.md` で指定する。この文書は
storage shape と recoverability requirement だけを定義する。

## recovered shell

parser が recoverable subtree を mark した場合、subtree が item、reference、label、
import、export の位置を識別するだけの source shape をまだ持つなら、resolver は
semantic shell を保持するべきである。

recovered-shell rule:

- 対応する node または table entry を recovered として mark する。
- source range と parser recovery anchor を保持する。
- 未解決または曖昧な参照を明示的に記録する。
- identity を決定的に表現できない declaration には `SymbolId` を割り当てない。
- 後続 child が malformed であることだけを理由に recoverable shell を落とさない。
- parser diagnostic を隠したり、syntax recovery を semantic validity に変換したりしない。

後続 phase は recovered shell を degraded input として扱い、それに依存する fact を
skip してよい。

## semantic origin と provenance

すべての resolved node、reference result、import/export result、declaration shell は、
diagnostics、navigation、incremental invalidation、downstream anchor construction に
十分な正規化 provenance を持たなければならない。

必須 origin field:

- source-map lookup のための `source_id`
- canonical module ownership のための `module_id`
- source range、または generated/recovered anchor
- source-shaped structural path、または module 内の deterministic ordinal
- import 経由で導入された fact の場合は任意の import edge id
- recovered syntax 由来の場合は recovery marker

origin は absolute path、memory address、hash-map iteration order、local import alias
に依存してはならない。source range は diagnostics と navigation のためのものである。
canonical identity は必要に応じて `ModuleId`、`SymbolId`、label origin path、または
deterministic structural ordinal から得る。

後続の `ObligationAnchor` construction はこれらの origin field を消費してよいが、
`ResolvedAst` は obligation を作成しない。

## 決定性

すべての id、table iteration、ambiguous candidate ordering、unresolved entry
ordering、debug rendering input は、同等の source、module-index input、dependency
summary に対して、実行間・platform 間で決定的でなければならない。

実装は raw `HashMap` や `HashSet` の iteration order を public rendering、
snapshot、diagnostic、serialized projection に露出してはならない。

resolver snapshot baseline 用の human-readable debug rendering は versioned debug
format であり、published artifact schema ではない。LF line ending、
locale-independent decimal formatting、deterministic string escaping、および
不安定な実装 `Debug` output ではなく手書き variant name を使う。

## 公開 enum の前方互換性

task R-026 は frontend task 25 の public-enum decision procedure をこの module に適用する。
`resolved_ast` が所有する公開 resolver enum はすべて forward-compatible API surface であり、
`#[non_exhaustive]` を維持しなければならない:

- `RecoveryState`
- `NodeResolutionState`
- `NodeReferenceKey`
- `ResolvedArenaError`
- `SurfaceResolvedArenaError`
- `NameLookupClass`
- `NameResolution`
- `LabelKind`
- `LabelExpectation`
- `LabelResolution`
- `ImportResolution`
- `ImportFailureClass`
- `ExportFailureClass`
- `ExportTarget`
- `ResolvedAstError`

この module は exhaustive な公開 enum 例外を所有しない。下流 consumer は wildcard
または fallback arm を持たなければならない。resolver 内部の match は、仕様化済みの
挙動を実装する範囲で、現在表現されている variant に対して exhaustive でよい。

## 計画中の data-shape test

Task R-004 は以下の focused unit test を追加しなければならない。

- `ModuleId`、`SymbolId`、`ResolvedNodeId` allocation の決定性
- arena child-id validation と cycle rejection
- resolved、unresolved、ambiguous、builtin、deferred-selector result に対する
  `NameRefTable` round-trip
- resolved、unresolved、ambiguous result に対する `LabelRefTable` round-trip
- `ResolvedImports` の source-order record と canonical target projection
- arena traversal 中の unresolved、ambiguous、deferred、recovered node に対する
  `NodeResolutionState` preservation
- 同等入力の再解決でも安定する node-to-table key と node-to-import key
- recovered-shell flag と origin preservation
- candidate list と table iteration の deterministic ordering

## R-032A frozen Surface structural-arena contract

R-032A は Checker Task 258B5C の最初の implementation prerequisite である。
parser-owned `SurfaceAst` node と resolver-owned structural node の間に欠けている
validated production mapping を修復する。canonical resolver responsibility、本書と
architecture の resolved-AST contract、既存 `SurfaceAst` / `ResolvedArena` API
は十分な authority である。以前の checker 作業で観測した private structural clone
は inventory evidence にすぎず、authority ではない。

exact API は次である。

```rust
SurfaceResolvedArena::lower(
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<SurfaceResolvedArena, SurfaceResolvedArenaError>

source_id(&self) -> SourceId
module(&self) -> &ModuleId
arena(&self) -> &ResolvedArena
resolved_node_for(&self, source: SurfaceNodeId) -> Option<ResolvedNodeId>
validate_against(
    &self,
    ast: &SurfaceAst,
    module: &ModuleId,
) -> Result<(), SurfaceResolvedArenaError>
```

`SurfaceResolvedArena` は complete one-to-one、child-first、same-index の
structural arena を所有する。各 surface node について exact kind、ordered
children、range、recovery state、root、source、canonical module を保持する。
structural node の `SemanticOrigin` は exact surface range を anchor とし、
`structural_path = [surface_node_id.index()]`、semantic key なし、
`NodeResolutionState::NotApplicable`、`reference_key = None` とする。この arena
は structural provenance であり、semantic resolution を主張しない。

`SurfaceResolvedArena` は `Debug`, `Clone`, `PartialEq`, `Eq` を derive し、
`Copy` は要求しない。`SurfaceResolvedArenaError` は `Debug` を derive して
`Display` / `std::error::Error` を実装し、`Clone` / `Eq` / `Copy` は要求しない。

exact public declaration は次である。

```rust
#[derive(Debug)]
#[non_exhaustive]
pub enum SurfaceResolvedArenaError {
    MissingRoot,
    StructuralPathComponentOverflow { node: SurfaceNodeId },
    InvalidChildOrder {
        node: SurfaceNodeId,
        child: SurfaceNodeId,
    },
    InvalidArena(ResolvedArenaError),
    SourceMismatch,
    ModuleMismatch,
    NodeCountMismatch,
    RootMismatch,
    NodeKindMismatch { node: SurfaceNodeId },
    ChildListMismatch { node: SurfaceNodeId },
    RangeMismatch { node: SurfaceNodeId },
    RecoveryMismatch { node: SurfaceNodeId },
    ResolutionStateMismatch { node: SurfaceNodeId },
    ReferenceKeyMismatch { node: SurfaceNodeId },
    OriginMismatch { node: SurfaceNodeId },
    StructuralPathMismatch { node: SurfaceNodeId },
}
```

downstream match は wildcard arm を持つ。structural node state が exact
`NodeResolutionState::NotApplicable` でない場合は
`ResolutionStateMismatch`、reference key が non-`None` の場合は
`ReferenceKeyMismatch`。surface `usize` index から公開 path `u32` component
への変換は checked で、unwrap/saturation/truncation/panic を禁止する。test は
wrong source/module/arena、missing/stale node、shape/recovery、state/key injection、
root、overflow を含む全 declared mismatch を個別に拒否する。同等入力は complete
mapping と deterministic id を保持する。

R-032A implementation ownership は exact に
`crates/mizar-resolve/src/resolved_ast.rs`、
`crates/mizar-resolve/src/resolved_ast/tests.rs`、
sole R-026 `SurfaceResolvedArenaError` owning-spec decision entry 用
`crates/mizar-resolve/tests/lint_policy.rs`、同期した resolver design record
だけである。R-032B より前の1 commit とする。label collection、runner、fixture、
sidecar、trace status/count、parser/frontend production、checker/type/proof
semantics、Cargo/workspace metadata は変更しない。

arena node の minimal structural origin `[surface_node_id.index()]` と R-032B
`labels.md` の richer projection/reference table origin は意図的に異なる。
R-032A は前者、R-032B は後者を validate し、相互に代用しない。

### S-026 lower-stage dependency と validation order

documentation 後の fresh preflight で、then-existing syntax consumer API は valid
disconnected `SurfaceAst` node をその `SurfaceNodeId` と共に列挙できなかった。
resolver 内で workaround すれば High `boundary_violation`、existing
API が十分という以前の主張は `design_drift`。したがって R-032A source は、
exact dense `SurfaceAst::node_views()` accessor を追加する別 mizar-syntax
S-026 documentation/implementation task まで未実装だった。その dependency は
実装・検証済みで、dedicated commit と fresh inventory 後に R-032A は
unblocked。R-032A ownership 自体は上記 Rust 3 files のままで、S-026 を
consume し syntax を変更しない。

`SurfaceResolvedArena` は exact に `source_id: SourceId`、
`module: ModuleId`、`arena: ResolvedArena` を store する。complete same-index
mapping は intrinsic で parallel mutable map はない。`lower` は
`ast.node_views()` を dense forward order で consume する。
`resolved_node_for` は source index が arena に存在する場合だけ same-index
resolved id を返す。

validation は次の exact precedence で fail closed する。

1. wrapper source
2. wrapper module
3. contained-arena child/root validity
4. node count
5. root
6. dense node order ごとに kind、ordered children、range/anchor、recovery、
   resolution state、reference key、origin core、structural path

`RangeMismatch` は origin anchor が exact
`SourceAnchor::Range(surface.range)` でない場合。`RecoveryMismatch` は
surface recovery、node `RecoveryState`、origin recovered flag の不一致。
`OriginMismatch` は range/recovery check 後の origin source/module/nonempty
import edge。`StructuralPathMismatch` は最後の exact one-component checked
path 専用。public builder input は child-first で real `u32` overflow は非現実的
なため、`InvalidChildOrder` と `StructuralPathComponentOverflow` は public
behavior を弱めたり unsafe construction を使わず private checked-core helper
から試験する。

R-032A test は independent mutation だけでなく simultaneous fault でこの
precedence を証明する。wrapper source は wrapper module/arena/count/root より
先、wrapper module は arena/count/root より先、invalid contained arena は
count/root より先、count は root より先、root は node-field mismatch より先。
adjacent per-node field を pair にして各 earlier field が next より先であること、
earlier dense node が later node の全 fault より先であることもfreezeする。
private checked-helper test は exact payload
`InvalidChildOrder { node, child }` と
`StructuralPathComponentOverflow { node }` をfreezeする。

### R-032A lint-policy ownership correction

implementation preflight で、frozen public `SurfaceResolvedArenaError` は
existing R-026 public-enum decision guard に必ずscanされることが判明した。
`crates/mizar-resolve/tests/lint_policy.rs` を除外すると、implementation は
mandatory guard failure または frozen ownership boundary 越境のどちらかになる。
これは High `design_drift` であり、`spec_gap`、`test_gap`、semantic decision
ではない。この文書はenumへR-026をすでに要求し、
`source_spec_correspondence.md`もguard ownerを`tests/lint_policy.rs`へ
割り当て済みである。

したがって prerequisite correction は later R-032A implementation scope に
`SurfaceResolvedArenaError` exact owning-spec decision entry だけを追加する。
別lint-policy change、runtime behavior、label collection、fixture、sidecar、
expectation、trace、specification、parser/frontend/checker source、
diagnostic code、Cargo changeはauthorizeしない。この同期documentation
correctionはseparate commitとし、three-Rust-file R-032A implementation commit
の前にfresh inventoryを要求する。

### R-032A implementation result

implementationはfrozen `SurfaceResolvedArena` API、public non-exhaustive
error table、exact three stored fieldsを提供する。全dense
`SurfaceAst::node_views()` entryをchild-first same-indexでlowerし、frozen
top-level/per-node precedenceをvalidateし、semantic state/keyなしのstructural
provenanceだけを保持する。focused evidenceはdisconnected/recovered/
root-not-last node、全named mismatch、invalid contained arena、simultaneous
precedence fault、exact helper payload、independent equivalent-input
determinism、out-of-range foreign id、downstream wildcard compatibilityを
coverする。このR-032A snapshot時点ではR-032Bはseparate pending taskだった。

### R-032B lint-policy ownership dependency（completed prerequisite record）

fresh R-032B inventoryは、`labels.md`でfreezeしたpublic
`ProofLabelSourceCollectionError`にも同じmandatory R-026 ruleを適用する。
旧two-Rust-file R-032B wordingはdecision-table ownerを欠き、High
`design_drift`であり、semantic `spec_gap`、`test_gap`、test-intent changeでは
ない。later R-032B implementationはexact
`crates/mizar-resolve/src/labels.rs`、
`crates/mizar-resolve/src/labels/tests.rs`、
`crates/mizar-resolve/tests/lint_policy.rs`で、policy fileはsole
`ProofLabelSourceCollectionError` owning-spec decision
`spec_name: "labels.md"`だけを受けられる。このcross-family noteはimplemented
R-032A arenaを再オープンまたは変更しない。

docs-only correctionはexact 31 design files、resolver 16、checker 8、
`mizar-test` 6、global ledger 1。source、specification、fixture、sidecar、
expectation、trace status/count、Cargo metadata、semantic contract、test intentは
変更しない。`spec_coverage_audit.md`はdeliberate no-op。independent
specification、test/scope、source/documentation consistency
reviewはすべて**NO FINDINGS**で、docs-only verification/count/hash gateはPASS。
independent final read-only qualityも**NO FINDINGS**で、全9 hard gates
PASS、capなし、valid `100/100`（`20/20/15/15/10/10/5/5`）。staging、
correction commit、post-commit invariant、fresh-inventory gateは後にcomplete。
R-032B implementationは
`b3a7e79a6b60db2974e911c69bb56ff5f4609064`でcommit済み。

### Checker Task 258B5C historical consumer overlay

historical B5Cはunchanged R-032A `SurfaceResolvedArena`とcommitted R-032B
`ProofLabelSourceCollector` / `LabelResolver` APIを`mizar-test`でprivateに
consumeする。exact fail fixture 2件、sidecar 2件、covered trace row 2件を
追加し、`crates/mizar-test/tests/metadata.rs`のfrozen active-count/CLI
assertion 4件をdeclaration stage `5`から`7`へ更新する。このmoduleと全
resolver production/API surfaceは変更しない。countはplan `421/389`、
pass/fail `228/193`、active
parse/declaration/type/proof `101/7/198/1`、warnings/errors `23/0`。

public codeは空のままで、routeはprivate key
`declaration_symbol.label.proof_scope_confinement`を使う。B5Cはconfinement
negative 2件だけを閉じ、R-G007はimport/name/dot-chain/other
label-reference coverageについてopenのまま。test、implementation、
source/documentation reviewと全verification gateは完了し、independent
final qualityは**NO FINDINGS**、全9 hard gates PASS、score capなし、valid
`100/100`。task-only cached-diff review、dedicated B5C commit
`33ac57e96f048dc40559565f54369cac854409a7`、post-commit fresh inventoryは
完了済み。

### Checker Task 263R arena preservation

later Task-263R implementationは`symbols`内でalready-collected declaration-shell
parent relationを読み、`SurfaceResolvedArena`、id、validation、lowering、diagnostic、
public APIを変更しない。new test 2件はexisting extractor outputを使い、dummy AST/
arena idをfabricateせず、R-032A/R-032B/B5C contractはclosedのまま。

## Source Theorem Semantic AST
`source_theorem_resolved_ast(&SurfaceAst, &SurfaceResolvedArena, &SymbolEnv) -> Result<Option<ResolvedAst>, String>` は以下の閉じた source profile の semantic snapshot を既存型だけで組み立てる。完全 ModuleResolver/signature/publication producer にはしない。
最初に source_theorem_builtin_type_reference_candidates の全入力 error/None をそのまま継承し、実 source_theorem_label_reference_candidates 結果も取得する。未供給 producer を空 table で置き換えず、既存検証を使って元 structural receipt は変更しない。
変数 lookup 前に全保存 node と直下 child を default-deny で網羅する。Root/CompilationUnit/ItemList、private VisibleItem/VisibilityMarker、単純 JustificationClause/ReferenceList/Reference は継承した正確な owner/citation shape を使う。item は theorem/lemma のみで import/export directive は存在しない。Root flat token は同じ元 token ID の再掲であり別の意味 use ではない。token は leaf とする。
Theorem/lemma は role keyword、継承検証済み label Identifier、colon、FormulaExpression 一件、ProofBlock 一件、末尾 semicolon だけとする。継承 open/assumed theorem は先頭 status keyword を持ち ProofBlock を持たない。private wrapper は既存の正確な private marker と theorem のみ。他の owner child は未対応であり、定理の妥当性を判定する規則ではない。
ProofBlock は proof/end token と直下 LetStatement/ConclusionStatement のみ。let は let・QualifiedVariableSegment 一件・semicolon、conclusion は thus・Proposition 一件・任意の継承単純 JustificationClause・semicolon とする。Proposition は FormulaExpression 一件のみ。compact/label/nested proof/condition/他の statement は未対応。
FormulaExpression は Universal QuantifiedFormula または BuiltinPredicateApplication 一件のみ。universal は for・QuantifierVariableSegment 一件・holds・直下 BuiltinPredicateApplication、各 variable segment は Identifier 一件・be/being・TypeExpression 一件とする。型は継承 bare set/object。equality は TermExpression・ReservedSymbol =・TermExpression、各 term wrapper は bare TermReference または NumeralTerm 一件とする。前者は Identifier 一件、後者は Numeral token 一件で、TermExpression・その唯一の child・末端 token は同じ非空の元範囲とする。他の formula/term/qualified/application/template/type/name-bearing shape は拒否し、数学的意味は追加しない。
shape admission 後に元 AST/module/unaugmented env で既存 SourceVariableScopeResolver::resolve_occurrences を呼ぶ。enum error は bare Debug で新 API 内部 String に写し、Display/public code/既存 caller は変更しない。segment binder token と実 Quantifier/Let binding row、bare TermReference node/token と実 Term reference row/target を node/range/spelling の一対一対応で確認する。scope は既存独立 local-binding family のままで、SymbolId や通常 NameRef 行を捏造しない。
全保存 Identifier token を継承検証済み theorem label slot、実 join 済み binder、bare occurrence child または実単純 citation site だけで網羅する。実 scope binding/reference と name/label table batch 全体の網羅を要求し、範囲一致だけを node identity にしない。余分・未分類 role は snapshot 全体を拒否する。reachability/nonroot-sharing/source/range/recovery は既存 structural check を使う。
元 dense ResolvedArena node を元順に clone し root/kind/child ID と順序/recovery/structural origin 全てを保持する。実 name/label table id を実 mapped site に一度だけ付け、既存結果に対応する NodeResolutionState（resolved/unresolved/ambiguous/deferred）を付ける。他 node は local を含め NotApplicable/no-key のままで local outcome は独立 scope に残す。table entry/ID/site/origin は階層的 label origin もそのまま保持し、flat node origin に書き換えない。
全 profile table と directive 不在を証明した ResolvedImports で既存 ResolvedAst::try_new を返す。既存 arena/AST constructor Display error は内部に伝播する。SurfaceResolvedArena を semantic に変更せず、ID 推測・出所置換・実 table 行欠落・未対応 node/edge/identifier role の無視は禁止。実 name/label 不在 source だけが全 admission 後の実空 batch を使う。
既存 labels/tests.rs に source_theorem_resolved_ast_* 二 family だけを追記し、実 Frontend helper は変更せず再利用する。元 private/public theorem・lemma・open/assumed と実 object/mixed/numeral-only source を使い、literal use site・mapped ID/key/state・全 table・元 node field/origin/root・実 unresolved citation state・replay/入力保持を独立に期待する。実下位 batch 比較は補助とし、lookup/scope matrix は重複しない。
負例は実 AST/env/arena/collector を再構築し、継承 type batch Some を先に示して新 closed shape/edge/identifier role の全体拒否を検証する。対応 use と未対応 formula/term/qualified/template/extra child の混在、隠れた/誤分類 identifier、bare wrapper/range 不一致と既存 structural error を区別する。実未宣言 local failure、継承拒否/error 優先、scope 成功だけでは未対応 name-bearing shape を許可しないことを確認する。正の scope/owner/table/受理状態/current-runtime 認証の捏造は禁止。
未公開 resolver metadata だけである。既存 Checker skeleton が未対応の private VisibleItem を受理可能にせず、型/証明妥当性、profile 外通常名、完全 env/index/signature/body-free summary/diagnostic producer、codec/runtime/source 認証、service activation/phase15/witness/footprint/reuse/cache/Doc と Steps6–8 は別 owner の作業に保つ。
