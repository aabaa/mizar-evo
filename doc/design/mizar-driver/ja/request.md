# Module: request

> 正本は英語です。英語版:
> [../en/request.md](../en/request.md)。

## 目的

この module は driver-owned な build request と build session の境界を定義する。

`mizar-driver` は batch、watch、LSP 由来 build request を受け取り、submit された
各 session について検証済みの `mizar-session` snapshot を 1 つ捕捉し、置き換え
られた watch/LSP session が current として公開されることを防ぐ current-session
publication guard を公開する。この module は source loading semantics、phase
semantics、diagnostic identity、artifact serialization、LSP protocol conversion を
所有しない。

## 所有境界

ロック済みのエディター入力では、`ImportedDefinitions` は定義移動用の情報と任意の [Resolver 索引](../../mizar-resolve/ja/imports.md#locked-source-interfaces) を保持する。開いていないファイルも同一の Session スナップショットに含め、読み込み時の対応表で範囲を保存済みの元バイト列に結び付ける。`references` は元のカーソル位置から一群を選び、全参照先を検証して重複を除き、パスと出現位置の順に返す。応答時に開いた文書の版と本文、ファイル集合、保存内容、マニフェストとロックのハッシュを照合する。不完全な索引では参照検索を無効にし、個別の定義移動は独立に扱う。

`request` が所有するもの:

- batch、watch、LSP 由来 build の request 形状;
- `mizar-session::BuildRequestId` を再定義せず、watch/LSP generation の置き換えで
  session を更新する driver-level currentness lane;
- 1 つの `BuildSessionId`、1 つの request lane、1 つの `BuildSnapshot`、
  `SnapshotRegistry::create_snapshot` が返す active snapshot lease を結び付ける
  `BuildSession` record;
- scheduler submission、cancellation、event publication gate が使う lifecycle
  state transition;
- driver-owned lane-current session と `mizar-session` request-generation current
  snapshot の両方を確認してから、diagnostics、build event、artifact-boundary handoff
  を current として公開する publication guard。

`request` が所有しないもの:

- source text の parse、import resolution、type checking、VC generation、proof
  acceptance、trusted status、kernel acceptance;
- cache compatibility、cache-key validation、proof-reuse validation;
- artifact manifest transaction、artifact serialization、publication-token issuance;
- LSP document-version protocol conversion、range conversion、code action、
  editor command。

## 公開 enum の互換性

この module の public enum はすべて downstream-facing な driver envelope であり、
`#[non_exhaustive]` を付ける。D-017 では以下について exhaustive exception を記録しない:

- `BuildRequestOrigin`;
- `LspPriority`;
- `BuildSessionState`;
- `BuildSessionOutcome`;
- `PublicationDecision`。

Downstream crate はこれらの enum を match するとき wildcard arm を持たなければならない。
Crate-local code は、新しい variant を request/session lifecycle とともに review すべき
場所では、既知 variant への exhaustive match を内部に保ってよい。

## データモデル

### Request Identity と Currentness Lane

`mizar-session::BuildRequestId` は 1 つの batch/watch/LSP request generation を識別
する。driver は submit される generation ごとに新しい `BuildRequestId` を割り当て、
それを `SnapshotRegistry::create_snapshot` と
`SnapshotRegistry::is_current_for_request` に渡さなければならない。

supersession は driver-owned であり、別個の `BuildLaneId` を使う。batch build では、
lane は通常 1 つの generation だけを持つ。watch と LSP build では、2 つの generation
が同じ `BuildSnapshotId` を生む場合でも、新しい session が古い session を atomically
に置き換えられるよう、複数の edit generation が 1 つの lane を共有できる。lane と
generation は `BuildRequest` 上の driver-owned metadata であり、どちらも
`BuildSnapshotId` の一部ではなく、cache や artifact compatibility authority として
使ってはならない。

### BuildRequest

```rust
struct BuildRequest {
    id: BuildRequestId,
    lane: BuildLaneId,
    origin: BuildRequestOrigin,
    generation: BuildRequestGeneration,
    workspace_root: WorkspaceRoot,
    profile: BuildProfile,
    targets: BuildTargets,
    source_inputs: SourceInputSet,
    dependency_inputs: DependencyInputSet,
    verifier_config: VerifierConfigInput,
}

enum BuildRequestOrigin {
    Batch(BatchRequest),
    Watch(WatchRequest),
    Lsp(LspRequest),
}
```

`BuildRequest` は driver の input envelope である。何を build するか、どの
source/dependency state を snapshot に捕捉するかを指定する。mutable phase output、
cache decision、artifact handle、LSP protocol payload、render 済み diagnostic text
を含めてはならない。

batch request は CLI arguments と package defaults から作られる。watch request は、
owner-provided file-change / coalescing layer が changed path と source snapshot
input を正規化した後、watch-facing orchestrator が作る。driver は OS file
watching、debouncing、source loading、file-to-module discovery rule を所有しない。
LSP request は `mizar-lsp` bridge が protocol conversion を終えた後に作る。driver
は protocol-agnostic な open-buffer source input と priority hint だけを受け取る。

### Request Origins

```rust
struct BatchRequest {
    invocation: BatchInvocation,
}

struct WatchRequest {
    watch_root: WorkspaceRoot,
    changed_paths: Vec<NormalizedPath>,
}

struct LspRequest {
    focus: Option<LspFocus>,
    priority: LspPriority,
}
```

batch request は別の session を置き換えずに terminal status へ進める。watch
request は、次の coalesced generation が accept されたとき、同じ watch lane の以前の
session を置き換える。これは同じ `BuildSnapshotId` を捕捉した場合も含む。
same-snapshot replacement は IR publisher の no-op であり、古い session を current のまま
保つ理由ではない。LSP request は、新しい open-buffer input がその lane の古い diagnostics
を置き換えるべきとき、同じ LSP lane の以前の session を置き換える。

`LspRequest` は protocol-agnostic のままでなければならない。`mizar-session` により
正規化済みの source input と、`mizar-lsp` が選んだ priority 情報は参照できるが、
LSP range、protocol payload としての document URI、JSON-RPC id、code-action edit、
render 済み diagnostic object を含めてはならない。

### BuildSession

```rust
struct BuildSession {
    id: BuildSessionId,
    request: BuildRequest,
    captured: CapturedSnapshot,
    state: BuildSessionState,
}

struct PendingBuildRequest {
    session_id: BuildSessionId,
    request: BuildRequest,
}

struct CapturedSnapshot {
    snapshot: BuildSnapshot,
    active_snapshot_lease: SnapshotLease,
}

enum BuildSessionState {
    SnapshotCaptured,
    Submitted,
    Running,
    Cancelling,
    Finished(BuildSessionOutcome),
}

enum BuildSessionOutcome {
    Succeeded,
    Failed,
    Blocked,
    Cancelled,
    Superseded,
}
```

session は 1 つの immutable snapshot 上の 1 回の scheduler run を表す。session id は
allocator-issued で、driver/scheduler bookkeeping の local identity である。snapshot
id は content-derived で、source/dependency/toolchain/verifier input state を識別する。
task result は session snapshot に属し、session id には属さない。別 session で再利用
できるのは、target snapshot に対する owner-provided cache validation を通った場合
だけである。

`PendingBuildRequest` は accepted request の pre-snapshot record である。完全な
`BuildSession` は snapshot capture の後にだけ存在する。`SnapshotCaptured` は
`SnapshotRegistry::create_snapshot` が `BuildSnapshot` と `ActiveBuild` lease を返した
状態である。`Submitted` は driver が planned graph を scheduler へ渡した状態である。
`Running` は scheduler-owned task がまだ session の event を生成し得る状態である。
`Cancelling` は cancellation が要求され、in-flight task が safe checkpoint で停止する
ことを期待される状態である。`Finished` は terminal。

`Superseded` は、lane がより新しい current session を指す watch/LSP session の terminal
state である。superseded session は stale diagnostic data や retained explanation handle
を持ち続け得るが、それらを current として公開してはならない。

## Native runtime-context definition

G14 は限定 producer に以下の Q1–Q3 を選択する。native LSP host 有効化は後続とする。`BuildSession::capture_native_lsp` は runtime identity と workspace metadata を内部取得し、既存 captured session と native `DriverSubmitInput` を返す。root と request lifecycle 入力だけを受け、plan/hash/source list は受け取らない。取得・検証・capture の失敗は新しい diagnostic を加えず `Result<_, String>` とする。既存の明示的呼出しと承認済み active-run cache binding の契約を維持する。

### Identity and same-request association

Driver は producer 内で既存の [running-image acquisition](../en/frontend_adapter.md#native-disk-cache-preparation) を使う。Linux の実行イメージ全体、参加コードの mapping evidence、既存の BLAKE3 derive-key domain が根拠となる。限定 native profile の `ToolchainInfo` は `mizar-driver/running-native-image/v1:` と当該 producer の小文字 hex digest の連結とする。同じ値を生成 plan と capture の dependency inputs に渡す。package version、lock metadata、環境の主張、呼出し側の label からは作らない。未対応 platform/linkage や evidence 不足では当該 profile を利用できない。
これは稼働中の workspace rlib closure の識別のみである。記録された release SemVer、package constraint、選択 pin、外部 backend build、release authentication は Build の [toolchain boundary](../../mizar-build/en/planner.md#toolchain-constraint-boundary) に従う別の事実である。runtime identity の一致は pin の充足や W0306 の選択を意味しない。既存の cache compatibility operands を変更せず、異なる image の互換性も定義しない。

producer は実際に検証された plan の verifier/build aggregates に既存の [workspace_config_content_hash](../../mizar-build/en/planner.md#current-package-configuration-content-fingerprint) を適用し、`VerifierConfigInput.hash` とする。これは package-content profile の明示的選択であり、万能な実効 verifier digest ではない。既存 encoding と package ごとの defaults/computation_replay を維持し、Proof fingerprint や raw TOML hash で代用しない。runtime policy、invocation override、backend、seed、budget は別の owner 入力であり、それらを使う後続 profile は完全な association を必要とする。config-to-policy mapping は追加しない。
明示的 native root の取得、検証済み plan、そこから生成した lock/config identity、実際の runtime identity、元の source capture tuples を 1 つの不変 request に対応させる。[workspace-only projection](../../mizar-build/en/planner.md#native-workspace-only-context-inputs) は planner が所有する。configuration/runtime/dependency selection の変更後は再構築し、foreign plan/capture は既存 guard で拒否する。digest は現在の file、原子的取得、live session/publication permission、後段 footprint の完全性を証明しない。

### Default LSP profile

`BuildProfile.name = "lsp"`、normal dependency selection、Frontend までの既存 `StageConfig::frontend` composition、外部 artifact roots なしを選択する。発見した全 workspace members と実際の source inputs を使う。OpenBuffer overlay の capture/version/currentness 規則は維持する。profile 名は routing metadata であり、phase input を捏造する権限ではない。
既定 profile は source/frontend diagnostics を観測し、完全な検証済み build を主張しない。Proof/replay、artifact emission、persistent cache preparation、外部 backend は有効化しない。明示的な豊富な profile は別扱いとする。新しい diagnostic や成功扱いの fallback は定義しない。runtime/workspace input が取得不能なら当該 profile は利用不能のままとし、placeholder や空 context で置き換えない。producer は全 indexed Disk sources を一度 capture する。OpenBuffer 対応と host lifecycle 統合は後続とする。返す submit input は normal dependencies と既存 unavailable cache defaults を使い、caller は `StageConfig::frontend(vec![])` を別途 compose する。

### G14 decisions and staged handoff

- **Q1 — snapshot runtime identity:** authenticated distribution/release identity を待つ代わりに上記 image producer の versioned string を選択する。release 認証や Cache compatibility 変更は行わない。
- **Q2 — LSP default:** 広い effective-policy/dependency 入力を待つ代わりに frontend-only `lsp`、normal dependencies、optional cache 無効を選択する。完全検証は別扱いとする。
- **Q3 — initial dependency scope:** authenticated registry manifests/artifacts を待つ代わりに Build 所有の厳密な workspace-only projection を選択する。未知の metadata は producer の代わりにならない。

stage は実行しない。native executable host、overlay、stdio/lifecycle 有効化は別の後続 unit とし、この入力 profile に policy integration、semantic coverage、build 完了の credit は与えない。

## Snapshot Capture

driver は、load 済み source version、dependency artifact reference、lockfile
identity、toolchain identity、verifier configuration identity から
`mizar-session::SnapshotInput` を組み立てる。snapshot identity と validation は
`mizar-session` が所有する。

従来の summary 捕捉は次を呼ぶ:

```rust
SnapshotRegistry::create_snapshot(request.id, snapshot_input)
```

返された `BuildSnapshot` と `SnapshotLease` は `BuildSession` の `CapturedSnapshot`
部分になる。lease reason は `RetentionReason::ActiveBuild` でなければならない。後続の
retention handoff が必要になったとき、driver はこの lease を `RetentionManager` に
bridge してよい。ただし snapshot の retain は currentness を作らない。request-generation
currentness は引き続き `SnapshotRegistry::is_current_for_request` で確認し、watch/LSP
supersession currentness は driver-owned lane table で確認する。

同一の canonical snapshot input は、別 session に現れても同一の `BuildSnapshotId`
を生まなければならない。`BuildSnapshotId` の再利用は、allocator-issued な session、
request、source、source-map、lease id が再利用可能であることを意味しない。

## Commented draft capture and retention
`BuildSession::capture_commented_module` は genuine metadata と sealed Frontend payload を protected native capture に結合し、[IR handoff](../../mizar-ir/ja/projection.md#commented-draft-handoff) を一度呼び、未公開の immutable draft と required handle を session clone 間で保持する。capture 失敗時は保持内容を変えない。
`commented_module` は Session/request と publisher の currentness・publication root・physical handle・typed Frontend の readability を確認して draft を借用し、cancelled session は拒否する。未登録と available-empty は区別する。session value は IR storage を pin せず draft を保持する。自動取得・source 再読/再構成・scheduler 起動・publication 資格の昇格・Doc attachment は供給しない。

## Commented artifact emission
`BuildSession::emit_commented_module` は captured loader の package root より厳密に下の既存 artifact root へ、安全な parent 検証後に未使用の `.mizir.json` path を atomic に予約し、同時 Driver emission による上書きを防いで保持 envelope を明示的に出力する。書込み前、transaction freshness check、readback 後に retained-read 検証と全 original handle の CurrentPackage 資格を確認し、OpenBuffer/InternalOnly は拒否する。これは point check であり、新たな currentness lease ではない。
Artifact 所有の commented codec/domain で完全 readback と outer hash を得る。既存 manifest transaction に導出済み package/source/provenance と witness reference を渡し、参照ファイルを検証して実 commit を返す。precommit failure は既存 manifest/main を保持し、late failure では orphan file や commit 済み manifest が残り得る。保持 draft は変更しない。Doc validated-publication consumption は未完了。

## Native source capture

`BuildSession::capture_source_load_failures` は成功済み native capture を変えず、実 Disk load を一度だけ試みた request/error を private に保持する。元の package/loader 束縛を要求し、非対応・重複・予想外の成功は原子的に拒否する。失敗 request に SourceVersion/text を作らず、初回の全件成功 capture と nonempty native currentness 条件は維持する。[診断専用 submit](driver.md#captured-source-load-failures) は保持 error を再読込せず消費する。


`BuildRequestDraft::capture_sources(allocator, registry, sources)` は保護された `BuildSession` または `DriverSubmitError` を返す。Native `(DiskSourceLoader, SourceInput)` が入力であり、summary があれば ID 前に draft を保持する `NativeSourceVersionsProvided { request }` で拒否する。同じ generic 型の異なる allocator instance は従来どおり許可する。
通常の request/session ID 取得後、実 `load_snapshot` を一度だけ呼ぶ。失敗は既存 capture error に元 pending を保持し、再試行用 descriptor clone は caller が保持する。成功は実 summary と元 loader/返された LoadedSource/SourceInput triple を CapturedSnapshot に保持する。source ID/map は registry allocator を使う。
Session の identity/request/capture/state と捕捉 snapshot/lease は crate 内だけで変更可能。公開 `id()`、`request()`、`captured()`、`state()`、`snapshot()`、`active_snapshot_lease()` は読み取り専用で、native_sources() は元 (DiskSourceLoader, LoadedSource, SourceInput) tuple または None を公開借用し、保存領域は private のまま。内部 lifecycle と watch 強制 supersession は維持する。clone は実 raw resource を保持し、終了時に lease/buffer を自動解放しない。
CapturedSnapshot は native tuple を private な共有 Arc slice に保持し、capture/Driver/result/error clone と LSP reader は元 tuple/map object を共有する。公開借用 accessor/signature と元 tuple の値の equality は変えない。
publisher owner が実 snapshot/work unit を承認してから[準備済み submit](driver.md#captured-native-submission)を呼ぶ。捕捉は publication 権限を付与しない。registry 検索や canonical ID 一致では個別の raw/version 捕捉を復元できない。

元 tuple の借用自体は live session/editor/publication 権限を持たず、外部 consumer が Driver 保存 session、live guard と現文書検査を使う。可変 access、新 ID、再読込、retain 操作は導入しない。

## Current effective theorem policy

Cargo policy は protected native capture と再検査した公開/export 対象の
owner identity から解決する。明示対象が空なら現在の module の export に展開し、
package の不完全な展開は拒否する。未対応 software target と正規 producer のない
空でない仮定許可も拒否する。解決・証明検査・再利用の前後で Cargo 設定/member を
active configuration と再照合する。各処理では開始時の型付き読取を共有し、下位段階で
拒否された場合も終了時には再読取する。呼出し側 policy で適用最低条件を置換しない。
source/session の currentness も独立に必要である。結果の Proof policy は対象と設定を
結び付けるが、claim 閉包や公開の authority は与えない。
Build の[有効設定](../../mizar-build/ja/planner.md#effective-verification-settings)を参照する。

## Current captured caller ensures check

`BuildSession::check_current_source_unary_caller_ensures(snapshots, source, policy)` は保護された一意の native source を選び、登録済み/保持 snapshot 全体、request input、選択 SourceVersion の関連と registry request currentness を要求する。Cancelled/superseded session は拒否する。保持 byte を再読込せず imports-free local lexical profile で解析し、元の resolved/typed unary pair を認証して Core に lower し、同一呼出しの生成物と指定 policy で変更のない [Proof conjunction](../../mizar-proof/en/status.md#bounded-caller-ensures-conjunction) を呼ぶ。
pipeline の boolean または error を返す前に関連/currentness guard 全体を再確認し、current な lower error は保持する。receipt、generic status、cache、symbol、promotion、publication authority は追加しない。Driver lane と editor currentness は別境界のままである。

`BuildSession::consume_current_source_unary_caller_ensures_e4_witness_file_status(snapshots, source, policy, read, expected)` は同じ完全な capture guard と genuine reconstruction を使い、保持 snapshot で変更のない [Proof status facade](../../mizar-proof/en/status.md#caller-ensures-e4-witness-draft) を一度呼ぶ。実際の projection/slice/staged tuple 全体を最終 guard まで保持し、lower error を返す前にも検査する。stale capture error が優先する。staged-only の `consume_current_source_unary_caller_ensures_e4_witness_file` はこの API に委譲する。指定 policy の下で呼出し時点の request/capture と FILE を関連付け、local E4 publication eligibility を与える。configuration-to-policy binding、保持 currentness receipt、完全な cache collector/compatibility binding、全 algorithm promotion、永続 transport の認証済み aggregate 生成と後段 authority は deferred のままである。

`BuildSession::consume_current_source_unary_caller_ensures_e1_typing_witness_file_status(snapshots, source, policy, read, expected)` は同じ完全な前後 guard と保持 byte からの再構築を使い、変更のない [Proof E1 typing status facade](../../mizar-proof/en/status.md#caller-ensures-e1-typing-witness-draft) を一度呼ぶ。最終検査後に tuple 全体を返し、stale capture error を lower error より優先する。指定 policy の下で呼出し時点の capture association と local E1 typing publication eligibility を与え、同じ後段 authority の境界を deferred のまま保つ。

`BuildSession::consume_current_source_unary_caller_ensures_e1_single_valuedness_witness_file_status(snapshots, source, policy, read, expected)` は同じ完全な前後 capture guard と保持 byte からの再構築を使い、変更のない [Proof E1 single-valuedness status facade](../../mizar-proof/en/status.md#caller-ensures-e1-single-valuedness-witness-draft) を一度呼ぶ。実際の tuple 全体または error を最終検査まで保持し、stale capture error を優先する。指定 policy の下で呼出し時点の capture association と local E1 single-valuedness publication eligibility を与え、同じ後段 authority の境界を deferred のままとする。

`BuildSession::consume_current_source_unary_caller_ensures_e1_inhabitation_witness_file_status(snapshots, source, policy, read, expected)` は同じ完全な前後 capture guard と保持 byte からの再構築を使い、変更のない [Proof E1 inhabitation status facade](../../mizar-proof/en/status.md#caller-ensures-e1-inhabitation-witness-draft) を一度呼ぶ。実際の tuple 全体または error を最終検査まで保持し、stale capture error を優先する。指定 policy の下で呼出し時点の capture association と local E1 inhabitation publication eligibility を与え、同じ後段 authority の境界を deferred のままとする。

`BuildSession::consume_current_source_unary_caller_ensures_e2_witness_file_status(snapshots, source, policy, read, expected)` は同じ完全な前後 capture guard と保持 byte からの再構築を使い、変更のない [Proof E2 status facade](../../mizar-proof/en/status.md#caller-ensures-e2-witness-draft) を一度呼ぶ。実際の tuple 全体または error を最終検査まで保持し、stale capture error を優先する。指定 policy の下で呼出し時点の capture association と local E2 publication eligibility を与え、五つの広域 closure と owner-gated scope を含め同じ後段 authority の境界を deferred のままとする。VC53-E1 は未完了のままである。

## Current-Session Publication Boundary

driver が session output を current として公開する前に、必ず次を確認する:

```rust
driver_lanes.is_current_session(
    session.request.lane,
    session.request.generation,
    session.id,
    session.captured.snapshot.id,
) &&
snapshot_registry.is_current_for_request(session.captured.snapshot.id, session.request.id)
```

両方の確認が必要である。driver-owned lane check は、古い generation と新しい generation
が同じ `BuildSnapshotId` を持つ場合も含め、obsolete な watch/LSP session を拒否する。
`mizar-session` registry check は、captured snapshot がそれを作成した request generation
の current snapshot であり続けていることを確認する。

この combined check は次で必須である:

- current diagnostics readiness;
- current build-event stream publication;
- watch/LSP consumer へ報告する final session status;
- real artifact owner seam が committed result を報告した場合の artifact-boundary
  handoff event;
- "latest" build state を公開する将来の driver API。

どちらかの確認が失敗した場合、request layer は suppressed publication decision を
返さなければならない。後続の event layer は、その decision を、古い session をまだ
subscribe している observer 向けの protocol-agnostic な stale/suppressed event に変換
してよい。driver は stale diagnostics、phase outputs、cache decisions、artifact
records を current として付け替えてはならない。

batch session は通常 superseding generation を持たないが、driver の publication path
が 1 つの freshness rule を共有するよう、同じ guard を使う。

## Supersession

watch と LSP orchestration は、同じ driver `BuildLaneId` に fresh な
`BuildRequestId` を持つ新しい request generation を作り、その新しい session を
driver-owned lane table で current と mark することで session を supersede する。
`SnapshotRegistry::create_snapshot` は新しい request generation の current snapshot
だけを更新し、watch/LSP lane supersession authority ではない。lane table は
`BuildRequestGeneration` について monotonic でなければならない。新しい generation が
current と mark された後に、古い generation が再び current になってはならず、同じ
generation の繰り返しは同じ session/snapshot tuple に限り有効である。driver lane
table が更新された後:

- lane 内の古い session は、より新しい generation と同じ `BuildSnapshotId` を持つ
  場合でも current publication に対して obsolete になる;
- 古い in-flight task は scheduler/cancellation seam を通じて cancel される;
- 完了済みの古い結果は、owner-provided cache validation path が新しい snapshot に
  適用可能であることを証明しない限り discard される;
- diagnostic、explanation、IR retention lease は、currentness を変えずに古い
  snapshot resources を生存させてよい。

driver は supersession を freshness boundary として扱い、新しい build が成功した
証拠として扱ってはならない。失敗した新しい session も lane の current session で
あり得る。その場合、古い successful output に戻すのではなく、新しい session 自身の
diagnostics/status を公開する。

## Error Handling

snapshot creation error は、phase diagnostics を発明せず driver request/session
failure として報告する。request layer は snapshot creation error を返すとき pending
request/session context を保持し、caller が submitted request に対して failure を報告
できるようにしなければならない。driver は event delivery のために owner error を wrap
してよいが、structured identity は owner-provided error または diagnostic record のまま
でなければならない。message text は presentation であり diagnostic identity として
使ってはならない。

cancellation は driver boundary で冪等である。すでに terminal な session を cancel
しても、その session は revive されず、無関係な snapshot は release されず、stale
output は publish されない。

## Tests

task D-003 implementation は次を cover する Rust tests を追加しなければならない:

- protocol payload を漏らさない batch、watch、LSP request construction;
- `SnapshotRegistry::create_snapshot` を通じた snapshot capture;
- 同一 canonical snapshot input が session をまたいで同一 `BuildSnapshotId` を生む;
- submitted generation ごとに fresh な `BuildRequestId` を割り当てつつ、複数の
  watch/LSP generation が 1 つの driver `BuildLaneId` を共有すること;
- watch/LSP supersession が lane-current snapshot だけでなく lane-current session を
  置き換えること;
- 古い generation を current に戻そうとする stale lane-current update の拒否と、
  同じ generation を異なる session で置き換えることの拒否;
- より新しい lane-current session と同じ snapshot id を持つ古い session を含む、
  superseded watch/LSP session の obsolete publication rejection;
- lane-current-session と `SnapshotRegistry::is_current_for_request` を組み合わせた
  publication guard;
- current diagnostics/artifact publication を伴わない stale/suppressed publication
  decision;
- snapshot creation error が pending request/session context を返すこと;
- current session と既に superseded された session の idempotent cancellation。

この module は orchestration state を定義し、language behavior を変えないため、
`.miz` test は不要である。
