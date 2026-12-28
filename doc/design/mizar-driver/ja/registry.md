# Module: registry

> 正本は英語です。英語版:
> [../en/registry.md](../en/registry.md)。

## 目的

明示的な [genuine reflexivity Kernel/status service](frontend_adapter.md#genuine-reflexivity-kernel-status-service) は通常 candidate check と別経路であり、過去の提案自体はサービス登録を行わない。

この module は driver-owned な phase service registry と salsa query 境界を定義する。

`mizar-driver` は phase service を 1 つの deterministic な front door の背後で
組み立て、scheduler work を service call へ写像し、phase crate が salsa に直接
依存しないよう query/database 層を所有する。registry は実 owner seam だけを結線する。
phase adapter、producer output、artifact publication token、LSP bridge が未準備なら、
fake adapter、stub API、provisional token、一時的な仮配線を登録せず、
`external_dependency_gap` または `deferred` として記録する。

## Production composition

`StageConfig` は cutoff、artifact root、VC schema、discharge/ATP/verifier 設定、witness/main/output path を束ねる。`StageConfig::frontend(roots)` は SourceLoad/Frontend、`StageConfig::source_theorem(roots)` は既存 bounded chain の ArtifactCommit までを選ぶ。opt-in 既定値は snapshot-generation-v1/snapshot-vc-v1、snapshot-native FOF、equality/native property 対応、first-order quantifier、scoped guard predicate、TPTP、owner の既定 policy、proof-witnesses/snapshot、main.mizir.json、artifacts である。
`assemble_registry(&config)` は既存登録 method と builder 検証へ委譲する。cutoff は既存 source adapter phase に限り、PackageResolve、BackendRun、DocumentationExtract は対象外。設定は snapshot 登録、公開権限付与、service 実行、scheduler 順序変更や bounded adapter の一般化を行わない。既存 transport/path 検証 error を伝播し、custom service 注入には従来の builder を使える。
inline `mizar_driver::facade` module は driver/request/registry の入口型と既存 owner 設定型を re-export する。依存や意味的権限を追加しない。

## 所有境界

`registry` が所有するもの:

- phase service の deterministic registration、lookup、duplicate-phase rejection;
- architecture phase 0 から 16 までの service table;
- registered service を呼び出す driver-owned salsa database と query adapter;
- `phase`、`cache_key`、`execute` を含む `PhaseService` 契約;
- protocol-agnostic な driver/service 境界としての `PhaseContext` と `PhaseResult`;
- service cache-key projection の純粋性検査;
- driver query outcome から `mizar-build` が消費できる scheduler/cache-seam input への
  変換。

`registry` が所有しないもの:

- source loading、parsing、name resolution、type checking、VC generation、proof
  acceptance、trusted status、kernel acceptance、ATP winner policy、artifact
  semantics;
- `mizar-cache` の cache compatibility decision、dependency-fingerprint construction、
  proof-reuse validation、cache-store lookup、cache promotion;
- `mizar-build` の task graph readiness、worker scheduling、resource admission、
  cancellation-state propagation、scheduler result collation;
- `mizar-ir` の sealed storage internals、IR identity assignment、artifact projection
  schema;
- `mizar-artifact` の manifest transaction、artifact serialization、publication-token
  issuance;
- `mizar-diagnostics` の diagnostic-code allocation、diagnostic identity、record
  aggregation、rendering、explanation/fix resolution;
- `mizar-lsp` の protocol conversion、document-version handling、editor command
  shaping、LSP diagnostic/code-action payload。

## 公開 enum の互換性

この module の public enum はすべて downstream-facing な registry boundary type であり、
`#[non_exhaustive]` を付ける。D-017 では以下について exhaustive exception を記録しない:

- `PhaseOwner`;
- `PhaseServiceAvailability`;
- `PhaseStatus`;
- `PhaseCacheIntent`;
- `PhaseRegistryError`。

Downstream crate はこれらの enum を match するとき wildcard arm を持たなければならない。
将来の phase owner、status、cache intent、registry error は、phase semantics、cache
compatibility、proof acceptance、artifact publication、LSP authority を driver に移さずに
追加できる。

## Gap 分類

| Gap | 分類 | registry での扱い |
|---|---|---|
| phase 4-14 の real semantic phase adapter がまだ揃っていない。 | `external_dependency_gap` | owning crate が real service surface を公開するまで、その phase は未登録のままにする。 |
| real phase-15 producer output と artifact publication token が driver から利用できない。 | `external_dependency_gap` | 後続で owner-provided な artifact/proof seam だけを受け取る。publication authority を作らない。 |
| real LSP protocol bridge と event consumption は `mizar-lsp` が所有する。 | `external_dependency_gap` | registry output は protocol-agnostic に保つ。event/LSP conversion はこの module の外に置く。 |
| durable cache lookup と compatibility は `mizar-cache` が所有する。 | 後続の cache integration task が real owner API を結線するまでは `external_dependency_gap` | task 5 は driver query boundary を通じて cache-key intent だけを記録する。compatibility、lookup、proof-reuse decision は `mizar-cache` に残す。 |
| 要求された `mizar-artifact` closeout report がこの checkout に存在しない。 | `repo_metadata_conflict` | 報告のみ。driver task stream では artifact metadata を修復しない。 |
| deterministic registration と cache-key purity test のために test-only registry fixture service が必要。 | 許可される test fixture | fixture は tests 内に限定し、real phase adapter として export したり提示したりしてはならない。 |

## Task D-015 意味論アダプター readiness

Task D-015 は driver core、event stream、CLI batch entry point、watch
orchestration が存在する状態で、semantic / proof / artifact / doc phase
adapter を監査する。この task では production semantic adapter を登録しない。
real adapter は、owning crate が次の seam を同時に公開した場合だけ登録できる:

- scheduler work-unit identity と sealed parent output handle 上の
  driver-callable service input;
- synthetic payload なしで `mizar-ir` に格納できる canonical producer output;
- message-text identity ではなく `mizar-diagnostics` を通る diagnostic record
  または文書化された diagnostics bridge; bounded [resolver](frontend_adapter.md#scheduled-source-theorem-module-resolver) と [signature service](frontend_adapter.md#scheduled-source-theorem-signature-collection) は診断を生成せず、unsupported/error は Blocking とする;
- proof、cache、artifact、LSP authority が owning crate に残ること。

| Service | D-015 readiness | 分類 |
|---|---|---|
| `ModuleResolver` | [bounded theorem producer](frontend_adapter.md#native-theorem-module-publication) は sealed resolved data を供給し、明示 bounded [resolver](frontend_adapter.md#scheduled-source-theorem-module-resolver) と [signature service](frontend_adapter.md#scheduled-source-theorem-signature-collection) が各 phase を担当する。一般 resolution/signature collection、public resolver 診断の採用と artifact-backed ModuleSummary reuse は未対応。 | `external_dependency_gap` |
| `SemanticChecker` | 限定 [type checking](frontend_adapter.md#scheduled-source-theorem-type-checking)、[registration resolution](frontend_adapter.md#scheduled-source-theorem-registration-resolution)、[overload resolution](frontend_adapter.md#scheduled-source-theorem-overload-resolution) service は実 theorem metadata を公開する。一般 checker family と public diagnostic adoption は未対応。 | `external_dependency_gap` |
| `Elaborator` | 限定 [elaboration](frontend_adapter.md#scheduled-source-theorem-elaboration) と [algorithm preparation](frontend_adapter.md#scheduled-source-theorem-algorithm-preparation) service は downstream 用の実 Core/preparation 入力を公開する。一般 elaboration/control-flow family は未対応。 | `external_dependency_gap` |
| `VcService` | 実[bounded generation](frontend_adapter.md#scheduled-source-theorem-vc-generation)と[singleton discharge](frontend_adapter.md#scheduled-source-theorem-vc-discharge) serviceは未信頼module IRを供給する。一般upstream payload familyと受理proof/ATP/cache/artifact consumerは未準備。 | `external_dependency_gap` |
| `AtpService` | [bounded ATP solve](frontend_adapter.md#scheduled-source-theorem-atp-solve) と [guarded Vampire](frontend_adapter.md#scheduled-guarded-vampire-backend) は binding 付き未信頼 source evidence を公開する。general backend integration、cache reuse、witness publication は未準備。 | `external_dependency_gap` |
| `KernelService` | [local candidate](frontend_adapter.md#scheduled-source-theorem-candidate-check)、[実 Vampire candidate](frontend_adapter.md#scheduled-guarded-vampire-backend)、[genuine reflexivity status](frontend_adapter.md#genuine-reflexivity-kernel-status-service) は別 profile で通常 Kernel 権限を維持する。一般 source family と cache integration は未対応。 | `external_dependency_gap` |
| `ArtifactService` | [限定 source theorem commit](frontend_adapter.md#scheduled-source-theorem-artifactcommit) と [genuine reflexivity FILE/Artifact consumer](frontend_adapter.md#genuine-reflexivity-fileartifact-consumer) は利用可能。full source emission と coherent SnapshotPublished は未対応で、driver に publication-token authority はない。closeout report 欠落は gap table の別の report-only `repo_metadata_conflict` に残る。 | `external_dependency_gap` |
| `DocExtractionService` | `mizar-doc` workspace crate は published-input 読取りと限定 documentation prerequisite を実装済み。登録された phase-16 extraction service は未対応。 | `deferred` |

D-015 では real adapter を登録しないため、既存の registry tests が適切な coverage である:
missing service が owner gap を報告すること、test-only fixture が tests 内に留まること、
duplicate coverage が拒否されること、driver/query boundary が proof / cache / artifact /
LSP authority を移動しないことを検証している。adapter ごとの fixture test は、それぞれの
real adapter を登録する後続 task で追加しなければならない。

## Phase Service Table

registry は architecture phase または連続した phase group ごとに 1 つの service
descriptor を記録する。descriptor は 1 つ以上の phase を cover する。service 名が
異なっていても、coverage が重複すれば拒否する。各 service は、real owning crate が
adapter seam を公開するまで absent でよい。

| Service | Phases | Owner seam | Registry status |
|---|---:|---|---|
| `WorkspacePlanner` | 0 | `mizar-build` planner | Real bootstrap owner は存在する。driver task 8 が planner semantics を複製せず結線する。 |
| `SourceLoad` | 1 | `mizar-frontend` | Disk source service。[source services](frontend_adapter.md) を参照。 |
| `Frontend` | 2-3 | `mizar-frontend` | 実disk frontend。[source services](frontend_adapter.md#disk-frontend-service) を参照。 |
| `ModuleResolver` | 4-5 | `mizar-resolve` | 明示 [SourceTheoremModuleResolver](frontend_adapter.md#scheduled-source-theorem-module-resolver) と [SourceTheoremSignatureCollection](frontend_adapter.md#scheduled-source-theorem-signature-collection) は bounded phase を担当。一般 resolver/signature service は `external_dependency_gap`。 |
| `SemanticChecker` | 6-8 | `mizar-checker` | 明示限定 theorem type/registration/overload service は利用可能。一般 checker service は `external_dependency_gap`。 |
| `Elaborator` | 9-10 | `mizar-core` | 明示限定 theorem elaboration/preparation service は利用可能。一般 Core/control-flow service は `external_dependency_gap`。 |
| `VcService` | 11-12 | `mizar-vc` | 明示[bounded generation](frontend_adapter.md#scheduled-source-theorem-vc-generation)と[singleton discharge](frontend_adapter.md#scheduled-source-theorem-vc-discharge)は利用可能。全generation/discharge profileとproof/ATP/cache/artifact統合は `external_dependency_gap` のまま。 |
| `AtpService` | 13 | `mizar-atp` | bounded [AtpSolve](frontend_adapter.md#scheduled-source-theorem-atp-solve) と opt-in [guarded Vampire BackendRun](frontend_adapter.md#scheduled-guarded-vampire-backend) を明示登録できる。general ATP/policy/evidence integration は `external_dependency_gap`。 |
| `KernelService` | 14 | `mizar-kernel`/`mizar-proof` | [local candidate check](frontend_adapter.md#scheduled-source-theorem-candidate-check)、[実 Vampire candidate check](frontend_adapter.md#scheduled-guarded-vampire-backend)、[genuine reflexivity status](frontend_adapter.md#genuine-reflexivity-kernel-status-service) を別々の限定 profile で供給する。一般受理統合は owner 作業。 |
| `ArtifactService` | 15 | `mizar-artifact` と producer seam | 明示限定 source theorem と genuine reflexivity FILE/Artifact commit は利用可能。full emission は `external_dependency_gap` のまま。registry は publication token を作らない。 |
| `DocExtractionService` | 16 | `mizar-doc` | [ソース文書コマンド](cli.md#source-documentation)は対象パッケージとスナップショットに限定した `SourceDocumentation` 出力を要求ごとに登録する。公開後の汎用サービスは `deferred` のまま。 |

Rust registry は concrete な phase key として
`mizar-build::task_graph::PipelinePhase` を使う。一部の `PipelinePhase` variant は
architecture subphase を意図的にまとめている。`Frontend` は lexing/parsing phases 2-3
を cover し、`BackendRun` は ATP dispatch の backend execution subphase である。
したがって registry の内部 rank は現在の `PipelinePhase` variant に対する deterministic
ordering であり、上の表の architecture phase number を置き換えるものではない。

registry は submitted task に対して missing-service diagnostic を公開してよいが、その
diagnostic は欠けている owner seam を識別しなければならない。phase を emulate したり、
output handle を fabricate したり、phase を complete と mark してはならない。

## データモデル

### PhaseService

registry-level trait は概念上の形である。task 5 は、利用可能な owner API に合う具体的な
Rust type parameter または object-safe adapter を選んでよい。

```rust
trait PhaseService {
    fn phase(&self) -> PhaseDescriptor;
    fn cache_key(&self, input: &PhaseInput, context: &PhaseCacheContext) -> PhaseCacheIntent;
    fn execute(&self, input: PhaseInput, context: PhaseExecutionContext<'_>) -> PhaseResult;
}
```

`phase` は次を含む descriptor を返す:

- service name;
- cover する architecture phase または連続 phase range;
- cache と query identity に使う service schema/version;
- owning crate または adapter owner;
- `execute` から期待される output kind family。

descriptor は registration identity であり、semantic authority ではない。phase の意味は
architecture spec と owning phase crate から来る。

`cache_key` は、与えられた input identity と context identity field から cache-key
intent または owner-provided cache-key request への純粋な projection である。cache
lookup は行わず、cache compatibility も決定しない。real cache seam が結線された後、
driver-owned query boundary が canonical `CacheKey` と lookup result の構築/検証を
`mizar-cache` に依頼する。

`execute` は 1 つの immutable input について owner service を実行し、structured output
を返す。scheduler state を mutate したり、event を直接 publish したり、artifact を
write したり、LSP payload へ変換したり、proof/cache/artifact record を trusted status
へ昇格したりしてはならない。

PhaseService は std::any::Any も継承し、direct query-boundary call も含め concrete implementer に static を要求する。non-static 借用 implementer は対象外であり、登録 service は既に static な所有を要求される。既存 service_for_phase lookup を crate-visible とし、明示的 native Disk cached scheduling 経路が実装の TypeId を組込み SourceLoadService/FrontendService と比較できるようにする。上書き可能な identity 宣言や新 field は作らず、descriptor/query/通常 dispatch は維持する。

### PhaseContext

```rust
struct PhaseContext {
    snapshot: BuildSnapshotId,
    work_unit: WorkUnit,
}

struct PhaseCacheContext {
    common: PhaseContext,
    input_identities: PhaseInputIdentities,
}

struct PhaseExecutionContext<'a> {
    common: PhaseContext,
    cancellation: Option<CancellationToken>,
    diagnostics: Option<DiagnosticSink>,
    output_publisher: Option<Arc<PhaseOutputPublisher>>,
    parent_outputs: Vec<SealedParentOutputHandle>,
    source_load: Option<SourceLoadInputs<'a>>,
}
```

`PhaseContext` は immutable な共通 driver/service identity 境界である。
`PhaseCacheContext` は `cache_key` に渡される narrowed view であり、purity contract が
許す immutable identity data だけを含む。`PhaseExecutionContext` は `execute` に渡され、
execution に必要な owner handle を含む。`PhaseInputIdentities`、
`PhaseDispatchInputBundle`、`SealedParentOutputHandle` は `mizar-ir` が所有する。
driver registry は scheduler-selected dispatch で IR 所有 bundle を消費する front door
にすぎない。各 field は owner seam への参照である:

- snapshot id は `request` と `mizar-session` から来る;
- session id と request generation は driver query/event/publication layer に残し、
  すべての `PhaseService` context から除外する;
- work-unit identity と cancellation は `mizar-build` から消費する;
- diagnostics は `mizar-diagnostics` producer sink と record を通る;
- output sealing は `mizar-ir` publisher/storage handle を通る。
- seal 済み parent output は、snapshot/currentness validation 後に `mizar-ir`
  dispatch input handle を通る。

output publisher と diagnostics handle は、real producer adapter がまだ external
dependency gap であるため optional である。parent output handle は、IR 所有
`PhaseDispatchInputProvider` が scheduler-selected task の validated snapshot-bound
dispatch bundle を供給する場合にだけ存在する。real adapter は registry context が供給する
owner handle を使うか、`external_dependency_gap` を報告しなければならない。private
sink、output store、生の parent-output hash、publication token で context を迂回しては
ならない。

`PhaseContext` は mutable scheduler internals、wall-clock time、worker id、event
subscriber、LSP protocol payload、artifact manifest transaction、owning crate から
提供されていない cache-store handle、cache lookup handle、publication token を公開しては
ならない。cache lookup は、`cache_key` が pure intent を返した後、`PhaseService` method
の外側にある driver-owned query adapter で行う。

### PhaseResult

```rust
struct PhaseResult {
    status: PhaseStatus,
    diagnostics: Vec<DiagnosticBatch>,
    output_refs: Vec<AnyPhaseOutputRef>,
    cache_observation: Option<PhaseCacheObservation>,
    artifact_commit: Option<mizar_artifact::manifest::ManifestCommit>,
}
```

公開 `artifact_commit` field は既存 owner operation の transport で、invocation receipt や publication authority ではない。`complete()` と cached SourceLoad/Frontend result は None とする。直接 registry result や caller 設定 field は event 受理を与えず、producer/task/current-output guard は [Driver Artifact Boundary](driver.md#artifact-boundary) が所有する。

`PhaseStatus` は driver/scheduler status projection である:

- `Complete` は、その phase が dependent に必要な output をすべて生成したことを表す;
- `Recoverable` は syntax-only または development 機能は継続できるが、semantic
  acceptance と proof status は degraded metadata を使ってはならないことを表す;
- `Blocking` は対象 unit の dependent work だけを停止する;
- `Fatal` は global build state を信頼できないため session を停止する;
- `Cancelled` は current output を公開せず cooperative cancellation を記録する。

status は proof acceptance、trusted status、cache compatibility、artifact publication
ではない。diagnostics は structured record/batch であり、render 済み message text は
決して identity ではない。

## Registration Rules

registration は session の scheduler submission 前に builder を通じて行う。builder は
immutable な `PhaseRegistry` を生成する。

1. 各 service descriptor を normalize する。
2. first covered phase、covered phase span、service name、schema version で descriptor
   を sort する。
3. architecture phase 0 から 16 のいずれかで coverage が重複したら拒否する。
4. phase span が空、非連続、0 から 16 の範囲外、または service table と互換しない
   descriptor を拒否する。
5. 後続の spec update が ownership を変えない限り、この spec に記録された owning-crate
   seam と異なる phase owner を主張する descriptor を拒否する。
6. table を freeze し、lookup order が registration order、hash-map order、plugin
   discovery order に依存しないようにする。

phase lookup は registered service descriptor、または gap classification を持つ
missing-service error のどちらかを返す。missing service は synthetic phase output を
決して生成しない。

## Cache-Key Purity Contract

`PhaseService::cache_key` が依存してよいもの:

- `BuildSnapshotId` と immutable snapshot content identity;
- package、module、work-unit、phase、output-kind identity;
- source hash、dependency artifact hash、lockfile hash、toolchain identity、language
  edition、verifier policy/configuration hash、owner schema version;
- owner-provided dependency slice または fingerprint;
- deterministic phase input hash と sealed parent output identity。

依存してはならないもの:

- `BuildSessionId`、`BuildRequestId`、`BuildLaneId`、request generation、watch/LSP
  supersession state;
- scheduler worker count、worker id、ready-queue timing、cancellation timing、event
  subscriber state、wall-clock time、input identity に記録されていない random seed、
  environment variable、declared source/dependency/artifact identity の外側にある
  filesystem metadata;
- render 済み diagnostic text、CLI progress formatting、LSP document-version payload、
  JSON-RPC id、protocol conversion 後の editor range、code action;
- previous cache hit/miss timing、cache-store directory iteration order、artifact commit
  order。

task 5 implementation は purity harness を含めなければならない。等価な input と context
identity で `cache_key` を 2 回実行したら、同一の intent/hash data を返さなければならない。
禁止された runtime/session field だけを変えても cache-key intent は変わってはならない。
必要な content identity を変えた場合は、intent が変わるか、明示的な uncacheable/no-key
result を返さなければならない。harness は test-only fixture service を使ってよいが、
production code は fake phase adapter を出荷してはならない。

## Salsa Query Boundary

`mizar-driver` は orchestration に使う salsa database を所有する。phase crate は pure
service を公開し、salsa に直接依存してはならない。そうしないと driver/query-engine の
lifetime と invalidation policy が semantic owner に漏れる。

registry は 1 つの driver process について driver database を作成または借用する。各
`BuildSession` について、driver は次の immutable input query を install する:

- captured `BuildSnapshot` identity と snapshot input summary;
- phase registry descriptor table;
- `mizar-build` 由来の phase 0 `BuildPlan` data;
- `mizar-build` が供給する task graph/work-unit identity;
- 各 phase が必要とする sealed parent output handle と diagnostic batch;
- verifier configuration と build profile identity。

derived query は snapshot id、phase descriptor、work unit、service schema version、
input-handle hash、owner dependency fingerprint で key 付けされる。derived query は次を
計算してよい:

- service cache-key intent;
- 後続の `mizar-cache` owner seam が使う cache-key intent と query observation;
- 後続の cache lookup が miss した、または disabled の場合の phase execution result;
- task の scheduler-visible output reference と diagnostic batch。

cancellation は cached query identity の semantic input ではない。cancellation token は
safe checkpoint で execution を停止し `Cancelled` を返してよいが、完了済み semantic
output を変えてはならない。古い snapshot/session の obsolete query result は diagnostics
や cache validation のために retain され得るが、current publication の前には request
module の publication guard を通らなければならず、別 snapshot で reuse する前には
`mizar-cache` validation を通らなければならない。

## Scheduler And Cache Seams

registry/driver layer は work を `mizar-build` へ submit する。scheduler semantics を
複製しない。scheduler は readiness、dependency blocking、resource admission、
cancellation propagation、terminal task state、canonical collation を所有する。
registry が提供するもの:

- 各 task の phase span を満たせる service を説明する registered service descriptor;
- scheduler が task execution を要求した場合だけ service work を実行する query adapter;
- `mizar-cache` が validation した後、`mizar-build` cache seam が受け取る形の
  caller-supplied cache decision。

validated cache hit は execution skip であり、completed scheduler dependency である。
proof evidence、semantic acceptance、trusted status、artifact publication authority では
ない。

## Diagnostics, Artifacts, And LSP Boundaries

phase service は `mizar-diagnostics` producer sink を通じて diagnostics を emit してよい。
registry は structured record と producer identity を保たなければならず、message text を
identity として扱ってはならない。

phase service は `mizar-ir` handle を通じて output を seal してよい。registry は publish
後の raw mutable IR value を公開してはならず、`mizar-ir` lineage、projection、
cache-adapter authority を local に構築してはならない。

artifact commit は artifact/proof/producer owner への handoff のままである。real artifact
publication token または producer output が利用できない場合、registry は
`external_dependency_gap` を記録し、publication の手前で停止する。

LSP protocol conversion は `mizar-lsp` に残る。registry は protocol-agnostic な phase
result と diagnostic readiness を後続の event stream へ渡してよいが、LSP diagnostic、
code action、document edit、JSON-RPC response、editor publication decision を作っては
ならない。

## Implementation で必要なテスト

task 5 は focused test を追加しなければならない:

- input order に依存しない deterministic registration;
- architecture phase ごとの duplicate coverage rejection;
- real owner seam の欠落が synthetic output なしで classified gap として報告されること;
- test-only fixture service による `PhaseService::cache_key` purity;
- registry が driver-local salsa/query boundary を作成または所有し、service の
  `cache_key`/`execute` call が registry query adapter を通じて仲介されることを示す
  positive guard;
- registry を通じて syntax/parser/phase owner crate が driver または salsa dependency を
  得ていないことを確認する salsa/query-boundary source scan。scan 対象 owner set は
  `mizar-lexer`、`mizar-syntax`、`mizar-parser`、`mizar-frontend`、`mizar-resolve`、
  `mizar-checker`、`mizar-core`、`mizar-vc`、`mizar-atp`、`mizar-kernel`、
  `mizar-proof`、`mizar-artifact`、`mizar-doc`;
- registry が cache compatibility、proof acceptance、artifact publication token、LSP
  payload、scheduler readiness semantics を構築しないことを示す boundary guard。

`SourceLoadInputs` は実 `CapturedSnapshot` を任意に借用して[Native service](frontend_adapter.md#native-captured-sources)へ運ぶ。Driver の二つの構築箇所から discovery/SourceLoad/Frontend が同じ捕捉を共有する。summary は Native 承認ではなく、登録 descriptor と owner rank は維持する。

register_source_theorem_atp_solve(policy,logic_profile,concrete_format)->Result<&mut Self,String>は[sole owner](frontend_adapter.md#scheduled-source-theorem-atp-solve)に従いcurrent transport可能configを登録し、未知future transportを登録前拒否する。実producer support errorとは別のadmissionである。

明示fallible register_source_theorem_candidate_check builderは[単一service owner](frontend_adapter.md#scheduled-source-theorem-candidate-check)に従い、実設定descriptorと登録前未知transport拒否を維持する。

明示的 opt-in `register_source_theorem_candidate_check_with_witness_files` は [service の単一所有者](frontend_adapter.md#scheduled-source-theorem-candidate-witness-data)に従い、旧登録は Kernel pair だけの出力を維持する。

[genuine FILE/Artifact consumer](frontend_adapter.md#genuine-reflexivity-fileartifact-consumer) は明示的な twelve-service opt-in profile であり、通常 assembly と candidate profile は既存ガードを維持する。
