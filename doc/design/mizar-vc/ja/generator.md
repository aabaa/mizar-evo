# Module: generator

unary descriptor は contract-free の範囲を保ち、保存された caller ensures があると後続の証明義務・既存 identity の生成前に拒否する。

限定 theorem bridge は既存 Core seed handoff・seed intake・candidate 正規化を使う。
lemma 引用の実際の終端証明義務と symbolic premise を保持し、VC を kernel 受理にしない。

> 正本は英語です。英語版:
> [../en/generator.md](../en/generator.md)。

## 目的

この module は `mizar-vc` の phase-11 VC generation を仕様化する。

generator は task 4 の `SeedIntakeTable`、immutable な `CoreIr`、immutable な
`ControlFlowIr`、source/core provenance、proof hint、verifier policy input を
消費する。後続 task 8 が normalize、classify、seed へ map back し、deterministic
`VcId` を割り当てる generation candidate を生成する。source syntax の parse、missing
checker payload の復元、VC discharge、ATP backend 呼び出し、proof validation、
artifact publication、registration acceptance は行わない。

Task 5 は仕様のみである。theorem/definition と registration-style correctness VC の
Rust source は task 6、algorithm VC generation は task 7、normalization、classification、
`VcId` assignment は task 8 が担当する。

## この仕様の gap 分類

| ID | 分類 | 証拠 | 扱い |
|---|---|---|---|
| GEN-G001 | `spec_gap` | task 5 より前に `generator.md` は存在せず、tasks 6-8 には generation contract が必要である。 | この task は Rust source なしで英語/日本語 generator spec を作成する。 |
| GEN-G002 | `external_dependency_gap` | `mizar-core` は現在、registration、redefinition、reduction correctness をすべての registration-style condition 向けの dedicated payload ではなく、利用可能な definition/checker seed と provenance を通じて運ぶ。 | 既に存在する explicit core/checker seed と provenance からのみ registration-style correctness VC を生成する。dedicated payload が欠けている場合は fabricated obligation ではなく `DeferredExternal` または no-VC record とする。 |
| GEN-G003 | `test_gap` / `source_drift` | tasks 6-8 より前に `src/generator.rs` や generator tests は存在しない。 | この仕様は implementation task の behavior と test obligation を名付ける。task 5 は Rust source を変更しない。 |
| GEN-G004 | historical `external_dependency_gap`; exact exception resolved | Task 31 より前は active source-derived `proof_verification` `.miz` runner support と extraction seam が利用不能だった。 | tasks 6-8 は explicit core/control-flow payload 上の Rust fixture を使った。Task 31 は exact Task-180 source-derived exception を追加し、broader corpus activation は task 15 と source-VC decomposition のもとで deferred に保つ。 |
| GEN-G005 | `external_dependency_gap` | `ObligationSeed` は first-class theorem status dependency metadata や dedicated registration/redefinition/reduction correctness payload field をまだ露出していない。 | Task 6 は upstream fixture が供給する namespaced explicit `CoreProvenance` marker だけを保持する。marker がない場合は seed kind / status に従って通常 candidate または visible no-candidate record になり、label、generic path、source text からこれらの semantics を推測してはならない。 |
| GEN-G006 | `external_dependency_gap` | 現在の `ObligationSeedHandoff` は contract、assertion、invariant obligations 用の flow-site metadata と goal formula を持つが、call-precondition、branch、match、range-loop、collection-loop、term-derived termination schema、authenticated partial-call termination evidence、complete ghost-isolation metadata はまだ公開していない。 | Task 7 は `ControlFlowObligationSite` metadata と goal formula を持つ explicit flow-derived seed row だけから candidate を生成する。欠けている proof family/zero-VC/static integration payload は fabricated VC ではなく visible no-candidate/deferred record に保つ。 |
| GEN-G007 | `source_drift` / `test_gap` | task 7 後の Rust source には task-6/task-7 の pre-normalized candidate はあるが、final `VcSet` normalizer、documented `VcKind` ordering rank、dense `VcId` assignment、normalizer tests はない。 | Task 8 は normalizer を実装し、下記の stable classification order を文書化し、dense id、seed accounting、duplicate rejection、deferred status preservation、expanded-mapping validation、stable rendering input の Rust test を追加する。 |
| GEN-G008 | `deferred` | Status transition、deterministic discharge、dependency slice、ATP translation、kernel/proof/cache/corpus integration、source-derived corpus runner activation は後続 module spec または未提供 external seam に依存する。 | Task 8 はそれらを out of scope として記録し、discharge、transition、slice、translation、publish、external integration record の fabricate を行わず existing status を保持しなければならない。 |

Task 5 では `doc/spec`、`.miz` fixture、expectation、traceability metadata を変更しない。
この文書は既存 architecture/spec requirement を精緻化するものであり、新しい language
semantics は導入しない。

## 入力と出力

必須入力:

- すべての handoff row が 1 回 intake-accounted された validated `SeedIntakeTable`;
- immutable `CoreIr` の proof skeleton、theorem proposition、definition correctness
  payload、proof hint、formula、source map、provenance;
- immutable `ControlFlowIr` の algorithm context、structured exit、contract site、
  loop metadata、ghost/runtime fact、termination metadata;
- upstream payload に含まれる場合の explicit registration、redefinition、reduction、
  checker、cluster、reduction-trace reference;
- status、premise restriction、local unfolding、computation request、open/assumed
  handling に影響する verifier policy input。

Generator output は normalize 前の candidate set である:

- stable seed reference、owner reference、generated formula reference、local context、
  symbolic premise ref、proof hint、source/core provenance、anchor ingredient を持つ
  candidate VC record;
- split、instantiated、schema-created formula 用の VC-local generated formula table;
- zero、one、expanded candidate cardinality を明示する seed-to-candidate bookkeeping;
- task 8 が消費する deterministic sort key と classification ingredient。

candidate set は final `VcIr` ではない。concrete `VcId`、final canonical ordering、
final `SeedAccountingTable`、discharge evidence、dependency slice、ATP/backend text を
外へ出してはならない。

## 全体 generation 規則

generator がしなければならないこと:

- explicit な `CoreIr`、`ControlFlowIr`、seed、provenance、policy payload だけを消費する;
- task 4 の handoff order を input evidence として保持しつつ、task 8 用に stable canonical
  sort key を提供する;
- required formula、source、owner、context、provenance data が欠ける場合は fail closed する;
- skipped、invalid、deferred、policy-open、missing-payload case を visible
  candidate/status/accounting record として表す;
- `NeedsAtp` 行き obligation は full local context と proof hint を持つ concrete candidate
  として保つ;
- generated formula を provenance と generation schema version 付きで VC-local table に置く;
- `CoreIr`、`ControlFlowIr`、seed handoff、upstream source map を mutate しない;
- hash-map iteration、worker completion order、backend availability、local absolute path、
  timing に依存しない。

generator がしてはならないこと:

- core/control-flow payload がない theorem、definition、registration、reduction、
  algorithm obligation を raw syntax から推測する;
- registration activation を proof acceptance に変える;
- unavailable registration、redefinition、reduction correctness condition を downstream
  resolution の fallback として利用可能にする;
- local context、disabled seed、policy-open obligation、deferred external gap を silent drop する;
- ATP encoding、backend process option、proof certificate、cache hit、kernel acceptance、
  artifact schema を選ぶ。

## Local Context Construction

すべての candidate VC は self-contained local context を持つ。ATP translation は source syntax
を読んだり semantic context を再構築したりせずに candidate を encode できなければならない。

obligation site で明示的に利用可能な場合に必要な context ingredient:

- binder declaration、normalized binder role、type predicate、sethood fact、
  non-emptiness fact;
- proof assumption、current thesis fact、local label、diffuse-proof fact、
  contradiction assumption、scoped witness;
- `by` justification、grouped citation、bulk citation、local proof label 由来の symbolic
  citation;
- checker fact、generated fact、`qua` evidence、registration trace、cluster trace、
  reduction trace;
- `ControlFlowIr` 由来の algorithm path condition、branch fact、loop invariant、
  hidden immutable loop metadata、post-havoc fact、structured exit context;
- definition opacity input、permitted local unfolding request、reduction policy input、
  `by computation` request;
- status、dispatch、premise limit、computation limit に影響する verifier policy input。

context entry は source/core provenance と canonical context sort key を持つ。key は insertion
order に依存せず、task 8 が local-context fingerprint を計算できる程度に stable でなければならない。
unknown または incomplete context は empty context として扱わない。candidate を conservative、
deferred、または diagnostic 付き error にしなければならない。

## 前提受入れの境界

`VC-PREMISE-ADMISSIBILITY`は、生の義務生成、ソース上の前提許容性、論理的証拠検査を別の責務として扱う。整合するVC/contextハッシュ、先行行ID、SAT反駁だけでは前提のソース意味論を認証できない。

### ソース由来と対応経路

| 由来 | 受入れと保持する文脈 | 対応する受理境界 |
|---|---|---|
| 局所型Guard／定理引用 | Checker/Coreは解決済み束縛変数、set Guard、ソース順序と引用先を保持し、`generate_source_theorem_vcs`は元の文脈・依存を保持する。 | `build_source_theorem_kernel_handoff`は生のグラフ全体を再生成し、set型の反射律だけを許す。先行引用の所有者・文脈を検査するが、検査する強い局所シークエントの前提はset Guardだけで、引用は元のtarget identityに残る。一般的な先行主張の採用ではない。 |
| 登録／透明な属性定義 | `check_source_existential_registration_proof`はソース、typed arena、symbolsを認証する。loweringと専用generatorは定義所有者、仮引数から実引数への代入、object Guard、ソース順序と登録correctness leafを保持する。 | `prove_source_existential_registration`は全leafを通常Kernelと現在policyで検査してからaccepted activationを作る。falseな本体で述語を定義しても、その本体を周囲の事実として仮定しない。一般的な条件付き登録と宣言時の属性付き型inhabitationはこの限定経路の対象外。 |
| Algorithmの経路・状態／先行assertion | ソース検査、Core/CFGと状態投影はalgorithm/statement所有者、不変入力、現在・snapshot値、代入事実、分岐Guard、loop文脈を保持する。`PendingAlgorithmAssertion`は同じflow/algorithm内の正確な先行goalを指す。 | VC検証は論理式・所有者・ソース順序を検査する。決定的dischargeはpending assertionを使わず、dependency sliceはsupport未解決とする。state Kernel handoffはassertion付きprofileを拒否する。生の条件付き生成からその連鎖のclean acceptanceは得られない。 |
| Native direct return | 認証されたソース/Core requestは元のGuard、束縛変数、不変の実入力、witness、algorithm/CFG/return位置、義務identityを保持する。 | Native Kernel規則は渡された型付き入力・環境前提の下で条件付き。Proof adoptionは元requestとの一致、Core arenaとの関連、snapshot、現在policyを検査する。direct-return全体の受理にはE1 typing・single-valuedness・inhabitation、E4 return、E2 correctnessが全て必要。局所的成功だけでは足りない。 |
| Native unary child/caller | 限定caller-ensures E4経路は元requestを認証し、同じCore内でcalleeの存在命題を検査してからcallerのreturnを合成する。 | `accept_source_unary_caller_ensures`は元のcaller E1/E2/E4 adoptionをrequest/Core関連と現在policyの下で全て要求する。このchild依存の合成でもcurrentnessはcaller責務であり、symbol・status・一般的な公開権限は与えない。 |
| import/core事実 | 汎用ATP投影はimport、局所仮説、引用前提、生成論理式を区別し、未対応の前提classを拒否する。 | Kernelはimport文・status・projectionと局所identityを不変なcaller contextに照合する。依存artifactの真正性とソース上の許容性はcallerの責務であり、汎用APIから一般的なソースimport・局所証明経路の対応は導けない。 |
| Policy入力 | Verifier policyはschedule、許可する証拠、taintとstatusを制御し、そのidentityはadoption/reuseに参加する。 | Policy入力は追加の論理公理ではない。汎用status projectionは選択証拠と渡された依存metadataを消費し、ソースの前提閉包を再構築しない。 |

実装所有者：[Checker registration](../../../../crates/mizar-checker/src/registration_resolution.rs)、[Core lowering](../../../../crates/mizar-core/src/elaborator.rs)、[VC generation](../../../../crates/mizar-vc/src/generator.rs)、[VC validation](../../../../crates/mizar-vc/src/vc_ir.rs)、[discharge](../../../../crates/mizar-vc/src/discharge.rs)、[dependency slicing](../../../../crates/mizar-vc/src/dependency_slice.rs)、[source handoff](../../../../crates/mizar-vc/src/kernel_evidence_handoff.rs)、[ATP projection](../../../../crates/mizar-atp/src/translator.rs)、[Proof adoption](../../../../crates/mizar-proof/src/status.rs)。

### 検査・公開・再利用

[Kernelのtrust model](../../mizar-kernel/en/soundness_argument.md#trust-model)は真正な不変caller contextを要求する。通常検査はtarget/polarity、正確な論理式・由来identity、import、代入、自身のSAT反駁を検査する。渡された正確なスコープにおける正当な矛盾仮説は許される。充足性検査やfalse前提の禁止ではソース上の許容性を代替できない。Native Algorithm規則は担当する操作入力を検査するが、完全に独立したsource-to-FOL検査器ではない。

限定された[Driver candidate経路](../../../../crates/mizar-driver/src/frontend_adapter/candidate.rs)は元のsource/Core/VC parentと不変Kernel contextを再構築する。[Artifact publication](../../../../crates/mizar-driver/src/frontend_adapter/artifact.rs)は限定ソースmoduleの全定理item、selected root、policy、witness関連を検査してからaccepted文を公開する。汎用status projectionはこのmodule全体の受理gateではない。[Cache validation](../../../../crates/mizar-cache/src/proof_reuse.rs)は現在のowner由来context・依存/status/policy/schema metadata・footprint完全性を検査し、誤って受け入れた前提を証明する機能は持たない。Native adoptionのcurrentnessと真正な環境前提はcaller責務。汎用artifact decodeは構造・identity・witness関係を検査し、ソース意味論を再検証しない。Driverの保存candidateは別途replayする。Proof-reuse schedulingは未接続で、限定定理phaseは不完全な依存footprintのため`NoKey`を使う。Cache fixtureは実際のsource-proof復元テストではない。

### 回帰と未対応の境界

| 監査class | 既存境界と残るcoverage |
|---|---|
| 不当なfalsum／先行主張を介する混入 | 真正な登録candidateテストはfalseな定義本体に対するcorrectness goalを拒否し、source handoffは変更されたグラフを拒否する。一般ソース証明で、metadataを完全に一致させて意味論的に不当なfalse前提を注入する経路のテストではない。そのソース受入れ経路が未対応。 |
| Scope・状態・Guard・推移的support | 真正なAlgorithmテストは代入/snapshot文脈とassertion profile拒否を扱い、pending assertionの正確な所有者・順序・goal検査にはunit fixtureもある。一般的な入れ子局所仮説と推移的な条件付き主張の採用は未対応。 |
| 宣言・stageの誤り／早過ぎる公理 | 登録proofがactivationに先行する。限定mode requestは宣言所有者・位置・文脈を認証し、builtin setだけを許す。一般的な属性付き宣言とmodel-extension順序は`DEF-INTRODUCTION-ORDER`の責務であり、use-siteハッシュ検証の責務ではない。 |
| Pending/failed proof／古いreuse | 真正candidate・publication・native adoptionテストは入力変更、異なるsnapshot/Core関連、拒否policyを検査する。汎用Kernel/import/cache mismatch fixtureは各局所契約のテストで、ソース前提の真理のテストではない。 |
| 正当な矛盾仮説 | Kernelの条件付き論理規則を維持する。上記の限定profileから一般ソースの局所矛盾仮説の受入れ経路は確立されず、汎用証拠fixtureからそのE2E対応は主張できない。 |
| 正当化された先行条件付き主張 | ソース定理引用はidentityに残るが強い検査シークエントには不要で、pending assertionは採用されず前提依存を保持する。実際に前提へ依存する受理済みの先行定理/assertion連鎖は、将来の所有producerに対する回帰gap。 |

既存の真正テスト所有者：[registration](../../../../crates/mizar-test/src/runner/tests/source_registration.rs)、[Algorithm state](../../../../crates/mizar-test/src/runner/tests/source_algorithm.rs)、[native return/adoption](../../../../crates/mizar-test/src/runner/proof_verification/term_proof_tests/source_algorithm_return.rs)、[unary caller](../../../../crates/mizar-test/src/runner/tests/algorithm.rs)、[Driver candidates](../../../../crates/mizar-driver/tests/source_load/native_theorem_candidate.rs)。direct-returnテストは実際のfrontend/checker/loweringを使う。unary caller evidenceテストはrunner構築のtyped adapterも使うowner単位の検査で、Driver全体のE2Eではない。Kernel/Cacheのfixtureのみのcontrolもこの区別を維持する。

`FOL-OBLIGATION-EXPORT`はこれらの由来、元と検査対象のシークエント、正確なGuard/論理式、束縛変数・状態代入、source/event/signature stage、必要supportと未解決statusを保持する必要がある。一般的な段階的origin証明、完全なmodel-extension admission、ソースimport閉包、条件付き主張の一般的合成はここでは未対応。このinventoryは新たな受理経路、export API、owner gate、coverage creditを与えない。

## Step 3: Theorem And Definition VCs

Theorem、lemma、proof-step、terminal-proof candidate は `CoreIr` 内の explicit proof skeleton と
terminal goal から生成する。

Generation rules:

- core proof context から theorem binder と type predicate を instantiate する;
- terminal proof obligation の goal として current `thesis` を保持する;
- proof assumption と scoped witness は owning block 内だけに保持する;
- `by` justification 由来の cited premise を symbolic `PremiseRef` として保持する;
- clean、non-clean、open、assumed、conditional theorem check 用に theorem status dependency を保持する;
- proof hint、local unfold request、computation request は backend dispatch decision ではなく
  symbolic hint として記録する。

Definition correctness candidate は explicit core definition-correctness payload からのみ生成する。
supported correctness family は existence、uniqueness、coherence、compatibility、consistency、
reducibility と、upstream seed がその condition を名付ける場合の definition-specific
sethood / non-emptiness obligation を含む。generated formula は definition owner、
correctness kind、source/core provenance、seed reference、generation schema を持たなければならない。

ordinary theorem、proof-step、definition-correctness、checker-initial の eligible seed は、この
仕様または後続 owning spec が explicit expansion schema を定義しない限り 1 candidate を生成する。
conjunction split、schema instantiation、generated helper formula は VC-local generated formula
table と task-8 seed mapping に表現しなければならない。

## Generated Core Obligation VCs

Generated core obligation candidate は explicit core seed kind からのみ生成する。必須 family:

- generated non-emptiness obligation;
- explicit upstream handoff が運ぶ generated sethood obligation。これは existing
  task-6/task-8 payload/kind の compatibility であり、Task-30 source-derived generator
  の authority ではない;
- generated Fraenkel membership axiom。

これらの candidate は、seed が core formula を名付けている場合はそれを使い、generator が
explicit core payload から schema を instantiate する必要がある場合は VC-local generated
formula を使う。candidate は seed kind、owner、source/core provenance、local proof path、
semantic origin、generated-formula schema を保持しなければならない。generated-obligation
payload が欠けている場合は `DeferredExternal` または visible no-VC mapping とする。generator は
それらを source syntax から再構築してはならない。

各 generated core obligation seed は、後続 owning spec が explicit expansion schema を定義しない
限り 1 candidate を生成する。Task 8 は concrete seed-to-VC mapping を記録し、duplicate ownership
を deterministic に拒否する。

## Registration-Style Correctness VCs

Registration-style correctness は explicit core/checker payload が存在する場合に限り、
registration、redefinition、reduction condition を扱う。generator は registration activation、
inferred attribute、raw source syntax から欠けている correctness obligation を合成してはならない。

explicit payload が存在する場合、candidate kind と provenance は次を区別しなければならない:

- existential cluster existence;
- conditional / functorial cluster coherence;
- core/checker seed が運ぶ redefinition compatibility または coherence;
- reduction `reducibility` equality のみ。simplification-order、size、variable-occurrence
  rule は invalid registration を reject する structural registration-time check で、proof VC
  にはならない;
- registration-style owner を provenance が識別するが正確な将来 seed kind がまだ安定していない
  checker-initial carried obligation。

registration-style candidate の規則:

- registration label/FQN、owner item、activation boundary、correctness condition は provenance
  であり、proof acceptance ではない;
- pending または failed correctness は downstream resolution に unavailable のままでなければならない;
- unavailable dedicated registration/redefinition/reduction payload は concrete reason 付きの
  `DeferredExternal` または visible no-VC mapping として記録する;
- reduction trace は upstream payload が applied rule を明示的に記録する場合に限り context または
  premise evidence として参照できる。

## Step 4: Algorithm VCs

Algorithm candidate は `ControlFlowIr` とそこから準備された algorithm seed row から生成する。
generator は language spec の structured Hoare-style schema に従い、source text から control flow
を再構築してはならない。

完全な algorithm VC model は次の candidate family を含む。

- 各 algorithm call の call precondition;
- すべての return edge と algorithm contract exit の postcondition;
- assertion obligation;
- 順序付き branch/match context、`otherwise` と partial の暗黙的 fail。
  match-exhaustiveness VC と旧 `exhaustive` 構文は作らない;
- while-loop invariant entry、preservation、break、continue、decreasing-measure obligation。
  normal exit は successor context で、exit VC ではない;
- `to` と `downto` の両方に対する range-loop positive-step、invariant-entry、
  invariant-preservation obligation。bound/hidden index は context で standalone VC ではない;
- collection-loop finiteness、processed-set、invariant-establishment、
  invariant-maintenance、order-independence obligation;
- call graph component と decreasing measure ごとに grouping された recursive /
  mutually recursive termination obligation;
- partial body-call の継続には fresh `returns` と postcondition fact を保持する。
  terminating caller は正常返却証拠を別に要求する (§20.13.1);
- ghost-only Pick site を含むすべての set-based / type-based Pick site 向けの Pick
  non-emptiness obligation;
- ghost-isolation static check と ghost-only `Pick` erasure record。isolation は
  `GhostErasureSafety` proof VC を作らない。

Algorithm context が保持しなければならないもの:

- assignment の pre-state から得られる old-state assignment fact;
- resolved lvalue path 由来の field-update alias identity;
- may-write location を forget / freshen しつつ immutable hidden loop value を保持する post-havoc loop context;
- loop の normal-exit `not C` fact を加えない break exit;
- measure が存在する場合に invariant と decreasing check を持つ continue exit;
- range-loop hidden value `a0`、`b0`、`s0`、`S0`、hidden exit index;
- explicit non-emptiness / type-inhabitation obligation を持つ fresh site-local logical
  value としての Pick binding;
- logical verification context 内だけの ghost fact。runtime dependency にはしない。

Task 7 は、現在の flow-derived handoff row が explicit `ControlFlowObligationSite` metadata と
goal formula を持つ subset、つまり requires、ensures、assertions、supported
loop-invariant phases だけの concrete generator implementation を所有する。残りの listed
family は、upstream payload と generated formula schema が明示的に公開されるまで visible
no-candidate/deferred record に保つ。

### Staged set copies

`generate_set_copy_conditions` は CFG 検査後の単一の Core 本体を扱う。
利用側は組込み set のガードと契約の範囲を検査し、各義務の種類、元の式 ID、局所的な値 ID の組を受け取り、等式を確認する。
検査がすべて成功した場合のみ結果の引数位置を利用できる。証明、再利用可能な成果物、E4・E5 の認定は生成しない。

各引数に異なる値 ID を割り当てる。複製先は次の代入まで同じ値を表す。
入口で各不変条件の等式を連言ごとに検査する。任意のループ先頭で書込先だけを新しい値とし、不変条件の等式で同じ値をまとめる。
恒等写像から開始して代入順に W(代入先) をその時点の W(代入元) に更新する。ガードが真という情報を使わずにこの置換で保存を検査する。

不等ガードの各変数 v は k 回の反復後に先頭の W^k(v) の値を持つ。正の k で両辺の値が等しくなることを要求し、
等しくならずに束縛 ID の組が再出現した場合は拒否する。早く抜けた場合に残りの反復は不要。
0 回の場合も含め、先頭に偽ガードの等式だけを追加して後続へ進み、実際の戻り値の全等式を検査する。
ループ内呼出し、入れ子制御、他の論理式や一般の停止性は対象外。

## Controlled Definition Unfolding

generator は `CoreIr` と proof hint からの explicit policy を通じてのみ definition unfold または
simplify してよい。

許可される入力:

- definition opacity / transparency metadata;
- proof hint 由来の local unfold request;
- resolution trace または checker payload に明示された reduction registration;
- discharge/computation policy が limit を固定するまで symbolic に保たれる computation request。

Unfolding output は source/core provenance 付きの generated formula または premise ref として表す。
explicit policy が unfolding を許さない場合、generator は opaque boundary を保持しなければならない。
traversal order、definition body の global availability、ATP convenience を使って goal を強めてはならない。

## Step 5: Normalization And Classification Handoff

Task 8 が final canonicalization、classification、`VcId` assignment を所有する。generator は
その task に必要な入力を供給する:

- module、owner、source/core provenance、seed canonical key、generation schema、expansion index
  に基づく stable candidate sort key;
- upstream API が提供する場合の normalized binder と local-context ingredient;
- explicit `VcKind` classification ingredient と priority hint;
- stable reference で sort された symbolic premise、または sorting input が incomplete な場合の
  conservative marker;
- generated formula provenance と schema version;
- candidate なし、1 candidate、dense zero-based expansion index を持つ expanded candidate という
  seed-to-candidate cardinality;
- required anchor ingredient が unavailable な場合の incomplete-anchor marker。

Task 8 はこれらの candidate を canonical `VcIr` に変換し、dense within-snapshot `VcId` を割り当て、
final `SeedAccountingTable` を作成し、duplicate を deterministic に拒否し、fingerprint input を
準備する。candidate key、source range、将来の `VcId` の一致は編集横断 proof reuse ではない。

## Task 6 Implementation Slice

Task 6 は最初の source module `src/generator.rs` を、explicit core seed family だけに対して
実装する。public surface は validated `SeedIntakeTable` と対応する `ObligationSeedHandoff`
から構築される normalize 前の `CoreGenerationCandidateSet` である。

Task 6 candidate が保持するもの:

- handoff id、seed origin、seed status、stable candidate sort key、schema version;
- 選択された `VcKind`、source reference、owner、local proof path、label、semantic origin、
  local context、symbolic premise、proof hint、goal formula、open status、provenance、
  incomplete anchor;
- skipped、deferred、error、missing-goal、後続 generator task が所有する seed kind 向けの
  no-candidate record。

candidate を生成する前に、Task 6 は同じ `ObligationSeedHandoff` から seed-intake table を
再計算し、供給された `SeedIntakeTable` と完全に一致しない場合は要求を拒否する。これにより
stale、partial、reordered、その他 mismatch のある intake が obligation を silent omission
したり復活させたりすることを防ぐ。

Task 6 が対応する active seed kind:

- `TheoremProof`;
- `DefinitionCorrectness`;
- `CheckerInitial`;
- `GeneratedNonEmptiness`;
- `GeneratedSethood`;
- `FraenkelMembershipAxiom`。

`AlgorithmContract`、`AlgorithmTermination`、`GhostErasure` の active seed は、task 7 まで
visible `DeferredExternal` no-candidate record として表す。Task 6 は final `VcId` の割り当て、
final `VcSet` の構築、algorithm VC generation、`Open` / visible no-candidate record を超える
status transition、dependency slice 計算、obligation discharge、ATP 呼び出し、corpus fixture
activation を行わない。

Task 6 の stable candidate sort key は module、generation schema、owner、seed canonical key、
source、core provenance、dense expansion index、handoff id、candidate kind から構築する。
Context entry は dense context id を割り当てる前に core formula id で sort する。元の context
insertion order は duplicate formula reference の tie-breaker としてのみ使う。

Registration-style correctness は `vc-registration-style:registration`、
`vc-registration-style:redefinition`、`vc-registration-style:reduction`、
`vc-registration-style:explicit-core-seed` のような namespaced explicit `CoreProvenance`
marker だけから検出する。label、generic local path、semantic-origin text だけでは seed を
registration-style correctness と分類しない。それ以外の `DefinitionCorrectness` と
`CheckerInitial` は通常の core/checker candidate または visible no-candidate record のままにする。

`vc-theorem-status:clean`、`vc-theorem-status:non-clean`、`vc-theorem-status:open`、
`vc-theorem-status:assumed`、`vc-theorem-status:conditional` のような explicit theorem status
dependency marker は、candidate local context の `VerifierPolicyInput` entry として保持する。
theorem-status payload がない場合、label、path、semantic origin、source text から捏造しない。

Task 6 は upstream provenance が explicit `vc-proof-goal:terminal` marker を含む場合に限り
terminal proof goal candidate を出す。それ以外の `TheoremProof` seed は proof-step candidate
のままである。Task 6 は explicit `vc-unfold:*` provenance marker が local unfolding を許す場合に
限り、local definition unfold request を作成する。

## Task 7 Implementation Slice

Task 7 は explicit flow-derived handoff row から algorithm candidate を生成するよう
`src/generator.rs` を拡張する。入力は immutable `ControlFlowOutput` を含めてもよく、
generator は flow-derived seed の `ControlFlowObligationSite` が参照先 `ControlFlowIr`
に属することを検証し、明示 CFG metadata から loop-invariant phase を分類する。raw source
text、label、generic semantic-origin string は algorithm payload ではない。

Task 7 は task-7 seed-intake rule が row を eligible としたうえで、次の条件がすべて
成り立つ場合に限り、deferred flow-derived seed から open candidate を生成してよい。

- row origin が `FlowDerived` である。
- entry が `ControlFlowObligationSite` を持つ。
- 参照先 `ControlFlowIr` が渡された `ControlFlowOutput` に存在する。
- seed kind と site kind が task-7 owned algorithm family を形成する。
- seed が explicit goal formula を持つ。

Seed intake は元の deferred seed status を bookkeeping に保持しつつ、goal-bearing flow row に
eligible one-candidate mapping を使う。生成 candidate には `VcStatus::Open` を使う。Task 8 は
final seed-to-VC mapping を所有し、この status transition を auditable にしなければならない。

Task 7 は explicit goal を持つ次の site mapping を support する。

- `Requires` -> `AlgorithmPrecondition`
- `Ensures` -> `AlgorithmPostcondition`
- `AlgorithmAssertion` と `StatementAssertion` -> `AlgorithmAssertion`
- `AlgorithmInvariant` -> `LoopInvariant { phase: Entry }`
- `LoopInvariant` -> 渡された `ControlFlowIr` が phase を区別するのに必要な loop header
  または exit kind を公開している場合、`Entry`、`Preservation`、`Break`、`Continue` の
  いずれかの `LoopInvariant`

Task 7 は次の case を visible no-candidate record として記録する。

- `ControlFlowObligationSite` を持たない flow-derived algorithm row。
- 参照先 `ControlFlowIr` が入力に存在しない row。
- explicit goal formula を持たない algorithm row。現在の `TerminationMeasure`、
  `PartialTermination`、`GhostPick`、`GhostAssignment` row を含む。
- explicit handoff payload としてまだ存在しない call-precondition、branch、match、
  range-loop、collection-loop、Pick non-emptiness proof family。
- historical ghost-erasure row は spec-backed proof family ではなく、zero-VC/static-check
  integration data とする。

Task 7 の algorithm context entry は symbolic かつ conservative である。site kind、ordinal、
statement、block、loop id、exit id、local id、assignment-effect id、対応する flow id などの
explicit site metadata は `VerifierPolicyInput` record または metadata-only local-context entry
として記録してよい。ただし、それらの formula が handoff または `ControlFlowIr` に存在しない
場合、path condition、old-state assignment fact、alias identity、post-havoc fact、hidden range
value、branch fact、ghost runtime fact を発明してはならない。

Task 7 は Rust fixture が `ControlFlowIr` に必要な `SymbolId` を構築できるよう、test-only
`mizar-resolve` dev-dependency を追加してよい。production `mizar-vc` code は
`mizar-core` と `mizar-session` input に限定される。

## Task 8 Implementation Slice

Task 8 は task-6/task-7 の pre-normalized candidate set を final `VcSet` data に
normalize する。`VcId` は current build snapshot 内でのみ dense に割り当て、concrete VC は
stable classification rank、candidate sort key、handoff id の順で ordering し、final
seed accounting row は handoff id 順に構築する。

Task-8 の `VcKind` classification rank:

1. `TheoremProofStep`
2. `TerminalProofGoal`
3. `DefinitionCorrectness`
4. `RegistrationStyleCorrectness`: `Registration`, `Redefinition`, `Reduction`,
   `ExplicitCoreSeed` の順
5. `CheckerInitial`
6. `GeneratedNonEmptiness`
7. `GeneratedSethood`
8. `FraenkelMembershipAxiom`
9. `AlgorithmPrecondition`
10. `AlgorithmPostcondition`
11. `CallPrecondition`
12. `AlgorithmAssertion`
13. `LoopInvariant`: `Entry`, `Preservation`, `Break`, `Continue`, `Exit` の順
14. `RangeLoop`: `PositiveStep`, `RangeBound`, `HiddenIndex` の順
15. `CollectionLoop`: `Finiteness`, `OrderIndependence` の順
16. `Termination`
17. `PartialTermination`（existing validation/sort shape のみ。current canonical spec から
    source-generate しない）
18. `GhostErasureSafety`（existing validation/sort shape のみ。ghost isolation は static
    check で source-generated VC ではない）
19. `PolicyDeferredTraceability`

将来の `VcKind` variant は、generator が emit する前に owning spec task によって末尾に追加する。
Task 8 は既存 candidate sort key を stable tie-breaker と duplicate-detection key として扱い、
kind classification semantics の唯一の供給元にはしない。

Task 8 が support するもの:

- concrete task-6/task-7 candidate ごとの `One` mapping。
- visible no-candidate record ごとの `NoConcreteVc` mapping。
- 既存 `VcSet` の `Expanded` mapping shape の validation。ただし explicit expansion schema
  が導入されるまでは、task-8 generator family は expanded candidate を作らない。

Normalization は duplicate candidate sort key と duplicate seed ownership を決定的に拒否する。
source reference、local context、symbolic premise、proof hint、status、provenance、
incomplete anchor、intake/generation が記録した元の `seed_status` を保持しなければならない。
normalization provenance は追加してよいが、VC discharge、policy status transition、
dependency slice 計算、ATP 呼び出し、corpus fixture activation、新しい algorithm payload family
の追加は行ってはならない。

## Task 20 reuse-identity wiring

Task 20 は milestone 内の generated-obligation reuse identity wiring を完成させる。
concrete generated candidate ごとに、generator は stable な source-shape、canonical-goal、
canonical-context hash marker を持つ `ObligationAnchor` を構築しなければならない。
generator-owned source-shape hash は source-shaped provenance が利用可能な場合に available
になり、stable な source-shaped ingredient を使い、`VcId`、source range、`SourceId`、handoff id、
candidate sort key、dense owner row id を除外する。Canonical goal/context hash marker は、
参照される formula と context entry の stable payload を `mizar-vc` が持つ場合だけ available
になる。現在の CoreFormulaId-only generator payload は raw upstream row id を hash せず、
incomplete / conservative-unknown のままにする。

Task 20 は cache reuse をそれ自体では許可しない。後続 consumer のために、complete
`ObligationAnchor`、canonical VC fingerprint、local-context fingerprint、dependency-slice
fingerprint、compatible verifier-policy fingerprint、選択された proof-evidence hash という
stable candidate ingredient を供給するだけである。`VcId`、source range、anchor の一致だけでは
引き続き不十分である。

## Task 30 source-derived integration contract

exhaustive contract は
[source_vc_decomposition.md](./source_vc_decomposition.md) を正本とする。VC Task 31 は
narrow Core-aware adapter で exact Task-180 direct terminal proof-node relation を検証してから
candidate を分類する。generic generator は現在 seed handoff しか見ず、real marker-free seed を
`TheoremProofStep` に分類するため、Task 31 は provenance を挿入・変更せず、認証済み構造を
`TerminalProofGoal` に分類しなければならない。

Tasks 32-55 は broader source-derived family をすべて所有する。特に declared entry
`requires` は callee-body context であり source-generated `AlgorithmPrecondition` proof VC
ではない。loop normal exit と range hidden/bound value は explicit canonical formula がない限り
context である。simplification-order/ghost isolation は static check で、source
`PartialTermination` / `GhostErasureSafety` VC は存在しない。
Task 30 は existing `GeneratedSethood` compatibility kind に source-derived family を
割り当てない。explicit mode-declaration sethood は `DefinitionCorrectness` を使い、
Fraenkel sethood は VC ではなく accepted prerequisite evidence である。
`GeneratedSethood` の source generation には将来の canonical authority と最初の real
source が必要である。
generated formula、substitution、binder、path、trace、old-state 表現は最初の real owning family
と共にだけ拡張し、empty infrastructure task を置かない。この canonical rule と異なる current
source behavior は relevant descendant に割り当てた `source_drift` であり、保持する authority
ではない。

## Planned Tests

Task 6 が追加すべき Rust coverage:

- explicit local context と symbolic citation を持つ theorem/proof-step terminal goal;
- clean、non-clean、open、assumed、conditional theorem status dependency の保持;
- 利用可能な existence、uniqueness、coherence、compatibility、consistency、reducibility payload
  と sethood / non-emptiness payload 向けの definition correctness candidate;
- generated non-emptiness、generated sethood、Fraenkel membership axiom seed 向けの
  generated core obligation candidate;
- explicit checker/core payload が利用可能な場合の registration-style correctness candidate;
- unavailable registration-style payload が fabricated candidate ではなく deferred/no-VC として記録されること;
- proof hint と local unfold request が symbolic に保持されること。

Task 7 が追加すべき Rust coverage:

- explicit flow-derived site からの goal-bearing algorithm precondition、postcondition、
  assertion、loop-invariant candidate;
- unavailable call-precondition、branch、match、range-loop、collection-loop、term-derived
  termination、Pick non-emptiness と、Task 30 が source-generated VC ではなく
  evidence-admission/zero-VC/static boundary と分類した historical partial/ghost row の
  visible no-candidate/deferred record;
- explicit flow-site metadata の conservative symbolic context preservation。loop
  header/backedge と break/continue exit classification を含むが、payload に存在しない
  old-state assignment fact、field-update alias identity、post-havoc fact、range-loop hidden
  metadata、branch fact、Pick fact は発明しないこと;
- traversal helper の map iteration に依存しない algorithm candidate の deterministic ordering。

Task 8 が追加すべき Rust coverage:

- deterministic candidate normalization と dense `VcId` assignment;
- no-VC と one-VC mapping を含む complete seed-to-VC accounting、および既存
  expanded-mapping contract の validation coverage;
- duplicate candidate または seed ownership rejection;
- local context、generated formula、incomplete anchor の stable rendering/fingerprinting input。

Task 5 では active `.miz` proof-verification fixture を追加しない。runner support と
source-derived extraction seam が external gap のままであるため。

## VC Task 31 exact Task-180 adapter

Task 31 は private leaf `generator/task180.rs` に実装された public borrowed adapter
`generate_exact_task180_vc(ExactTask180VcInput)` を1つ追加する。input は immutable
`CoreIr`、target `BuildSnapshotId`、explicit generation/VC schema version を運ぶ。
adapter は Core package/module から length-framed UTF-8 form
`package=<byte-len>:<package>;module=<byte-len>:<module>` で `VcModuleRef` を導出し、
source path や debug text から module identity を推測しない。

adapter は exact Core Task-31 public/valid theorem、`False` formula、pending proof、
direct terminal node、active theorem seed、source map、reference、range、provenance を
atomic に検証する。empty control-flow output、singleton `ExistingCore` handoff、fresh に
再計算した `EligibleOneVc` intake を内部で構築・検証し、その後だけ existing candidate
builder/normalizer で1つの open `TerminalProofGoal` を返す。failure は
`ExactTask180VcError` であり、partial candidate set を公開しない。

これは generic marker-based terminal classification の `design_drift` を Task 180
だけで閉じる exact structural exception である。terminal marker は注入しない。
discharge、`NeedsAtp` transition、ATP/kernel/proof-policy execution、theorem acceptance、
fact publication、general theorem/definition/algorithm generation は行わない。

## public enum policy

task 17 は `generator` の public enum をすべて downstream forward-compatible API surface
として分類する。後続の candidate、normalization、handoff validation error を downstream の
exhaustive match を壊さず追加できるよう、各 enum は `#[non_exhaustive]` を維持しなければならない。

| public enum | decision |
|---|---|
| `ExactTask180VcError` | `#[non_exhaustive]` downstream forward-compatible surface。 |
| `GeneratorError` | `#[non_exhaustive]` downstream forward-compatible surface。 |

この module が所有する exhaustive public enum exception はない。現在の variant を意図的に
列挙する `mizar-vc` 内部 match は exhaustive のままでよい。

## Bounded source return postconditions

`generate_source_algorithm_postconditions(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` は object 仮引数一つの平坦な profile を検証し、CFG/handoff と既存 intake/normalization を導出する。不変の単一 return は既存 Core 項等式を保持する。初期化 var/const・型付き局所書込み・等式 assert は認証済み program-value 世代を使用し、書込み前に RHS を評価し、古い事実と独立記憶領域を保持して新しい等式・型ガードを追加する。prefix 否定一つの等式 assertion は既存 Not(Generated(ProgramEquals)) を使い、実変数・書込み世代と両ソース式の範囲を保持し、全行を計上する。ensures は等式のみとする。assertion 目標は直前の文脈を使用し、後続には同じ目標を assertion handoff への未証明依存としてのみ渡す。return は現在値で result を置換する。未加工の正規化文脈は非公開とし、ソース・所有者・map・由来・書込み順序・依存リンクを原子的に検証する。assert と ensures は open VC、終了メタデータは元の status の NoConcreteVc とし、obligation がなければ完全なゼロ VC を返す。未対応制御、ghost pick・未対応 ghost flow、不正・診断付き入力を拒否する。anchor と未解決依存は再利用不可に留め、discharge・承認・terminating 昇格を行わない。

引数が一つ以外の object と単一 if の場合には `ALGORITHM_GENERATION_V2` と `ALGORITHM_VC_V2` の両方と[元の検査済み構文](../../mizar-core/ja/elaborator.md#static-source-algorithm-lowering)を要求する。ヘッダ順、CFG の不変局所変数、初期化集合、各ガード前提を照合し、ループ境界でも未使用入力を残す。空列から前提を作らない。返却値のガードまたは検査済みの 0 により、同値保存の結果型を契約節と独立に検査する。二つの直接返却を持つ単一 if では各出口と各通常節を対応させ、条件の極性を保つ。表明・ループ入口・保存・出口で、ソースと照合済みのオペランドと到達定義から全前提と目標を検査する。Driver はソースから再生成し、単項の証明射影は別に保つ。

## Bounded void-claim generation

`generate_source_void_claim(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` は先行する仮引数なし void algorithm の bare return、claim を source とする theorem seed、型付き algorithm 依存、実際の全称命題と proof-local 汎化・目標を認証する。空 interface は実行変数 binder や状態前提を追加しない。新鮮な CFG/handoff と既存 intake/normalization により open theorem-proof VC 一つと正直な終了メタデータ accounting を生成する。VC は ExistingCore seed 依存と theorem・terminal・algorithm の関連 source を保持し、所有者不整合、wrapper・依存の欠落、空でない実行 interface、不完全な source/map を拒否する。実行・定理受理・再利用適格性・Task274 証拠を推測せず、状態・snapshot claim は保留する。

## Source existential-registration proof

`generate_source_existential_registration(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion,
&VcSchemaVersion) -> Result<VcSet, String>` は全 [Core
profile](../../mizar-core/ja/elaborator.md#source-existential-registration-proof)、正規定義ラベルと実定義・逆参照・ガード・本体・source の対応を検証する。ラベルだけを前提・証拠とせず、kernel の定義置換を引き続き要求する。元の登録 seed を実
capture-safe 束縛置換に従い、証人型と属性本体の二つの open leaf へ順序付き Expanded で結ぶ。

この source operation だけが別の active nonempty seed を NoConcreteVc(BuiltinSetInhabitation { origin })
に対応させ、実 Exists-set 目標と行を保持する。汎用 intake は active goal を VC 候補のままとする。独立 base inhabitation により choice
型事実を生成し、属性目標を仮定しない。seed/term/formula/leaf/source map/owner の不足・余剰を拒否し、公開 reason/ID や provenance text
を受理証拠にしない。

## Three-registration source-proof extension

実装した集約 profile は Core 全 graph を認証し、各元親を証人型と完全な属性目標の順序付き leaf に対応させる。既存 generator signature のまま Open VC 6件を生成する。
独立に再照合する active nonempty seed 3件と各自の BuiltinSetInhabitation accounting を保持し、汎用 intake は変えない。同じ型名や別の親の証明で gate を満たさない。
連言 leaf は両証人属性の既存 generated And と実際の両ガード付き定義前提を使う。canonical label だけを前提にせず、一方の conjunct や theorem の真偽で目標を置換しない。
各 VC を実 parent・proof・origin・型付き参照から対応付け、証拠の不足・余剰・親の混同を拒否する。元の単一登録出力と [handoff](./kernel_evidence_handoff.md#three-registration-source-proof-extension) 再照合を維持する。

## Bounded computation request generation

`generate_source_computation_request(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` は唯一の source 付き theorem、別々の zero 出現二つ、等式、終端 computation 要求、active theorem-proof seed/backref を検証する。
既存 intake/candidate/normalization で実 Core goal と厳密な seed accounting を保ち、正規化前に実要求由来の `ComputationHint::SymbolicRequest(ProofHintKey("by-computation(steps:<digits>)"))` を付ける。
steps 表記と source provenance を保持し、`0` は実行主張なしの無制限要求のままとする。VC は前提・discharge・policy 置換・反射等式受理なしで Open に留める。
Core goal hash は保守的なままで、dependency slicing は opaque computation dependency を残し、discharge/reuse evidence にはしない。source 経路は検証済み Core seed から active handoff を直接構築し、汎用 Core-aware handoff は要求を捨てず computation 終端を明示的に deferred にする。

## Flat snapshot postconditions

実装済みの snapshot 拡張は Core/CFG 捕捉を完全検証して既存 `generate_source_algorithm_postconditions` を使う。初期化 ghost var/const は既存 program-value 世代を使い、runtime sink の ghost 依存拒否を保つ。捕捉は状態・仮定を変更せず、通常の返却 postcondition は Open に留める。
全 handoff 行を保持し、ghost 初期化は既存 GhostErasure/NoConcreteVc、終了は元の未解決 status を残す。捕捉は証明や ghost-erasure 証明書ではなく、snapshot claim 置換・限定 while 以外の loop・限定 return Pick 以外の事後条件失敗は未対応とする。

## 限定 while 事後条件

`generate_source_algorithm_postconditions` は一ループ Core グラフと新規 CFG/handoff、ループ所有の入口・後退辺 site、実際の最終 return を検証する。認証済み本体の代入先から MayWrite を計算し、そのローカルだけを cutpoint で freshen して不変仮引数を保つ。初期化事実は入口だけに残す。入口・保存 invariant と return の Open VC を生成する。保存は havoc 後の invariant・guard に実際の旧状態代入を適用し、return は cutpoint invariant と guard の否定を使い、本体代入事実を使わない。この source generator 内で両 invariant handoff と具体化した出口要約を認証する。出口仮定は既存 LoopInvariantAvailable、未解決依存は PremiseRef::ConservativeUnknown とし、実 dependency slice を再利用不可に保つ。型付き依存リンクや単独 VcSet のソース認証は約束しない。本体 invariant は帰納仮定であり受理済み証明や自己依存ではない。全 handoff 行と未解決の termination metadata を保持し、decreasing VC・実行・discharge・昇格を追加しない。

## 限定 runtime Pick 事後条件

`generate_source_algorithm_postconditions` は、ソース由来 Pick/Return の完全な組、範囲包含、相異なる parameter/result/Pick/logical binder、bare-set predicate、一つの ExistingCore inhabitation seed、新規 CFG/handoff を認証する。選択値を仮定せず、実際の `exists q. is_set(q)` を Open `GeneratedNonEmptiness` VC として生成し、実 Pick 文で識別する p と厳密な object(a), set(p) 文脈から Open 事後条件を生成する。result を p で置換し、型互換性から p=a、ID の違いから不等性を導かない。未解決の algorithm termination accounting を保持し、builtin 抑制、StableChoice origin、Discharged 根拠、汎用 CFG 再設計を行わない。意味上の認証は結果全体の replay が所有し、依存・再利用は保守的に扱う。

## Bounded unary child-request descriptor

`generate_source_unary_child_call_descriptor(source, typed, symbols, core, request)` は [限定 Core producer](../../mizar-core/ja/elaborator.md#static-source-algorithm-lowering) を fresh Checker 認証と Core/request 全体の再生成一致の後で消費する。上流エラーを保持し、記述子の拒否は `algorithms.unary_child.invalid_request`。既存 ID の組 `((formal, actual), (formal_guard, actual_guard), (callee_result, caller_result))` を不可分に返す。元の atomic object guard は捕獲のない入力対応を表し、結果スロットは対応情報だけを表す。immutable Core/request が元の Apply/Return/source 関係を保持する。

この記述子は schedulable E4 graph、Kernel/Proof 検査、evidence/adoption と意味的 credit を除外する。[child 存在 producer](#bounded-unary-child-existential) が caller 入力の instantiation 検査を所有し、Proof adoption は別の責務とする。結果の等式や terminating 意図は evidence を与えない。range と syntax/environment 一般化は保留する。

## Bounded unary caller E2 request

`generate_source_unary_child_call_caller_e2_request(source, typed, symbols, core, request)` は既存 Checker と Core lowering で新規認証し、Core/request 全体の一致を確認して caller の `ensures result = actual` を要求する。上流 error を先に返し、局所拒否は `algorithms.unary_child.invalid_caller_e2_request` とする。既存 `(LocalContext, [VcGeneratedFormula; 4])` は元 caller object guard と、全 parameter/result/Var ID より fresh な result 宣言（加算検査）だけを保持する。policy inputs と provenance は空である。

行は正確な caller/flow/Return/actual の AlgorithmReturns、fresh result と actual の ProgramEquals、Implies、宣言 result の Forall である。ID は行番号、全行は SplitGoal、value の definition annotation は無い。`object(actual) |- forall r. (returns_caller(actual,r) -> r=actual)` を未証明のまま要求し、returns や ensures を前提に加えない。入力は不変。この request は checking、Proof authority、acceptance/status、currentness、complete footprints/cache、promotion/publication を除外する。旧 descriptor/E4/E1/child/direct-return/Proof 経路は clause を持つ unary pair を引き続き拒否する。詳細は [英語版](../en/generator.md#bounded-unary-caller-e2-request) を参照。

`check_source_unary_child_call_caller_e2_request_with_schema` は変更しない五入力 producer を一度呼び、元 guard、宣言済み binder、caller relation、順序付き等式と認証済み Core から再構築した callee flow を Kernel `check_unary_caller_return_postcondition_schema` へ一度渡す。成功時だけ元 tuple 全体と同じ呼び出しの実 schema を返す。射影・flow・Kernel 拒否は local E2 error、上流 error はそのまま保持する。旧 `check_source_unary_child_call_caller_e2_request` は委譲して scalar だけを捨てる。schema storage や後続 authority は追加しない。

## Clause-bearing unary caller E1 typing request

`generate_source_unary_child_call_caller_ensures_e1_typing_request(source, typed, symbols, core, request)` は変更しない [E2 producer](#bounded-unary-caller-e2-request) を最初に一度呼び、認証とエラーを保持する。row zero の AlgorithmReturns から元の result を取り、row one の等式 shape だけを `ProgramTypePredicate(object(original result))` に置換する。context、四行、metadata、binder、参照をそのまま保持する。元の object-input guard だけの下で `forall r. returns_caller(actual,r) -> object(r)` を要求し、returns は前件のままとする。局所 shape 拒否は E2 error を保持する。checking、Proof、後続権限を与えず、legacy 拒否と E2 の保留事項を維持する。

`check_source_unary_child_call_caller_ensures_e1_typing_request_with_schema` は同じ入力で変更しない producer を最初に一度呼び、上流エラーを保持する。元の guard、fresh な宣言 binder、正確な caller target、atomic object conclusion、認証済み Core から再構築した callee flow を既存 [Kernel typing schema reporting](../../mizar-kernel/en/checker.md#bounded-unary-caller-e1-typing) に一度渡す。成功時のみ元 tuple 全体と実際の同一呼出しの Kernel schema を返し、局所拒否は `algorithms.unary_child.invalid_caller_e4_request` を保持する。旧 checker は委譲して scalar だけを捨てる。要求された schema を受け取らず刻印しない。元の object-input guard の下で caller result typing のみ検査し、schema storage、Proof、後続 authority は与えない。

## Clause-bearing unary caller E4 request

`generate_source_unary_child_call_caller_ensures_e4_request(source, typed, symbols, core, request)` は未変更の [E2 producer](#bounded-unary-caller-e2-request) を最初に一度呼び、認証とエラーを保持する。元の context、fresh binder、caller AlgorithmReturns 行を保持し、第二行は同じ result を Generated(0) に対して存在量化する。ID は 1、metadata は元のままで、既存 `(LocalContext, [VcGeneratedFormula; 2])` を返す。等式・含意・全称 goal を除き、`object(actual) |- exists r. returns_caller(actual,r)` のみを要求する。局所 shape 拒否は E2 error を保持する。checking・witness・evidence・acceptance authority は与えず、旧 E1/E4 は caller ensures を拒否し、E2 と本 API は正確な clause を要求する。E2 の全 deferral を維持する。詳細は [英語版](../en/generator.md#clause-bearing-unary-caller-e4-request) を参照。

`check_source_unary_child_call_caller_ensures_e4_result(source, typed, symbols, core, request)` は未変更の request producer を最初に一度呼ぶ。認証済み Core と descriptor から callee flow/Return、actual input、fresh result、元の guard を取り、未変更 Kernel child rule で同一 Core の真正な child evidence を得て caller composition rule に渡す。成功時だけ変更しない descriptor と既存 opaque caller result を一体で返す。認証エラーを優先し、局所拒否は `algorithms.unary_child.invalid_caller_e4_request`。result は actual witness と guard を保持し、等しい cloned Core も自身の arena で検査する。旧拒否と Proof identity/policy/adoption、全体 acceptance/status、currentness、footprint/cache、publication の deferral は維持する。

## Clause-bearing unary caller E1 single-valuedness request

`generate_source_unary_child_call_caller_ensures_e1_single_valuedness_request(source, typed, symbols, core, request)` は変更しない [ensures E4 producer](#clause-bearing-unary-caller-e4-request) を最初に一度呼び、認証・エラー、元の context prefix/policy inputs と caller relation を保持する。次の context ID、異なる sort key、検査付き後続 variable で第二 result 宣言を追加し、存在量化行の metadata を同じ caller/flow/Return/actual の第二 returns に使う。既存六行 tuple に And、順序付き ProgramEquals、Implies、両宣言の Forall を追加し、追加行は空 provenance の SplitGoal とする。局所 shape/overflow/context 拒否は `algorithms.unary_child.invalid_caller_e4_request` を維持する。

元の object-input guard だけの下で `forall r,s. (returns_caller(actual,r) & returns_caller(actual,s)) -> r=s` を要求する。returns は前件のままで、ensures・E1/E3・child returns を前提や証明にしない。identity、adoption、storage、後続権限を与えず、legacy 拒否と E4 の保留事項を維持する。

`check_source_unary_child_call_caller_ensures_e1_single_valuedness_request_with_schema` は変更しない producer を最初に一度呼び、上流 error を保持する。唯一の元 guard、両宣言 binder、正確な caller targets と順序付き equality を射影し、認証済み Core から callee flow を再構築して、既存 [Kernel schema checker](../../mizar-kernel/ja/checker.md#bounded-unary-caller-e1-single-valuedness) を一度呼ぶ。成功時だけ変更しない六行 tuple 全体と同一呼び出しの実際の schema を返し、局所 shape/flow/Kernel 拒否は `algorithms.unary_child.invalid_caller_e4_request` を維持する。旧 `check_source_unary_child_call_caller_ensures_e1_single_valuedness_request` は委譲して scalar だけを捨てる。要求 schema の受入れや刻印、storage、Proof や後続 authority は与えない。

## Clause-bearing unary caller E1 inhabitation request

`generate_source_unary_child_call_caller_ensures_e1_inhabitation_request(source, typed, symbols, core, request)` は変更しない [ensures E4 producer](#clause-bearing-unary-caller-e4-request) を一度先に呼び、認証と上流エラーを保持する。row zero の AlgorithmReturns shape だけを `ProgramTypePredicate(object(result))` に置換し、context、fresh binder、Exists row、metadata をそのまま保持し、既存 tuple の witness として `request.actual` を返す。局所 shape 拒否は E2 error を維持する。唯一の caller object guard の下で、returns や requires/ensures を仮定せず全 typed input に `exists r. object(r)` を要求する。checking、evidence、identity、adoption、後続権限を与えない。legacy の clause-bearing 拒否と E4 の保留事項は維持する。

`check_source_unary_child_call_caller_ensures_e1_inhabitation_result` は変更しない request producer を同じ入力で最初に一度呼び、上流エラーを保持する。fresh な宣言 binder、atomic object body、保持した actual witness、唯一の元の guard を変更しない [Kernel introduction](../../mizar-kernel/en/checker.md#bounded-e1-inhabitation-witness-introduction) に一度渡し、guard を child obligation と唯一の context の両方に使う。成功時のみ元の tuple 全体と同じ呼び出しの opaque `ObjectInhabitationCheck` を返し、局所拒否は `algorithms.unary_child.invalid_existential_request` を保持する。等しい cloned Core は自身に束縛された evidence を得る。caller object inhabitation のみを検査し、除外した後続 authority は別のままとする。

## Bounded unary child existential

`generate_source_unary_child_call_existential_request(source, typed, symbols, core, request)` は descriptor で Core/request 全体を認証する。既存型の組 `(LocalContext, [VcGeneratedFormula; 2], CoreTermId)` は元 caller object guard のみを CheckerFact とし、fresh result binder、行0の `AlgorithmReturns(callee, flow, callee Return, actual, r)`、行1の `Exists r`、actual witness を保持する。immutable Core/request は source・Apply・Return・formal/actual/result-slot 対応を保持する。VcSet・seed・scheduling・snapshot identity は作らない。

`check_source_unary_child_call_existential_result` は再生成した request を同じ呼出しの [Kernel 規則](../../mizar-kernel/ja/checker.md#unary-child-existential-instantiation) で検査し、変更しない request と既存の不透明な結果を不可分に返す。上流認証エラーが `algorithms.unary_child.invalid_existential_request` に先行する。元 direct-return API は維持する。Proof identity/current-policy/adoption、caller E4 受理、E1、一般置換、range、syntax/environment 一般化は延期し、evidence・status・promotion・publication・coverage credit は与えない。詳細は [英語版](../en/generator.md#bounded-unary-child-existential) を参照。

## Bounded unary caller E1 inhabitation request

`generate_source_unary_child_call_caller_e1_inhabitation_request(source, typed, symbols, core, request)` は既存の [child existential producer](#bounded-unary-child-existential) を先に呼び、新規認証全体と上流エラーを維持する。context、fresh binder、row metadata、存在量化 row、actual-input witness をそのまま保持し、row zero の shape だけを `ProgramTypePredicate(object(r))` に置換する。唯一の caller object-input guard の下で、normal return や requires/ensures を仮定せず、全 typed input に `exists r. object(r)` を要求する。局所 shape 拒否は `algorithms.unary_child.invalid_existential_request` を維持する。

この tuple は checking、native adoption、identity、status、acceptance、currentness、cache、promotion、publication を与えない。E1 typing/single-valuedness、E2、algorithm 全体の credit は別であり、E4 と direct-return API は変更しない。

`check_source_unary_child_call_caller_e1_inhabitation_result` は同じ入力で先に request producer を呼び、上流エラーを維持する。fresh な宣言 binder、atomic object body、actual-input witness、元 guard を既存の [Kernel introduction rule](../../mizar-kernel/ja/checker.md#限定-e1-inhabitation-の存在導入) に一度渡し、元 guard を child obligation と唯一の context の両方に使う。成功時だけ変更しない tuple と同じ Core に束縛された opaque `ObjectInhabitationCheck` を返し、局所拒否は `algorithms.unary_child.invalid_existential_request` を維持する。この checking は caller object inhabitation のみを与え、上記の後続権限は別途必要である。

## Bounded unary caller E1 typing request

`generate_source_unary_child_call_caller_e1_typing_request(source, typed, symbols, core, request)` は既存 [caller E4 producer](#bounded-unary-caller-e4-descriptor) を一度先に呼び、新規認証全体と上流エラーを維持する。既存の `(LocalContext, [VcGeneratedFormula; 4])` は元 context、caller returns 行、fresh binder を保持する。行1は object(result)、行2は returns から object への含意、行3は元 result binder の全称量化となる。元行の metadata を保持し、追加行は空 provenance の SplitGoal とする。局所 shape 拒否は `algorithms.unary_child.invalid_caller_e4_request` を維持する。

元 caller object-input guard のみの下で `forall r. returns_caller(actual,r) -> object(r)` を要求し、return/requires/ensures を context fact にしない。request producer 自体は checking を与えない。

`check_source_unary_child_call_caller_e1_typing_request_with_schema` は同じ入力で既存 producer を先に呼び、上流エラーを維持する。正確な caller target、宣言 result binder、atomic object conclusion、唯一の元 guard、再構築した callee flow を [Kernel typing schema reporting](../../mizar-kernel/ja/checker.md#bounded-unary-caller-e1-typing) に一度渡す。成功時だけ tuple 全体を変更せず実際の同一呼出しの Kernel schema と組にして返し、局所拒否は `algorithms.unary_child.invalid_caller_e4_request` を維持する。旧 `check_source_unary_child_call_caller_e1_typing_request` は委譲して scalar だけを捨てる。要求された schema は受け取らず刻印しない。Proof schema association、policy/native adoption、single-valuedness、E2、全体受理、status、currentness、complete footprint/cache、promotion、publication は与えない。raw identity の unknown/incomplete/cache-miss と child/E4/inhabitation/direct-return 経路は変更しない。詳細は [英語版](../en/generator.md#bounded-unary-caller-e1-typing-request) を参照。

## Bounded unary caller E1 single-valuedness request

`generate_source_unary_child_call_caller_e1_single_valuedness_request(source, typed, symbols, core, request)` は未変更の [caller E4 request](#bounded-unary-caller-e4-descriptor) を同一入力で一度再生成し、認証と上流 error を保つ。既存の `(LocalContext, [VcGeneratedFormula; 6])` は元 context の prefix、policy inputs、caller returns 行を保持する。次の context ID と、元の fresh result より一つ大きい変数（加算を検査）で result 宣言を追加し、両変数を認証済み Core 変数より fresh にする。existential 行の metadata を再利用し、result だけを新変数に替えた同一 caller/flow/Return/input relation を置く。順序付き二宣言に対する And、ProgramEquals、Implies、Forall 行を追加する。ID は行番号、追加行は SplitGoal・空 provenance とし、局所 shape/overflow/context 拒否は `algorithms.unary_child.invalid_caller_e4_request` を再利用する。

元の caller object guard のみの下で `forall r,s. (returns_caller(actual,r) & returns_caller(actual,s)) -> r=s` を要求する。returns は前件に留まり、E1/E3・requires/ensures・child returns・function equation を前提や証明にしない。checking、Kernel/Proof authority、identity、policy/native adoption、E2、whole acceptance/status、currentness、complete footprints/cache、promotion/publication は与えず、既存経路を維持する。

`check_source_unary_child_call_caller_e1_single_valuedness_request_with_schema` は同じ五入力で未変更 producer を最初に一度呼び、認証と上流 error を保つ。両 caller target、両宣言 binder、順序付き等式、唯一の元 Core guard、再構築した callee flow を [Kernel schema reporting](../../mizar-kernel/ja/checker.md#bounded-unary-caller-e1-single-valuedness) に一度渡す。成功時のみ元の六行 tuple 全体と実際の同一呼出しの Kernel schema を返し、局所 shape/flow または Kernel 拒否は `algorithms.unary_child.invalid_caller_e4_request` を再利用する。旧 `check_source_unary_child_call_caller_e1_single_valuedness_request` は委譲して scalar だけを捨てる。要求 schema を受け取らず刻印しない。Proof association、identity、policy/native や後続 authority は与えない。

## Bounded unary caller E4 descriptor

`generate_source_unary_child_call_caller_e4_request(source, typed, symbols, core, request)` は既存 child existential を先に再生成し、source/Core/request 全体の新規認証と上流エラーを維持する。既存の `(LocalContext, [VcGeneratedFormula; 2])` を返し、caller object guard と fresh result binder を共有する。row zero は caller の元 CFG flow・Return・actual を結ぶ `AlgorithmReturns`、row one はその結果の存在量化である。不変の Core/request が Return→Apply→callee/actual、formal/result-slot/source の対応を保持する。child witness、VcSet、seed、scheduling identity は生成しない。

`check_source_unary_child_call_caller_e4_result(source, typed, symbols, core, request, child)` はこの descriptor を先に再生成し、明示的 child evidence の検査より前に上流エラーを維持する。正確な caller relation と元 guard を [Kernel composition 規則](../../mizar-kernel/ja/checker.md#bounded-unary-caller-operational-composition) に渡し、変更しない descriptor と既存の不透明な結果を不可分に返す。局所拒否は `algorithms.unary_child.invalid_caller_e4_request`。同値な clone Core でも、その arena で新たに検査した child が必要である。

この descriptor 単独では checked operational composition と normal-return evidence は与えない。受動的な [Proof caller identity](../../mizar-proof/ja/status.md#arena-local-caller-e4-association) は current-policy/adoption、E1/E2、全体受理の権限を与えず、child identity は caller target の権限にならない。unknown dependency、cache miss、caller 所有の currentness は維持する。一般 evidence・status・publication・complete footprint・profile 拡大は含まない。詳細は [英語版](../en/generator.md#bounded-unary-caller-e4-descriptor) を参照。

## Bounded direct-return E1/E4 producer design

`generate_source_algorithm_direct_return_requests(source, check, symbols, core, snapshot, generation_schema, vc_schema)` は、変更しない [idalgo source](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz) の要求専用経路である。immutable object parameter、object result、equality ensures、唯一の `return a` に限定する。[fixture expectation](../../../../tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.expect.toml) と既存 postcondition generator は維持する。call、loop、Pick、recursion、group、syntax input、premise exposure は範囲外。

**真正入力と関係。** 直接依存する Checker/Resolver が source typing と resolved symbol の認証を、Core が lowering と CFG を所有する。同じ immutable resolved source、typed tree、symbol environment を再検査し、完全な Core を再構築して比較した上で、完全な CFG/handoff を生成・検証する。algorithm symbol、認証済み terminating intent、順序付き object parameter/result guard、equality ensures、実 parameter return reference、唯一の statement、source map、provenance を要求する。requires 省略は P=⊤。ID、名前、metadata、等式だけでは認証しない。関係 atom は当該 algorithm、flow、return statement、実 immutable input、別に束縛された候補 result を参照し、この source body の正常実行とその結果を意味する。未検証の operational request であり、等式の別名、関数等式、検証済み証拠ではない。

**独立した四つの Open goal。** object(a) だけを前提とし、capture のない明示的な result binder を使う。E1 typing は `forall r. returns(a,r) -> object(r)`、E1 single-valuedness は `forall r,s. (returns(a,r) & returns(a,s)) -> r=s`、E1 全 typed input inhabitation は `exists r. object(r)`、独立した E4 は `exists r. returns(a,r)`。実 return a は将来の witness 候補であり、生成済み証明ではない。inhabitation は return/P を、単一値性は E1/E3/ensures を、E4 は宣言意図・関数等式・E2 continuation・受理済み postcondition を仮定しない。

新 VcSet は元 postcondition を保持し、その source seed を四要求へ個別に展開する。goal のない PartialTermination 行は Deferred のまま。真正な再生成で source/type/body/return/CFG association、snapshot、generation/VC schema を保持する。binder declaration は premise ではない。意味認証には結果全体の再生成が必要であり、独立した VcSet 構築は認証を与えない。未完成 dependency footprint は conservative/reuse-ineligible のまま。proof policy や checker-schema receipt を捏造せず、adoption は実 checker/policy も束縛する。

**Proof 境界。** 真正 Kernel check、policy、義務別 identity、原子的 replay/adoption は Proof が所有する。[既存 source identity](../../mizar-proof/ja/status.md#source-algorithm-return-obligation-identity) と [return reflexivity result](../../mizar-proof/ja/status.md#source-algorithm-return-reflexivity-status) は旧 postcondition だけを扱う。Open/missing/rejected/stale/cross-bound E1 は記号導入を block し、E4 は独立検証まで未取得。E1 は E4 を、E4 は E1/E2 を補わない。status promotion、aggregate receipt、acceptance、coverage、E5 execution、import を与えない。

**Producer 行列（五ケース）。** 真正 source/check/Core/CFG を使い、全 formula/context/seed accounting/provenance を比較する。

| Case | Producer の結果と独立した proof control |
|---|---|
| 変更しない fixture | 全出力を実 upstream data と比較し、元 postcondition、Deferred termination、別々の四 Open goal を保持する。 |
| E1 typing | parameter/result typing の欠落・cross-binding を拒否し、typing 自体は証明を要する Open goal。 |
| E1 single-valuedness | 別々の量化 result が同じ relation/input を共有し、ensures/E3 は premise/proof にならない。 |
| E1 inhabitation | 全 typed input で object result が存在する goal。return/P 仮定や precondition 下だけの witness 一般化はない。 |
| E4 と isolation | 独立 return existential。stale/cross-source/check/Core/CFG、schema 変更は拒否または異なる再生成結果となる。欠落・差替え proof、宣言、旧 postcondition、continuation、stopping-only evidence は adoption を許可せず、この producer は adoption を行わない。 |

### 元の E1 typing descriptor

`generate_source_algorithm_e1_typing_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` は authentic direct-return graph を再生成してから Open E1 typing のみを選ぶ。元の単一 Forall result binder、含意、AlgorithmReturns 前件の正確な algorithm/CFG/return/input 関連、atomic object 結論、唯一の CheckerFact 入力 guard/premise を要求する。source/Core/CFG 認証は変更しない producer が所有し、その error は選択拒否に先行する。

`(VcSet, ContextEntryId, VcFormulaRef, VcFormulaRef, VcFormulaRef, DependencySlice)` として、変更しない graph 全体、元 binder、前件、結論、Core typed-input guard、元の raw slice 全体を返す。元の式への参照であり、置換、子の scheduling、checking、proof credit は与えない。Open4/Deferred、unknown/incomplete/cache-miss、呼出側 currentness を保つ。環境解釈、single-valuedness、adoption、symbol introduction、promotion、reuse、acceptance/coverage は伴わず、formula-cycle hardening は別件のままとする。

`check_source_algorithm_e1_typing_request` は先にその記述子を再生成し、上流 error と選択拒否を保つ。元の binder、returns 前件、object 結論、Core guard のみを Kernel の[限定型付け規則](../../mizar-kernel/ja/checker.md#bounded-original-e1-typing)へ射影し、成功時には変更しない六要素 tuple 全体を返し、失敗時は拒否する。E4 converse、native evidence、Proof adoption、status 変更は与えず、記述子の Open4/Deferred とその他の除外事項を保つ。

`check_source_algorithm_e1_typing_request_with_schema` は同じ記述子を先に認証し、その呼出しの検査成功時だけ Kernel 所有の `u16` スキーマを取得し、`(変更しない六要素 tuple, schema)` を一体で返す。検査失敗は `algorithms.direct_return.invalid_e1_typing_check` を保つ。記述子のみの API はこれに委譲してスキーマだけを除く。この scalar は Proof policy eligibility/adoption を与えない。

### 元の E1 single-valuedness descriptor

`generate_source_algorithm_e1_single_valuedness_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` は authentic direct-return graph を再生成してから Open single-valuedness のみを選ぶ。元の順序付き相異なる二つの Forall result 宣言、同一 algorithm/CFG/return/input を共有するちょうど二つの AlgorithmReturns atom を前件とする含意、対応する ProgramEquals 結論、唯一の CheckerFact 入力 guard/premise を要求する。producer error は選択拒否 (`algorithms.direct_return.invalid_e1_single_valuedness_request`) に先行する。

`(VcSet, [ContextEntryId; 2], [VcFormulaRef; 2], VcFormulaRef, VcFormulaRef, DependencySlice)` として、変更しない graph、元 binder、元 returns atom、等式結論、Core guard、元の raw slice 全体を返す。native typing result は不要。元の式の射影であり、置換、checking、新たな proof premise、credit を与えない。Open4/Deferred、unknown/incomplete/cache-miss、呼出側 currentness を保ち、環境解釈、adoption、symbol introduction、acceptance は範囲外。formula-cycle hardening は別件のままとする。

`check_source_algorithm_e1_single_valuedness_request` は先にこの descriptor を認証し、producer/選択 error を保つ。元の順序付き binder 宣言、二つの returns atom、等式、Core guard を Kernel の[限定 single-valuedness rule](../../mizar-kernel/ja/checker.md#bounded-original-e1-single-valuedness)へ射影する。成功時のみ six-tuple/raw slice 全体を変更せず返し、局所拒否は `algorithms.direct_return.invalid_e1_single_valuedness_check` とする。native typing prerequisite、Proof association/adoption、status 変更、symbol introduction、acceptance credit は与えず、descriptor の除外事項を保つ。

`check_source_algorithm_e1_single_valuedness_request_with_schema` は同じ descriptor を先に認証し、その呼出しの検査成功時だけ Kernel 所有の `u16` スキーマを取得し、`(変更しない六要素 tuple, schema)` を一体で返す。検査失敗は `algorithms.direct_return.invalid_e1_single_valuedness_check` を保つ。descriptor のみの API はこれに委譲してスキーマだけを除く。この scalar は native typing prerequisite や Proof association/policy/adoption を与えない。

### E1 inhabitation witness-reduction request

`generate_source_algorithm_e1_inhabitation_witness_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` は既存 producer で四要求の authentic graph 全体を再生成し、元の error を保つ。Open E1-inhabitation existential のみを選び、変更しない `VcSet`、実 return の `CoreTermId`、元の binder `ContextEntryId`、置換後の子 `VcFormulaRef::Core(parameter.ty_guard)`、親の raw `DependencySlice` 全体を返す。選択 ID と元 set 全体で goal/context/anchor/fingerprint を保持する。Proof identity の権限は既存 Proof route に残る。

binder と term の組は object(r) の fresh r を実 immutable a に置換する記述である。単一 existential binder、object body、parameter との変数の相違を要求する。atomic body に nested binder はなく capture は生じない。子は元の typed-input context における authentic object(a) guard の要求記述であり、新たな実行可能 VC や検証済み前提ではない。親の式・provenance・Open 四要求・Deferred termination・incomplete/reuse-ineligible slice を維持する。generic substitution、Kernel wire/evidence、checking、existential introduction 検証、Proof adoption、symbol introduction、promotion、publication、acceptance/coverage credit は与えない。

### E4 operational-reduction request

`generate_source_algorithm_e4_operational_reduction_request(source, check, symbols, core, snapshot, generation_schema, vc_schema, vc_id)` は authentic direct-return graph 全体を再生成した後、その Open E4 existential のみを選ぶ。既存型の tuple として、変更しない `VcSet`、実 return の `CoreTermId`、元の existential `ContextEntryId`、独立した置換後の `VcGeneratedFormulaShape::AlgorithmReturns` と残余 `VcGeneratedFormulaShape::True`、親の raw `DependencySlice` 全体を返す。選択した元の goal/context/anchor と Proof identity は変えない。

単一の fresh existential binder と、元 relation の正確な algorithm・CFG・唯一の return statement・immutable input を要求する。candidate result を、その statement が実際に返す parameter に置換する。atomic relation に nested binder はない。`returns(a,a)` から `True` への組は、immutable variable の評価がその input を返し、唯一の `Return` がその値で正常終了するという具体的な operational step の要求である。未検証の reduction proposal であり、検証済み実行や正常復帰の fact ではない。残余 `True` は operation や existential introduction の証明を与えない。equality alias、premise、relation interpretation、graph rewrite、新たな実行可能 VC、evidence、checking、adoption、symbol introduction、status promotion、publication、acceptance/coverage credit は導入しない。四要求は Open、termination は Deferred、raw slice は incomplete/reuse-ineligible のままとする。call・他の body・任意の candidate result の reduction は対象外とする。


### E4 authenticated validator handoff

`generate_source_algorithm_e4_validator_handoff_request` は operational-reduction producer の入力と借用した `[(CoreVarId, CoreFormulaId, T)]` environment を受け取る。environment を調べる前に authentic E4 descriptor を再生成する。認証済み immutable parameter と guard に一致する単一 binding のみを許し、不正な binding には handoff を返さない。既存 tuple だけで `(original_descriptor, (core, algorithm_id, environment), (statement_id, returned_term_id, &value))` を返す。raw slice は選択した target ID を保持する。元の graph・existential binder・raw slice・独立した shape 全体を保持し、渡された Core・environment・opaque value を複製・解釈せずそのまま借用する。

入力 tuple は Kernel の[条件付き validator](../../mizar-kernel/ja/checker.md#bounded-varsole-return-local-validation) への正確な要求であり、出力 tuple は期待する局所的 association であって検証済み結果ではない。この関数は Kernel を呼ばない。初期化と parameter guard の意味的充足は呼出側の明示的前提であり、guard ID は association のみを示す。environment premise は VC context に追加しない。Kernel checking・元の E4 proof・existential introduction・result typing/contracts・Proof identity/currentness/policy binding・adoption は別途必要である。四要求は Open、termination は Deferred のままで、evidence・symbol・status・publication・acceptance/coverage credit を与えない。

### E4 checked local request

`check_source_algorithm_e4_local_request` は handoff と同じ引数を受け、最初にそれを呼んで上流エラーを保持する。返された入力 tuple そのものを変更しない Kernel `check_sole_return_var` に渡す。実際の statement/term ID と借用値のポインタ同一性が期待出力に一致することを要求し、拒否時はエラー、成功時だけ変更しない元 descriptor を返す。任意の T に Eq/Clone を要求せず、値を解釈・複製しない。

これは handoff の呼出側前提に基づく条件付き局所検査であり、意味的 environment association や元の AlgorithmReturns proof は与えない。E4 existential introduction、Proof identity/current-policy binding、adoption は延期のままである。descriptor/raw slice と Open4/Deferred は変わらず、汎用 evidence/status/reuse や広い credit は与えない。

### E4 checked instantiated child

`check_source_algorithm_e4_instantiated_request` は operational-reduction producer と同じ
引数を受け、最初に呼んでエラーを保持する。元 E4 存在量化の result binder、単一の
型付き入力 Core CheckerFact と premise 対応を認証し、置換済み AlgorithmReturns
tuple 全体・実際の witness・元仮定を Kernel の symbolic child rule に渡す。
成功時だけ変更しない元 descriptor を返し、拒否は atomic。型付き入力仮定の下の
`returns(a,a)` のみを検査し、opaque 実行値や既存 local consumer の前提は変えない。
この child consumer では E4 存在導入・意味的 environment 対応・Proof identity/current-policy binding/adoption は延期。
raw unknown・incomplete/cache miss・Open4/Deferred と credit の除外を維持する。
詳細は [英語版](../en/generator.md#e4-checked-instantiated-child) を参照。

### E4 checked original existential

`check_source_algorithm_e4_existential_result` は operational-reduction producer と同じ
引数を受け、最初に呼んでエラーを保持する。単一の元 existential binder、元の
AlgorithmReturns body、型付き入力 Core CheckerFact と正確な premise 対応を認証し、
元 tuple・変更しない binder・実際の witness・元仮定を Kernel の存在導入 rule に渡す。
成功時だけ変更しない descriptor と同じ認証呼出しで生成した真正な Kernel
`AlgorithmReturnsExistentialCheck` を返す。`check_source_algorithm_e4_existential_request`
は委譲し result のみを捨てて descriptor-only 動作を維持する。先行 boolean や detached child/residual は
証明にならず、既存 child consumer は独立する。[Proof 元 identity 関連付け](../../mizar-proof/ja/status.md#original-e4-request-identity-association) は独立する。Proof が限定的な [current-policy 消費](../../mizar-proof/ja/status.md#original-e4-current-policy-consumption) と [native 元 E4 adoption](../../mizar-proof/ja/status.md#native-original-e4-adoption) を所有する。意味的 environment 対応、別の E1 義務、広範な body 解釈は延期する。
raw unknown・incomplete/cache miss・Open4/Deferred と evidence・symbol・promotion・
publication・acceptance/coverage の除外を維持する。
詳細は [英語版](../en/generator.md#e4-checked-original-existential) を参照。

## Reflected Algorithm Obligations

§§20.7/20.13.1 は E1 の型/inhabitation/単一値性と検証済み E2 部分正当性を要求する。E4 正常復帰は terminating/昇格の文脈に適用し、すべての部分定義には要求しない。
C/文脈を含む完全な core/CFG 入力を消費し、Adm/InputOK と適合環境ガードを保つ。宣言を証明にしない。
子呼出の前提/正常復帰、失敗、範囲、invariant、選択された decreasing measure を義務に含める。
テストは許される文脈で guarded な open syntax を含む E4 のない guarded 部分正当性を受理する。全入力の結果 inhabitation/単一値性の欠落、継続だけによる子復帰、合法な partial match 終端省略に対する暗黙失敗 handoff の欠落、未検証 promotion/方程式ラベルを拒否する。選択 measure、子 requires/復帰、明示/暗黙失敗の対照例は完全なガードを保つ。
既存の symbolic computation request は Open な転送に留まり、E5 実行と公開は実際の生成側が所有する。

## Reflected Formation Requests

暫定 request から source-authenticated conditional library/all-input Binder formation goal を生成し、算法 E1/E2/E4 とは独立させる。有限 KΓ/Adm equivalence、range/construction/uniqueness、正確な premise と UID/context/C binding を保持する。Open goal は formation を認証しない。Proof acceptance は対応する formation-dependent checked/runtime consumer より先に Checker に戻す。

### Formation dependency inventory and request-only design

これは文書上の設計であり request format の実装ではない。適用条件は [§13.10](../../../spec/en/13.term_expression.md#1310-function-binder--) と [§20.5.3](../../../spec/en/20.algorithm_and_verification.md#2053-reflected-syntax) に従う。選択された操作に規定された前提だけを要求する。structural retrieval/matching と T7 は現在の数学的値のない open Var も扱えるが、formation/meaning には固有の条件が必要。構造アクセスも空虚な全称命題も domain element/compatible environment を供給しない。
正確な参照、条件付き premise、未実装の D1–D3 certification route は [pinned library inventory](../../mizar-checker/en/typed_ast.md#pinned-library-inventory) が所有する。各適用 use は実際に instance 化した proof/premise を resolved declaration、元の type/attribute、source/tree、順序付き UID、保持 context/C に結び付ける。library/scheme の名前や無関係な受理 instance では不足する。

| Request dependency | 必要な真正入力と条件付き義務 | 未実装の production route |
|---|---|---|
| 選択した分類/use | resolved/desugared term/formula、完全な明示/暗黙 value argument、signature/application guard、opaque saved original/free UID、元の type/view premise。R1 correspondence と R2 insertion context は別。 | AST-PARSE/resolved reflected record と AST-TYPE formation intake。 |
| Fresh Binder domain/codomain | resolution 前に構築 mode を固定し、outer declaration type と期待する認証済み Function/PartFunc または exact carrier から fresh UID に依存しない A/B を決める。全入力が head type を満たし、個体の仮定や image/carrier を捏造しない。 | 認証済み type/carrier 入力と per-use compatibility request 生成。 |
| Multi-head Binder | 順序付き相異なる head、outer context 内の left-nested Pn/Dn factor、認証済み pair/product law と有限 decomposition。全 head を同時に拡張し、任意の subset-product/dependent-head へ一般化しない。 | library binary foundation/derivation と reflected product/decomposition request。 |
| Body/range/view | 実際の A の全 packed input について extended-context compatibility、body typing/application、使用 premise 付き E(u)∈B。依存する元の型はその環境で解釈し、固定 view は all-input proof を要する。restriction は全体構築後。 | all-input formation goal と一致する検証済み instance。 |
| Construction/uniqueness | 実際の well-formed な認証済み scheme instance、exact dom=A、rng⊆B、pointwise value/uniqueness、B={}⇒A={} を含む。PartFunc expectation でも新規 Binder の実際の A を縮めない。 | 適用 scheme-premise 検証と per-use construction/uniqueness evidence。 |
| Empty domain | 対応する syntax/type と認証済み構築は必須。空の A は現在の head/body value や body environment を作らず空関数を与える。A={} から factor を推論しない。 | 同じ formation route を通る真正な empty-domain 検証。 |
| Capture/reconstruction | 保存した実際の A/input type、完全な順序付き capture group、outer/extended context、capture-specific C/default B。Function は A=A0、PartFunc は A⊆A0 を要求し A を保持。明示 B' でも range proof を保持し、Var equality から C を同一視しない。R2 は free UID を保持し、衝突する inner binder と依存参照だけを rename する。 | 真正な capture/C correspondence、per-use reconstruction goal と adoption。 |
| 有限 KΓ/Adm | classification row ごとに使用した type/attribute/dependency/application/view 条件だけを記録し、AdmΓ(ρ) iff ∧KΓ(ρ) を証明。量化制限/local implication guard を保持し、有限 formula を列挙せず全 ambient assumption に置換しない。 | reflected condition-record producer と equivalence 検証。 |
| M1–M3 | 条件付き node meaning は implicit value/signature/guard を含む。pure R1 correspondence、mixed R2 meaning、保存した opaque term/formula/FV context は実際の基礎証明が必要。boolean term と truth condition は別。 | conditional foundation request と Proof 検証。 |
| M4 | 上記 all-input construction により internal extended environment で Binder meaning を与え、空 A も含む。新 kernel lambda rule や無条件の public val_at は作らない。 | conditional valuation と結び付いた per-use Binder evidence。 |
| M5–M7 | M5 は現在の Adm を保持し updated compatibility equivalence を証明し、v は update 前に解釈。M6 はさらに local valid_at と UID-independent return type または正当な view が必要。M7 は両環境の compatibility と変更 UID 以外の一致、および構造上の non-occurrence を要求し逆は認めない。UID substitution は捕獲を避け type/domain 参照を含み挿入 term に再入しない。 | guard 付き update/view/non-occurrence/substitution request と受理 instance。valid_at 展開だけでは条件の証明にならない。 |

実際の seam と責務:
- Checker input: [syntax Binder node](../../../../crates/mizar-syntax/src/ast.rs)、[resolver collect_declarations](../../../../crates/mizar-resolve/src/names.rs)、[Checker source-context installation](../../../../crates/mizar-checker/src/type_checker.rs) は限定された数学的 Binder の shape/head/context metadata を供給する。resolver は algorithm/match と明示 expr-annotation host を拒否し、これは真正な reflected classification/all-input formation ではない。[BindingEnv/BindingContextOwner/BinderIdentity](../../../../crates/mizar-checker/src/binding_env.rs) は identity を保持するが KΓ/compatible valuation environment は作らない。[SourceEvidenceRequestKind](../../../../crates/mizar-checker/src/source_evidence.rs) に reflected formation payload はない。
- Core transport: [provisional formation boundary](../../mizar-core/en/core_ir.md#provisional-formation-transport) は真正な暫定 formula/structure と正確な入力の zero-credit 保存を所有する。[Core IR](../../../../crates/mizar-core/src/core_ir.rs)/[elaborator](../../../../crates/mizar-core/src/elaborator.rs) に reflected formation transport はなく、既存 checked lowering で代用したり暫定 request を実行したりしない。
- VC requests: [generator](../../../../crates/mizar-vc/src/generator.rs) には source-theorem/symbolic-computation/algorithm-postcondition 生成があるが reflected formation goal はない。既存 Open request は義務を discharge しない。将来の request は表の正確な条件付き meaning を E1/E2/E4 と独立に保持し Proof に渡す。受理済み formation evidence を先に要求する必要はない。
- Proof acceptance: [formation evidence policy](../../mizar-proof/en/policy.md#formation-evidence-boundary) が真正な library/per-use 検証を所有する。[ProofStatusProjectionInput/ProjectedProofStatus](../../../../crates/mizar-proof/src/status.rs) と [Kernel imported/formula evidence](../../../../crates/mizar-kernel/src/checker.rs) は供給済み evidence を消費/投影するだけで reflected formation authority は作らない。
- Checker adoption: [formation boundary](../../mizar-checker/en/typed_ast.md#reflected-syntax-formation) は元 request、正確な premise、現在の source/tree、library version/content/declaration、type/UID/context/C に一致する真正な受理 evidence の re-entry を所有する。Open/rejected/missing、stale、wrong-premise、cross-context/swapped evidence は adoption を block する。production adoption join はなく、再生成時も requested meaning を弱めない。adoption 後にのみ final checked Core handoff が可能。runtime execution、algorithm-contract acceptance、public-fact import は別 producer を必要とする。

既存の [Binder parser test](../../../../crates/mizar-test/src/runner/tests/binder.rs)、[resolver binding test](../../../../crates/mizar-resolve/src/labels/tests.rs)、[Kernel evidence test](../../../../crates/mizar-kernel/src/formula_evidence/tests.rs)、[Proof status test](../../../../crates/mizar-proof/src/status/tests.rs) は syntax/identity または汎用 evidence control を検査するが、この request→proof→adoption route は検査しない。真正な accepted と Open/failed の all-input/empty-domain formation、used-only KΓ/equivalence と conditional M1–M7、wrong/missing premise、stale UID/context/C、capture collision、same-name library impostor、swapped-evidence rejection は真正 producer まで延期。formation だけで E1/E2/E4 を満たしたり T4/T6 import を許可したりしない。この inventory は executable coverage/acceptance を供給せず、未解決の foundational/acceptance meaning は人間が所有する。

## Full Computation Closure Admission

ソース所有の R6-A/B 閉包・分類準備は R3 に先行できるが、VC58 の同一パッケージ Open 目標を含む R6-C 一意性目標生成は R3 の検証済み export を前提とする。

将来の computation admission は真正な local/検証済み exported body/dependency から、内部 private helper を含め direct/transitive に評価する全算法を対象とする。non-ghost Pick/unordered set iteration を含む各 value-returning callee に type/precondition guard と完全な ensures uniqueness goal (§20.9.2) を保持するか、t/φ に result が現れない正確な result=t/result=true iff φ exemption を確認する。procedure 自体はこの obligation の対象外。非適用の value-returning control は non-ghost Pick と unordered set loop の両方を持たない。ordered sequence と non-ghost Pick、ghost Pick と unordered set loop の組合せは引き続き要件を発生させる。不足する closure/classification/contract input は admission を block する。テストは各適用境界、imported/transitive nondeterministic callee、真正な proof/exemption と Open/failed goal、古い contract/group/call/dependency、偽 exemption を explicit computation/ground-evaluation discharge の両方で点検する。

## Source theorem VC generation

`generate_source_sequent` はローカルまたは import 側の検査済みシーケントを
lowering し、Proof と出力用に Core と完全な未加工の `m-seq` グラフを返す。

`generate_source_theorem_vcs(&CoreIr, BuildSnapshotId, &GenerationSchemaVersion, &VcSchemaVersion) -> Result<VcSet, String>` は generator.rs の既存 generic raw generation block だけを所有する。
build_control_flow_ir、build_obligation_seed_handoff、SeedIntakeTable::try_from_handoff の順で、既存 validation と Display error text を保つ。
実 Core package/path の UTF-8 byte 長と値を `package={}:{};module={}:{}` に frame した VcModuleRef を使い、指定 generation schema、実 intake/handoff/Some(flow) で CoreGenerationCandidateSet::try_from_seed_intake を呼ぶ。
続いて指定 VC schema/snapshot、実 core.source_id() と同じ candidates で try_normalize し、Display error と元 graph 全体を保つ。
同一 task の直接 production caller は Proof canonical inputs、VC theorem-handoff replay、fresh Proof theorem reflexivity check の三つ。registration の専用 generator と独立 test 構築は変更しない。
最初の caller は lower/roots/Core56 を generation より前に保つ。replay は selected lookup を前に、whole equality/profile check を後に保ち、実 selected anchor generation schema と set VC schema/snapshot を使う。周囲の旧 statement、validation、構造、順序、error は全て保つ。
これは theorem-profile validator、source seal、acceptance/現在性 API ではない。type/field/adapter/helper/dependency/encoder/receipt/validation を追加せず、anchor/status/schema と generic behavior 全てを保つ。

## E1 inhabitation witness-introduction check

`check_source_algorithm_e1_inhabitation_witness` は元の記述子を再生成し、元の
existential・result binder・原子 object 本体・単一 CheckerFact とその premise を照合する。
元の型付き context と child を Kernel の限定規則へ渡し、成功時のみ未変更の記述子を返す。
上流 error の優先順序、raw slice/unknown、Open4/Deferred は保持する。
証拠、Proof binding/adoption、状態変更、symbol、promotion、publication、acceptance/coverage credit はこの API から与えない。
[元 E4 checking](#e4-checked-original-existential) は独立する。詳細は [英語版](../en/generator.md#e1-inhabitation-witness-introduction-check) を参照。

`check_source_algorithm_e1_inhabitation_result` は同じ再認証を行い、未変更の記述子と
Kernel の不透明な借用結果を組にして返す。元 binder/body/context を結果生成時に検査する。
既存 API はこの経路へ委譲する。Core のみ借用し、元の全要求・選択 ID・witness/child・
raw slice が元要求との対応を保持する。この API は Proof identity/policy 消費と adoption を行わない。
実装済みの [限定 native E1 consumption](../../mizar-proof/ja/status.md#bounded-native-e1-result-consumption) と [inhabitation adoption](../../mizar-proof/ja/status.md#native-e1-inhabitation-adoption) は Proof 所有。currentness は caller 所有のまま。詳細は同じ英語節を参照。

## Production obligation export boundary

承認済みの本境界は下記 bounded profile を規定するが、汎用 wire schema を確定するものではない。初期静的監査を `5743abecf` の production 経路の棚卸しで置き換える。既存の [前提許容境界](../en/generator.md#premise-admission-boundary)、[定義導入境界](../../mizar-checker/en/source_mode_definition.md#inhabitation-request-and-initial-obligation-boundary)、[Kernel の論理/native 区分](../../mizar-kernel/en/soundness_argument.md#conditional-logical-boundary)が許容性と受理を引き続き所有し、今回の射影はそれらを変更しない。出力は独立 Translation Validation の未信頼入力であり、構文解析、source 変換、P=>R、Kernel 健全性の証明ではない。

### 現行 production の棚卸し

下表のパスは `crates/` 起点。symbol は既存実装の接点であり、新 API の約束ではない。

| 実際の producer / consumer | 利用可能な内容と出力限界 |
|---|---|
| `mizar-core/src/core_ir.rs`: `ObligationSeed`, `CoreTermKind`, `CoreFormulaKind`; `mizar-checker/src/type_checker.rs`: `check_source_theorem_registration_closure` | seed は owner/source/context/任意 goal と theorem、correctness、generated、Algorithm、erasure の由来を保持する。Core には言語固有の項、型述語、error があり、それ自体は独立 FOL 符号化ではない。限定 theorem は空の registration DB を要求し、registration 依存入力を拒否する。 |
| `mizar-vc/src/generator.rs`: `generate_source_theorem_vcs`, `CoreGenerationCandidateSet::try_from_seed_intake` / `try_normalize`; `generator/task180.rs`: `generate_exact_task180_vc` | source/Core → CFG → handoff/intake → candidate → raw VcSet。theorem 名の helper は汎用 raw 生成であり全 producer ではない。registration、computation、void claim、Algorithm contract、direct/unary request は別経路。VcSet/seed を作らない request tuple も棚卸しに残す。 |
| `mizar-vc/src/vc_ir.rs`: `VcSet`, `VcIr`, `SeedAccounting`, `SeedVcMapping`, `PremiseRef` | generated formula/VC 全表、元 seed mapping、anchor、局所 context、symbolic premise、goal、status を ATP 選択なしに取得できる。one/expanded/no-concrete は deferred、invalid、missing goal、builtin、policy を区別する。symbolic reference と operational/generated 式は owner の実体か明示的 unsupported を必要とする。 |
| `mizar-vc/src/discharge.rs`: `try_discharge`, `DischargeEvidenceRecord` | discharge は式/seed inventory を保持して status/provenance を更新し、replay 入力と説明を作る。tautology、局所 contradiction/fact、trace、定義 reduction、限定 computation を扱い、pending Algorithm assertion は fact/contradiction から除外する。discharge 前の内容と結果 observation/evidence を分ける。 |
| `mizar-vc/src/kernel_evidence_handoff.rs`: `build_source_theorem_kernel_handoff`, `build_source_theorem_discharge_kernel_handoff` | raw 再生成で graph を認証する。限定 set-reflexivity は元の引用を落とした強い guard-only sequent を証明し、target identity には元の引用を保持する。設定済み discharge/ATP handoff は singleton、NeedsAtp 限定。元と実検査の前提本文および強い sequent との関係を両方保存する。 |
| `mizar-core/src/elaborator.rs`: `source_theorem_formula_payloads`, `source_theorem_core_semantic_payload`; `mizar-vc/src/vc_ir.rs`: `source_theorem_canonical_components`; `dependency_slice.rs`: `DependencySlice` | 限定 canonical Core/VC bytes、symbol/variable manifest、anchor、依存の completeness/unknown を再利用する。一般的な過去 signature、前提 authority、全 prerequisite の妥当性は供給しない。digest は対応の認証であり、本文と source/variable 解釈も出力する。 |
| `mizar-atp/src/translator.rs`: `translate_declarations`, `translate_source_theorem_sequent`; `problem.rs`: `AtpProblemParts` | status/profile 制約付き lowering は backend の declaration/axiom/conjecture、type/symbol map、provenance、target binding を供給する。TPTP/SMT は選択問題だけを扱い、discharged/open/native/unsupported を強制変換しない。format、polarity、元および実検査 sequent への map を保存する。 |
| `mizar-driver/src/frontend_adapter/vc.rs`: `native_theorem_kernel_handoff_with_core_vc_parents`; `candidate.rs`: 限定 Vampire check; `mizar-proof/src/status.rs`: `check_source_kernel_handoff` | Driver は元 source/Core/VC ancestry を認証し、candidate の manifest、式本文、substitution、provenance、最終 goal を比較して immutable Kernel context を構築する。Proof は local/cited/generated 式から別途 context を作り、この限定 consumer では imported requirement を拒否する。期待 context の再構成ではなく、実際の呼び出しを捕捉する。 |
| `mizar-kernel/src/checker.rs`: `KernelEvidenceCheckInput`, `check_kernel_evidence`; `sat_encoding.rs`: `encode_formula_evidence` | 実 target、parsed evidence、任意 context、check-kind、policy、limits が substitution/equality/CNF/SAT 検査へ入る。ProofObligation は G を否定し、ConsistencyCheck は G を肯定して goal を証明しない。通常の式木は Atom/Not/And/Or であり一般量化計算ではない。汎用 PolicyBoundedBuiltin は context matching を欠くが現 VC/ATP producer は拒否する。designation を正当な背景として扱わない。 |
| `mizar-kernel/src/checker.rs`: sole-return、typing、single-valuedness、existential、object-inhabitation、unary caller/child API; `mizar-proof/src/status.rs`: native consumer; `mizar-driver/src/request.rs`: current unary consumer | native は caller の guard/environment/currentness の下で Core を調べ、時に CFG を再構築する。論理 wire は native prerequisite の後に続き得る。元 request/input/target、実 rule/result、composition edge を分けて出力し、局所成功から FOL 同値性、汎用 evidence、Algorithm 全体の妥当性を主張しない。登録 theorem phase chain に一般 Algorithm scheduling はない。 |
| `mizar-checker/src/source_mode_definition.rs`: `validate_input_rows`; `type_checker.rs`: dependent mode/functor; `registration_resolution.rs`: `evaluate_existential_candidate` | B2 は限定 source/request/site 対応と activated registration の pattern/correctness/evidence/guard 検査を保持する。一般的 attributed declaration consumer、宣言時環境、旧新 signature event、stage-local evidence 対応は未供給。B1 の一般 lexical/import および受理済み conditional-claim chain も未対応。 |
| `mizar-proof/src/policy.rs`: `evaluate_candidate`; `mizar-artifact/src/verified_artifact.rs`: `ObligationMetadata`; `proof_witness.rs`; `mizar-proof/src/witness_store.rs` | policy は checked、外部 taint、assumed/open、diagnostic を区別する。Artifact/witness JSON は ID、要約、identity/status、witness reference の射影であり、完全な premise/goal/stage 本文ではない。利用可能なら実 witness payload を読む。metadata や accepted bit で欠けた義務内容を補わない。 |
| `mizar-cache/src/proof_reuse.rs`: `validate_proof_reuse`; `mizar-driver/src/driver.rs`: source/frontend rehydration; `frontend_adapter/{core,vc,candidate}.rs`: storage codec | reuse は class、schema/toolchain/policy/dependency/evidence/completeness を検査し、不確実なら miss。Driver cache は限定 frontend/Core 入力を復元する。theorem/Algorithm VC codec は schema と Core bytes を保存して再生成する。独立 sequent bundle や旧 stage の妥当性証明ではない。再利用 evidence は元 request/check 対応を保持し、なければ unavailable とする。 |
| `mizar-driver/src/cli.rs`: `run_batch` → `run_invocation_with_driver`; `registry.rs`: `assemble_registry`, `PhaseService`; `frontend_adapter/frontend.rs`: semicolon export | CLI Build、sealed phase service、direct request API、ATP encoder、frontend text、Artifact/witness JSON、cache codec と public export/write/encode を確認した。status 非依存の完全 production obligation bundle interface は見つからなかった。限定 theorem service は ArtifactCommit まで登録され、catalog の availability gap を全 native service の不在と解釈しない。 |

### 射影と completeness の判断

真正な生成後および実 check 呼び出しの傍らで、既存 VC/Driver owner surface 上の opt-in 読取専用 library operation を用いる。通常 Build の scheduling、受理、コストを維持する。初期 slice に新 crate、並行 IR、自動 project replay、一般 CLI 拡張は不要。所有する実体を immutable snapshot とし、status と後発 evidence は正確な content/request identity を参照する別 observation とする。根拠のある canonical bytes を再利用し、再コンパイル必須の Core storage を独立 consumer 向け本文とは見なさない。
version 付き envelope は content と observation を分ける。content は source bytes/unit/dependency 入力、Core/schema/tool/profile/policy identity、signature と安定した symbol/variable 解釈、raw VC/generated formula、全 seed disposition を持ち、request-only/native/semantic 側義務と未具体化 producer gap も列挙する。元 ID/anchor、全 premise role/本文/guard、binder 順序/free variable、lexical/path/shared assignment、goal/polarity、正確な直接/推移 prerequisite、transformation edge を保存する。no-concrete seed と unsupported operation を filtering で消さない。VcSet を尽くしただけで全 source 義務を網羅したとは主張しない。
各 source event は declaration/goal/extension ID、宣言時環境、正確な S_i/B_i、旧新 signature、導入 license 条件、support origin/status を持つ。B_0 は S_0 で閉じた整形式理論であり、B_i はそれ以前に正当に導入された定義公理のみで B_0 を拡張する。production が実際に供給する内容と authority を出力し、終端 Core/theory から過去 stage を再構成しない。条件付き生成と別途正当化された stage-local validity を区別し、終端 signature の妥当性で旧 stage を代替するには独立 model/reduct coverage 論証を要する。event/stage/background/license の欠落は現検査が成功しても incomplete とする。
元義務→discharged/backend/native request→実検査 sequent を明示的 record で結び、両端の実 formula/premise bytes を保持する。substitution、強化/削除前提、guard/polarity 変更、主張する根拠を記録する。各 check/evidence observation は正確な request、実 context、check-kind、target、profile/policy、evidence bytes/reference に結び、rejected/open/assumed を昇格させない。native record は rule、完全な operational input、caller 制限を示し、独立の正当化まで FOL coverage を incomplete に保つ。
inventory completeness、具体化した論理内容の completeness、stage/admission completeness、実 check 対応を論理妥当性から分離する。全欠落 field/link は reason と owner を持ち、cache hit で元入力 snapshot がない場合も含む。export error から complete bundle を公開しない。部分 bundle は欠落を明記する。現在ある identity だけで完全な独立 staged FOL coverage を得る profile はない。
最終的な最小 decoder/sample は formal #18/#19 と連携し、双方の interface 確認前に reference identity schema や互換性を強制しない。

### 限定 follow-up と比較 fixture

最初の実装可能 profile は source→Checker/Core→raw VC の真正な set 型 declarative reflexivity。`crates/mizar-driver/` の既存 `tests/source_load/native_theorem_vcs.rs`、`native_theorem_discharge.rs`、`native_theorem_kernel.rs`、`native_theorem_candidate.rs`、`scheduled_theorem_candidate.rs` と、元/handoff/witness を比較する `mizar-test/src/runner/proof_verification/term_proof_tests/source_theorem_reflexivity.rs` を用いる。他の mutation case の前に、この共通 source fixture を実 export setup で成立させる。既存テストは producer seam の根拠であり、一般 source closure を保証しない。
後続テストは pre-ATP/設定 ATP の元本文と実検査本文を比較し、missing/extra/wrong-origin premise、guard/goal/polarity/symbol/context、義務/seed/prerequisite の欠落、assumed と checked observation を変異させる。合法な scoped contradiction を維持し、汎用 Kernel fixture で真正な source-scoped admission を代用しない。staged definition は真正 producer がある時に future symbol/background、早すぎる公理、誤 stage、先行宣言への後発 registration、request/evidence 不一致を検査し、未供給なら gap に残す。既存 `native_algorithm.rs` と `native_disk.rs` は真正 native storage/currentness と cache rehydration を扱うが、宣言 stage や native-to-FOL semantics の欠落を補わない。今回 source fixture、受理期待値、trace credit、audit owner を変更しない。

### Local quantified sequent

`generate_source_sequent` は Proof と [Driver の射影](../../mizar-driver/ja/frontend_adapter.md#source-sequent-export) で検査済み Core と未加工の `m-seq` 生成を共有する。
対象は有効な定理 seed 一つ、引渡し一つ、未解決 VC 一つで、文脈の順序と前提参照をすべて保持する。
ガード付き定義は明示的な引用時だけ使用できる。定義の原始的な前提と定理の直接依存を区別する。
生成した副条件、方針由来の前提、異なる分割を含む場合は切り捨てずに拒否する。
各段階の導入許可と独立したソースの閉包検証は対象外。

### Implemented raw reflexivity profile

[Driver](../../../../crates/mizar-driver/src/frontend_adapter/vc.rs) の `SourceLoadInputs::native_theorem_obligation_export_with_core_vc_parents` は、捕捉済み source と raw Core/VC graph 全体の認証後、opt-in JSON bytes を返す。schema 1 は `content_id`、不変 `content`、独立した raw `observations` を持つ。ID は `mizar-driver/obligation-export/content/v1\0` と serialized content の連結の BLAKE3 である。数値 byte 配列で既存 canonical Core/formula codec と Kernel request codec を保持し、ID、origin、guard、変数、依存辺を明示する。対象は先行引用を含む set 反射律 producer であり、元の引用本体と、より強い guard-only request を併記する。この request は実際の Kernel 呼出しを記録しない。
envelope は bounded inventory/logical material と source closure、stage/admission、actual-check association を区別する。未提供の producer/stage/background/license/native justification、check/backend/evidence/cache association には owner と理由を付す。未対応・改変 graph は bundle を公開せず失敗する。通常 Build、受理、schedule は本操作を呼ばない。[実ソース export テスト](../../../../crates/mizar-driver/tests/source_load/native_theorem_vcs.rs)が interface を検証し、上記の広い比較 fixture は将来 profile に残る。

## 有界 Boolean 検証

A-BOOL の `check_source_boolean_foundation` は選択した元 base.boolean の source context、完全な typed 射影、宣言環境を認証する。locked/offline の Build 選択で所有 package/source file と client の通常の `base` 依存先を一致させ、呼出側の Module 同一性だけで別 foundation を選択できない。不変 seal は実 Mode と Kernel が検査した通常の順序数を保持し、元ソースが非循環定義・existence 引用・guard・順序を認証する。`check_source_boolean_algorithm` は元 Algorithm、Core lowering 全体、共有 CFG を再検査して Kernel の E2/E4 検査へ渡す。結果の seal は source/Core/CFG/foundation、snapshot、正確な Open VcSet の対応を保持する。各 E2 は実際の返却値を量化し、完全な結果処理と通常の事後条件一つを要求する。E2 と検証対象の E4 の定義域には入力ガードと全 requires の連言を用いる。事前条件の要求は Open のままとする。全入力での正常返却は停止性を証明する場合だけ要求する。定義域外は経路なし、失敗は経路があって結果なしとする。unsafe 節の位置を仮定として保持し、E5 への取込みを拒否する。

`BooleanAlgorithmValidation::program` は認証済み Core、CFG、公開名を Codegen に渡す。`runtime_context` は両ソースとロック済み入力を再検査して検証時のスナップショットに結び付ける。実行用の射影がなくても数学的検査は有効である。

検証結果は順序付きレシピ適用、定理参照と候補経路を保持する。基本演算だけの参照は認証済みの順序数の等式を使う。取込み時に検査器とデータ引数を含む固定済み依存の本体を再検査する。取込みごとに元の呼出し箇所と現在の文脈を照合し、[Kernel の判定](../../mizar-kernel/ja/computation.md) を使う。候補経路に返却の証明能力はない。
